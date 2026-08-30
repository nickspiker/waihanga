---
id: 0003
title: Decide the LLM provider abstraction
status: open
author: nick (PIN from bootstrap)
tags: [pin, architecture, api]
---

# Context

`src/api.rs` is an empty stub.

# What to decide

- Which providers waihanga supports on day one (Anthropic is the likely
  starting point; others grow as demand appears)
- Whether we wrap provider SDKs, write raw HTTP, or stream via some neutral
  message format
- How cache-break markers, thinking budgets, tool-use rounds are exposed
- How credentials are loaded (see ticket 0007 for the `src/auth.rs` lookup
  order — env var, XDG config file, optional keyring)

# Related

- Ticket 0002 (agent loop) — this is what the loop will call into
