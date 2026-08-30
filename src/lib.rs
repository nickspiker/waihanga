//! waihanga — agent orchestration for large codebases.
//!
//! Ticketing (PIN) system, LLM provider abstraction, tool dispatch surface,
//! and managed agent loop. This crate is a WIP skeleton; most modules are intentionally minimal until their open design questions close — see the
//! `tickets/` directory at the repo root.

pub mod api;
pub mod auth;
pub mod query;
pub mod tickets;
pub mod tools;
