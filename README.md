<p align="center"><img src="web/logo.svg" alt="" width="62"></p>
<h1 align="center">StyleScope</h1>
<p align="center"><strong>See what your CSS costs.</strong></p>
<p align="center">A Rust analyzer for tracking stylesheet growth, finding duplication and exploring the cascade.<br>Use the CLI in CI, the library in a build tool, or WebAssembly in your browser.</p>

<p align="center">
  <a href="https://lockvy.github.io/StyleScope/"><img src="https://img.shields.io/badge/Open%20analyzer-63e6b4?style=for-the-badge" alt="Open live analyzer"></a>
  <a href="https://github.com/lockvy/StyleScope/releases"><img src="https://img.shields.io/badge/Downloads-273340?style=for-the-badge" alt="Downloads"></a>
  <a href="https://lockvy.github.io/StyleScope/api/stylescope/"><img src="https://img.shields.io/badge/Rust%20API-273340?style=for-the-badge" alt="Rust documentation"></a>
</p>

<p align="center">
  <a href="https://github.com/lockvy/StyleScope/releases"><img src="https://img.shields.io/github/v/release/lockvy/StyleScope?include_prereleases&amp;sort=semver" alt="Latest release including prereleases"></a>
  <a href="https://github.com/lockvy/StyleScope/releases"><img src="https://img.shields.io/github/downloads/lockvy/StyleScope/total?label=downloads" alt="GitHub asset downloads"></a>
  <a href="LICENSE"><img src="https://img.shields.io/github/license/lockvy/StyleScope" alt="License"></a>
  <a href="https://github.com/lockvy/StyleScope/actions/workflows/deploy.yml"><img src="https://img.shields.io/github/actions/workflow/status/lockvy/StyleScope/deploy.yml?branch=main&amp;label=web" alt="Web deployment"></a>
  <a href="https://github.com/lockvy/StyleScope/actions/workflows/ci.yml"><img src="https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fapi.github.com%2Frepos%2Flockvy%2FStyleScope%2Factions%2Fworkflows%2Fci.yml%2Fruns%3Fbranch%3Dmain&amp;query=%24.workflow_runs%5B0%5D.status&amp;label=tests" alt="Latest test workflow state"></a>
  <a href="Cargo.toml"><img src="https://img.shields.io/badge/dynamic/toml?url=https%3A%2F%2Fraw.githubusercontent.com%2Flockvy%2FStyleScope%2Fmain%2FCargo.toml&amp;query=%24.package%5B%27rust-version%27%5D&amp;label=rust" alt="Declared Rust version"></a>
  <a href=".github/workflows/ci.yml"><img src="https://img.shields.io/badge/dynamic/yaml?url=https%3A%2F%2Fraw.githubusercontent.com%2Flockvy%2FStyleScope%2Fmain%2F.github%2Fworkflows%2Fci.yml&amp;query=%24.jobs.test.strategy.matrix.os%5B%2A%5D&amp;label=platform%20checks" alt="Configured platform checks"></a>
  <a href="https://github.com/lockvy/StyleScope"><img src="https://img.shields.io/github/stars/lockvy/StyleScope?style=flat" alt="Stars"></a>
  <a href="https://github.com/lockvy/StyleScope/forks"><img src="https://img.shields.io/github/forks/lockvy/StyleScope?style=flat" alt="Forks"></a>
  <a href="https://github.com/lockvy/StyleScope/commits/main"><img src="https://img.shields.io/github/last-commit/lockvy/StyleScope" alt="Last commit"></a>
</p>

![StyleScope banner](assets/banner.svg)

**Public preview.** The report schema and scoring weights can change. See [release notes](CHANGELOG.md), [Actions](https://github.com/lockvy/StyleScope/actions) and the [compatibility tracker](docs/parity.md).

## Contents

[Overview](#overview) · [Quick start](#quick-start) · [Gallery](#gallery) · [Features](#features) · [Comparison](#comparison) · [Performance](#performance) · [Installation](#installation) · [CLI reference](#cli-reference) · [Configuration](#configuration) · [Rust library](#rust-library) · [PostCSS](#postcss) · [Web application](#web-application) · [Architecture](#architecture) · [Project structure](#project-structure) · [Testing](#testing) · [Roadmap](#roadmap) · [Contributing](#contributing) · [FAQ](#faq) · [Acknowledgments and license](#acknowledgments-and-license)

## Overview

A new component can add a few kilobytes, introduce another near-identical palette or make an override harder to change. StyleScope gives developers a way to see those changes before merging them.

- **Frontend teams** can compare a branch to a saved baseline and fail CI when gzip size or specificity exceeds a limit.
- **Design system maintainers** can inspect the values behind every property count, including custom properties, font stacks and spacing resets.
- **Tool authors** can call the Rust API to build their own reports or feed PostCSS output through the native binary.

Rust lets one source-oriented engine run as a standalone executable and as WebAssembly. The scanner reads balanced CSS tokens, borrows input slices and retains metrics without building a transformation tree. Independent stylesheets can run on separate Rayon workers.

## Quick start

Open the [live analyzer](https://lockvy.github.io/StyleScope/). Its first report measures the dashboard's own CSS. Choose **New analysis** or drop a CSS file anywhere on the page.

With [Rust](https://rustup.rs/) and Git installed, use the same commands in PowerShell, macOS Terminal or a Linux shell.

```sh
git clone https://github.com/lockvy/StyleScope.git
cd StyleScope
cargo install --locked --path .
stylescope tests/fixtures/upstream.css
```

The fixture should produce **12 rules**, **11 selectors**, **22 declarations** and a **96/100** score. Two keyframe stops count as rules but do not contribute selectors.

```sh
stylescope web --save baseline
stylescope web --before .stylescope/history/baseline.json --budget examples/budget.json
stylescope web -f html -o report.html
```

Change a stylesheet between the first two commands to see signed differences. Output files and named snapshots must be new.

## Gallery

The dashboard and palette use the actual application stylesheet. The selector ranking and terminal use [the upstream fixture](tests/fixtures/upstream.css).

[![Dark dashboard with a source-order specificity chart, property distribution and color palette](assets/dashboard.png)](https://lockvy.github.io/StyleScope/)

| Light theme | Specificity and rule rankings |
|---|---|
| [![Light dashboard](assets/light.png)](assets/light.png) | [![Selector analysis](assets/selectors.png)](assets/selectors.png) |
| **Color palette and typography** | **Optimization recommendations** |
| [![Tokens](assets/tokens.png)](assets/tokens.png) | [![Insights](assets/insights.png)](assets/insights.png) |

<details><summary>Mobile interface and terminal output</summary>
<p><img src="assets/mobile.png" width="280" alt="Mobile layout"> <img src="assets/terminal.png" width="570" alt="CLI fixture output"></p>
</details>

## Features

| Area | What the report shows |
|---|---|
| Size | Raw UTF-8 bytes, gzip bytes, rules, selectors, declarations and media counts |
| Cascade | Source-order graph, full specificity triples, ranked selectors, repeated selectors, selector-type incidence, complexity and longest rules |
| Declarations | Per-property value frequencies, pair uniqueness, distinct values, important declarations, vendor prefixes and zero spacing resets |
| Design tokens | Color literals including modern functions, font sizes, font stacks, custom properties and shorthand font observations |
| Modern CSS | Nested rules, conditional blocks, layers, container queries and media profiles. Inspect raw backgrounds, borders, shadows and z-index values under Properties |
| Review | Exact duplicate blocks, same-block redundant declarations, weighted score, recommendations and before/after deltas |
| Automation | stdin, sorted directory scans, parallel files, opt-in content cache, named snapshots, JSON budgets and five output formats |

## Comparison

The table compares documented entry points. It makes no claim that undocumented capabilities are absent.

| Project | Analysis entry point | Example documented focus |
|---|---|---|
| [StyleScope](src/lib.rs) | Rust library, native CLI and Wasm worker | Project deltas, budgets and authored values |
| [CSS Stats 4.0.5](https://github.com/cssstats/cssstats/tree/1bfbf3ae54ff8086cb068eecb5ce958a9509b1c5/packages/cssstats) | JavaScript function and PostCSS plugin | Rule sizes, specificity graphs and media breakdowns |
| [Project Wallace CSS Analyzer](https://github.com/projectwallace/css-analyzer) | JavaScript with TypeScript types | Design tokens, complexity and detailed metrics |
| [csskit](https://csskit.rs/docs/) | Rust CSS toolchain | Color analysis and browser compatibility |

StyleScope is independent. Its JSON structure differs from CSS Stats. It preserves custom properties, counts descriptors such as declarations in `@font-face`, and counts each nested declaration once. The [parity checklist](docs/parity.md) tracks differences and measured overlap.

## Performance

In identical fresh-process trials the Rust engine took **9.502 ms** on Bootstrap 5.3.8 and **0.841 ms** on Pure 3.0.0. The comparison uses the original `cssstats@4.0.5` npm package. Results vary with input and hardware.

![Measured analysis speedup](assets/benchmarks.svg)

| Input | Rust ms | JS ms | Speedup | Time saved | Rust / JS MB/s |
|:--|--:|--:|--:|--:|--:|
| fixture | 0.293 | 6.326 | 21.59× | 95.4% | 3.03 / 0.14 |
| 10 KB | 0.488 | 10.700 | 21.93× | 95.4% | 20.49 / 0.93 |
| 100 KB | 2.760 | 30.981 | 11.23× | 91.1% | 36.24 / 3.23 |
| 1 MB | 20.636 | 172.234 | 8.35× | 88.0% | 48.46 / 5.81 |
| 10 MB | 213.795 | 1,484.700 | 6.94× | 85.6% | 46.77 / 6.74 |
| 100 MB | 2,761.814 | 17,188.639 | 6.22× | 83.9% | 36.21 / 5.82 |
| Pure 3.0.0 | 0.841 | 14.649 | 17.41× | 94.3% | 18.69 / 1.07 |
| Bootstrap 5.3.8 | 9.502 | 74.479 | 7.84× | 87.2% | 24.43 / 3.12 |

| Input | Peak MiB Rust / JS | CPU % Rust / JS | Process ms Rust / JS | Gzip bytes Rust / JS |
|:--|--:|--:|--:|--:|
| fixture | 3.79 / 48.91 | — / — | 8.35 / 244.55 | 366 / 368 |
| 10 KB | 3.66 / 51.33 | — / — | 8.15 / 247.72 | 881 / 873 |
| 100 KB | 4.65 / 66.07 | — / 70.9 | 10.74 / 280.00 | 7,842 / 7,598 |
| 1 MB | 10.08 / 148.52 | 105.9 / 98.4 | 29.51 / 413.74 | 75,677 / 73,834 |
| 10 MB | 53.27 / 562.92 | 125.5 / 134.2 | 236.86 / 1,757.59 | 754,935 / 736,449 |
| 100 MB | 496.08 / 4,285.24 | 121.7 / 141.0 | 2,979.77 / 17,665.75 | 7,547,244 / 7,363,093 |
| Pure 3.0.0 | 3.65 / 53.43 | — / — | 8.38 / 256.41 | 3,578 / 3,571 |
| Bootstrap 5.3.8 | 7.05 / 76.46 | — / 94.8 | 19.00 / 321.82 | 31,143 / 30,601 |

Startup probes measured 8.36 ms for the Rust process and 237.51 ms for Node loading CSS Stats. Peak working set reached **496.08 MiB vs 4,285.24 MiB** at 100 MB. Rust used more sampled CPU at 1 MB and estimated more compressed bytes on seven inputs. These measurements do not establish a universal 10× improvement.

The machine ran Windows 11 Pro on a Core i7-12700K with 20 logical processors, about 32 GiB RAM, rustc 1.100.1 and Node v26.13.0. Each adapter times analysis plus gzip after file reading. Median of three independent processes per input, except one run per engine for 100 MB. The synthetic inputs cycle through 4,096 selectors. All eight inputs agreed on seven core metrics. Full reports, web rendering and warm-service JavaScript were outside the timer.

[Method, per-input CPU, memory and gzip](BENCHMARKS.md) · [Raw trials with hashes](benchmarks/results.json) · [Sequential baseline](benchmarks/sequential.json) · [Reproduce](#testing)

## Installation

### Windows, macOS and Linux

Use the stable toolchain from [rustup](https://rustup.rs/). Windows MSVC builds require the Visual Studio C++ build tools. On macOS use Xcode Command Line Tools. Linux needs a C toolchain and linker. The manifest declares Rust 1.90. CI uses current stable.

```sh
cargo install --locked --git https://github.com/lockvy/StyleScope.git stylescope
stylescope --version
```

For a source checkout, `cargo build --release --locked` produces `target/release/stylescope` on Unix and `target\release\stylescope.exe` on Windows. To install from that checkout use `cargo install --path . --locked`. No crates.io or Homebrew package is required.

### Preview binaries

**[v0.1.0-alpha.1](https://github.com/lockvy/StyleScope/releases/tag/v0.1.0-alpha.1)** · [Windows x86-64](https://github.com/lockvy/StyleScope/releases/download/v0.1.0-alpha.1/stylescope-windows-x86_64.tar.gz) · [Linux x86-64](https://github.com/lockvy/StyleScope/releases/download/v0.1.0-alpha.1/stylescope-linux-x86_64.tar.gz) · [SHA256SUMS](https://github.com/lockvy/StyleScope/releases/download/v0.1.0-alpha.1/SHA256SUMS)

[Releases](https://github.com/lockvy/StyleScope/releases) lists available archives. Choose the matching platform, verify the SHA-256 digest, and extract into an empty directory. The preview targets x86-64 Windows and Linux. For macOS, use the source build until native checks pass.

| Platform | Check digest | Extract and run |
|---|---|---|
| Windows PowerShell | `Get-FileHash stylescope-windows-x86_64.tar.gz` | `tar -xzf stylescope-windows-x86_64.tar.gz` then `.\stylescope.exe --version` |
| Linux | `sha256sum stylescope-linux-x86_64.tar.gz` | `tar -xzf stylescope-linux-x86_64.tar.gz` then `./stylescope --version` |

Compare the digest with the corresponding line in SHA256SUMS. The archives are unsigned. The Linux preview uses the static musl target and the pure Rust BLAKE3 implementation.

### Docker

Build with the included multi-stage image. The runtime executes as an unprivileged user.

```sh
docker build -t stylescope .
echo 'a { color: teal }' | docker run --rm -i stylescope -f json
```

For browser installation see [Web application](#web-application).

## CLI reference

```text
stylescope [OPTIONS] [INPUT]
```

There is a single command. Paths are relative to the working directory. Use `--` before a filename beginning with a dash.

| Argument | Default | Behavior |
|---|---|---|
| `INPUT` | `-` | UTF-8 CSS file, directory, saved JSON report or stdin. A .json extension selects report loading |
| `--before PATH` | off | Compare to CSS, a directory or a saved report. Signed changes are current minus prior. Use stdin at most once |
| `-f, --format FORMAT` | `text` | `text`, `json`, `csv`, `html` or `pdf` |
| `-o, --output PATH` | stdout | Create a new file. Parent directory must exist |
| `--budget FILE` | off | Read one JSON policy, report violations on stderr and fail if exceeded |
| `--cache` | off | Store per-file analysis under `.stylescope/cache`. Keys include version and BLAKE3 content digest |
| `--save NAME` | off | Create `.stylescope/history/NAME.json`. ASCII letters, digits, hyphens and underscores |
| `--history` | off | List saved paths, then exit without reading input |
| `-h, --help` | — | Print command help |
| `-V, --version` | — | Print package version |

Directory scans include CSS extensions case-insensitively, skip `.git`, `.stylescope`, `node_modules` and `target`, and do not descend through child symlinks. Gzip bytes sum separate files. The cache still reads files to check content. Delete only the cache directory to invalidate cached results without losing snapshots.

```sh
echo 'a { color: red; color: red }' | stylescope
stylescope web --cache -f json -o analysis.json
stylescope web --before analysis.json -f csv
stylescope tests/fixtures/upstream.css -f pdf -o summary.pdf
stylescope --history
```

The first example has two declarations, one redundant declaration and a score of 87. Text and PDF summarize scalar metrics and advice. CSV contains `metric,value,delta`. HTML adds expandable data. JSON includes `bytes`, `gzip`, `stats`, `media`, `summary`, `metrics`, `delta` and `violations`. Use `-o` for binary PDF files. Full JSON and HTML can be much larger than the source.

**Exit codes** are `0` for success, `1` for input, configuration, I/O or runtime errors, and `2` for budget failures or Clap argument errors. Budget failures still write the report. A syntax skip is diagnostic and does not itself fail the command.

## Configuration

No implicit config file or application-specific environment variables. The optional `RAYON_NUM_THREADS` runtime variable controls the directory worker pool. By default Rayon chooses the thread count. `--budget` accepts [this example](examples/budget.json).

```json
{
  "bytes": 200000,
  "gzip": 40000,
  "rules": 1500,
  "selectors": 2500,
  "declarations": 6000,
  "colors": 60,
  "specificity": 120,
  "min_score": 85
}
```

All fields are optional nonnegative integers. Omitted limits are disabled. All except `min_score` are inclusive maxima. Sizes are bytes, colors are distinct literal spellings and specificity is the capped decimal maximum. Unknown keys fail. An empty object enables no limits. In CI, after installation, run `stylescope web --budget examples/budget.json -f json`.

### How the score works

Start at 100. Subtract the rounded sum of 30 × duplicate rule fraction, 25 × redundant declaration fraction, 20 × important declaration fraction and 25 × complex selector fraction. Empty denominators contribute zero. Complex means an ID, more than four class-like components or more than four compound steps. This is a review heuristic. [Definitions and tradeoffs](ARCHITECTURE.md#maintainability).

## Rust library

Add the repository as a dependency. For reproducible deployments pin the revision in your lockfile.

```toml
[dependencies]
stylescope = { git = "https://github.com/lockvy/StyleScope.git" }
```

```rust
use stylescope::{Report, analyze};

fn main() -> std::io::Result<()> {
    let css = std::fs::read_to_string("site.css")?;
    let report = analyze(&css);
    println!("{} declarations", report.stats.declarations);
    for (color, uses) in &report.stats.colors {
        println!("{color} × {uses}");
    }
    let combined = Report::combine([report, analyze("a { color: teal }")]);
    println!("{} unique values", combined.summary.unique_values);
    Ok(())
}
```

- `analyze(&str) -> Report` takes UTF-8 text without configuration. I/O errors belong to the caller. The scanner tolerates malformed CSS. Inspect `stats.skipped` and do not rely on it as a validator.
- `Report::combine` consumes reports in order and recomputes the project summary. `Stats::summarize` also works on a `Media` profile.
- `Stats::rankings` returns descending rule and selector indices. `Weight` is the full three-component specificity tuple. `Counts` stores ordered frequencies. Report types implement Serde serialization and deserialization.

[API reference](https://lockvy.github.io/StyleScope/api/stylescope/) · [Runnable example](examples/inspect.rs). Run `cargo run --example inspect` from the repository.

## PostCSS

[The PostCSS 8 adapter](examples/postcss.cjs) runs the installed CLI in `OnceExit` and pushes a `stylescope` message. It leaves the output tree alone. Install PostCSS in your Node project. From the checkout, with the CLI on PATH, use the adapter as follows.

```js
const postcss = require('postcss')
const stylescope = require('./examples/postcss.cjs')
const result = postcss([stylescope()]).process('a { color: teal }', { from: undefined }).sync()
console.log(result.messages.find(m => m.type === 'stylescope').stats.metrics)
```

Pass `{binary: '/absolute/path/to/stylescope'}` to select another build. To analyze substituted values, put `postcss-custom-properties` with `preserve: false` ahead of the adapter. This optional bridge is synchronous and caps captured output at 64 MiB.

## Web application

1. Open the [dashboard](https://lockvy.github.io/StyleScope/). Use **New analysis** to paste CSS, upload a file or enter a public HTTPS URL. Dropping a .css file also works.
2. Hover over a chart bar or focus it and use arrow keys. Switch from specificity to declarations per rule. Above 175 observations each bar represents the peak of a contiguous group. The donut groups declarations by property-name patterns.
3. Explore **Selectors**, **Properties**, **Design tokens** and **Insights**. Expand a property for its values. Select a swatch to copy it. Use **View source CSS** for the exact input. Long ranked lists show 150 entries and the token view displays up to 500 swatches. Export JSON for all entries.
4. **Save** stores CSS plus comparison metrics in browser local storage. **History** reanalyzes a snapshot, compares against it or deletes it. Up to ten entries fit subject to browser quotas. The theme switch persists locally.
5. **Export** downloads JSON, CSV or standalone HTML. **Print / PDF** prints the active tab using the browser’s PDF option. Browser JSON is the core report without CLI policy fields.

Uploads and pasted text stay local. Only URL analysis contacts external input sites. The browser requires CORS and accepts HTTPS domains on the default port without credentials, literal IPs or redirects. It reads static CSS or HTML including inline styles and up to ten linked stylesheets, with a 12-second deadline and 4 MiB aggregate transfer limit. No JavaScript execution, recursive `@import` or server proxy. Host checks are syntactic. DNS resolution and network permissions remain with the browser. Use the CLI for larger files.

### Build and serve

```sh
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.130 --locked
```

Run `sh scripts/web.sh` on macOS or Linux, or `./scripts/web.ps1` in PowerShell. Start `python -m http.server 8000 --bind 127.0.0.1 --directory web` with Python 3 and visit [localhost](http://127.0.0.1:8000). A static host must serve the generated `web/pkg` directory with Wasm MIME support. Include the license and dependency notices. [Pages](.github/workflows/deploy.yml) also deploys rustdoc under `api/`.

## Architecture

```mermaid
flowchart LR
  CLI[CLI and Rayon] --> Core[stylescope library]
  UI[Static browser app] --> Worker[Web Worker]
  Worker --> Wasm[Wasm bindings]
  Wasm --> Core
  Core --> Scan[Token scanner]
  Scan --> Stats[Rules, selectors and value maps]
  Stats --> Report[Summary and media profiles]
  Report --> Output[Exports and budget checks]
  Report --> UI
```

```mermaid
flowchart TD
  Files[Sorted project files] --> Pool[Parallel workers]
  Pool --> Hit{Cached digest?}
  Hit -->|Yes| Decode[Read report]
  Hit -->|No| Parse[Scan and gzip]
  Decode --> Merge[Ordered merge]
  Parse --> Merge
  Merge --> Compare[Recompute score and deltas]
```

[Architecture guide](ARCHITECTURE.md) covers the parsing pipeline, data structures, browser sequence, compression, memory tradeoffs and report generation. No unsafe Rust is permitted in this project's sources.

## Project structure

```text
.github/       CI, release, Pages, benchmark workflows, Dependabot and templates
assets/        Original banner, social image, screenshots and measured chart
benchmarks/    Node baseline, pinned inputs, harness, regression checks and raw data
docs/          Upstream parity and design research
examples/      Rust integration, PostCSS adapter, benchmark probe and JSON budget
scripts/       Browser tests, Wasm builds and notice generation
src/
  lib.rs       Report types, aggregation, scoring and Wasm binding
  scan.rs      Balanced block traversal and fingerprints
  selector.rs  Specificity and complexity
  values.rs    Properties, fonts, palettes and spacing
  main.rs      Arguments, cache, traversal, budgets and snapshots
  output.rs    CLI encoders
tests/         CLI tests, regression cases and upstream fixture
web/           HTML, CSS, browser modules, worker and icons
Cargo.toml     Package, target dependencies and release profile
Cargo.lock     Pinned Rust graph
Dockerfile     Multi-stage CLI container
```

## Testing

```sh
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo build --release --locked
cargo doc --no-deps --locked
npm ci --prefix benchmarks --ignore-scripts
node benchmarks/check.cjs
```

Use `cargo test --lib` for selector unit tests, `cargo test --test cli` for process-level behavior, `cargo test --test parity` for regression cases and `cargo test --doc` for the library example. Node checks compare the upstream fixture and two frameworks, then test the PostCSS adapter with and without custom property processing.

Build the web app, install Playwright with `python -m pip install playwright`, then run `python scripts/browser.py` with Chrome installed. `BROWSER` selects the Playwright channel. `CAPTURE=1` refreshes screenshots. `LIVE_DEMO` selects a deployed app. `REMOTE_CSS` optionally supplies the Pure 3.0.0 CSS URL on cdn.jsdelivr.net for the external fetch check. These are test harness settings only.

For benchmarks, use an idle machine with several GiB free. The following rewrites the local benchmark JSON and SVG.

```sh
cargo build --release --locked --example measure
python -m pip install psutil==7.2.2
python benchmarks/run.py
python benchmarks/report.py
```

See [the benchmark protocol](BENCHMARKS.md) for input construction, memory guards and sampling limitations.

## Roadmap

- [x] Rust engine, CLI, PostCSS bridge and browser dashboard
- [x] Snapshot comparisons, project caching, reports and budgets
- [x] JavaScript regression checks and measured benchmarks
- [ ] Include file paths in aggregated rule records
- [ ] Expand CSS grammar and malformed-input tests
- [ ] Stabilize report schema and maintainability weights before 1.0

[Release checklist](ROADMAP.md)

## Contributing

Read [CONTRIBUTING.md](CONTRIBUTING.md) and [the community guidelines](CODE_OF_CONDUCT.md). Start with a small reproducible stylesheet and a failing test, use a focused branch such as `fix/selector-escape`, and write imperative commit subjects. Include test evidence and behavior changes in a pull request. [Open an issue](https://github.com/lockvy/StyleScope/issues/new/choose) with a minimal public example or follow [private reporting guidance](SECURITY.md).

## FAQ

**Will this make my CSS faster?** StyleScope measures and flags review candidates. It does not rewrite CSS, measure runtime rendering cost or detect unused selectors from a page.

**Is a high score proof of quality?** No. A small stylesheet with poor naming can score well. Compare trends under consistent inputs and review the flagged selectors.

**Why do the numbers differ from CSS Stats?** Authored variables, nested rules, descriptors, modern pseudo-classes and compression settings can all change results. Use the comparator for the specifically tested fields. Colors are literal spellings, so red and its hex equivalent are separate entries.

**Can I analyze Sass or CSS-in-JS?** Compile to CSS first. Source maps and runtime-generated styles are not resolved.

**Can I use it without installing Rust?** The hosted browser app runs without Rust installed. The native CLI can also run in the provided container.

**What stays on disk?** CLI caching and snapshots are opt-in. Saved browser history contains raw CSS. Exported reports can contain selectors, URLs and declaration values. Review before sharing.

**Can I use it commercially?** StyleScope is MIT-licensed. Retain the license and applicable third-party notices when distributing copies.

## Acknowledgments and license

Inspired by [CSS Stats](https://cssstats.com/) and the [original repository](https://github.com/cssstats/cssstats) by Adam Morse, Brent Jackson, John Otander and contributors. StyleScope is an independent Rust implementation with its own interface, schema and scoring. It has no official successor status.

[MIT license](LICENSE) · [Original copyright and notices](THIRD_PARTY_NOTICES.md) · [Rust dependency licenses](DEPENDENCIES.txt) · [Contributors](CONTRIBUTORS.md)
