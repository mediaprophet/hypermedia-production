//! Academic review, annotation, log diagnostics, and repair tools.
//!
//! Grounded in authoring rights and collaborative review (UDHR Art. 19, 27; ICESCR Art. 15).

pub mod ai_repair;
pub mod logrules;
pub mod snippets;
pub mod suggest;

pub use ai_repair::{EditKind, EditOp, apply_edits, propose_edits};
pub use logrules::{TeXDiagnostic, enrich_diagnostics};
pub use snippets::{Snippet, expand as expand_snippet, load_snippets};
pub use suggest::{
    ResolveStatus, Suggestion, apply_suggestion, context_around, resolve as resolve_suggestion,
};
