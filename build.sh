#!/bin/sh
# Builds the engine for the browser and puts it into the site.
set -e
cd "$(dirname "$0")/engine"
CARGO_TARGET_DIR=target-web cargo build --release --lib --target wasm32-unknown-unknown
cp target-web/wasm32-unknown-unknown/release/gol2.wasm ../site/gol2.wasm
