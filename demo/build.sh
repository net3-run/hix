#!/usr/bin/env bash
# Generates the RPC dispatcher and the browser modules, bundles the page, and
# compiles the demo server.
set -euo pipefail

here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
root="$(cd "$here/.." && pwd)"
cd "$here"

# 1. Rust dispatcher (src/gen) and webc-aligned browser codecs (web/gen) from src/api.
#    Stale generated files from removed routes or types are pruned automatically.
cargo run --quiet --manifest-path "$root/Cargo.toml" -p higen --bin higen -- \
  -j web/gen

# 2. One browser bundle: page code + generated modules + @i18n.site/icode/hix runtime.
if [ -L node_modules/@i18n.site/icode ] || [ ! -d node_modules/@i18n.site/icode ]; then
  rm -rf node_modules
  bun install
fi
mkdir -p web/dist
bun build web/app.js --outfile web/dist/app.js --target browser --minify

# 3. The server embeds index.html and web/dist/app.js.
cargo build
