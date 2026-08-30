---
id: 0005
title: Implement tickets read/write and re-encode seed tickets as VSF
status: open
author: nick (bootstrap plan)
tags: [tickets, implementation]
---

# Context

`src/tickets.rs` defines types; `src/tickets/schema.rs` defines VSF schemas
(behind the `vsf-schema` feature). All five I/O functions are `todo!()`
stubs. Seed tickets 0001–0007 are `.md` files because the writer doesn't
exist yet.

# Scope

1. Implement the stubbed API in `src/tickets.rs`:
   - `open_ticket`, `read_ticket`, `append_comment`, `set_status`, `list_tickets`
2. Finalize on-disk layout details left open in `src/tickets/schema.rs`:
   - How tags are represented (VSF list vs joined string)
   - How comments are nested (array of sections vs parallel arrays)
3. Add a `register_schemas()` entry point.
4. Write a small CLI subcommand to dump/list tickets.
5. Re-encode `0001-0007.md` into proper `.vsf` files and drop an
   `index.vsf`. Keep the `.md` files as rendered views, or drop them.

# Dependencies

- `vsf = "0.3"` (crates.io) is wired up behind the `vsf-schema` feature.
  Switch to the local path dep once the vsf repo's spirix pin is resolved
  (tracked outside waihanga).

# Open questions for when we get here

- Atomicity: write `0042.vsf.tmp` then rename, or rely on VSF's built-in
  BLAKE3 verification for corruption detection?
- Concurrency: single-writer? Advisory lockfile? Nothing?
- Filename collisions when title slug changes — rename on edit, or freeze
  filename at creation?
