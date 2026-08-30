//! PIN/ticket data model.
//!
//! Tickets are how work gets done in waihanga. Both humans and agents open tickets; both comment on them. Storage is one file per ticket plus an index file. This module defines the data shapes; wire format is left to callers (VSF schemas are provided in the `schema` submodule behind the
//! `vsf-schema` feature). All I/O operations are stubbed; implementation is tracked by ticket 0005.

use std::path::Path;

#[cfg(feature = "vsf-schema")]
pub mod schema;

/// Monotonic ticket identifier, assigned at creation. Padded to four digits in filenames so lexical sort equals chronological order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct TicketId(pub u32);

/// 32-byte party identity. Opaque to this crate — callers choose how to derive it (e.g. BLAKE3 of a handle, VSF `hP` Photon handle proof, or any other 32-byte scheme). Maps cleanly to `vsf::VsfType::hP` when the
/// `vsf-schema` feature is enabled.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct PartyId(pub [u8; 32]);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Open,
    InProgress,
    NeedsInput,
    Done,
    WontFix,
}

#[derive(Debug, Clone)]
pub struct Comment {
    pub author: PartyId,
    pub at: chrono::DateTime<chrono::Utc>,
    pub body: String,
}

#[derive(Debug, Clone)]
pub struct Ticket {
    pub id: TicketId,
    pub title: String,
    pub body: String,
    pub author: PartyId,
    pub status: Status,
    pub tags: Vec<String>,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub updated_at: chrono::DateTime<chrono::Utc>,
    pub comments: Vec<Comment>,
}

#[derive(Debug, Clone)]
pub struct TicketIndexEntry {
    pub id: TicketId,
    pub title: String,
    pub status: Status,
    pub updated_at: chrono::DateTime<chrono::Utc>,
}

#[derive(Debug, Clone)]
pub struct TicketDraft {
    pub title: String,
    pub body: String,
    pub author: PartyId,
    pub tags: Vec<String>,
}

#[derive(Debug, Clone, Copy)]
pub enum StatusFilter {
    All,
    Only(Status),
}

pub fn open_ticket(_root: &Path, _draft: TicketDraft) -> anyhow::Result<TicketId> {
    todo!("implemented by ticket 0005")
}

pub fn read_ticket(_root: &Path, _id: TicketId) -> anyhow::Result<Ticket> {
    todo!("implemented by ticket 0005")
}

pub fn append_comment(_root: &Path, _id: TicketId, _comment: Comment) -> anyhow::Result<()> {
    todo!("implemented by ticket 0005")
}

pub fn set_status(_root: &Path, _id: TicketId, _new: Status) -> anyhow::Result<()> {
    todo!("implemented by ticket 0005")
}

pub fn list_tickets(
    _root: &Path,
    _filter: StatusFilter,
) -> anyhow::Result<Vec<TicketIndexEntry>> {
    todo!("implemented by ticket 0005")
}
