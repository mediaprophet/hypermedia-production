//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

use super::*;
use vibe::Value;

#[path = "../production_simplify.rs"]
pub(super) mod production_simplify;

mod boolean_and_simplify;
pub mod compile_10d_impostor_lod;
mod compile_10d_pbr;
mod compile_10d_pbr_mat5;
pub use compile_10d_pbr_mat5::bind_wave_matter_preset_to_mat5;
mod compile_10d_pbr_meshlet;
pub mod compile_10d_slim_wire;
pub mod compile_10d_two_tier;
mod dxf_and_mesh_import;
mod loft_and_densify;

#[cfg(test)]
mod compile_10d_sota12_tests;
#[cfg(test)]
mod tests;

pub(super) fn is_production_handle(value: &Value) -> bool {
    matches!(value, Value::Record(record) if record.contains_key("handle") && record.contains_key("type"))
}

impl AssetHost<'_> {
    pub(super) fn manifold_ext(&mut self, id: &str, a: &Args) -> Result<Value, String> {
        match id {
            "hypermedia.manifold.boolean_3d"
            | "manifold.boolean_3d"
            | "hypermedia.mesh.boolean_3d" => self.manifold_boolean_3d(a),
            "hypermedia.manifold.simplify"
            | "manifold.simplify"
            | "hypermedia.mesh.simplify" => self.manifold_simplify(a),
            "hypermedia.manifold.import_mesh"
            | "manifold.import_mesh"
            | "hypermedia.mesh.import" => self.manifold_import_mesh(a),
            "hypermedia.manifold.project_dxf"
            | "manifold.project_dxf"
            | "hypermedia.mesh.dxf" => self.manifold_project_dxf(a),
            "hypermedia.manifold.compile_10d_pbr"
            | "manifold.compile_10d_pbr"
            | "hypermedia.mesh.compile_10d_pbr" => self.manifold_compile_10d_pbr(a),
            "hypermedia.manifold.loft" | "manifold.loft" | "hypermedia.mesh.loft" => {
                self.manifold_loft(a)
            }
            _ => Err(format!("Unknown manifold operation: {id}")),
        }
    }
}
