<p align="center"><img width="72" src="web/logo.svg" alt=""></p>
<h1 align="center">StyleScope</h1>
<p align="center"><strong>See what your CSS costs.</strong><br>Inspect specificity, design tokens and duplicate rules in Rust, at the terminal or in the browser.</p>

![StyleScope dashboard analyzing its own CSS](assets/dashboard.png)

## Quick start

With stable Rust and Git installed, run the following from the project root.

```sh
cargo install --path . --locked
stylescope tests/fixtures/upstream.css
stylescope web --budget examples/budget.json
```

## Web application

Build the WebAssembly package using `rustup target add wasm32-unknown-unknown`, `cargo install wasm-bindgen-cli --version 0.2.130 --locked` and `sh scripts/web.sh` or `./scripts/web.ps1`. Serve it with `python -m http.server 8000 --directory web --bind 127.0.0.1`. Open [the analyzer](http://127.0.0.1:8000) and choose **New analysis**.

Independent MIT project inspired by [CSS Stats](https://github.com/cssstats/cssstats). See [notices](THIRD_PARTY_NOTICES.md), [known differences](docs/parity.md) and [raw measurements](benchmarks/results.json).
