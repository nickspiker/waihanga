---
id: 0002
title: Shape the managed agent loop
status: open
author: nick (PIN from bootstrap)
tags: [pin, architecture, query]
---

# Context

`src/query.rs` holds a name-only stub: `pub struct AgentLoop;`.

# What to decide

- Does `AgentLoop` consume tickets as a work queue directly, or does a
  higher-level scheduler hand tickets to it?
- How does the loop surface "I need human input" — post a comment with
  status `NeedsInput` on the active ticket? Spawn a dedicated dialog ticket?
- How does tool dispatch plug in? (blocked on ticket 0001)
- Streaming output — do agent tokens flow to disk, to a bus, both?
- Sub-agent spawning — does it create a child ticket and the parent waits on
  its completion status?

# Related

- Ticket 0001 (tool dispatch) — blocker for a full answer
