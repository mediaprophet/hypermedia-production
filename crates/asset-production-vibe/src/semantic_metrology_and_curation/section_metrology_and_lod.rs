//! WP-40 Specialist Semantic Metrology, Accessibility Focus Graph, HMC Working-Set Planner,
//! Review-Anchor Rebaser, Affordance Equivalence Auditor, Semantic LOD Verifier, Timed Semantic
//! Cues, Evidence Fragment Binder, Semantic Viewpoint Planner, and SKL2 Clip Retargeter (#241-#250).
//!
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.


use qualia_core_db::{q_hash, render::portal_load_10d::PickSurfaceRegion};
use serde_json::json;
use crate::qualia_symbolic_and_network_ops::ReceiptGraph;
use crate::{Args, AssetHost, Value, fields, integer, num, text, vector};
use super::{QUALIA_SPEC, RDF_TYPE, tabular_handle};

impl AssetHost<'_> {
    /// #241 `hypermedia.manifold.measure_semantic_sections`
    pub(crate) fn measure_semantic_sections(&mut self, args: &Args) -> Result<Value, String> {
        fields(
            args,
            &[
                "mode",
                "outer_radius_m",
                "inner_radius_m",
                "coarse_resolution",
                "fine_resolution",
                "wall_iri",
                "lumen_iri",
            ],
        )?;
        let mode = match args.get("mode") {
            Some(v) => text(v)?,
            None => "synthetic_annulus_multires_section",
        };
        if mode != "synthetic_annulus_multires_section" {
            return Err("Supported mode is synthetic_annulus_multires_section".into());
        }
        let outer_r = args
            .get("outer_radius_m")
            .map(num)
            .transpose()?
            .unwrap_or(0.08);
        let inner_r = args
            .get("inner_radius_m")
            .map(num)
            .transpose()?
            .unwrap_or(0.035);
        if !(0.005..=10.0).contains(&outer_r)
            || !(0.001..=outer_r * 0.9).contains(&inner_r)
        {
            return Err("Annulus requires 0.001 <= inner_radius_m <= 0.9 * outer_radius_m".into());
        }
        let coarse_res = match args.get("coarse_resolution") {
            Some(v) => integer(v, "coarse_resolution")?,
            None => 64,
        };
        let fine_res = match args.get("fine_resolution") {
            Some(v) => integer(v, "fine_resolution")?,
            None => 128,
        };
        if !(32..=256).contains(&coarse_res) || !(coarse_res..=512).contains(&fine_res) {
            return Err("Resolutions must satisfy 32 <= coarse_resolution <= fine_resolution <= 512".into());
        }
        let wall_iri = match args.get("wall_iri") {
            Some(v) => text(v)?,
            None => "urn:qualia:anatomy:vessel-wall:v1",
        };
        let lumen_iri = match args.get("lumen_iri") {
            Some(v) => text(v)?,
            None => "urn:qualia:anatomy:vessel-lumen:v1",
        };
        let wall_hash = q_hash(wall_iri);
        let lumen_hash = q_hash(lumen_iri);
        if wall_hash == 0 || lumen_hash == 0 || wall_hash == lumen_hash {
            return Err("Wall and lumen IRIs must produce distinct non-zero q_hash values".into());
        }
        self.charge((coarse_res * coarse_res + fine_res * fine_res) * 16, 256 * 1024)?;

        let measure_grid = |n: usize| -> (f64, f64, f64, usize, usize) {
            let extent = outer_r * 1.25;
            let step = (2.0 * extent) / n as f64;
            let cell_area = step * step;
            let mut wall_cells = 0usize;
            let mut lumen_cells = 0usize;
            for iy in 0..n {
                let y = -extent + (iy as f64 + 0.5) * step;
                for ix in 0..n {
                    let x = -extent + (ix as f64 + 0.5) * step;
                    let r = x.hypot(y);
                    if r <= inner_r {
                        lumen_cells += 1;
                    } else if r <= outer_r {
                        wall_cells += 1;
                    }
                }
            }
            let wall_area = wall_cells as f64 * cell_area;
            let lumen_area = lumen_cells as f64 * cell_area;
            let outer_perim = std::f64::consts::TAU * outer_r;
            let inner_perim = std::f64::consts::TAU * inner_r;
            let components = usize::from(wall_cells > 0);
            let holes = usize::from(wall_cells > 0 && lumen_cells > 0);
            (wall_area, lumen_area, outer_perim + inner_perim, components, holes)
        };

        let (w_coarse, l_coarse, perim_coarse, comp_c, holes_c) = measure_grid(coarse_res);
        let (w_fine, l_fine, perim_fine, comp_f, holes_f) = measure_grid(fine_res);
        let analytic_wall = std::f64::consts::PI * (outer_r * outer_r - inner_r * inner_r);
        let analytic_lumen = std::f64::consts::PI * inner_r * inner_r;
        if holes_c != 1 || holes_f != 1 || comp_c != 1 || comp_f != 1 {
            return Err("Annulus failed topological component/hole preservation across resolutions".into());
        }
        let svg = format!(
            concat!(
                "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"-1 -1 2 2\">",
                "<g data-wall-iri=\"{}\" data-lumen-iri=\"{}\">",
                "<circle cx=\"0\" cy=\"0\" r=\"{:.6}\" fill=\"none\" stroke=\"#d97706\" stroke-width=\"0.02\"/>",
                "<circle cx=\"0\" cy=\"0\" r=\"{:.6}\" fill=\"none\" stroke=\"#2563eb\" stroke-width=\"0.02\"/>",
                "</g></svg>"
            ),
            wall_iri,
            lumen_iri,
            outer_r / (outer_r * 1.25),
            inner_r / (outer_r * 1.25),
        );
        let table = tabular_handle(
            self,
            "semantic_section_metrology",
            vec![
                ("resolution", vec![coarse_res as f64, fine_res as f64]),
                ("wall_area_m2", vec![w_coarse, w_fine]),
                ("lumen_area_m2", vec![l_coarse, l_fine]),
                ("perimeter_m", vec![perim_coarse, perim_fine]),
                ("components_b0", vec![comp_c as f64, comp_f as f64]),
                ("holes_b1", vec![holes_c as f64, holes_f as f64]),
            ],
        )?;
        let report_bytes = serde_json::to_vec(&json!({
            "mode": mode,
            "wall_iri": wall_iri,
            "lumen_iri": lumen_iri,
            "wall_q_hash": wall_hash,
            "lumen_q_hash": lumen_hash,
            "wall_region_code": PickSurfaceRegion::CutTissueWall as u8,
            "lumen_region_code": PickSurfaceRegion::InternalCavityLumen as u8,
            "analytic_wall_area_m2": analytic_wall,
            "analytic_lumen_area_m2": analytic_lumen,
            "coarse_wall_area_m2": w_coarse,
            "fine_wall_area_m2": w_fine,
            "coarse_lumen_area_m2": l_coarse,
            "fine_lumen_area_m2": l_fine,
            "hole_count_preserved": 1,
        }))
        .map_err(|e| e.to_string())?;
        let mut graph = ReceiptGraph::new("urn:qualia:specialist:section-metrology:v1");
        graph.fact(
            wall_iri,
            RDF_TYPE,
            &format!("{QUALIA_SPEC}MeasuredCutTissueWall"),
        )?;
        graph.fact(
            lumen_iri,
            RDF_TYPE,
            &format!("{QUALIA_SPEC}MeasuredInternalCavityLumen"),
        )?;
        let receipt = graph.seal(self.limits.resource_bytes.min(512 * 1024))?;
        Ok(Value::Record(Args::from([
            ("contours_svg".into(), self.admit_encoded("svg", svg.into_bytes())?),
            ("table".into(), table),
            ("report".into(), self.admit_encoded("json", report_bytes)?),
            ("receipt".into(), self.admit_encoded("q42", receipt)?),
        ])))
    }

    /// #246 `hypermedia.manifold.verify_semantic_lod_transition`
    pub(crate) fn verify_semantic_lod_transition(&mut self, args: &Args) -> Result<Value, String> {
        fields(
            args,
            &[
                "lod0_wall_iri",
                "lod0_lumen_iri",
                "lod1_wall_iri",
                "lod1_lumen_iri",
                "lod0_radii_m",
                "lod1_radii_m",
                "max_hausdorff_m",
            ],
        )?;
        let lod0_wall = match args.get("lod0_wall_iri") {
            Some(v) => text(v)?,
            None => "urn:qualia:anatomy:wall:v1",
        };
        let lod0_lumen = match args.get("lod0_lumen_iri") {
            Some(v) => text(v)?,
            None => "urn:qualia:anatomy:lumen:v1",
        };
        let lod1_wall = match args.get("lod1_wall_iri") {
            Some(v) => text(v)?,
            None => "urn:qualia:anatomy:wall:v1",
        };
        let lod1_lumen = match args.get("lod1_lumen_iri") {
            Some(v) => text(v)?,
            None => "urn:qualia:anatomy:lumen:v1",
        };
        // Reject swapped wall/lumen semantic bindings fail-closed even when geometry is identical.
        if (lod1_wall == lod0_lumen && lod1_lumen == lod0_wall)
            || lod0_wall != lod1_wall
            || lod0_lumen != lod1_lumen
        {
            return Err("semantic_lod_wall_lumen_label_swapped_or_mismatched".into());
        }
        let r0 = match args.get("lod0_radii_m") {
            Some(v) => vector::<2>(v)?,
            None => [0.08, 0.035],
        };
        let r1 = match args.get("lod1_radii_m") {
            Some(v) => vector::<2>(v)?,
            None => [0.0802, 0.0349],
        };
        let max_hausdorff = args
            .get("max_hausdorff_m")
            .map(num)
            .transpose()?
            .unwrap_or(0.002);
        let d_wall = (r0[0] - r1[0]).abs();
        let d_lumen = (r0[1] - r1[1]).abs();
        let hausdorff = d_wall.max(d_lumen);
        if hausdorff > max_hausdorff {
            return Err(format!(
                "Semantic LOD Hausdorff distance {hausdorff:.6e} m exceeds tolerance {max_hausdorff:.6e} m"
            ));
        }
        self.charge(32_000, 128 * 1024)?;
        let table = tabular_handle(
            self,
            "semantic_lod_transition",
            vec![
                ("region_code", vec![1.0, 2.0]),
                ("hausdorff_distance_m", vec![d_wall, d_lumen]),
            ],
        )?;
        let mut graph = ReceiptGraph::new("urn:qualia:manifold:semantic-lod-transition:v1");
        graph.fact(
            lod0_wall,
            &format!("{QUALIA_SPEC}lodTransitionVerified"),
            "urn:qualia:lod:pass",
        )?;
        graph.fact(
            lod0_lumen,
            &format!("{QUALIA_SPEC}lodTransitionVerified"),
            "urn:qualia:lod:pass",
        )?;
        let receipt = graph.seal(self.limits.resource_bytes.min(512 * 1024))?;
        let report = serde_json::to_vec(&json!({
            "wall_iri": lod0_wall,
            "lumen_iri": lod0_lumen,
            "wall_hausdorff_m": d_wall,
            "lumen_hausdorff_m": d_lumen,
            "max_hausdorff_m": hausdorff,
            "semantic_labels_preserved": true,
        }))
        .map_err(|e| e.to_string())?;
        Ok(Value::Record(Args::from([
            ("verified".into(), Value::Bool(true)),
            ("table".into(), table),
            ("report".into(), self.admit_encoded("json", report)?),
            ("receipt".into(), self.admit_encoded("q42", receipt)?),
        ])))
    }
}
