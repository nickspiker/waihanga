---
id: 0007
title: Implement the credential loader in src/auth.rs
status: open
author: nick (bootstrap plan)
tags: [auth, implementation]
---

# Context

`src/auth.rs` is currently a documentation-only stub describing the intended
lookup order. No code.

# Scope

Implement, in this order of precedence:

1. **Explicit programmatic argument** — `Provider::with_api_key(key)` style.
   Overrides everything below.
2. **Environment variable** — provider-specific name, e.g.
   `ANTHROPIC_API_KEY`. Cheap, dev-friendly, no files.
3. **Config file** — `$XDG_CONFIG_HOME/waihanga/auth.*` resolved via the
   `dirs` crate. Format: TOML initially; migrate to VSF once `vsf-schema`
   is stable. Enforce mode 0600 on Unix.
4. *(Optional, future)* — `keyring` crate for macOS Keychain / Linux Secret
   Service / Windows DPAPI.

# Blocked on

- Ticket 0003 (provider abstraction) — need to know the provider trait shape
  before the loader has a concrete signature to target.

# Open questions

- Should credential rotation live here (cache, TTL, refresh) or in the
  provider layer?
- Do we want a `waihanga auth login` CLI subcommand that writes the config
  file, or leave users to `$EDITOR` it themselves?
- Multi-profile support (`--profile work` vs `--profile personal`) — day-one
  requirement or future ticket?
