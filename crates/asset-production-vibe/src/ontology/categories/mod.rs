//! Top-level mathematical/physical categories of the Hypermedia & QualiaDB asset ontology (84 categories).
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

mod part_a;
mod part_b;

/// Top-level mathematical/physical categories of the Hypermedia & QualiaDB asset ontology.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CategoryDescriptor {
    pub id: &'static str,
    pub sub_id: u16,
    pub iri: &'static str,
    pub object_space: &'static str,
    pub pubmorphism_purpose: &'static str,
    pub replaces_legacy_terms: &'static [&'static str],
}

const fn concat_cats<const N: usize>(parts: &[&[CategoryDescriptor]]) -> [CategoryDescriptor; N] {
    let seed = parts[0][0];
    let mut out = [seed; N];
    let mut off = 0;
    let mut p = 0;
    while p < parts.len() {
        let mut i = 0;
        while i < parts[p].len() {
            out[off] = parts[p][i];
            off += 1;
            i += 1;
        }
        p += 1;
    }
    assert!(off == N);
    out
}

const ALL_CATEGORIES: [CategoryDescriptor; part_a::PART.len() + part_b::PART.len()] =
    concat_cats(&[part_a::PART, part_b::PART]);

pub const CATEGORIES: &[CategoryDescriptor] = &ALL_CATEGORIES;
