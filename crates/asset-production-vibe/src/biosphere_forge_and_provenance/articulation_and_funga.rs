//! Wave 4A morphisms #461–#465: Arthropod Gait + Cuticle EMF, SKL2 Enthesis Admission,
//! Multi-Branch SDF Collar Welding, Mycelium Anastomosis + Bioluminescence,
//! and Slime-Mold Physarum / Splash-Cup / Lichen Grid Steppers.
//!
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

use super::{
    emf_cell_to_value, f32_slice, f32_vec3, opt_f32, opt_f64, opt_str, opt_usize, opt_vec3_f32,
    rec, store_mesh,
};
use crate::{Args, AssetHost};
use biosphere_authoring_forge::{
    compute_pipe_model_radii_zero_heap, evaluate_arthropod_gait_zero_heap,
    evaluate_botanical_growth, evaluate_fungal_wood_decay_modulus, normalize_skin_weights_checked,
    remap_skin_weights_by_lineage_zero_heap, solve_arthropod_terrain_ik_batch_zero_heap,
    step_fairy_ring_and_lichen_grid, step_mycelium_foraging_and_anastomosis_zero_heap,
    step_physarum_network, step_splash_cup_peridioles, synthesize_cuticle_emf_field_zero_heap,
    weld_multi_junction, AdmittedSkl2Rig, ArthropodBodyPlan, BarycentricUvEnthesis,
    BotanicalLimits, BotanicalOrgan, BotanicalRecipe, ChildBranchAttachment, CuticleEmfSpectralCell,
    CuticleOpticalProfile, ExoskeletonJointKind, ExoskeletonJointLimit, FungalEcologicalGuild,
    FungalFruitingBodySpec, FungalVocLichenCell, HyphalEdge, HyphalNode, IkContactResult,
    LimbChainSpec, MultiJunctionBudget, MultiJunctionSpec, MycorrhizalAttractor, PgaMotor6Dof,
    PhysarumVeinEdge, RetinacularPulleySpec, SkinWeight4, SplashCupPeridiole, MAX_HYPHAL_EDGES,
    MAX_HYPHAL_NODES,
};
use std::collections::BTreeMap;
use vibe::Value;

impl AssetHost<'_> {
    /// #461 `qualia.biosphere.step_arthropod_gait_and_cuticle_emf`
    pub(crate) fn step_arthropod_gait_and_cuticle_emf(&mut self, args: &Args) -> Result<Value, String> {
        crate::fields(
            args,
            &[
                "body_plan",
                "gait_cycle",
                "stride_length_m",
                "step_height_m",
                "thorax_elevation_m",
                "upper_length_m",
                "lower_length_m",
                "substrate_height_m",
                "terrain_normal",
                "thin_film_thickness_nm",
                "chitin_ior",
                "melanin_absorption",
                "micro_setae_roughness",
                "view_dir",
                "joint_angle_rad",
            ],
        )?;
        let body_plan = match opt_str(args, "body_plan", "hexapod")? {
            "hexapod" | "hexapod_6leg" => ArthropodBodyPlan::Hexapod6Leg,
            "arachnid" | "arachnid_8leg" => ArthropodBodyPlan::Arachnid8Leg,
            "decapod" | "crustacean_decapod" => ArthropodBodyPlan::CrustaceanDecapod,
            "myriapod" | "myriapod_segmented" => ArthropodBodyPlan::MyriapodSegmented,
            other => return Err(format!("Unsupported body_plan '{other}'")),
        };
        let leg_count = body_plan.leg_count();
        let gait_cycle = opt_f32(args, "gait_cycle", 0.25, 0.0, 1.0e6)?;
        let stride_length_m = opt_f32(args, "stride_length_m", 0.08, 1.0e-4, 5.0)?;
        let step_height_m = opt_f32(args, "step_height_m", 0.025, 0.0, 2.0)?;
        let thorax_elevation_m = opt_f32(args, "thorax_elevation_m", 0.04, 1.0e-3, 2.0)?;
        let upper_length_m = opt_f32(args, "upper_length_m", 0.05, 1.0e-3, 2.0)?;
        let lower_length_m = opt_f32(args, "lower_length_m", 0.06, 1.0e-3, 2.0)?;
        let substrate_height_m = opt_f32(args, "substrate_height_m", 0.0, -1.0e4, 1.0e4)?;
        let terrain_normal = opt_vec3_f32(args, "terrain_normal", [0.0, 1.0, 0.0])?;
        let view_dir = opt_vec3_f32(args, "view_dir", [0.0, 0.707, 0.707])?;

        if let Some(v) = args.get("joint_angle_rad") {
            let angle = crate::num(v)? as f32;
            let limit = ExoskeletonJointLimit {
                kind: ExoskeletonJointKind::Hinge,
                axis: [0.0, 0.0, 1.0],
                min_angle_rad: -1.5,
                max_angle_rad: 2.6,
            };
            limit
                .enforce_limit(angle)
                .map_err(|e| format!("Exoskeleton joint limit violation: {e:?}"))?;
        }

        let mut offsets = [0.0f32; 16];
        let mut tips = [[0.0f32; 3]; 16];
        let mut stance = [false; 16];
        evaluate_arthropod_gait_zero_heap(
            body_plan,
            gait_cycle,
            stride_length_m,
            step_height_m,
            &mut offsets[..leg_count],
            &mut tips[..leg_count],
            &mut stance[..leg_count],
        )
        .map_err(|e| format!("Arthropod gait evaluation failed: {e:?}"))?;

        let limb_spec = LimbChainSpec {
            upper_length: upper_length_m,
            lower_length: lower_length_m,
            foot_length: 0.01,
            min_hinge_rad: 0.08,
            max_hinge_rad: 2.75,
            pole_vector: [0.0, 1.0, 0.0],
        };
        let substrate_heights = [substrate_height_m; 16];
        let terrain_normals = [terrain_normal; 16];
        let mut ik_out = [IkContactResult::default(); 16];
        solve_arthropod_terrain_ik_batch_zero_heap(
            body_plan,
            gait_cycle,
            stride_length_m,
            step_height_m,
            thorax_elevation_m,
            &limb_spec,
            &substrate_heights[..leg_count],
            &terrain_normals[..leg_count],
            &mut ik_out[..leg_count],
        )
        .map_err(|e| format!("Arthropod IK batch failed: {e:?}"))?;

        let profile = CuticleOpticalProfile {
            thin_film_thickness_nm: opt_f32(args, "thin_film_thickness_nm", 215.0, 40.0, 2500.0)?,
            chitin_ior: opt_f32(args, "chitin_ior", 1.56, 1.0, 3.0)?,
            melanin_absorption: opt_f32(args, "melanin_absorption", 0.35, 0.0, 1.0)?,
            micro_setae_roughness: opt_f32(args, "micro_setae_roughness", 0.12, 0.0, 1.0)?,
        };
        let mut emf_cells = [CuticleEmfSpectralCell {
            e_field_xyz: [0.0; 3],
            b_field_xyz: [0.0; 3],
            poynting_flux: 0.0,
            wavelength_nm: 550.0,
            refractive_n: 1.56,
            extinction_k: 0.0,
            coherence_phase: 0.0,
            stokes_quv: [0.0; 3],
            spectral_sigma: 0.0,
            linear_rgb_preview: [0.0; 3],
        }; 16];
        synthesize_cuticle_emf_field_zero_heap(
            &profile,
            &tips[..leg_count],
            &terrain_normals[..leg_count],
            view_dir,
            &mut emf_cells[..leg_count],
        )
        .map_err(|e| format!("Cuticle EMF synthesis failed: {e:?}"))?;

        let legs: Vec<Value> = (0..leg_count)
            .map(|i| {
                rec(BTreeMap::from([
                    ("leg_index".into(), Value::U64(i as u64)),
                    ("phase_offset".into(), Value::F64(f64::from(offsets[i]))),
                    ("stance".into(), Value::Bool(stance[i])),
                    ("tip_position_m".into(), f32_vec3(tips[i])),
                    ("solved_ankle_m".into(), f32_vec3(ik_out[i].solved_ankle_position)),
                    ("hinge_angle_rad".into(), Value::F64(f64::from(ik_out[i].hinge_angle_rad))),
                    ("penetration_prevented".into(), Value::Bool(ik_out[i].penetration_prevented)),
                ]))
            })
            .collect();
        let stance_count = stance[..leg_count].iter().filter(|&&s| s).count();
        self.charge(leg_count * 64, 0)?;
        Ok(rec(BTreeMap::from([
            ("leg_count".into(), Value::U64(leg_count as u64)),
            ("stance_leg_count".into(), Value::U64(stance_count as u64)),
            ("legs".into(), Value::List(legs)),
            ("primary_cuticle_emf".into(), emf_cell_to_value(&emf_cells[0])),
            (
                "cuticle_emf_cells".into(),
                Value::List(emf_cells[..leg_count].iter().map(emf_cell_to_value).collect()),
            ),
        ])))
    }

    /// #462 `qualia.anatomy.admit_skl2_enthesis_and_lineage_weights`
    pub(crate) fn admit_skl2_enthesis_and_lineage_weights(
        &mut self,
        args: &Args,
    ) -> Result<Value, String> {
        crate::fields(
            args,
            &[
                "joint_count",
                "triangle_count",
                "bind_motors",
                "enthesis_radial_depth_d",
                "enthesis_barycentric",
                "pulley_glide_radius_m",
                "raw_weights",
                "derived_to_source_vertex",
            ],
        )?;
        let joint_count = opt_usize(args, "joint_count", 4, 1, 256)?;
        let triangle_count = opt_usize(args, "triangle_count", 16, 1, 1_000_000)?;
        let radial_depth_d = opt_f32(args, "enthesis_radial_depth_d", 0.04, 0.0, 1.0)?;
        let bary = opt_vec3_f32(args, "enthesis_barycentric", [0.34, 0.33, 0.33])?;
        let pulley_r = opt_f32(args, "pulley_glide_radius_m", 0.015, 1.0e-4, 2.0)?;

        let parents: Vec<Option<u16>> = (0..joint_count)
            .map(|i| if i == 0 { None } else { Some((i - 1) as u16) })
            .collect();
        let bind_motors: Vec<PgaMotor6Dof> = match args.get("bind_motors") {
            None => vec![PgaMotor6Dof::IDENTITY; joint_count],
            Some(v) => {
                let items = crate::list(v)?;
                if items.len() != joint_count {
                    return Err("bind_motors length must equal joint_count".into());
                }
                let mut out = Vec::with_capacity(joint_count);
                for item in items {
                    let c: [f64; 8] = crate::vector(item)?;
                    let mut arr = [0.0f32; 8];
                    for k in 0..8 {
                        arr[k] = c[k] as f32;
                    }
                    out.push(PgaMotor6Dof { components: arr });
                }
                out
            }
        };

        let mut raw_weights = vec![SkinWeight4 {
            joint_indices: [0, 0, 0, 0],
            weights: [1.0, 0.0, 0.0, 0.0],
        }; 4];
        if let Some(v) = args.get("raw_weights") {
            let items = crate::list(v)?;
            if items.is_empty() || items.len() > 65_536 {
                return Err("raw_weights must contain 1..=65536 vertex entries".into());
            }
            raw_weights.clear();
            for item in items {
                let w: [f64; 4] = crate::vector(item)?;
                let j1 = (1usize).min(joint_count - 1) as u16;
                let j2 = (2usize).min(joint_count - 1) as u16;
                let j3 = (3usize).min(joint_count - 1) as u16;
                let norm = normalize_skin_weights_checked(
                    [0, j1, j2, j3],
                    [w[0] as f32, w[1] as f32, w[2] as f32, w[3] as f32],
                    joint_count,
                )
                .map_err(|e| format!("Skin weight normalization failed: {e:?}"))?;
                raw_weights.push(norm);
            }
        }

        let entheses = vec![BarycentricUvEnthesis {
            enthesis_id: 1,
            bone_joint_index: (joint_count - 1) as u16,
            host_triangle_index: 0,
            barycentric_uvw: bary,
            uv0: [0.5, 0.5],
            radial_depth_d,
        }];
        let pulleys = vec![RetinacularPulleySpec {
            pulley_id: 1,
            bone_joint_index: (joint_count.saturating_sub(1)) as u16,
            local_anchor_m: [0.0, 0.02, 0.0],
            glide_radius_m: pulley_r,
            max_deflection_rad: 1.2,
        }];

        let admitted = AdmittedSkl2Rig::admit(
            parents,
            bind_motors,
            vec![None; joint_count],
            entheses,
            pulleys,
            raw_weights.clone(),
            Vec::new(),
            triangle_count,
        )
        .map_err(|e| format!("SKL2 rig admission failed: {e:?}"))?;

        let remapped_count = if let Some(v) = args.get("derived_to_source_vertex") {
            let items = crate::list(v)?;
            let lineage: Vec<u32> = items
                .iter()
                .map(|x| crate::integer(x, "derived_to_source_vertex").map(|n| n as u32))
                .collect::<Result<_, _>>()?;
            let mut out = vec![
                SkinWeight4 {
                    joint_indices: [0; 4],
                    weights: [0.0; 4],
                };
                lineage.len()
            ];
            remap_skin_weights_by_lineage_zero_heap(&admitted.skin_weights, &lineage, &mut out)
                .map_err(|e| format!("Vertex lineage remap failed: {e:?}"))?
        } else {
            admitted.skin_weights.len()
        };

        self.charge((joint_count + admitted.skin_weights.len()) * 16, 0)?;
        Ok(rec(BTreeMap::from([
            ("admitted".into(), Value::Bool(true)),
            ("joint_count".into(), Value::U64(admitted.joint_count as u64)),
            ("enthesis_count".into(), Value::U64(admitted.entheses.len() as u64)),
            ("pulley_count".into(), Value::U64(admitted.pulleys.len() as u64)),
            ("source_weight_count".into(), Value::U64(admitted.skin_weights.len() as u64)),
            ("remapped_vertex_count".into(), Value::U64(remapped_count as u64)),
            ("periosteum_depth_d".into(), Value::F64(f64::from(radial_depth_d))),
        ])))
    }

    /// #463 `hypermedia.manifold.weld_multibranch_sdf_collar_junction`
    pub(crate) fn weld_multibranch_sdf_collar_junction(
        &mut self,
        args: &Args,
    ) -> Result<Value, String> {
        crate::fields(
            args,
            &[
                "mode",
                "parent_radius_m",
                "parent_length_m",
                "child_count",
                "child_radius_m",
                "child_length_m",
                "insertion_angle_deg",
                "collar_blend_m",
                "collar_segments",
                "pipe_exponent",
                "tip_radius_m",
            ],
        )?;
        let mode = opt_str(args, "mode", "weld")?;
        let parent_radius_m = opt_f32(args, "parent_radius_m", 0.18, 0.005, 5.0)?;
        let parent_length_m = opt_f32(args, "parent_length_m", 0.9, 0.05, 20.0)?;
        let child_count = opt_usize(args, "child_count", 3, 1, 12)?;
        let child_radius_m = opt_f32(args, "child_radius_m", 0.08, 0.002, 4.5)?;
        let child_length_m = opt_f32(args, "child_length_m", 0.65, 0.05, 20.0)?;
        let insertion_angle_deg = opt_f32(args, "insertion_angle_deg", 42.0, 12.0, 168.0)?;
        let collar_blend_m = opt_f32(args, "collar_blend_m", 0.04, 1.0e-4, 2.0)?;
        let collar_segments = opt_usize(args, "collar_segments", 12, 6, 32)? as u32;
        let pipe_exponent = opt_f64(args, "pipe_exponent", 2.0, 1.1, 3.5)?;
        let tip_radius_m = opt_f64(args, "tip_radius_m", f64::from(child_radius_m), 1.0e-4, 2.0)?;

        let mut parents = Vec::with_capacity(child_count + 1);
        parents.push(None);
        for _ in 0..child_count {
            parents.push(Some(0));
        }
        let mut pipe_radii = vec![0.0f64; child_count + 1];
        compute_pipe_model_radii_zero_heap(&parents, tip_radius_m, pipe_exponent, &mut pipe_radii)?;

        if mode == "growth" {
            let recipe = BotanicalRecipe {
                version: 2,
                part_id: "botanical_crown".into(),
                organs: vec![
                    BotanicalOrgan {
                        key: "root".into(),
                        parent: None,
                        position_m: [0.0, 0.0, 0.0],
                    },
                    BotanicalOrgan {
                        key: "trunk".into(),
                        parent: Some("root".into()),
                        position_m: [0.0, f64::from(parent_length_m), 0.0],
                    },
                ],
                attractors_m: (0..child_count)
                    .map(|i| {
                        let a = (i as f64 / child_count as f64) * std::f64::consts::TAU;
                        [
                            0.6 * a.cos(),
                            f64::from(parent_length_m) + f64::from(child_length_m),
                            0.6 * a.sin(),
                        ]
                    })
                    .collect(),
                node_length_m: 0.25,
                kill_radius_m: 0.2,
                perception_radius_m: 2.5,
                cone_angle_rad: 1.2,
                max_iterations: 6,
                tip_radius_m,
                pipe_exponent,
                ring_slices: collar_segments as usize,
            };
            let grown = evaluate_botanical_growth(&recipe, BotanicalLimits::default())?;
            let positions: Vec<[f32; 3]> = grown
                .vertices
                .iter()
                .map(|p| [p[0] as f32, p[1] as f32, p[2] as f32])
                .collect();
            let v_count = positions.len();
            let t_count = grown.triangles.len();
            let mesh_handle = store_mesh(self, positions, grown.triangles)?;
            self.charge((v_count + t_count) * 4, 0)?;
            return Ok(rec(BTreeMap::from([
                ("mesh".into(), mesh_handle),
                ("mode".into(), Value::String("growth".into())),
                ("vertex_count".into(), Value::U64(v_count as u64)),
                ("triangle_count".into(), Value::U64(t_count as u64)),
                ("adopted_nodes".into(), Value::U64(grown.adopted.len() as u64)),
                ("pipe_root_radius_m".into(), Value::F64(pipe_radii[0])),
            ])));
        }

        let children: Vec<ChildBranchAttachment> = (0..child_count)
            .map(|i| ChildBranchAttachment {
                organ_id: (i + 2) as u64,
                radius_m: child_radius_m,
                azimuth_angle_deg: (i as f32) * (360.0 / child_count as f32),
                insertion_angle_deg,
                split_uv_seam_id: (i + 1) as u32,
                length_m: child_length_m,
            })
            .collect();
        let spec = MultiJunctionSpec {
            parent_organ_id: 1,
            parent_radius_m,
            parent_collar_limit_ratio: 0.92,
            parent_length_m,
            children,
            blend_radius_m: collar_blend_m,
            grid_resolution_m: 0.06,
            min_sibling_separation_deg: 15.0,
            collar_segments,
        };
        let welded = weld_multi_junction(&spec, MultiJunctionBudget::default())
            .map_err(|e| format!("Multi-branch SDF collar weld failed: {e}"))?;
        let triangles: Vec<[u32; 3]> = welded
            .indices
            .chunks_exact(3)
            .map(|c| [c[0], c[1], c[2]])
            .collect();
        let v_count = welded.vertices.len();
        let t_count = triangles.len();
        let seam_pairs = welded.seam_vertex_pairs.len();
        let tangent_count = welded.tangents.len();
        let mesh_handle = store_mesh(self, welded.vertices, triangles)?;
        self.charge((v_count + t_count) * 4, 0)?;
        Ok(rec(BTreeMap::from([
            ("mesh".into(), mesh_handle),
            ("mode".into(), Value::String("weld".into())),
            ("child_count".into(), Value::U64(child_count as u64)),
            ("vertex_count".into(), Value::U64(v_count as u64)),
            ("triangle_count".into(), Value::U64(t_count as u64)),
            ("seam_vertex_pairs".into(), Value::U64(seam_pairs as u64)),
            ("tangent_count".into(), Value::U64(tangent_count as u64)),
            ("pipe_root_radius_m".into(), Value::F64(pipe_radii[0])),
        ])))
    }

    /// #464 `qualia.biosphere.grow_mycelium_anastomosis_and_bioluminescence`
    pub(crate) fn grow_mycelium_anastomosis_and_bioluminescence(
        &mut self,
        args: &Args,
    ) -> Result<Value, String> {
        crate::fields(
            args,
            &[
                "guild",
                "steps",
                "step_length_m",
                "influence_radius_m",
                "anastomosis_radius_m",
                "ambient_lux_factor",
                "bioluminescence_intensity",
                "initial_modulus_gpa",
                "substrate_moisture",
                "temperature_c",
                "colonization_years",
                "wind_speed_m_s",
            ],
        )?;
        let guild = match opt_str(args, "guild", "white_rot")? {
            "ectomycorrhizal" => FungalEcologicalGuild::Ectomycorrhizal,
            "arbuscular" => FungalEcologicalGuild::ArbuscularMycorrhizal,
            "white_rot" => FungalEcologicalGuild::SaprotrophicWhiteRot,
            "brown_rot" => FungalEcologicalGuild::SaprotrophicBrownRot,
            "lichenized" => FungalEcologicalGuild::LichenizedSymbiont,
            other => return Err(format!("Unsupported fungal guild '{other}'")),
        };
        let steps = opt_usize(args, "steps", 12, 1, 64)?;
        let step_length_m = opt_f32(args, "step_length_m", 0.04, 1.0e-3, 1.0)?;
        let influence_radius_m = opt_f32(args, "influence_radius_m", 0.45, 0.01, 10.0)?;
        let anastomosis_radius_m = opt_f32(args, "anastomosis_radius_m", 0.06, 1.0e-3, 1.0)?;
        let ambient_lux_factor = opt_f32(args, "ambient_lux_factor", 0.05, 0.0, 1.0)?;
        let biolum_intensity = opt_f32(args, "bioluminescence_intensity", 0.88, 0.0, 1.0)?;
        let initial_modulus_gpa = opt_f32(args, "initial_modulus_gpa", 12.0, 0.1, 25.0)?;
        let substrate_moisture = opt_f32(args, "substrate_moisture", 0.55, 0.0, 1.0)?;
        let temperature_c = opt_f32(args, "temperature_c", 22.0, -5.0, 40.0)?;
        let colonization_years = opt_f32(args, "colonization_years", 2.0, 0.0, 100.0)?;
        let wind_speed_m_s = opt_f32(args, "wind_speed_m_s", 1.5, 0.05, 30.0)?;

        let mut nodes = [HyphalNode {
            position_m: [0.0; 3],
            radius_m: 1.0e-4,
            nutrient_potential: 0.8,
            attached_host_root_id: u16::MAX,
            is_active_tip: 0,
            generation: 0,
        }; MAX_HYPHAL_NODES];
        nodes[0].is_active_tip = 1;
        nodes[1] = HyphalNode {
            position_m: [0.05, 0.0, 0.0],
            radius_m: 1.0e-4,
            nutrient_potential: 0.8,
            attached_host_root_id: u16::MAX,
            is_active_tip: 1,
            generation: 1,
        };
        let mut edges = [HyphalEdge {
            from_node: 0,
            to_node: 1,
            is_anastomosis_bridge: false,
            conductance: 1.0,
        }; MAX_HYPHAL_EDGES];
        let mut attractors = [
            MycorrhizalAttractor {
                position_m: [0.18, 0.0, 0.04],
                concentration: 0.9,
                host_root_id: 1,
                colonized: false,
            },
            MycorrhizalAttractor {
                position_m: [0.12, 0.0, -0.08],
                concentration: 0.85,
                host_root_id: 2,
                colonized: false,
            },
            MycorrhizalAttractor {
                position_m: [0.24, 0.02, 0.0],
                concentration: 0.95,
                host_root_id: 3,
                colonized: false,
            },
        ];

        let receipt = step_mycelium_foraging_and_anastomosis_zero_heap(
            &mut nodes,
            2,
            &mut edges,
            1,
            &mut attractors,
            step_length_m,
            influence_radius_m,
            anastomosis_radius_m,
            steps,
        );
        let mut fb = FungalFruitingBodySpec::ghost_fungus_omphalotus();
        fb.guild = guild;
        fb.bioluminescence_intensity = biolum_intensity;
        let (stipe_apex_m, stipe_tangent, stipe_r) = fb.evaluate_gravitropic_stipe_frame(1.0);
        let (active_gills, gill_relief_m) = fb.evaluate_turing_lamellae_at(0.04, 0.0);
        let (settling_v, plume_conc) =
            fb.evaluate_spore_plume_concentration(wind_speed_m_s, 0.18, 1.5, 0.0, 0.0);
        let biolum_cell = fb.synthesize_bioluminescent_emf_v4_cell([0.0, 1.0, 0.0], ambient_lux_factor);
        let (remaining_mass_frac, decayed_modulus_gpa) = evaluate_fungal_wood_decay_modulus(
            initial_modulus_gpa,
            guild,
            substrate_moisture,
            temperature_c,
            colonization_years,
        );

        self.charge(steps * 128, 0)?;
        Ok(rec(BTreeMap::from([
            ("node_count".into(), Value::U64(receipt.node_count as u64)),
            ("edge_count".into(), Value::U64(receipt.edge_count as u64)),
            (
                "anastomosis_loop_count".into(),
                Value::U64(receipt.anastomosis_loop_count as u64),
            ),
            ("first_betti_number_b1".into(), Value::U64(receipt.first_betti_number_b1 as u64)),
            ("colonized_host_roots".into(), Value::U64(receipt.colonized_host_roots as u64)),
            (
                "total_hyphal_length_m".into(),
                Value::F64(f64::from(receipt.total_hyphal_length_m)),
            ),
            ("stipe_apex_m".into(), f32_vec3(stipe_apex_m)),
            ("stipe_tangent".into(), f32_vec3(stipe_tangent)),
            ("stipe_apex_radius_m".into(), Value::F64(f64::from(stipe_r))),
            ("turing_active_gills".into(), Value::U64(u64::from(active_gills))),
            ("gill_relief_m".into(), Value::F64(f64::from(gill_relief_m))),
            ("spore_settling_m_s".into(), Value::F64(f64::from(settling_v))),
            ("spore_plume_conc".into(), Value::F64(f64::from(plume_conc))),
            ("wood_remaining_mass_frac".into(), Value::F64(f64::from(remaining_mass_frac))),
            ("wood_decayed_modulus_gpa".into(), Value::F64(f64::from(decayed_modulus_gpa))),
            ("bioluminescent_emf_cell".into(), emf_cell_to_value(&biolum_cell)),
        ])))
    }

    /// #465 `qualia.biosphere.step_slime_mold_splash_cup_and_lichen`
    pub(crate) fn step_slime_mold_splash_cup_and_lichen(
        &mut self,
        args: &Args,
    ) -> Result<Value, String> {
        crate::fields(
            args,
            &[
                "dt_s",
                "relax_iters",
                "raindrop_impact_speed_m_s",
                "target_stem_radius_m",
                "grid_dim",
                "dx_m",
                "steps",
            ],
        )?;
        let dt_s = opt_f32(args, "dt_s", 0.05, 1.0e-4, 10.0)?;
        let relax_iters = opt_usize(args, "relax_iters", 6, 1, 16)? as u32;
        let raindrop_speed = opt_f32(args, "raindrop_impact_speed_m_s", 6.5, 0.0, 20.0)?;
        let stem_radius = opt_f32(args, "target_stem_radius_m", 0.002, 5.0e-4, 0.05)?;
        let grid_dim = opt_usize(args, "grid_dim", 4, 2, 16)?;
        let dx_m = opt_f32(args, "dx_m", 0.1, 0.02, 2.0)?;
        let steps = opt_usize(args, "steps", 4, 1, 32)?;

        let mut veins = [
            PhysarumVeinEdge {
                node_a: 0,
                node_b: 1,
                length_m: 0.08,
                radius_m: 0.0006,
                conductivity: 0.8,
                flux_q: 0.0,
                signal_conc: 0.6,
                peristalsis_phase: 0.0,
                wall_modulus_pa: 1200.0,
                decay_alpha: 0.15,
                active_tension_pa: 25.0,
                alive_flag: 1,
            },
            PhysarumVeinEdge {
                node_a: 1,
                node_b: 2,
                length_m: 0.10,
                radius_m: 0.0005,
                conductivity: 0.6,
                flux_q: 0.0,
                signal_conc: 0.4,
                peristalsis_phase: 1.0,
                wall_modulus_pa: 1200.0,
                decay_alpha: 0.15,
                active_tension_pa: 20.0,
                alive_flag: 1,
            },
            PhysarumVeinEdge {
                node_a: 0,
                node_b: 2,
                length_m: 0.14,
                radius_m: 0.0004,
                conductivity: 0.3,
                flux_q: 0.0,
                signal_conc: 0.3,
                peristalsis_phase: 2.0,
                wall_modulus_pa: 1200.0,
                decay_alpha: 0.15,
                active_tension_pa: 15.0,
                alive_flag: 1,
            },
        ];
        let mut pressures = [1.0f32, 0.4, -1.0];
        let sources = [1.0f32, 0.0, -1.0];
        let mut alive_veins = 0usize;
        for _ in 0..steps {
            alive_veins =
                step_physarum_network(&mut veins, &mut pressures, &sources, dt_s, relax_iters);
        }

        let mut peridioles = [SplashCupPeridiole {
            pos_xyz_m: [0.0, 0.02, 0.0],
            vel_xyz_m_s: [0.0; 3],
            mass_kg: 4.5e-6,
            cord_free_len_m: 0.06,
            wrap_angle_rad: 0.0,
            anchor_stem_id: 0,
            cup_angle_rad: 1.05,
            flight_state: 0,
        }];
        let mut tethered = 0usize;
        for _ in 0..steps {
            tethered = step_splash_cup_peridioles(&mut peridioles, raindrop_speed, stem_radius, dt_s);
        }

        let n_cells = grid_dim * grid_dim;
        let base_cell = FungalVocLichenCell {
            fairy_biomass_b: 0.25,
            fairy_resource_r: 0.85,
            fairy_grass_boost: 0.2,
            lichen_radius_m: 0.02,
            lichen_height_m: 0.002,
            lichen_photo_e: 0.75,
            oxalic_etch_depth_m: 0.0,
            voc_plume_conc: 0.4,
            voc_source_age_s: 120.0,
            chitinase_front: 0.1,
            cap_curl_rad: 0.05,
            ink_drip_rate: 0.0,
            cell_xy_idx: 0,
            species_profile: 0b111,
            diptera_visits: 0,
            flags: 0,
        };
        let mut curr = vec![base_cell; n_cells];
        let mut next = vec![base_cell; n_cells];
        for _ in 0..steps {
            step_fairy_ring_and_lichen_grid(&curr, &mut next, grid_dim, grid_dim, dx_m, dt_s);
            std::mem::swap(&mut curr, &mut next);
        }

        let conductivities: Vec<f32> = veins.iter().map(|v| v.conductivity).collect();
        self.charge(steps * n_cells * 16, 0)?;
        Ok(rec(BTreeMap::from([
            ("physarum_alive_veins".into(), Value::U64(alive_veins as u64)),
            ("physarum_conductivities".into(), f32_slice(&conductivities)),
            ("peridiole_flight_state".into(), Value::U64(u64::from(peridioles[0].flight_state))),
            ("peridiole_position_m".into(), f32_vec3(peridioles[0].pos_xyz_m)),
            ("peridiole_tethered_count".into(), Value::U64(tethered as u64)),
            ("lichen_radius_m".into(), Value::F64(f64::from(curr[0].lichen_radius_m))),
            ("oxalic_etch_depth_m".into(), Value::F64(f64::from(curr[0].oxalic_etch_depth_m))),
            ("fairy_biomass_b".into(), Value::F64(f64::from(curr[0].fairy_biomass_b))),
            ("chitinase_front".into(), Value::F64(f64::from(curr[0].chitinase_front))),
        ])))
    }
}
