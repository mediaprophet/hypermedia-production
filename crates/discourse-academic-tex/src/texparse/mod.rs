//! Academic TeX parsing: surface lexer, document structure, BibTeX, magic comments,
//! project dependency graph, and document statistics.

#![forbid(unsafe_code)]

pub mod bib;
pub mod caps;
pub mod graph;
pub mod lex;
pub mod magic;
pub mod stats;
pub mod structure;

pub use bib::{BibEntry, BibFile, parse_bib};
pub use graph::{
    Dep, DepKind, ProjectGraph, build, declares_document_class, extract_deps, resolve,
};
pub use lex::{Pos, Tok, Token, lex};
pub use magic::{Magic, parse as parse_magic};
pub use stats::{DocStats, analyze};
pub use structure::{DocStructure, Env, Heading, Issue, parse_structure};
