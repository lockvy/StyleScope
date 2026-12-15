# Contributing to StyleScope

Start with a minimal CSS case in tests/parity.rs. Describe the expected observation and cite a CSS specification or upstream behavior when relevant. The [parity tracker](docs/parity.md) lists intentional differences.

1. Fork, clone and install stable Rust with rustfmt and Clippy. Use Node and npm for parity testing and Python for browser or benchmark work.
2. Create a branch such as `fix/selector-escape` or `feat/layer-summary`. Keep changes focused.
3. Put analysis logic in the library, filesystem and exit codes in the CLI, interaction in web/. Use safe Rust and deterministic ordering. Explain new dependencies and regenerate `python scripts/notices.py` when the lockfile changes.
4. Run `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings`, `cargo test --locked` and `cargo build --release --locked`. Run `npm ci --prefix benchmarks --ignore-scripts` and `node benchmarks/check.cjs` for metrics changes. Rebuild Wasm and run `python scripts/browser.py` with Playwright and Chrome for UI changes.
5. Write imperative, descriptive commits. A pull request should include the change, motivation, compatibility impact, test evidence and, where appropriate, real screenshots or reproducible timings.

Report bugs through the issue templates. Supply a minimized public sample, version, platform, steps and actual versus expected results. Follow [security guidance](SECURITY.md) for sensitive reports and the [code of conduct](CODE_OF_CONDUCT.md) throughout.

## Maintainers

Review monthly dependency updates. Keep wasm-bindgen CLI, library pin and checked archive digest in sync. Regenerate notices and rerun comparisons after upgrading the baseline. Update the changelog and package version before a release. Push to main, check CI and Pages, then dispatch Release on main. The workflow checks the exact push SHA and creates a tag from Cargo.toml. A hyphen in the version selects a prerelease. Inspect the archives and SHA256SUMS, then verify installation from a clean clone. Never replace an existing tag. Publishing to crates.io is a separate decision.
