# waihanga

Agent orchestration for large codebases.

Waihanga is a Rust-first agent and ticketing system aimed at codebases in
the 100,000+ lines-of-code range, where shared work, tool dispatch, and
human/agent coordination need structure beyond a chat window. Both humans
and agents open tickets; both comment on them; the agent loop treats the
ticket file as the unit of work.

**Status:** WIP. Single-crate skeleton. Open design questions live in
[`tickets/pending/`](tickets/pending/); `tickets/in_progress/`
and [`tickets/complete/`](tickets/complete/) track state by folder
(temporary scheme until the VSF-backed ticket index lands: see ticket 0005).

## Modules

| Module | Status | Purpose |
|---|---|---|
| [`api`](src/api.rs) | one call | `api::anthropic::send`, a single round-trip to Anthropic; the provider abstraction is ticket 0003 |
| [`auth`](src/auth.rs) | env only | credential lookup: `{PROVIDER}_API_KEY` from the environment; the file fallback is ticket 0007 |
| [`query`](src/query.rs) | stub | managed agent loop |
| [`tickets`](src/tickets.rs) | real types, stubbed I/O | PIN/ticket data model |
| [`tickets::schema`](src/tickets/schema.rs) | real | VSF schema (feature-gated) |
| [`tools`](src/tools.rs) | stub | tool dispatch surface |

Build: `cargo check`. Binary: `cargo run` reads `ANTHROPIC_API_KEY` from the environment and sends one ping to Anthropic as a connectivity check.

Enable VSF schemas (optional, currently decoupled until the `vsf` crate
stabilizes): `cargo check --features vsf-schema`.

## License

MIT. See [LICENSE](LICENSE).
