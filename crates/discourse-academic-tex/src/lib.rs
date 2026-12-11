//! # Discourse Academic TeX Engine
//!
//! A pure Rust, UI-agnostic categorical domain crate providing complete TeX/LaTeX
//! processing, mathematical typesetting, document parsing, citation management,
//! PDF generation, and collaborative review primitives.
//!
//! Grounded in international human rights guarantees of scientific and artistic
//! freedom, moral rights, and collaborative participation in scientific progress
//! (UDHR Articles 19 & 27; ICESCR Article 15) and Informatics Fiduciary duties.

#![forbid(unsafe_code)]

pub mod bibliography;
pub mod catalog;
pub mod review;
pub mod texparse;
pub mod texpdf;
pub mod typeset;

pub use bibliography::{
    AuditReport as BibAuditReport, Format as BibFormat, audit_bib as audit_bib_file,
    sniff as sniff_format,
};
pub use catalog::{CommandSpec as CommandSignature, catalog};
pub use review::{Suggestion, TeXDiagnostic, apply_suggestion, enrich_diagnostics, expand_snippet};
pub use texparse::{DocStats, DocStructure, ProjectGraph, parse_bib, parse_magic, parse_structure};
pub use texpdf::{Doc as PdfDoc, Page as PdfPage, Ttf};
pub use typeset::{Fragment as MathMetrics, Item, Style, math as layout_formula};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn full_discourse_pipeline_smoke() {
        let tex =
            "\\documentclass{article}\n\\begin{document}\nHello world $E=mc^2$\n\\end{document}\n";
        let structure = parse_structure(tex);
        assert_eq!(structure.issues.len(), 0);
        assert_eq!(structure.envs.len(), 1);
        assert_eq!(structure.envs[0].name, "document");

        let stats = texparse::analyze(tex);
        assert!(stats.words >= 2);

        let catalog_cmds = catalog();
        assert!(!catalog_cmds.is_empty());
    }
}
