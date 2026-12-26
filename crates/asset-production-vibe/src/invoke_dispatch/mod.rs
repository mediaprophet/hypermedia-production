//! Ordered invocation dispatcher partitioned into `< 420`-line modules.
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

impl AssetHost<'_> {
    pub(crate) fn dispatch_canonical(
        &mut self,
        canonical_id: &str,
        args: &Args,
    ) -> Result<Value, String> {
        if let Some(res) = self.try_dispatch_part_01(canonical_id, args) { return res; }
        if let Some(res) = self.try_dispatch_part_02(canonical_id, args) { return res; }
        if let Some(res) = self.try_dispatch_part_03(canonical_id, args) { return res; }
        if let Some(res) = self.try_dispatch_part_04(canonical_id, args) { return res; }
        if let Some(res) = self.try_dispatch_part_05(canonical_id, args) { return res; }
        if let Some(res) = self.try_dispatch_part_06(canonical_id, args) { return res; }
        if let Some(res) = self.try_dispatch_part_07(canonical_id, args) { return res; }
        if let Some(res) = self.try_dispatch_part_08(canonical_id, args) { return res; }
        self.sound(canonical_id, args)
    }
}
