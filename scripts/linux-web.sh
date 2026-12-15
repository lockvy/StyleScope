#!/usr/bin/env bash
set -euo pipefail
rustup target add wasm32-unknown-unknown
tool=wasm-bindgen-0.2.130-x86_64-unknown-linux-musl
curl -fsSL --retry 3 "https://github.com/wasm-bindgen/wasm-bindgen/releases/download/0.2.130/$tool.tar.gz" -o "$RUNNER_TEMP/tool.tar.gz"
echo "9687f3bb551b9f66f37ed32a40d7913a00f7962db653054e56857bc306c3227f  $RUNNER_TEMP/tool.tar.gz" | sha256sum -c -
tar -xzf "$RUNNER_TEMP/tool.tar.gz" -C "$RUNNER_TEMP"
export PATH="$RUNNER_TEMP/$tool:$PATH"
sh scripts/web.sh
cp LICENSE THIRD_PARTY_NOTICES.md DEPENDENCIES.txt web/
