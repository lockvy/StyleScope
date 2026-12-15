use stylescope::{Report, analyze};
#[test]
fn upstream_fixture() {
    let report = analyze(include_str!("fixtures/upstream.css"));
    let s = &report.stats;
    assert_eq!(
        (s.rules.len(), s.selectors.len(), s.declarations),
        (12, 11, 22)
    );
    assert_eq!(
        report.summary.specificity_graph,
        [10, 100, 10, 10, 11, 30, 10, 20, 20, 1, 10]
    );
    assert_eq!(report.summary.repeated[".red"], 2);
    assert_eq!(s.vendor.values().sum::<usize>(), 5);
    assert_eq!(s.important.len(), 2);
    assert_eq!(s.resets.len(), 3);
    assert_eq!(s.font_sizes["1.5em"], 1);
    assert_eq!(report.media[0].query, "(min-width: 30em)");
    assert_eq!(report.media[0].stats.declarations, 3);
}
#[test]
fn balanced() {
    let r = analyze(
        "/* foo */ [data-x=','],:is(a,b){content:'a;:}'; color: var(--a, red); background:linear-gradient(#123,#abc);}",
    );
    assert_eq!(r.stats.selectors[0].text, "[data-x=',']");
    assert_eq!(r.stats.declarations, 3);
    assert_eq!(r.stats.properties["color"]["var(--a, red)"], 1);
    assert_eq!(r.stats.colors.len(), 3);
}
#[test]
fn modern() {
    let r = analyze(
        "@layer ui {#root,.a { --accent: oklch(50% .1 20); @container card (width>22rem){ &:hover {color:var(--accent)} .title{font: italic 700 1em/1.4 Inter, serif} } }}",
    );
    assert_eq!(r.stats.declarations, 3);
    assert_eq!(r.stats.selectors[2].specificity, [1, 1, 0]);
    assert_eq!(r.stats.selectors[3].specificity, [1, 1, 0]);
    assert_eq!(r.stats.font_families["Inter, serif"], 1);
    assert_eq!(r.stats.colors["oklch(50% .1 20)"], 1);
    assert_eq!(r.stats.at_rules["container"], 1);
}
#[test]
fn dedup() {
    let r = analyze("a{color:red;color:red}a{color:red;color:red}@layer x{a{color:red;color:red}}");
    assert_eq!(r.summary.duplicates["a"], 1);
    assert_eq!(r.stats.redundant["color: red"], 3);
    assert_eq!(r.summary.score, 77);
}
#[test]
fn merge() {
    let a = analyze("p{color:blue}");
    let report = Report::combine([a.clone(), a]);
    assert_eq!(report.summary.duplicates["p"], 1);
    assert_eq!(report.summary.unique_ratio, 0.5);
}
#[test]
fn empty() {
    let r = analyze("");
    assert_eq!(r.summary.score, 100);
    assert!(r.gzip > 0);
}
#[test]
fn unicode() {
    let css = ".⛄ {content:'❄'}";
    assert_eq!(analyze(css).bytes, css.len());
}
#[test]
fn depth_limit() {
    let css = format!(
        "{}a{{color:red}}{}",
        "@layer x {".repeat(1000),
        "}".repeat(1000)
    );
    assert!(analyze(&css).stats.skipped > 0)
}
#[test]
fn important() {
    let r = analyze(
        "x{color:red ! /* note */ IMPORTANT; content:'!important';display:-ms-flexbox;display:flex}",
    );
    assert_eq!(r.stats.important.len(), 1);
    assert!(r.stats.redundant.is_empty())
}
#[test]
fn media() {
    let r = analyze("@media screen{a{x:y}@media (color){b{y:z}}}");
    assert_eq!(r.media[0].stats.rules.len(), 2);
    assert_eq!(r.media[1].stats.rules.len(), 1);
}
