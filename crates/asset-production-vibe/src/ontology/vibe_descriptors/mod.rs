//! VibeScript ABI FuncDescriptor tables, sub-namespace descriptors, and HypermediaOntologyProvider.
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

mod sub_namespaces;
#[cfg(test)]
mod tests;

use super::ONTOLOGY_NQUINS;
#[cfg(test)]
use super::MORPHISMS;
use sub_namespaces::SUB_NAMESPACES;
use vibescript_abi::{
    BorrowedSliceView, CallerOutputSlice, FuncDescriptor, NQuin48, ProviderDescriptor, SemVer64,
    StableFuncId, TargetProfileMask, VibeNamespaceProvider, VibeTrap,
};

const fn function_count(sub_id: u16) -> usize {
    let mut index = 0;
    let mut count = 0;
    while index < super::ALL_MORPHISMS.len() {
        if super::ALL_MORPHISMS[index].abi_descriptor.stable_id.sub_namespace_id == sub_id {
            count += 1;
        }
        index += 1;
    }
    count
}

const fn functions_in<const N: usize>(sub_id: u16) -> [FuncDescriptor; N] {
    let mut functions = [super::ALL_MORPHISMS[0].abi_descriptor; N];
    let mut index = 0;
    let mut count = 0;
    while index < super::ALL_MORPHISMS.len() {
        let descriptor = super::ALL_MORPHISMS[index].abi_descriptor;
        if descriptor.stable_id.sub_namespace_id == sub_id {
            functions[count] = descriptor;
            count += 1;
        }
        index += 1;
    }
    assert!(count == N);
    functions
}


pub static HYPERMEDIA_PROVIDER_DESCRIPTOR: ProviderDescriptor = ProviderDescriptor::const_new(
    "https://ns.civics.au/hypermedia/ext/production",
    "hypermedia",
    SemVer64::new(0, 3, 0, 0),
    SemVer64::new(0, 3, 0, 0),
    TargetProfileMask::ALL_CPU,
    SUB_NAMESPACES,
    ONTOLOGY_NQUINS.len() as u32,
);

/// Zero-heap VibeScript namespace provider exposing the ontological contracts and `NQuin48` triples
/// for all Hypermedia asset production morphisms.
pub struct HypermediaOntologyProvider;


impl VibeNamespaceProvider for HypermediaOntologyProvider {
    fn descriptor(&self) -> &'static ProviderDescriptor {
        &HYPERMEDIA_PROVIDER_DESCRIPTOR
    }

    fn static_ontology_nquins(&self) -> &'static [NQuin48] {
        ONTOLOGY_NQUINS
    }

    fn call(
        &self,
        stable_id: StableFuncId,
        _inputs: &[BorrowedSliceView<'_>],
        output: &mut CallerOutputSlice<'_>,
    ) -> Result<u64, VibeTrap> {
        let found = SUB_NAMESPACES
            .iter()
            .flat_map(|ns| ns.functions.iter())
            .find(|f| f.stable_id == stable_id)
            .ok_or(VibeTrap::FunctionNotFound)?;
        output.push_u64_le(found.contract.schema_hash)?;
        Ok(1)
    }
}
