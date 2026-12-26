use super::*;
use vibescript_abi::VibeNamespaceProvider;

#[test]
fn all_ontology_nquins_verify_five_field_parity_and_spans() {
    let provider = HypermediaOntologyProvider;
    let desc = provider.descriptor();
    assert!(desc.versions.is_engine_compatible());
    let quins = provider.static_ontology_nquins();
    assert_eq!(crate::OPERATIONS.len(), MORPHISMS.len());
    assert_eq!(quins.len(), MORPHISMS.len() * 3);
    for (idx, q) in quins.iter().enumerate() {
        assert!(q.verify_parity(), "NQuin48 at index {idx} failed parity");
        let expected = q.0[..5].iter().fold(0u64, |acc, w| acc ^ *w);
        assert_eq!(q.parity(), expected);
    }
    for ns in desc.sub_namespaces {
        for f in ns.functions {
            assert_eq!(f.stable_id.sub_namespace_id, ns.sub_id);
            assert!(
                f.contract.validate_spans(quins.len()),
                "Invalid NQuin span on {}",
                f.name
            );
        }
    }
}

#[test]
fn zero_craft_names_in_canonical_categories_or_morphism_ids() {
    for cat in CATEGORIES {
        assert!(!cat.id.contains("craft"));
    }
    for m in MORPHISMS {
        assert!(
            !m.id.contains("craft"),
            "Canonical morphism ID {} must not contain 'craft'",
            m.id
        );
        assert_eq!(canonical_morphism_id(m.id), Some(m.id));
        for alias in m.aliases {
            assert_eq!(canonical_morphism_id(alias), Some(m.id));
        }
    }
}

#[test]
fn wp50_wp51_all_1300_morphisms_have_explicit_params_and_valid_qudt_bounds() {
    assert_eq!(MORPHISMS.len(), 1300);
    assert_eq!(CATEGORIES.len(), 84);
    for m in MORPHISMS {
        assert!(
            !m.abi_descriptor.params.is_empty(),
            "{} missing explicit ParamSpec entries",
            m.id
        );
        assert!(
            !(m.abi_descriptor.params.len() == 1 && m.abi_descriptor.params[0].name == "args_record"),
            "{} still uses DEFAULT_PARAMS placeholder",
            m.id
        );
        for b in morphism_param_qudt_bounds(m.id) {
            assert!(
                vibescript_abi::qudt_units::normalize_qudt_unit(b.qudt_unit_iri).is_some(),
                "{} param '{}' has unnormalized QUDT unit IRI '{}'",
                m.id,
                b.name,
                b.qudt_unit_iri
            );
        }
    }
    for m in &MORPHISMS[460..] {
        let bounds = morphism_param_qudt_bounds(m.id);
        assert!(
            !bounds.is_empty(),
            "{} missing static ParamQudtBoundsSpec entries",
            m.id
        );
    }
}

#[test]
fn all_ontology_iris_use_canonical_wcts0002_civics_namespace_and_zero_sovereign_terms() {
    assert!(
        HYPERMEDIA_PROVIDER_DESCRIPTOR
            .canonical_iri
            .iri
            .starts_with("https://ns.civics.au/"),
        "Provider IRI must use https://ns.civics.au/: {}",
        HYPERMEDIA_PROVIDER_DESCRIPTOR.canonical_iri.iri
    );
    for cat in CATEGORIES {
        assert!(
            cat.iri.starts_with("https://ns.civics.au/"),
            "Category {} IRI must use https://ns.civics.au/: {}",
            cat.id,
            cat.iri
        );
        assert!(!cat.iri.contains("qualiadb.org"));
        assert!(!cat.pubmorphism_purpose.to_lowercase().contains("sovereign"));
    }
    for m in MORPHISMS {
        let iri = m.abi_descriptor.canonical_iri.iri;
        assert!(
            iri.starts_with("https://ns.civics.au/"),
            "Morphism {} IRI must use https://ns.civics.au/: {}",
            m.id,
            iri
        );
        assert!(!iri.contains("qualiadb.org"));
        for text in [m.id, m.summary, m.domain, m.codomain, m.teleology] {
            let lower = text.to_lowercase();
            assert!(!lower.contains("sovereign"), "Banned term in {}: {text}", m.id);
            assert!(!lower.contains("owl:sameas"), "owl:sameAs in {}: {text}", m.id);
            assert!(!lower.contains("owl:thing"), "owl:Thing in {}: {text}", m.id);
        }
    }
    for m in &MORPHISMS[1186..] {
        assert!(
            !m.morphism.contains("_and_"),
            "Wave 15 atomic morphism {} must not use _and_ portmanteau",
            m.id
        );
    }
}

