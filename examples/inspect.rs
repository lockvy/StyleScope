fn main() {
    let report = stylescope::analyze("article > h1 { font-size: 2rem; color: navy }");
    println!("{:?}", report.stats.font_sizes);
}
