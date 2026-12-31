//! O(1) indexed invocation dispatcher partitioned into `< 150`-line modules.
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

mod part_01;
mod part_02;
mod part_03;
mod part_04;
mod part_05;
mod part_06;
mod part_07;
mod part_08;

use crate::*;
use std::collections::HashMap;
use std::sync::OnceLock;

pub(super) type DispatchFn = for<'a> fn(&mut AssetHost<'a>, &Args) -> Result<Value, String>;
pub(super) type DispatchIdFn =
    for<'a> fn(&mut AssetHost<'a>, &str, &Args) -> Result<Value, String>;

fn primary_dispatch_table() -> &'static HashMap<&'static str, DispatchFn> {
    static TABLE: OnceLock<HashMap<&'static str, DispatchFn>> = OnceLock::new();
    TABLE.get_or_init(|| {
        let cap = part_01::ENTRIES.len()
            + part_02::ENTRIES.len()
            + part_03::ENTRIES.len()
            + part_04::ENTRIES.len()
            + part_05::ENTRIES.len()
            + part_06::ENTRIES.len()
            + part_07::ENTRIES.len();
        let mut map: HashMap<&'static str, DispatchFn> = HashMap::with_capacity(cap);
        for table in [
            part_01::ENTRIES,
            part_02::ENTRIES,
            part_03::ENTRIES,
            part_04::ENTRIES,
            part_05::ENTRIES,
            part_06::ENTRIES,
            part_07::ENTRIES,
        ] {
            for &(id, handler) in table {
                map.entry(id).or_insert(handler);
            }
        }
        map
    })
}

fn extension_dispatch_table() -> &'static HashMap<&'static str, DispatchIdFn> {
    static TABLE: OnceLock<HashMap<&'static str, DispatchIdFn>> = OnceLock::new();
    TABLE.get_or_init(|| {
        let cap = part_07::DOMAIN_EXTENSION_IDS.len() + part_08::EXACT_ENTRIES.len();
        let mut map: HashMap<&'static str, DispatchIdFn> = HashMap::with_capacity(cap);
        for &id in part_07::DOMAIN_EXTENSION_IDS {
            map.entry(id).or_insert(|h, id, a| h.domain_extension_op(id, a));
        }
        for &(id, handler) in part_08::EXACT_ENTRIES {
            map.entry(id).or_insert(handler);
        }
        map
    })
}

impl AssetHost<'_> {
    pub(crate) fn dispatch_canonical(
        &mut self,
        canonical_id: &str,
        args: &Args,
    ) -> Result<Value, String> {
        if let Some(&handler) = primary_dispatch_table().get(canonical_id) {
            return handler(self, args);
        }
        if let Some(res) = self.try_dispatch_wave_fallbacks(canonical_id, args) {
            return res;
        }
        if let Some(&handler) = extension_dispatch_table().get(canonical_id) {
            return handler(self, canonical_id, args);
        }
        if let Some(res) = self.dispatch_prefix_fallback(canonical_id, args) {
            return res;
        }
        self.sound(canonical_id, args)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dispatch_tables_have_zero_duplicate_keys_and_expected_counts() {
        let primary_declared = part_01::ENTRIES.len()
            + part_02::ENTRIES.len()
            + part_03::ENTRIES.len()
            + part_04::ENTRIES.len()
            + part_05::ENTRIES.len()
            + part_06::ENTRIES.len()
            + part_07::ENTRIES.len();
        assert_eq!(primary_dispatch_table().len(), primary_declared);
        assert_eq!(primary_declared, 538);

        let ext_declared = part_07::DOMAIN_EXTENSION_IDS.len() + part_08::EXACT_ENTRIES.len();
        assert_eq!(extension_dispatch_table().len(), ext_declared);
        assert_eq!(crate::OPERATIONS.len(), 1300);
        assert_eq!(crate::ontology::MORPHISMS.len(), 1300);
        assert_eq!(crate::ontology::ONTOLOGY_NQUINS.len(), 3900);
        assert_eq!(crate::ontology::CATEGORIES.len(), 84);
    }
}
