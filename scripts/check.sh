#!/usr/bin/env bash
# Pull-request / agent gate for Domain (gotigin.com).
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

PASS=0
step() {
  local name="$1"
  shift
  echo "==> $name"
  if "$@"; then
    echo "PASS $name"
    PASS=$((PASS + 1))
  else
    echo "FAIL $name"
    echo "SUMMARY FAIL ($PASS passed before failure)"
    exit 1
  fi
}

step "bash -n tracked scripts" bash -c '
  fail=0
  while IFS= read -r f; do
    bash -n "$f" || fail=1
  done < <(git ls-files "*.sh")
  exit "$fail"
'

# check-site-dev-prod rebuilds esbuild bundles; needs site node_modules.
if [[ ! -d "$ROOT/sites/gotigin-website/node_modules" ]]; then
  step "npm install gotigin-website" bash -c 'cd sites/gotigin-website && npm install'
fi
step "site-dev-prod" ./scripts/check-site-dev-prod.sh

PIN="$ROOT/scripts/wadhu-makepad-pin.txt"
if [[ ! -f "$PIN" || ! -s "$PIN" ]]; then
  echo "FAIL: missing scripts/wadhu-makepad-pin.txt (Wadhu commit for Makepad vendor)" >&2
  exit 1
fi
step "wadhu-makepad-pin present" test -s "$PIN"

# Local: vendor may be a symlink into Wadhu. CI must not rely on that —
# workflow checks out Wadhu at the pinned commit and runs setup there, or
# Domain runs its own setup-makepad when present.
if [[ ! -d "$ROOT/vendor/makepad/widgets" ]]; then
  if [[ -x "$ROOT/scripts/setup-makepad.sh" ]]; then
    step "setup-makepad" ./scripts/setup-makepad.sh
  else
    echo "FAIL: vendor/makepad missing and no setup-makepad.sh" >&2
    exit 1
  fi
fi

# Site crate tests need a full Makepad desktop stack. Keep them in CI when
# vendor is present; they are not required for the deploy-lock / site-dev-prod gate.
if [[ "${CHECK_SITE_CRATE:-0}" == "1" ]] && [[ -d "$ROOT/vendor/makepad/widgets" ]]; then
  if cargo metadata --no-deps --format-version 1 2>/dev/null | grep -q 'gotigin-website'; then
    step "gotigin-website tests" cargo test -p gotigin-website
  fi
fi

echo "SUMMARY PASS ($PASS steps)"
