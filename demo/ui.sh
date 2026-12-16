#!/usr/bin/env bash
# Install the same WebC runtime for the demo and the protocol tests.
set -euo pipefail
cd "$(dirname "$0")"
if [[ -n "${WEBC_DIR:-}" ]]; then
  bun "$WEBC_DIR/pkg/cli/src/_.js" add hix -o web/ui --from "$WEBC_DIR/dist/dl"
elif [[ ! -f web/ui/hix/_.js ]]; then
  bunx --package @webc.site/cli webc add hix -o web/ui
fi
