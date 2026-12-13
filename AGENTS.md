# Agent guide — Domain (gotigin.com)

Read this file first. If a `.cursor/rules` file disagrees, **this file wins**.

## Commands

- Gate: `./scripts/check.sh`
- Site preview / deploy scripts under `sites/gotigin-website/scripts/`

**Agents never run deploy scripts.** The deploy lock refuses agent sessions; owner types the Firebase project id on a clean `main`.

## Never

- Python in this workspace
- Read `.env`, `*.jks`, `*.password`, `Internal/stripe`, `Internal/paddle`
- Depend on a local symlink into Wadhu for CI — use `scripts/wadhu-makepad-pin.txt`
- Treat Internal handovers as the work queue — open items: local `Internal/STATUS.md`

## Done means

Evidence on the PR, green `./scripts/check.sh`, fresh review, owner verifies. Session end is not done.
