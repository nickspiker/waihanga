---
id: 0004
title: Decide what to do with inherited web/docs artifacts
status: done
author: nick (PIN from bootstrap)
tags: [pin, housekeeping, resolved]
---

# Context

Bootstrap left these artifacts at the repo root from the scaffolding
waihanga was stripped out of:

- `plan.md` — inherited roadmap doc
- `index.html` — inherited landing page
- `CNAME` — GitHub Pages domain
- `public/` — inherited image assets
- `docs/` — inherited user docs
- `spec/` — large inherited architecture reference
- `LICENSE.md` — inherited GPL-3 license

# Resolution

**Deleted all.** Full clean slate. User: "I can always look at the Claurst
code if I nuke something I want later."

Also fixed during the same sweep:
- `.devcontainer/devcontainer.json` — renamed `claurst-*` volume mounts and
  paths to `waihanga-*`; updated `PATH` to the flattened `target/` location.
- `.gitignore` — swapped `src-rust/target/` → `target/` and
  `.claurst/` → `.waihanga/`.
