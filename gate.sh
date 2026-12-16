#!/usr/bin/env bash
# Local gate for the hix workspace.
#
# Runs formatting, clippy, intra-doc links, the browser-runtime tests and the
# Rust suite in one command. A failing test is retried once within the same
# run, because a shared host can make a timing-sensitive assertion fail under
# load; a test that fails both attempts is a regression. Pass --strict to treat
# the first failure as final.

set -u
DIR=$(realpath "$0") && DIR=${DIR%/*}
cd "$DIR"

strict=0
for arg in "$@"; do
  case "$arg" in
    --strict) strict=1 ;;
    -h | --help)
      cat <<'TXT'
usage: ./gate.sh [--strict]

  --strict  a single test failure fails the gate without a retry
TXT
      exit 0
      ;;
    *)
      echo "unknown argument: $arg" >&2
      exit 2
      ;;
  esac
done

echo "gate start, load $(cut -d' ' -f1-3 /proc/loadavg 2>/dev/null || echo unknown)"

run() {
  echo "+ $*"
  "$@"
}

# A bare `cargo fmt` formats every workspace member; `--all` would also walk
# path dependencies, which after the split reach into the sibling hio checkout
# and would gate on unrelated edits there.
run cargo +nightly fmt --check || exit 1
run cargo +nightly clippy --workspace --tests --all-targets --all-features -- -D warnings -W clippy::absolute_paths || exit 1

# The browser runtime tests drive a throwaway Cargo package that links the
# workspace crates.
run ./demo/ui.sh || exit 1
run bun test test/e2e/e2e.test.js || exit 1

run cargo +nightly test --doc --workspace --all-features || exit 1

# Intra-doc links are resolved only by `cargo doc`; denying warnings here also
# covers invalid HTML tags and redundant explicit link targets.
run env RUSTDOCFLAGS="-D warnings" cargo +nightly doc --workspace --all-features --no-deps || exit 1

retries=1
[ "$strict" = 1 ] && retries=0
if run ./test.sh --no-fail-fast --retries "$retries"; then
  echo "gate pass, load $(cut -d' ' -f1-3 /proc/loadavg 2>/dev/null || echo unknown)"
  exit 0
fi
echo "gate fail: the test run failed, load $(cut -d' ' -f1-3 /proc/loadavg 2>/dev/null || echo unknown)"
exit 1
