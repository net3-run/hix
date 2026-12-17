#!/usr/bin/env bash
# Generates the RPC dispatcher and the browser modules, bundles the page, and
# compiles the demo server.
set -euo pipefail

here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
cd "$here"

# 1. Rust dispatcher (src/gen) and webc-aligned browser codecs (web/ui) from src/api.
#    Stale generated files from removed routes or types are pruned automatically.
cargo install --locked --debug --root "$here/target" higen@0.4.0
"$here/target/bin/higen" -j web/ui

# 2. Bundle the page, generated calls and the WebC runtime.
./ui.sh
bun i --frozen-lockfile
bun build web/app.js --external './ui/*' --outfile web/dist/app.js --target browser --minify
bun build node_modules/@i18n.site/icode/{encode,decode}.js --outdir web/dist --target browser --minify
./web/assets.js > web/dist/assets.rs

# 3. Embed the browser assets in the server.
cargo build "$@"
