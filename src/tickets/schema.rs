//! VSF schemas for the ticket on-disk format.
//!
//! Each ticket is stored as a single VSF file containing one `ticket`
//! section. A sibling `index.vsf` holds a `ticket_index` section listing all tickets by id, title, status, and updated_at for fast listing without parsing every ticket.
//!
//! Party identity is a 32-byte `VsfType::hP` (Photon handle proof) —
//! derivable from a handle via `vsf::handle::handle_to_public_id`.

use vsf::schema::{SectionSchema, TypeConstraint};

/// Schema for a single ticket file.
pub fn ticket_schema() -> SectionSchema {
    SectionSchema::new("ticket")
        .description("A waihanga ticket (PIN / work item)")
        .field("id", TypeConstraint::AnyUnsigned)
        .field("title", TypeConstraint::AnyString)
        .field("body", TypeConstraint::AnyString)
        .field("author", TypeConstraint::AnyHash) // hP (Photon handle proof)
        .field("status", TypeConstraint::AnyString)
        .field("tags", TypeConstraint::AnyString)
        .field("created_at", TypeConstraint::AnyEagleTime)
        .field("updated_at", TypeConstraint::AnyEagleTime)
        // Comments are nested records; exact representation (array of sections vs inlined parallel arrays) is finalized by ticket 0005.
}

/// Schema for the index file listing all tickets.
pub fn ticket_index_schema() -> SectionSchema {
    SectionSchema::new("ticket_index")
        .description("Directory of all waihanga tickets")
        .field("id", TypeConstraint::AnyUnsigned)
        .field("title", TypeConstraint::AnyString)
        .field("status", TypeConstraint::AnyString)
        .field("updated_at", TypeConstraint::AnyEagleTime)
}
