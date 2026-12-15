//! Inspect authored CSS without rewriting the cascade.
//!
//! ```
//! let report = stylescope::analyze(".link { color: teal }");
//! assert_eq!(report.stats.declarations, 1);
//! assert_eq!(report.stats.selectors[0].specificity, [0, 1, 0]);
//! ```
#![forbid(unsafe_code)]
mod scan;
mod selector;
mod values;
use flate2::{Compression, write::GzEncoder};
pub use selector::{Selector, Weight};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::io::Write;

/// Exact authored spellings mapped to their occurrence counts.
pub type Counts = BTreeMap<String, usize>;

#[derive(Debug, Default, Serialize, Deserialize, Clone)]
pub struct Rule {
    pub selector: String,
    pub declarations: usize,
    pub line: u32,
    pub fingerprint: String,
}

/// Counts within the entire stylesheet or a media condition.
#[derive(Debug, Default, Serialize, Deserialize, Clone)]
pub struct Stats {
    pub rules: Vec<Rule>,
    pub selectors: Vec<Selector>,
    pub declarations: usize,
    pub properties: BTreeMap<String, Counts>,
    pub important: Counts,
    pub vendor: Counts,
    pub resets: Counts,
    pub redundant: Counts,
    pub colors: Counts,
    pub font_sizes: Counts,
    pub font_families: Counts,
    pub at_rules: Counts,
    pub conditions: BTreeMap<String, Counts>,
    pub skipped: usize,
}

#[derive(Debug, Default, Serialize, Deserialize, Clone)]
pub struct Media {
    pub query: String,
    pub stats: Stats,
}

#[derive(Debug, Default, Serialize, Deserialize, Clone)]
pub struct Summary {
    pub unique_pairs: usize,
    pub unique_values: usize,
    pub unique_ratio: f64,
    pub max_rule: usize,
    pub average_rule: f64,
    pub specificity_max: u32,
    pub specificity_average: f64,
    pub max_weight: Weight,
    pub specificity_graph: Vec<u32>,
    pub selector_types: Counts,
    pub repeated: Counts,
    pub duplicates: Counts,
    pub complex: usize,
    pub score: usize,
    pub advice: Vec<String>,
}

/// A serializable report. Graphs use source order, including nested rules.
#[derive(Debug, Default, Serialize, Deserialize, Clone)]
pub struct Report {
    pub bytes: usize,
    pub gzip: usize,
    pub stats: Stats,
    pub media: Vec<Media>,
    pub summary: Summary,
}

fn bump(map: &mut Counts, key: &str) {
    if let Some(n) = map.get_mut(key) {
        *n += 1
    } else {
        map.insert(key.to_owned(), 1);
    }
}
fn merge_map(a: &mut Counts, b: Counts) {
    for (k, v) in b {
        *a.entry(k).or_default() += v;
    }
}
fn join_maps(a: &mut BTreeMap<String, Counts>, b: BTreeMap<String, Counts>) {
    for (k, v) in b {
        merge_map(a.entry(k).or_default(), v)
    }
}
impl Stats {
    fn merge(&mut self, other: Self) {
        self.rules.extend(other.rules);
        self.selectors.extend(other.selectors);
        self.declarations += other.declarations;
        self.skipped += other.skipped;
        join_maps(&mut self.properties, other.properties);
        join_maps(&mut self.conditions, other.conditions);
        merge_map(&mut self.important, other.important);
        merge_map(&mut self.vendor, other.vendor);
        merge_map(&mut self.resets, other.resets);
        merge_map(&mut self.redundant, other.redundant);
        merge_map(&mut self.colors, other.colors);
        merge_map(&mut self.font_sizes, other.font_sizes);
        merge_map(&mut self.font_families, other.font_families);
        merge_map(&mut self.at_rules, other.at_rules);
    }
    /// Return rule and selector indices, descending by size and full specificity respectively.
    pub fn rankings(&self) -> (Vec<usize>, Vec<usize>) {
        let mut rules: Vec<_> = (0..self.rules.len()).collect();
        let mut selectors: Vec<_> = (0..self.selectors.len()).collect();
        rules.sort_by_key(|&i| std::cmp::Reverse(self.rules[i].declarations));
        selectors.sort_by_key(|&i| std::cmp::Reverse(self.selectors[i].specificity));
        (rules, selectors)
    }
    /// Compute project-wide uniqueness, graphs, exact duplicate occurrences and score.
    pub fn summarize(&self) -> Summary {
        use std::collections::{HashMap, HashSet};
        let mut result = Summary::default();
        let mut values = HashSet::new();
        for entries in self.properties.values() {
            result.unique_pairs += entries.len();
            values.extend(entries.keys());
        }
        result.unique_values = values.len();
        result.unique_ratio = result.unique_pairs as f64 / self.declarations.max(1) as f64;
        let mut seen = HashSet::new();
        let mut sum = 0;
        for r in &self.rules {
            sum += r.declarations;
            result.max_rule = result.max_rule.max(r.declarations);
            if !seen.insert(&r.fingerprint) {
                bump(&mut result.duplicates, &r.selector)
            }
        }
        result.average_rule = sum as f64 / self.rules.len().max(1) as f64;
        let mut names = HashMap::new();
        let mut total = 0u64;
        let mut types = [0; 6];
        for s in &self.selectors {
            *names.entry(s.text.as_str()).or_insert(0usize) += 1;
            for (i, v) in types.iter_mut().enumerate() {
                *v += usize::from(s.kinds & (1 << i) != 0);
            }
            let value = selector::chart(s.specificity);
            result.specificity_max = result.specificity_max.max(value);
            result.max_weight = result.max_weight.max(s.specificity);
            result.specificity_graph.push(value);
            total += value as u64;
            if s.complexity > 4 || s.specificity[0] > 0 || s.specificity[1] > 4 {
                result.complex += 1
            }
        }
        result.selector_types = [
            "id",
            "class",
            "attribute",
            "pseudoClass",
            "pseudoElement",
            "type",
        ]
        .into_iter()
        .zip(types)
        .map(|(n, v)| (n.into(), v))
        .collect();
        result.specificity_average = total as f64 / self.selectors.len().max(1) as f64;
        result.repeated = names
            .into_iter()
            .filter(|(_, n)| *n > 1)
            .map(|(k, n)| (k.into(), n))
            .collect();
        let penalties = [
            (
                result.duplicates.values().sum::<usize>(),
                self.rules.len(),
                30,
                "duplicate rules. Review cascade order before merging",
            ),
            (
                self.redundant.values().sum(),
                self.declarations,
                25,
                "repeated declarations. Check the last occurrence within each block",
            ),
            (
                self.important.values().sum(),
                self.declarations,
                20,
                "important declarations. Consider cascade layers for overrides",
            ),
            (
                result.complex,
                self.selectors.len(),
                25,
                "high-weight or deep selectors. Consider shorter scopes or :where()",
            ),
        ];
        let mut loss = 0.0;
        for (count, base, weight, message) in penalties {
            if count > 0 {
                result.advice.push(format!("{count} {message}."));
                loss += weight as f64 * count as f64 / base.max(1) as f64;
            }
        }
        result.score = 100usize.saturating_sub(loss.round() as usize);
        result
    }
}

impl Report {
    /// Combine independent files in caller order. Gzip totals assume separate transfers.
    pub fn combine(reports: impl IntoIterator<Item = Self>) -> Self {
        let mut project = Self::default();
        for r in reports {
            project.bytes += r.bytes;
            project.gzip += r.gzip;
            project.stats.merge(r.stats);
            project.media.extend(r.media);
        }
        project.summary = project.stats.summarize();
        project
    }
}

/// Tolerant syntax analysis. Check `stats.skipped` for discarded fragments.
pub fn analyze(css: &str) -> Report {
    let mut report = Report {
        bytes: css.len(),
        ..Default::default()
    };
    #[cfg(not(target_arch = "wasm32"))]
    if css.len() >= 512 * 1024
        && rayon::current_thread_index().is_none()
        && std::thread::available_parallelism().is_ok_and(|n| n.get() > 1)
    {
        std::thread::scope(|scope| {
            let gzip = scope.spawn(|| compressed(css));
            scan::stylesheet(css, &mut report);
            report.summary = report.stats.summarize();
            report.gzip = gzip.join().expect("gzip worker");
        });
        return report;
    }
    report.gzip = compressed(css);
    scan::stylesheet(css, &mut report);
    report.summary = report.stats.summarize();
    report
}

fn compressed(css: &str) -> usize {
    let mut gzip = GzEncoder::new(Vec::new(), Compression::default());
    gzip.write_all(css.as_bytes()).expect("in-memory gzip");
    gzip.finish().expect("finish in-memory gzip").len()
}

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen::prelude::wasm_bindgen]
pub fn inspect(css: &str) -> String {
    serde_json::to_string(&analyze(css)).expect("finite metrics")
}

// Finish a component before recording the next token's byte offset.
fn skip_component(p: &mut cssparser::Parser) {
    let _ = p.parse_nested_block::<_, _, ()>(|q| {
        while q.next().is_ok() {}
        Ok(())
    });
}
