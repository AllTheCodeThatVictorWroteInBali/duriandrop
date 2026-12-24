#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$PWD/target}"
export CARGO_PROFILE_RELEASE_OPT_LEVEL=1 CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16
cargo build --release --locked --target wasm32-unknown-unknown
dest=../Durian-Web
mkdir -p "$dest"
"${WASM_BINDGEN:-wasm-bindgen}" --target web --out-dir "$dest" --no-typescript "$CARGO_TARGET_DIR/wasm32-unknown-unknown/release/durian_drop.wasm"
cp web/durian-drop-share.png web/cursor.svg web/index.html web/wordmark.png web/durian.png "$dest"
node web/pack.mjs
(cd "$dest" && zip -q -9 ../Durian-Drop-1.0.26-Web.zip index.html durian-drop-share.png cursor.svg wordmark.png durian.png durian_drop.js durian_drop_bg.wasm)
