#!/usr/bin/env bash
# Vérifie que les défis du jour sont les mêmes en WASM qu'en natif (docs/idees/defi_du_jour.md, §2) :
# compile examples/defi_empreinte.rs pour wasm32-unknown-unknown, calcule sous Node l'empreinte des défis n° 1 à
# 396 (01/12/2026 au 31/12/2027) et la compare à celle que le test natif fige (DEFIS_2027, src/defi.rs).
set -euo pipefail
cd "$(dirname "$0")/.."
cargo build --release --example defi_empreinte --target wasm32-unknown-unknown
wasm="target/wasm32-unknown-unknown/release/examples/defi_empreinte.wasm"
expected=$(grep -o 'DEFIS_2027: u64 = 0x[0-9A-F_]*' src/defi.rs | sed 's/.*0x//; s/_//g')
node -e '
const fs = require("fs");
const bytes = fs.readFileSync(process.argv[1]);
WebAssembly.instantiate(bytes, { env: {} }).then(({ instance }) => {
  const t0 = performance.now();
  const h = BigInt.asUintN(64, instance.exports.defi_empreinte(1, 396));
  const got = h.toString(16).toUpperCase().padStart(16, "0");
  const want = process.argv[2].toUpperCase().padStart(16, "0");
  console.log("WASM   : 0x" + got + " (" + Math.round(performance.now() - t0) + " ms)");
  console.log("natif  : 0x" + want + " (DEFIS_2027, figée par le test natif)");
  if (got !== want) { console.log("DIFFÉRENT"); process.exit(1); }
  console.log("identiques");
});
' "$wasm" "$expected"
