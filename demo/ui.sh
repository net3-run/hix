#!/usr/bin/env bash
# Install the same WebC runtime for the demo and protocol tests.
set -euo pipefail
cd "$(dirname "$0")"
webc=${WEBC_DIR:-../../../any/webc}
mkdir -p web/dist
args=(add Captcha.hix -o web/ui --lang zh)
if [[ -d "$webc/pkg/cli" ]]; then
  (cd "$webc" && bun dl)
  bun "$webc/pkg/cli/src/_.js" "${args[@]}" --from "$webc/dist/dl" > web/dist/webc.json
elif [[ ! -s web/dist/webc.json || ! -f web/ui/Captcha.hix/_.js ]]; then
  bunx --package @webc.site/cli webc "${args[@]}" > web/dist/webc.json
fi
