#!/usr/bin/env bash
# Present docs/legal/*.md as formatted HTML for gotigin.com.
# Do not hand-edit the generated HTML under static/.
#
#   ./sites/gotigin-website/scripts/present-legal.sh
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/../../.." && pwd)"
SITE="$ROOT/sites/gotigin-website"
LEGAL="$ROOT/docs/legal"
TMPL="$SITE/legal-template.html"

if [[ ! -f "$TMPL" ]]; then
  echo "error: missing $TMPL" >&2
  exit 1
fi
if ! command -v pandoc >/dev/null 2>&1; then
  echo "error: pandoc required to present legal Markdown" >&2
  exit 1
fi

# The link-preview picture's address carries a short hash of the file, so chat
# apps that cache previews fetch a changed picture (see deploy-firebase.sh).
PREVIEW="$SITE/static/media/link-preview.jpg"
if [[ ! -f "$PREVIEW" ]]; then
  echo "error: missing $PREVIEW — run sites/gotigin-website/scripts/make-link-preview.sh" >&2
  exit 1
fi
PREVIEW_V="$(sha256sum "$PREVIEW" | cut -c1-10)"
# The account page is hand-written HTML with the same preview tags: keep its
# picture address in step with the picture (it kept an old ?v= otherwise).
sed -i -E "s#(link-preview\.jpg\?v=)[0-9a-f]+#\1$PREVIEW_V#g" "$SITE/static/account/index.html"
# Kept on one line wherever they appear (extended regex alternatives).
NOWRAP='UDYAM-GJ-20-0301312|U62011GJ2026PTC179660|D-U-N-S|\+91 99677 17702'

present() {
  local slug="$1" title="$2" description="$3" canonical="$4" md_name="$5"
  local md="$LEGAL/$md_name"
  if [[ ! -f "$md" ]]; then
    echo "error: missing $md" >&2
    exit 1
  fi
  local out_dir="$SITE/static/$slug"
  mkdir -p "$out_dir"
  pandoc "$md" \
    -f markdown \
    -t html5 \
    --wrap=none \
    --template="$TMPL" \
    --metadata title="$title" \
    -V lang=en \
    -V description="$description" \
    -V canonical="$canonical" \
    -V preview_v="$PREVIEW_V" \
    -o "$out_dir/index.html"
  # Company ids and the phone number are one token each: a phone browser
  # broke them at their hyphens ("UDYAM-GJ-20-" / "0301312"). Only body
  # text carries them (never a <meta>/<title>/<link> attribute).
  sed -i -E "/<(meta|title|link) /!s/($NOWRAP)/<span class=\"nowrap\">\1<\/span>/g" "$out_dir/index.html"
  cp "$md" "$SITE/static/${slug}.md"
  if [[ -d "$SITE/public" ]]; then
    mkdir -p "$SITE/public/$slug"
    cp "$out_dir/index.html" "$SITE/public/$slug/index.html"
    cp "$md" "$SITE/public/${slug}.md"
  fi
  echo "  /$slug ← $md"
}

echo "Presenting docs/legal → sites/gotigin-website/static/"
present privacy "Privacy — Gotigin" \
  "Privacy policy for GOTIGIN SOFTWARE &amp; HARDWARE PRIVATE LIMITED and gotigin.com." \
  "https://gotigin.com/privacy" "PRIVACY.md"
present terms "Terms — Gotigin" \
  "Terms of use for gotigin.com and company-level Gotigin services." \
  "https://gotigin.com/terms" "TERMS.md"
present cancellation "Cancellation & refund — Gotigin" \
  "Cancellation and refund policy for Gotigin company and brand purchases." \
  "https://gotigin.com/cancellation" "CANCELLATION.md"
present data-deletion "Data deletion — Gotigin" \
  "How to ask Gotigin to delete your personal data, for the company and for each product." \
  "https://gotigin.com/data-deletion" "DATA_DELETION.md"
present support "Support — Gotigin" \
  "Support contact for Gotigin company and brand routing." \
  "https://gotigin.com/support" "SUPPORT.md"
present help "Help — Gotigin" \
  "Help for Gotigin — names, brands, products, and company pages." \
  "https://gotigin.com/help" "HELP.md"
present about "About — Gotigin" \
  "About Gotigin and GOTIGIN SOFTWARE &amp; HARDWARE PRIVATE LIMITED." \
  "https://gotigin.com/about" "ABOUT.md"
present cookies "Cookies — Gotigin" \
  "Cookie policy for gotigin.com." \
  "https://gotigin.com/cookies" "COOKIES.md"
present security "Security — Gotigin" \
  "Security practices and vulnerability reporting for Gotigin." \
  "https://gotigin.com/security" "SECURITY.md"

echo "Done. Deploy with ./sites/gotigin-website/scripts/deploy-firebase.sh"
