#!/bin/sh
# Builds the plugin component and checks the package. Needs the wasm32-unknown-unknown target and wasm-tools.
set -e
cd "$(dirname "$0")"
export CARGO_TARGET_DIR="$(cd .. && pwd -W 2>/dev/null || pwd)/build/rust"
python -X utf8 package.py
# keep this computer's folder names out of the plugin
H=${CARGO_HOME:-$HOME/.cargo}; command -v cygpath >/dev/null && H=$(cygpath -w "$H")
export RUSTFLAGS="--remap-path-prefix=$H=cargo"
cargo build --release --lib --target wasm32-unknown-unknown
WT=../build/tools/wasm-tools.exe; [ -x "$WT" ] || WT=wasm-tools
"$WT" component new "$CARGO_TARGET_DIR/wasm32-unknown-unknown/release/deviation_check.wasm" -o ../deviation-check/deviation-check.wasm
solidcraft-cli plugin check ../deviation-check
