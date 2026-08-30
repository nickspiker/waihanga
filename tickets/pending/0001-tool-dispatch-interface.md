---
id: 0001
title: Design the Tool dispatch trait surface
status: open
author: nick (PIN from bootstrap)
tags: [pin, architecture, tools]
---

# Context

`src/tools.rs` is stubbed to a bare `pub trait Tool {}`. The tool stack is
expected to be reworked from scratch.

# What to decide

Everything about the trait surface is open:

- Argument shape (typed per-tool vs generic value bag)
- Return shape (sync vs async, single result vs streaming)
- Permission/gating model
- Error shape
- How a tool describes its schema for the model
- Whether tools can spawn sub-tickets mid-execution

# Deferred to

A future ticket when tool requirements are clearer. Per user: "It's likely
we'll be reworking the tool stack completely so I wouldn't focus on that too
much."
