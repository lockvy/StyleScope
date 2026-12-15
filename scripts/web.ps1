$ErrorActionPreference = "Stop"
cargo build --locked --lib --release --target wasm32-unknown-unknown
if ($LASTEXITCODE) { throw "Wasm build failed" }
wasm-bindgen --target web --out-dir web/pkg target/wasm32-unknown-unknown/release/stylescope.wasm
if ($LASTEXITCODE) { throw "Bindings failed" }
