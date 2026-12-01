#!/bin/sh
# Builds the browser version into dist/ (static files: index.html, .js, .wasm).
# Needs: rustup target wasm32-unknown-unknown, and wasm-bindgen-cli matching Cargo.lock
# (installed into .tools/ automatically when missing).
set -eu
cd "$(dirname "$0")/.."

WB_VERSION=$(awk '/^name = "wasm-bindgen"$/{getline; gsub(/[^0-9.]/,""); print; exit}' Cargo.lock)
WB=".tools/bin/wasm-bindgen"
if [ ! -x "$WB" ] || [ "$("$WB" --version | awk '{print $2}')" != "$WB_VERSION" ]; then
  echo "Installing wasm-bindgen-cli $WB_VERSION into .tools/ …"
  cargo install wasm-bindgen-cli --version "$WB_VERSION" --locked --root .tools
fi
rustup target add wasm32-unknown-unknown >/dev/null 2>&1 || true

cargo build --release --target wasm32-unknown-unknown --locked
rm -rf dist
mkdir -p dist
"$WB" --target web --no-typescript --out-dir dist --out-name ascii-circuit \
  target/wasm32-unknown-unknown/release/ascii-circuit.wasm
W=apps/ascii-circuit/web
cp $W/index.html $W/favicon.svg $W/preview-1440.png $W/preview-768.png $W/preview-390.png dist/
echo "Browser build ready in dist/"
