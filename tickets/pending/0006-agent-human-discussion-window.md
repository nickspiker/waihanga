---
id: 0006
title: Design the agent ↔ human discussion mechanism on tickets
status: open
author: nick (bootstrap context)
tags: [pin, architecture, tickets, ux]
---

# Context

The ticket schema already carries a `comments: Vec<Comment>` thread. But
the *interaction model* is undecided. From the bootstrap brief: "there may
be a text input window for agents for discussion on issues but not sure yet."

# What needs deciding

- When an agent posts a comment with status `NeedsInput`, how does the human
  find out? (tail a log? CLI notification? TUI inbox? desktop notification?)
- When the human replies, how does the waiting agent get woken up? (poll?
  a file watcher? a bus event?)
- Is the "text input window" a separate UI surface (TUI pane, web page,
  editor popup) or just "edit the ticket file and save"?
- Can multiple agents talk on one ticket at once, or is it serialized?
- Do agents see the full comment thread every turn, or just the latest?

# Related

- Ticket 0002 (managed agent loop) — this is where `NeedsInput` gets
  surfaced from
- Ticket 0005 (tickets read/write) — the storage layer this relies on
