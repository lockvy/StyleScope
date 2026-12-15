//! Native I/O, parallel execution and CI policy. No filesystem access in the library.
mod output;
use clap::{Parser, ValueEnum};
use rayon::prelude::*;
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    fs,
    io::{self, Read, Write},
    path::{Path, PathBuf},
    process::ExitCode,
};
use stylescope::{Report, analyze};
use walkdir::WalkDir;

type Result<T> = std::result::Result<T, Box<dyn std::error::Error + Send + Sync>>;

#[derive(Clone, Copy, ValueEnum)]
enum Format {
    Text,
    Json,
    Csv,
    Html,
    Pdf,
}
#[derive(Parser)]
#[command(version, about = "Measure CSS, compare revisions and enforce budgets")]
struct Args {
    /// CSS file, directory, saved JSON or - for stdin
    #[arg(default_value = "-")]
    input: PathBuf,
    /// Compare with earlier CSS, directory or saved JSON
    #[arg(long)]
    before: Option<PathBuf>,
    /// Report encoding
    #[arg(short, long, value_enum, default_value = "text")]
    format: Format,
    /// Write to a new file instead of stdout
    #[arg(short, long)]
    output: Option<PathBuf>,
    /// JSON limits. Exit 2 when exceeded
    #[arg(long)]
    budget: Option<PathBuf>,
    /// Reuse per-file reports in .stylescope/cache
    #[arg(long)]
    cache: bool,
    /// Save a new JSON snapshot in .stylescope/history
    #[arg(long, value_name = "NAME")]
    save: Option<String>,
    /// List saved snapshot paths and exit
    #[arg(long)]
    history: bool,
}

#[derive(Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
struct Budget {
    bytes: Option<usize>,
    gzip: Option<usize>,
    rules: Option<usize>,
    selectors: Option<usize>,
    declarations: Option<usize>,
    colors: Option<usize>,
    specificity: Option<usize>,
    min_score: Option<usize>,
}

type Metrics = BTreeMap<&'static str, usize>;
fn metrics(r: &Report) -> Metrics {
    let s = &r.stats;
    BTreeMap::from([
        ("bytes", r.bytes),
        ("gzip", r.gzip),
        ("rules", s.rules.len()),
        ("selectors", s.selectors.len()),
        ("declarations", s.declarations),
        ("properties", s.properties.len()),
        ("unique_values", r.summary.unique_values),
        ("colors", s.colors.len()),
        ("media", r.media.len()),
        ("specificity", r.summary.specificity_max as usize),
        ("duplicates", r.summary.duplicates.values().sum()),
        ("redundant", s.redundant.values().sum()),
        ("important", s.important.values().sum()),
        ("skipped", s.skipped),
        ("score", r.summary.score),
    ])
}
impl Budget {
    fn violations(&self, m: &Metrics) -> Vec<String> {
        let mut messages = vec![];
        for (key, limit) in [
            ("bytes", self.bytes),
            ("gzip", self.gzip),
            ("rules", self.rules),
            ("selectors", self.selectors),
            ("declarations", self.declarations),
            ("colors", self.colors),
            ("specificity", self.specificity),
        ] {
            if let Some(max) = limit.filter(|&limit| m[key] > limit) {
                messages.push(format!("{key} {} exceeds {max}", m[key]))
            }
        }
        if let Some(min) = self.min_score.filter(|&min| m["score"] < min) {
            messages.push(format!("score {} below {min}", m["score"]))
        }
        messages
    }
}

#[derive(Serialize)]
struct Export {
    #[serde(flatten)]
    report: Report,
    metrics: Metrics,
    delta: BTreeMap<&'static str, i64>,
    violations: Vec<String>,
}

fn file(path: &Path, cache: bool) -> Result<Report> {
    let css = fs::read_to_string(path).map_err(|e| format!("{} — {e}", path.display()))?;
    if !cache {
        return Ok(analyze(&css));
    }
    let folder = Path::new(".stylescope/cache");
    fs::create_dir_all(folder)?;
    let key = blake3::hash(css.as_bytes());
    let location = folder.join(format!("{}-{key}.json", env!("CARGO_PKG_VERSION")));
    if let Ok(bytes) = fs::read(&location)
        && let Ok(report) = serde_json::from_slice(&bytes)
    {
        return Ok(report);
    }
    let report = analyze(&css);
    let temp = location.with_extension(format!(
        "{}.{}.tmp",
        std::process::id(),
        rayon::current_thread_index().unwrap_or_default()
    ));
    write_new(&temp, &serde_json::to_vec(&report)?)?;
    if let Err(e) = fs::rename(&temp, &location) {
        fs::remove_file(temp)?;
        if !location.is_file() {
            return Err(e.into());
        }
    }
    Ok(report)
}
fn load(path: &Path, cache: bool) -> Result<Report> {
    if path == Path::new("-") {
        let mut css = String::new();
        io::stdin().read_to_string(&mut css)?;
        return Ok(analyze(&css));
    }
    if !path.is_dir() {
        if path.extension().is_some_and(|e| e == "json") {
            let mut report: Report =
                serde_json::from_reader(io::BufReader::new(fs::File::open(path)?))?;
            report.summary = report.stats.summarize();
            return Ok(report);
        }
        return file(path, cache);
    }
    let mut paths = vec![];
    for entry in WalkDir::new(path)
        .sort_by_file_name()
        .into_iter()
        .filter_entry(|e| {
            e.depth() == 0
                || !matches!(
                    e.file_name().to_str(),
                    Some("node_modules" | "target" | ".stylescope" | ".git")
                )
        })
    {
        let entry = entry?;
        if entry.file_type().is_file()
            && entry
                .path()
                .extension()
                .is_some_and(|e| e.eq_ignore_ascii_case("css"))
        {
            paths.push(entry.into_path())
        }
    }
    if paths.is_empty() {
        return Err("No CSS files found".into());
    }
    let reports: Vec<_> = paths
        .par_iter()
        .map(|p| file(p, cache))
        .collect::<Result<_>>()?;
    Ok(Report::combine(reports))
}
fn write_new(path: &Path, bytes: &[u8]) -> Result<()> {
    fs::File::create_new(path)
        .map_err(|e| format!("{} — {e}", path.display()))?
        .write_all(bytes)?;
    Ok(())
}
fn run(a: Args) -> Result<bool> {
    let folder = Path::new(".stylescope/history");
    if a.history {
        if folder.exists() {
            let mut files = fs::read_dir(folder)?
                .map(|e| e.map(|e| e.path()))
                .collect::<io::Result<Vec<_>>>()?;
            files.sort();
            for file in files {
                println!("{}", file.display());
            }
        }
        return Ok(false);
    }
    let budget: Budget = match a.budget {
        Some(path) => serde_json::from_slice(&fs::read(path)?)?,
        None => Budget::default(),
    };
    if a.input == Path::new("-") && a.before.as_deref() == Some(Path::new("-")) {
        return Err("stdin cannot be used twice".into());
    }
    let report = load(&a.input, a.cache)?;
    let current = metrics(&report);
    let mut delta = BTreeMap::new();
    if let Some(before) = a.before {
        let prior = metrics(&load(&before, a.cache)?);
        for (&key, &value) in &current {
            delta.insert(key, value as i64 - prior[key] as i64);
        }
    }
    let violations = budget.violations(&current);
    let export = Export {
        report,
        metrics: current,
        delta,
        violations,
    };
    if let Some(name) = a.save {
        if name.is_empty()
            || !name
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
        {
            return Err("Use letters, digits, _ or - for snapshot names".into());
        }
        fs::create_dir_all(folder)?;
        write_new(
            &folder.join(format!("{name}.json")),
            &serde_json::to_vec(&export)?,
        )?;
    }
    let bytes = output::render(&export, a.format)?;
    if let Some(path) = a.output {
        write_new(&path, &bytes)?
    } else {
        io::stdout().write_all(&bytes)?
    }
    for v in &export.violations {
        eprintln!("budget: {v}")
    }
    Ok(!export.violations.is_empty())
}
fn main() -> ExitCode {
    match run(Args::parse()) {
        Ok(false) => ExitCode::SUCCESS,
        Ok(true) => ExitCode::from(2),
        Err(e) => {
            eprintln!("stylescope: {e}");
            ExitCode::FAILURE
        }
    }
}
