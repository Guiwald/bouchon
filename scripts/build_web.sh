#!/usr/bin/env bash
# Construit la version web dans dist/ : bouchon.wasm + index.html + le JS de macroquad + le plugin de sauvegarde.
set -euo pipefail
cd "$(dirname "$0")/.."
cargo build --release --target wasm32-unknown-unknown --bin bouchon
MQ_DIR=$(cargo metadata --format-version 1 | python3 -c 'import json,sys; m=json.load(sys.stdin); print([p["manifest_path"] for p in m["packages"] if p["name"]=="macroquad"][0].rsplit("/",1)[0])')
rm -rf dist && mkdir -p dist
cp target/wasm32-unknown-unknown/release/bouchon.wasm dist/
cp "$MQ_DIR/js/mq_js_bundle.js" dist/
cp web/index.html web/bouchon_storage.js web/manifest.webmanifest dist/
cp src/retours/retours_calque.js dist/  # module-retours : le calque « Donner mon avis »
cp web/icon-*.png dist/ 2>/dev/null || true
ls -la dist
