#!/usr/bin/env bash
# Run gotigin.com locally — one tree like deploy (Khaynjo / Wadhu pattern):
#   1) build debug wasm
#   2) overlay /privacy /terms /about … beside Makepad home
#   3) tools/serve-dir (a small Rust static server)
#
# Serves at http://127.0.0.1:8030 with this site's Auth Emulator (scripts/dev-stack.sh, :9130)
# running beside it; Ctrl+C stops what this run started. DEV_STACK=0 serves the files alone.
# A port already in use is refused, never taken.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/../../.." && pwd)"
SITE="$ROOT/sites/gotigin-website"
PKG="$ROOT/target/makepad-wasm-app/debug/gotigin-website"
PORT="${PORT:-8030}"

# A port already in use (another preview or run-web of this site, or any other program) is
# refused, never taken — checked before any build.
if (exec 3<>"/dev/tcp/127.0.0.1/$PORT") 2>/dev/null; then
  echo "error: port $PORT is already in use (another preview of this site?) — stop that first" >&2
  exit 1
fi

cd "$ROOT"
if [[ ! -d vendor/makepad-full/tools/cargo_makepad ]]; then
  echo "error: vendor/makepad-full missing — run ./scripts/setup-makepad.sh" >&2
  echo "       and ensure vendor/makepad-full exists (symlink from another Gotigin workspace is fine locally)." >&2
  exit 1
fi
if [[ ! -d vendor/makepad/widgets ]]; then
  echo "error: vendor/makepad missing — run ./scripts/setup-makepad.sh" >&2
  exit 1
fi

cargo run -q --manifest-path vendor/makepad-full/tools/cargo_makepad/Cargo.toml -- \
  wasm --no-threads build -p gotigin-website "$@"

if [[ ! -f "$PKG/index.html" ]]; then
  echo "error: missing $PKG/index.html" >&2
  exit 1
fi

"$SITE/scripts/overlay-legal-onto-pkg.sh" "$PKG"
# Same start-up screen as the deployed site (the debug wasm is bigger, so
# the ring simply takes longer). Also injects lang-nav.js for the language chip.
"$SITE/scripts/patch-web-shell.sh" "$PKG/index.html"
# Language packs (site i18n): the wasm and site-i18n.js fetch /i18n/<code>.tsv.
mkdir -p "$PKG/i18n"
cp "$SITE"/translations/*.tsv "$PKG/i18n/"

echo "Serving $PKG at http://127.0.0.1:${PORT}/ (Ctrl+C to stop)"
echo "    One tree: / = Makepad SPA; /privacy /terms /about /help … = same site"
# Dev = complete local: this site's Firebase Auth Emulator (scripts/dev-stack.sh) runs while
# this server does; pages served here sign in only there and load no Analytics. When this
# script stops (Ctrl+C, or a TERM to it), it stops only what its own start started — an
# emulator that was already running (another preview, a manual dev-stack.sh up) keeps running.
# DEV_STACK=0 serves the files alone (then nothing can sign in).
STACK="$SITE/scripts/dev-stack.sh"
if [[ "${DEV_STACK:-1}" != "0" ]]; then
  mkdir -p "$SITE/.dev"
  STACK_RECORD="$SITE/.dev/started-by-$$"
  : > "$STACK_RECORD"
  trap '"$STACK" stop-recorded "$STACK_RECORD"; rm -f "$STACK_RECORD"' EXIT
  trap 'exit 130' INT TERM
  DEV_STACK_RECORD="$STACK_RECORD" "$STACK" up
fi
# The server runs as a child, so a TERM to this script (not only Ctrl+C) stops it and the stack.
cargo run -q --manifest-path "$ROOT/Cargo.toml" -p serve-dir -- "$PKG" --bind 127.0.0.1 --port "$PORT" &
SERVER=$!
trap 'kill -TERM "$SERVER" 2>/dev/null || true; exit 130' INT TERM
wait "$SERVER"
