use std::{env, fs, time::Instant};
fn main() {
    let Some(path) = env::args().nth(1) else {
        return;
    };
    let css = fs::read_to_string(path).unwrap();
    let t = Instant::now();
    let r = stylescope::analyze(&css);
    let ms = t.elapsed().as_secs_f64() * 1000.;
    println!(
        "[{ms},{},{},{},{},{},{},{},{}]",
        r.stats.rules.len(),
        r.stats.selectors.len(),
        r.stats.declarations,
        r.stats.properties.len(),
        r.summary.unique_pairs,
        r.media.len(),
        r.summary.specificity_max,
        r.gzip
    );
}
