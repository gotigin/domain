# gotigin.com — Makepad company website

Package `gotigin-website`. **One website**, one Firebase Hosting tree (same
shape as Khaynjo / Wadhu):

```text
public/
  index.html              ← Makepad SPA (scrolling company page)
  gotigin-website.wasm
  /privacy/…              ← formatted legal HTML (Play / Meta / Store)
  /terms/…
  /cancellation/…
  /about/…
  /help/…
  /support/…
  /data-deletion/…
  /cookies/…
  /security/…
  /robots.txt
  /sitemap.xml
  /site.webmanifest
  /favicon.ico · /favicon.png
  /js/firebase-init.js
  /media/link-preview.jpg ← picture for link previews (see below)
  /build-id.txt           ← what is live
```

The SPA is one **scrolling** page: hero → brands and products → company
pages → company → close. Same-site paths (`/privacy`, `/cancellation`,
`/about`, …) replace the tab (`OpenUrlInPlace::Yes`). Brand sites open in a
new tab. Legal HTML is not an in-app Makepad route. The shell also carries a
`<noscript>` summary and Organization JSON-LD for crawlers.

Legal Markdown lives in [`docs/legal/`](../../docs/legal/). Present with
`./sites/gotigin-website/scripts/present-legal.sh` (also run by deploy).

## Run

```bash
./sites/gotigin-website/scripts/run-desktop.sh   # native
./sites/gotigin-website/scripts/run-web.sh       # debug tree + local sign-in → :8030
./sites/gotigin-website/scripts/preview-web.sh   # the deploy tree + local sign-in → :8030
```

### Local preview uses local services only

`preview-web.sh` stages the tree the way deploy does, starts this site's Firebase
Auth Emulator (`scripts/dev-stack.sh up`, project `gotigin-com`), then serves
http://127.0.0.1:8030. Ctrl+C (or a TERM to the script) stops the server and the
emulator it started; an emulator that was already running keeps running. Ports:
8030 site, 9130 Auth Emulator (hub 4431, logging 4531; 127.0.0.1 only, no outside
connection); a port already in use is refused before any build, never taken over.
Test accounts are kept between runs in `sites/gotigin-website/.dev/` (git-ignored).

A page on localhost, 127.x or a private LAN address signs in only through that
emulator (Google shows the emulator's test-account chooser) and never loads
Analytics; gotigin.com uses only production (`client/site-env.js`, rule in
`sites/_shared/client/dev-mode.js`). `DEV_STACK=0` serves the files alone (no
sign-in). `run-web.sh` (the debug loop) starts and stops the emulator the same
way. The emulator alone: `./sites/gotigin-website/scripts/dev-stack.sh
up|down|status`. Guard: `./scripts/check-site-dev-prod.sh` (static; `deploy-firebase.sh`
runs it before every deploy) fails if the switch, its ports, the bundles or the local
servers drift.

## Deploy

```bash
./sites/gotigin-website/scripts/deploy-firebase.sh
./sites/gotigin-website/scripts/deploy-firebase.sh --dry-run
```

Firebase project: **`gotigin-com`** (`.firebaserc`). Attach custom domain
**gotigin.com** in Hosting after first deploy.

`preview-web.sh` and `deploy-firebase.sh` pass `-Z trim-paths --config
'profile.release.trim-paths="object"'` after `build` (cargo-makepad sets
`RUSTFLAGS` itself; arguments after `build` reach cargo unchanged), so panic
locations and `file!()` in the wasm read `/rustc/<hash>/library/…`,
`/cargo/registry/<id>/<crate>-<version>/…` or a workspace-relative path,
never `$HOME/.rustup` or `$HOME/.cargo`. Check:
`grep -aoE '/home/[a-z0-9_]+/[^/]*/' sites/gotigin-website/public/*.wasm | sort | uniq -c`.
Four strings remain: Makepad's `script_mod!` stores
`env!("CARGO_MANIFEST_DIR")` (this crate, makepad-platform, -draw, -widgets)
to resolve crate resource URLs, and no compiler flag remaps `env!` — that
needs a Makepad patch (in the Wadhu workspace, which `vendor/` links to).
Changing the setting recompiles everything once (std included).

## The shell around the wasm

Several things live in the HTML, because nothing can run before the wasm has
arrived and link crawlers never run it at all:

- **Start-up screen** — `shell/boot.{css,html,js}` and `shell/logo.webp`,
  inlined into `index.html` by `scripts/patch-web-shell.sh` (run by
  `run-web.sh` and by deploy). The logo sits in a ring that fills with the
  real wasm download, then the status reads "Starting" until the canvas has
  painted and the screen fades out. It says so when the connection is slow
  and offers Reload and the plain pages when the page cannot start.
- **Crawlable summary** — `shell/noscript.html` and `shell/json-ld.json`
  (Organization with `contactPoint` support@gotigin.com and
  `sameAs` github.com/gotigin). Same patch script inlines them so
  crawlers that skip wasm still see company, brands, products, and contact.
- **Link preview** — `static/media/link-preview.jpg`, a 1200×630 JPEG of the
  real first screen, named by the Open Graph and Twitter tags on the home
  page and on every legal page. One set of tags serves WhatsApp, X,
  LinkedIn, Facebook, Telegram, Discord, Slack and iMessage. After the
  first screen changes: `run-web.sh` in one terminal, then
  `./sites/gotigin-website/scripts/make-link-preview.sh http://127.0.0.1:8030/`,
  commit the picture, deploy. Its address carries a hash of the file, so
  apps that cache previews fetch the new one.
- **Addresses that change per build** — the wasm and its loader get
  `?v=<build id>`, and the wasm is served `immutable`, so a returning
  visitor downloads it once per release. `/build-id.txt` says what is live.

- **Fonts cut to the page's own characters** — `scripts/subset-fonts.sh`
  (deploy only; builds `tools/font-tools` on first use) rewrites the staged
  copies of the two IBM Plex Sans faces to the characters in `src/*.rs`
  plus plain Latin: 355 KB → 90 KB, the same pixels. A character the page
  starts to use is picked up on the next deploy.
- **Where the fonts come from** — `resources/fonts/`: the `IBMPlexSans-*`
  faces are Makepad's bundled copies (`vendor/makepad/widgets/resources`,
  byte-identical); the `NotoSans*` faces are notofonts' static hinted TTFs,
  `https://raw.githubusercontent.com/notofonts/notofonts.github.io/d14cc173a70dc57962ed2d4ad278fc9df83bf9f3/fonts/<Family>/hinted/ttf/<Family>-<Weight>.ttf`
  (`NotoSans-SemiBold.ttf` SHA-256 `a4e91fd5…76f92d0`, added 2026-11-29 for
  Latin-extended headings); `SiteCJK-*` are cut from noto-cjk Sans2.004.
  Fonts come from these upstream releases, never from a machine's font
  folder.

What the page downloads (measured 2026-11-21, empty cache): the wasm is
1.3 MB compressed — the Makepad runtime, already built for size (opt-level
z, `build-std`, stripped); the site's own code adds almost nothing. Two
things were tried on it and do not help: `--split` sends more bytes, not
fewer (its second half stays on the start-up path), and Binaryen's
`wasm-opt -Os / -Oz` makes the file 10–15% smaller raw but 2–3% **larger**
once compressed, with the same time to first paint. The pictures in
`resources/media/` are 192 px WebP with transparent corners because they
are drawn at 40–56 px on dark cards; keep new ones that small.

## URLs

| Path | What |
| --- | --- |
| `/` | Makepad company SPA |
| `/privacy` | Company privacy policy |
| `/terms` | Terms of use |
| `/cancellation` | Cancellation and refund policy |
| `/data-deletion` | Play / Meta deletion instructions |
| `/support` | Support contact |
| `/help` | Help centre / verification links |
| `/about` | Company + brand map |
| `/cookies` | Cookie policy |
| `/security` | Security & vulnerability reporting |
| `/robots.txt` | Crawler rules (points at sitemap) |
| `/sitemap.xml` | Home + legal URLs |
| `/site.webmanifest` | PWA/manifest metadata |
