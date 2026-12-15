# Performance and accuracy

![Relative analysis time](assets/benchmarks.svg)

## Test environment

Windows 11 Pro x86-64, build 26100. Intel Core i7-12700K, 20 logical processors, 34,088,599,552 bytes available physical capacity reported by psutil. Rust 1.100.1 (20ddd0171), optimized release with thin LTO. Node v26.13.0, cssstats 4.0.5, psutil 7.2.2. Measured locally on December 15, 2026. Results characterize this machine and these inputs.

## Results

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

Process startup without input, including launching, loading and exiting, took a median **8.36 ms** for the Rust measurement binary and **237.51 ms** for Node loading CSS Stats. This measures a fresh process with normal OS filesystem caching. It is neither a cold disk test nor a warmed JavaScript service. The Rust probe has no CLI argument parser.

## Interpretation

- The 100 MB sample contains 951,446 rules and 4,757,230 declarations. Its one run is a stress check. Use more trials for planning.
- StyleScope did not reach 10× on Bootstrap or any synthetic input of at least 1 MB. It produced larger gzip estimates on seven inputs. The compressors use different implementations and settings. Neither estimate predicts your CDN exactly.
- Concurrent gzip reduced 10 MB time from 281.94 ms to 213.79 ms, but raised sampled process CPU from 97.7% to 125.5%. At 1 MB, StyleScope consumed more CPU as a percentage of elapsed time than CSS Stats. Memory for 100 MB increased slightly compared with sequential Rust. Small-case shifts between runs include noise.
- Across the eight inputs, both tools matched on rule, selector, declaration, distinct property, unique property/value, media query and maximum decimal specificity counts. The upstream fixture additionally checks rule size and specificity series and selector order. This is limited field parity, not validation of every possible stylesheet.

## Method

Each trial starts a new process. The two adapters read identical UTF-8 files, start their clocks after reading, analyze, then emit only the elapsed time and a small metric vector. Parsing, analysis and gzip count toward engine time. File I/O, startup, teardown, report serialization and rendering do not. Process measurements include I/O and startup. Neither tool uses cached analysis. JavaScript enables `preserveCustomProperties` and `specificityGraph`, retains media profiles and has a 12 GiB V8 old-space limit. StyleScope also does token extraction, duplicate detection and scoring. Workloads overlap without doing identical work.

Decimal target sizes use deterministic CSS with cycling selectors and colors, five declarations per rule and space padding. These files emphasize repeated structure. The independent Pure and Bootstrap minified stylesheets come from pinned npm packages. Each case uses three trials with alternating launch order, except the single 100 MB pair. The table reports medians. Speedup = JS ms / Rust ms. Time saved = 100 × (1 − Rust ms / JS ms). Throughput = bytes / 1,000 / milliseconds.

The parent samples process statistics about every 2 ms. Peak is the highest observed Windows peak working set counter, or sampled RSS elsewhere. CPU = 100 × last observed user plus system CPU seconds divided by wall seconds. Multithreaded processes can exceed 100%. Short processes can finish between samples and Windows CPU time is coarse, so CPU under 20 ms of engine time is omitted. A raw zero is not evidence of zero CPU use. The guard stops trials after 300 seconds, over 10 GiB resident memory or below 2 GiB available system memory.

## Reproduce

Use a machine with ample free memory. Run at the repository root. This replaces the local raw results and chart.

```sh
cargo build --release --locked --example measure
npm ci --prefix benchmarks --ignore-scripts
python -m pip install psutil==7.2.2
python benchmarks/run.py
python benchmarks/report.py
cargo build --release --locked
node benchmarks/check.cjs
```

[Raw trials and input SHA-256](benchmarks/results.json) · [Earlier sequential run](benchmarks/sequential.json) · [Rust probe](examples/measure.rs) · [JS probe](benchmarks/measure.cjs) · [Harness](benchmarks/run.py)

Each raw metrics array contains rules, selectors, declarations, distinct properties, unique pairs, media queries, maximum decimal specificity and gzip bytes, in that order. Benchmark Actions runs upload separate JSON artifacts. GitHub-hosted performance varies with runner hardware.
