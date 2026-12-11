//! Academic bibliography utilities: identifier parsing, format conversion, and audit.

#![forbid(unsafe_code)]

pub mod audit;
pub mod identifiers;
pub mod import;

pub use audit::{AuditFinding, AuditReport, Severity, audit_bib};
pub use identifiers::{Ident, parse_identifier};
pub use import::{Format, convert, emit, norm_title, sniff};
