#!/usr/bin/env sh
set -eu
cargo rustc --locked --lib --crate-type cdylib --release --target wasm32-unknown-unknown
wasm-bindgen --target web --out-dir web/pkg target/wasm32-unknown-unknown/release/stylescope.wasm
