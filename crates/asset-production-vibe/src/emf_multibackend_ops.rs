//! Wave 3B EMF Impostor, Spectral Standpoint, Canopy Biophysics, Horizon Tiling,
//! Multi-Backend Shader Verification & Budget Audit adapters for `AssetHost`.
//!
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

use std::collections::BTreeMap;

use bytemuck::bytes_of;
#[cfg(not(target_arch = "wasm32"))]
use qualia_core_db::{
    container_10d::impostor_section::{compress_split_blocks_zstd, decompress_split_blocks_zstd},
    etalon_render::prism_webgl2::{
        sanitize_with_profile, SanitizeProfile, MAX_WEBGL2_COMBINED_TEXTURE_UNITS,
    },
};
use qualia_core_db::{
    container_10d::{
        archetype_ref_section::{
            encode_archetype_ref_record, encode_instance_batch,
            encode_instance_overrides_with_physiology, instance_batch_encoded_len,
            instance_override_v2_encoded_len, ArchetypeDigestAlg, ArchetypeRefRecord,
            ArchetypeTargetKind, InstanceBatchRecord, PhysiologicalEmfOverride8,
            ARCHETYPE_REF_RECORD_SIZE, OVERRIDE_FLAG_COORDS_10D, OVERRIDE_FLAG_PHYSIOLOGICAL_EMF,
        },
        impostor_section::{split_block_planes_8b_16b, unsplit_block_planes_8b_16b},
        material_section::{
            encode_mat4_emf_companion_bindings, mat4_emf_companion_encoded_len,
            Mat4EmfCompanionBinding, MaterialRecord, EPISTEMIC_CLASS_COUNTERFACTUAL,
            EPISTEMIC_CLASS_EMPIRICAL, EPISTEMIC_CLASS_FICTIONAL, EPISTEMIC_CLASS_HYPOTHESIS,
            EPISTEMIC_CLASS_MODEL_ESTIMATE,
        },
        GRAPHICS_ASSET_RING_BYTES,
    },
    etalon_render::{
        instance_culling::horizon_tiles::{
            bayer_prefix_rank_key, evaluate_horizon_tile_prefix_count,
            sort_tile_instances_bayer_prefix, HorizonTileRecord64, HORIZON_TILE_DEFAULT_SIZE_M,
        },
        prism_webgl2::compile_all_entry_points,
        spectral::{
            basis::{evaluate_cie1931_wyman_xyz, evaluate_spectral_reflectance, JakobHanikaCoeffs},
            lut::{invert_srgb_to_coeffs, project_coeffs_to_srgb},
            validate_standpoint_epistemic_admission, EmfBandValidityMask, EmfEpistemicSourceClass,
        },
        texture_codec::{
            block_encode_simd::{
                compressed_16b_byte_len, encode_bc3_image_into, encode_bc5_image_into,
                encode_eac_rg11_image_into, encode_etc2_rgba8_image_into, psnr_rgba8,
                psnr_u11_pairs, psnr_u8_channels,
            },
            emf_standpoint::{
                project_emf_planes_to_rgba8_into, DisplayGamut, EmfObserverStandpoint,
                EmfSurfacePlanesView,
            },
            transcode::{
                decode_bc5_image_into, decode_compressed_image_to_rgba8,
                decode_eac_rg11_image_into, CompressedBlockFormat,
            },
        },
        vegetation::{
            apply_physiological_override_8b, pack_physiological_override_8b,
            LeafEmfSurfaceSpectrum, LeafOpticalBiophysicsParams,
        },
    },
    q_hash,
    render::{
        assets::Mesh,
        compile_10d::{compile_mesh_to_10d, upgrade_legacy_10d_to_holographic_v2},
    },
};
use etalon_wgsl_forge::wesl_linker::WeslModuleRegistry;
use sha2::{Digest, Sha256};

use crate::{
    boolean, count, fields, integer, list, num, number, record, required, text, vector, Args,
    AssetHost, Value,
};

const PROLOG_SENTINEL_BYTES: usize = 42 * 1024 * 1024;
const AGGREGATE_PRODUCTION16_BYTES: usize = 2 * 1024 * 1024 * 1024;
const PACKAGE_PRODUCTION16_BYTES: usize = 2304 * 1024 * 1024;

fn hex_lower(bytes: &[u8]) -> String {
    use std::fmt::Write;
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        let _ = write!(&mut s, "{b:02x}");
    }
    s
}

fn parse_hex_32(hex: &str, label: &str) -> Result<[u8; 32], String> {
    let trimmed = hex.trim().strip_prefix("0x").unwrap_or(hex.trim());
    if trimmed.len() != 64 {
        return Err(format!("{label} must be 64 hex characters"));
    }
    let mut out = [0u8; 32];
    for (i, slot) in out.iter_mut().enumerate() {
        *slot = u8::from_str_radix(&trimmed[i * 2..i * 2 + 2], 16)
            .map_err(|_| format!("{label} contains invalid hex at byte {i}"))?;
    }
    Ok(out)
}

fn parse_epistemic_input(
    args: &Args,
) -> Result<(EmfEpistemicSourceClass, EmfBandValidityMask, &'static str), String> {
    let class_str = match args.get("epistemic_class") {
        Some(v) => text(v)?,
        None => "BIOPHYSICAL_PROSPECT",
    };
    let (source_class, default_mask, canonical_tag) = match class_str {
        "VIS_ONLY" | "InferredMetamericVisibleOnly" | "UpliftedRgbPrior" => (
            EmfEpistemicSourceClass::InferredMetamericVisibleOnly,
            EmfBandValidityMask::VIS_ONLY,
            "VIS_ONLY",
        ),
        "BIOPHYSICAL_PROSPECT" | "ConstitutiveBiophysicalModel" => (
            EmfEpistemicSourceClass::ConstitutiveBiophysicalModel,
            EmfBandValidityMask::ALL_BIOPHYSICAL,
            "BIOPHYSICAL_PROSPECT",
        ),
        "CALIBRATED" | "CalibratedMeasurement" => (
            EmfEpistemicSourceClass::CalibratedMeasurement,
            EmfBandValidityMask::ALL_BIOPHYSICAL,
            "CalibratedMeasurement",
        ),
        other => {
            return Err(format!(
                "Unknown epistemic_class '{other}'. Expected VIS_ONLY, BIOPHYSICAL_PROSPECT, or CalibratedMeasurement"
            ))
        }
    };
    let mask = match args.get("band_validity_mask") {
        Some(v) => {
            let bits = u32::try_from(integer(v, "band_validity_mask")?)
                .map_err(|_| "band_validity_mask exceeds u32".to_string())?;
            EmfBandValidityMask::from_bits(bits)
                .ok_or_else(|| format!("Invalid band_validity_mask bits {bits:#x}"))?
        }
        None => default_mask,
    };
    Ok((source_class, mask, canonical_tag))
}

fn parse_standpoint_name(
    name: &str,
    exposure_ev: f32,
    ambient_kelvin: f32,
) -> Result<(EmfObserverStandpoint, EmfBandValidityMask, &'static str), String> {
    match name {
        "HumanPhotopicD65" | "photopic" => Ok((
            EmfObserverStandpoint::HumanPhotopicCie1931 {
                target_gamut: DisplayGamut::Srgb,
                exposure_ev,
                illuminant_temp_k: 6504.0,
            },
            EmfBandValidityMask::PAR_VISIBLE,
            "HumanPhotopicD65",
        )),
        "HumanScotopic" | "scotopic" => Ok((
            EmfObserverStandpoint::HumanMesopicPurkinje {
                scotopic_rod_weight: 1.0,
                exposure_ev,
            },
            EmfBandValidityMask::PAR_VISIBLE,
            "HumanScotopic",
        )),
        "PollinatorUvTrichromat" | "pollinator_uv" => Ok((
            EmfObserverStandpoint::PollinatorUvBlueGreen { exposure_ev },
            EmfBandValidityMask(EmfBandValidityMask::UV_A.0 | EmfBandValidityMask::PAR_VISIBLE.0),
            "PollinatorUvTrichromat",
        )),
        "FalseColorNdvi" | "ndvi" => Ok((
            EmfObserverStandpoint::MultispectralNdviSwir,
            EmfBandValidityMask::NDVI,
            "FalseColorNdvi",
        )),
        "SwirMoisture1600Nm" | "swir_moisture" => Ok((
            EmfObserverStandpoint::MultispectralNdviSwir,
            EmfBandValidityMask(
                EmfBandValidityMask::NIR_RED_EDGE.0 | EmfBandValidityMask::SWIR_HYDRATION.0,
            ),
            "SwirMoisture1600Nm",
        )),
        "ThermalLwIr8To14Um" | "thermal_lwir" => Ok((
            EmfObserverStandpoint::ThermalLwIrPlanck {
                ambient_kelvin,
                min_k: (ambient_kelvin - 15.0).max(200.0),
                max_k: ambient_kelvin + 25.0,
            },
            EmfBandValidityMask::LWIR_THERMAL,
            "ThermalLwIr8To14Um",
        )),
        "StokesDoLP" | "stokes_dolp" => Ok((
            EmfObserverStandpoint::PolarimetricDoLpAoLp,
            EmfBandValidityMask::STOKES_POLARIMETRIC,
            "StokesDoLP",
        )),
        other => Err(format!(
            "Unknown standpoint '{other}'. Expected HumanPhotopicD65, HumanScotopic, PollinatorUvTrichromat, FalseColorNdvi, ThermalLwIr8To14Um, SwirMoisture1600Nm, or StokesDoLP"
        )),
    }
}

fn leaf_params_from_args(args: &Args) -> Result<LeafOpticalBiophysicsParams, String> {
    let chlorophyll = number(args, "chlorophyll_ug_cm2", 45.0)? as f32;
    let carotenoid = number(args, "carotenoid_ug_cm2", 10.0)? as f32;
    let anthocyanin = number(args, "anthocyanin_ug_cm2", 1.5)? as f32;
    let water_ewt = number(args, "water_ewt_g_cm2", 0.015)? as f32;
    let dry_matter = number(args, "dry_matter_lma_g_cm2", 0.012)? as f32;
    let mesophyll_n = number(args, "mesophyll_n", 1.8)? as f32;
    let cuticle_ior = number(args, "cuticle_ior", 1.45)? as f32;
    let cuticle_roughness = number(args, "cuticle_roughness", 0.25)? as f32;
    let leaf_temp_offset_k = number(args, "leaf_temp_offset_k", -1.2)? as f32;

    if !(0.0..=150.0).contains(&chlorophyll)
        || !(0.0..=60.0).contains(&carotenoid)
        || !(0.0..=100.0).contains(&anthocyanin)
        || !(0.0..=0.5).contains(&water_ewt)
        || !(0.0001..=0.2).contains(&dry_matter)
        || !(1.0..=4.0).contains(&mesophyll_n)
        || !(1.05..=2.2).contains(&cuticle_ior)
        || !(0.0..=1.0).contains(&cuticle_roughness)
        || !(-40.0..=80.0).contains(&leaf_temp_offset_k)
    {
        return Err("Leaf optical biophysics trait outside physical domain".into());
    }

    Ok(LeafOpticalBiophysicsParams {
        structure_n: mesophyll_n,
        chlorophyll_ab_ug_cm2: chlorophyll,
        carotenoid_ug_cm2: carotenoid,
        anthocyanin_ug_cm2: anthocyanin,
        equivalent_water_cm: water_ewt,
        dry_matter_g_cm2: dry_matter,
        cuticle_ior,
        cuticle_roughness,
        leaf_temp_offset_k,
    })
}

fn parse_emf_plane_vec4(
    val: Option<&Value>,
    count_px: usize,
    default: [f32; 4],
    name: &str,
) -> Result<Vec<[f32; 4]>, String> {
    match val {
        None => Ok(vec![default; count_px]),
        Some(single @ Value::List(items))
            if items.len() == 4
                && matches!(
                    items.first(),
                    Some(Value::F64(_) | Value::I64(_) | Value::U64(_))
                ) =>
        {
            let v = vector::<4>(single)?.map(|x| x as f32);
            Ok(vec![v; count_px])
        }
        Some(Value::List(items)) => {
            if items.is_empty() {
                return Err(format!("{name} list cannot be empty"));
            }
            let mut out = Vec::with_capacity(count_px);
            for idx in 0..count_px {
                let item = &items[idx % items.len()];
                out.push(vector::<4>(item)?.map(|x| x as f32));
            }
            Ok(out)
        }
        Some(_) => Err(format!("{name} must be a 4-element vector or list of vec4")),
    }
}

fn f32_4_list(arr: [f32; 4]) -> Value {
    Value::List(arr.into_iter().map(|x| Value::F64(f64::from(x))).collect())
}

fn f64_3_list(arr: [f64; 3]) -> Value {
    Value::List(arr.into_iter().map(Value::F64).collect())
}

fn encode_rgba8_png(width: u32, height: u32, rgba: &[u8]) -> Result<Vec<u8>, String> {
    let mut bytes = Vec::new();
    {
        let mut encoder = png::Encoder::new(&mut bytes, width, height);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        let mut writer = encoder.write_header().map_err(|e| e.to_string())?;
        writer.write_image_data(rgba).map_err(|e| e.to_string())?;
    }
    Ok(bytes)
}

fn unit_box_mesh(min: [f32; 3], max: [f32; 3]) -> Mesh {
    let [x0, y0, z0] = min;
    let [x1, y1, z1] = max;
    Mesh {
        positions: vec![
            [x0, y0, z0],
            [x1, y0, z0],
            [x1, y1, z0],
            [x0, y1, z0],
            [x0, y0, z1],
            [x1, y0, z1],
            [x1, y1, z1],
            [x0, y1, z1],
        ],
        triangles: vec![
            [0, 2, 1],
            [0, 3, 2],
            [4, 5, 6],
            [4, 6, 7],
            [0, 1, 5],
            [0, 5, 4],
            [1, 2, 6],
            [1, 6, 5],
            [2, 3, 7],
            [2, 7, 6],
            [3, 0, 4],
            [3, 4, 7],
        ],
        min,
        max,
    }
}

impl AssetHost<'_> {
    /// 1. `hypermedia.electromagnetics.synthesize_prospect_leaf_emf`
    pub(crate) fn synthesize_prospect_leaf_emf(&mut self, args: &Args) -> Result<Value, String> {
        fields(
            args,
            &[
                "chlorophyll_ug_cm2",
                "carotenoid_ug_cm2",
                "anthocyanin_ug_cm2",
                "water_ewt_g_cm2",
                "dry_matter_lma_g_cm2",
                "mesophyll_n",
                "cuticle_ior",
                "cuticle_roughness",
                "leaf_temp_offset_k",
                "incidence_rad",
                "polarization_azimuth_rad",
            ],
        )?;
        self.charge(64, 4096)?;
        let params = leaf_params_from_args(args)?;
        let incidence_rad = number(args, "incidence_rad", 0.35)? as f32;
        let polarization_azimuth_rad = number(args, "polarization_azimuth_rad", 0.0)? as f32;
        let spec = LeafEmfSurfaceSpectrum::synthesize(
            &params,
            incidence_rad,
            polarization_azimuth_rad,
        );

        let r_450 = spec.evaluate_visible_reflectance(450.0);
        let r_550 = spec.evaluate_visible_reflectance(550.0);
        let r_660 = spec.evaluate_visible_reflectance(660.0);
        let par_transmittance = spec.par_transmittance();
        let par_mean_refl = (r_450 + r_550 + r_660) / 3.0;
        let par_absorptance = (1.0 - par_mean_refl - par_transmittance).clamp(0.0, 1.0);
        let uv_refl = spec.e1_bio_optical[0];
        let nir_refl = spec.e1_bio_optical[1];
        let swir_refl = spec.e1_bio_optical[2];
        let ndvi = (nir_refl - r_660) / (nir_refl + r_660 + 1.0e-6);
        let (lwir_emissivity, lwir_dt_k) = spec.lwir_emissivity_and_dt();
        let dolp = spec.linear_polarization_degree();

        Ok(Value::Record(BTreeMap::from([
            ("vis_rgb".into(), f64_3_list([f64::from(r_660), f64::from(r_550), f64::from(r_450)])),
            ("par_absorptance".into(), Value::F64(f64::from(par_absorptance))),
            ("par_transmittance".into(), Value::F64(f64::from(par_transmittance))),
            ("uv_reflectance".into(), Value::F64(f64::from(uv_refl))),
            ("nir_reflectance".into(), Value::F64(f64::from(nir_refl))),
            ("swir_reflectance".into(), Value::F64(f64::from(swir_refl))),
            ("ndvi".into(), Value::F64(f64::from(ndvi))),
            ("lwir_emissivity".into(), Value::F64(f64::from(lwir_emissivity))),
            ("lwir_delta_t_k".into(), Value::F64(f64::from(lwir_dt_k))),
            ("dolp".into(), Value::F64(f64::from(dolp))),
            ("rf_alpha_l_db_m".into(), Value::F64(f64::from(spec.e2_polarimetric_rf[2]))),
            ("rf_alpha_c_db_m".into(), Value::F64(f64::from(spec.e2_polarimetric_rf[3]))),
            ("e0_visible_basis".into(), f32_4_list(spec.e0_visible_basis)),
            ("e1_bio_optical".into(), f32_4_list(spec.e1_bio_optical)),
            ("e2_polarimetric_rf".into(), f32_4_list(spec.e2_polarimetric_rf)),
            ("epistemic_class".into(), Value::String("BIOPHYSICAL_PROSPECT".into())),
            (
                "band_validity_mask".into(),
                Value::U64(u64::from(LeafEmfSurfaceSpectrum::BAND_VALIDITY_MASK.bits())),
            ),
        ])))
    }

    /// 2. `hypermedia.electromagnetics.fit_spectral_basis_jakob`
    pub(crate) fn fit_spectral_basis_jakob(&mut self, args: &Args) -> Result<Value, String> {
        fields(args, &["rgb", "srgb"])?;
        self.charge(48, 2048)?;
        let rgb_val = args
            .get("rgb")
            .or_else(|| args.get("srgb"))
            .ok_or("Missing rgb or srgb triplet")?;
        let rgb64 = vector::<3>(rgb_val)?;
        if rgb64.iter().any(|&c| !(0.0..=1.0).contains(&c)) {
            return Err("Linear sRGB components must lie in [0.0, 1.0]".into());
        }
        let target = [rgb64[0] as f32, rgb64[1] as f32, rgb64[2] as f32];
        let coeffs = invert_srgb_to_coeffs(target, [0.0, 0.0, 0.0]);
        let (reconstructed, _) = project_coeffs_to_srgb(coeffs);
        let rmse = (((target[0] - reconstructed[0]).powi(2)
            + (target[1] - reconstructed[1]).powi(2)
            + (target[2] - reconstructed[2]).powi(2))
            / 3.0)
            .sqrt();
        let cmf_550 = evaluate_cie1931_wyman_xyz(550.0);
        let jh = JakobHanikaCoeffs::new(coeffs[0], coeffs[1], coeffs[2]);
        let r_550 = evaluate_spectral_reflectance(&jh, 550.0);

        Ok(Value::Record(BTreeMap::from([
            (
                "coeffs".into(),
                f64_3_list([f64::from(coeffs[0]), f64::from(coeffs[1]), f64::from(coeffs[2])]),
            ),
            (
                "reconstructed_rgb".into(),
                f64_3_list([
                    f64::from(reconstructed[0]),
                    f64::from(reconstructed[1]),
                    f64::from(reconstructed[2]),
                ]),
            ),
            ("rmse".into(), Value::F64(f64::from(rmse))),
            ("reflectance_550nm".into(), Value::F64(f64::from(r_550))),
            (
                "wyman_cmf_550nm_xyz".into(),
                f64_3_list([f64::from(cmf_550[0]), f64::from(cmf_550[1]), f64::from(cmf_550[2])]),
            ),
            ("epistemic_class".into(), Value::String("VIS_ONLY".into())),
            (
                "epistemic_source_class".into(),
                Value::String("UpliftedRgbPrior".into()),
            ),
            (
                "band_validity_mask".into(),
                Value::U64(u64::from(EmfBandValidityMask::VIS_ONLY.bits())),
            ),
        ])))
    }

    /// 3. `hypermedia.electromagnetics.verify_mueller_surface_sheaf`
    pub(crate) fn verify_mueller_surface_sheaf(&mut self, args: &Args) -> Result<Value, String> {
        fields(args, &["stokes_samples", "mueller_matrices", "tolerance"])?;
        let tol = number(args, "tolerance", 1.0e-5)?;
        if !(0.0..=1.0e-2).contains(&tol) {
            return Err("tolerance must lie in [0.0, 1e-2]".into());
        }
        let mut violations: Vec<Value> = Vec::new();
        let mut max_dop = 0.0f64;
        let mut min_s0 = f64::INFINITY;
        let mut sample_count = 0usize;

        if let Some(samples_val) = args.get("stokes_samples") {
            let items = list(samples_val)?;
            if items.len() > 65_536 {
                return Err("stokes_samples exceeds 65,536 bound".into());
            }
            self.charge(items.len() * 4, items.len() * 32)?;
            for (idx, item) in items.iter().enumerate() {
                let s = vector::<4>(item)?;
                sample_count += 1;
                min_s0 = min_s0.min(s[0]);
                let pol = (s[1] * s[1] + s[2] * s[2] + s[3] * s[3]).sqrt();
                let dop = if s[0] > 1.0e-12 {
                    pol / s[0]
                } else if pol > tol {
                    f64::INFINITY
                } else {
                    0.0
                };
                if dop.is_finite() {
                    max_dop = max_dop.max(dop);
                }
                if s[0] < -tol || pol > s[0] + tol {
                    violations.push(Value::String(format!(
                        "stokes[{idx}]: S0={:.6} < |P|={:.6}",
                        s[0], pol
                    )));
                }
            }
        }

        let mut passive = true;
        if let Some(mats_val) = args.get("mueller_matrices") {
            let mats = list(mats_val)?;
            if mats.len() > 4096 {
                return Err("mueller_matrices exceeds 4096 bound".into());
            }
            self.charge(mats.len() * 16, mats.len() * 128)?;
            const PROBES: [[f64; 4]; 7] = [
                [1.0, 0.0, 0.0, 0.0],
                [1.0, 1.0, 0.0, 0.0],
                [1.0, -1.0, 0.0, 0.0],
                [1.0, 0.0, 1.0, 0.0],
                [1.0, 0.0, -1.0, 0.0],
                [1.0, 0.0, 0.0, 1.0],
                [1.0, 0.0, 0.0, -1.0],
            ];
            for (m_idx, mat_val) in mats.iter().enumerate() {
                let m = vector::<16>(mat_val)?;
                if m[0] < -tol || m[0] > 1.0 + tol {
                    passive = false;
                    violations.push(Value::String(format!(
                        "mueller[{m_idx}]: M00={:.6} outside [0, 1]",
                        m[0]
                    )));
                }
                for (p_idx, probe) in PROBES.iter().enumerate() {
                    let mut out = [0.0f64; 4];
                    for r in 0..4 {
                        out[r] = m[r * 4] * probe[0]
                            + m[r * 4 + 1] * probe[1]
                            + m[r * 4 + 2] * probe[2]
                            + m[r * 4 + 3] * probe[3];
                    }
                    let pol = (out[1] * out[1] + out[2] * out[2] + out[3] * out[3]).sqrt();
                    if out[0] < -tol || out[0] > 1.0 + tol || pol > out[0] + tol {
                        passive = false;
                        violations.push(Value::String(format!(
                            "mueller[{m_idx}] probe[{p_idx}]: S0_out={:.6}, |P_out|={:.6}",
                            out[0], pol
                        )));
                    }
                }
            }
        }

        if sample_count == 0 && args.get("mueller_matrices").is_none() {
            return Err("Provide stokes_samples and/or mueller_matrices".into());
        }
        if !min_s0.is_finite() {
            min_s0 = 1.0;
        }
        let valid = violations.is_empty() && passive;
        Ok(Value::Record(BTreeMap::from([
            ("valid".into(), Value::Bool(valid)),
            ("passive".into(), Value::Bool(passive)),
            ("sample_count".into(), Value::U64(sample_count as u64)),
            ("max_dop".into(), Value::F64(max_dop)),
            ("min_s0".into(), Value::F64(min_s0)),
            ("violations".into(), Value::List(violations)),
        ])))
    }

    /// 4. `hypermedia.electromagnetics.project_observer_standpoint`
    pub(crate) fn project_observer_standpoint(&mut self, args: &Args) -> Result<Value, String> {
        fields(
            args,
            &[
                "standpoint",
                "epistemic_class",
                "band_validity_mask",
                "e0",
                "e1",
                "e2",
                "width",
                "height",
                "exposure_ev",
                "ambient_kelvin",
            ],
        )?;
        let standpoint_name = text(required(args, "standpoint")?)?;
        let exposure_ev = number(args, "exposure_ev", 0.0)? as f32;
        let ambient_kelvin = number(args, "ambient_kelvin", 293.15)? as f32;
        let (standpoint, required_mask, canonical_standpoint) =
            parse_standpoint_name(standpoint_name, exposure_ev, ambient_kelvin)?;
        let (epistemic_class, band_mask, canonical_epistemic) = parse_epistemic_input(args)?;

        validate_standpoint_epistemic_admission(
            epistemic_class,
            band_mask,
            standpoint.required_bands().union(required_mask),
        )
        .map_err(|err| format!("Fail-closed standpoint rejection ({canonical_standpoint}): {err}"))?;

        let width = count(args, "width", 4, 256)? as u32;
        let height = count(args, "height", 4, 256)? as u32;
        let n_px = (width as usize) * (height as usize);
        self.charge(n_px * 8, n_px * 52)?;

        let default_spec = LeafEmfSurfaceSpectrum::synthesize(
            &LeafOpticalBiophysicsParams::from_economics_and_turgor(
                &qualia_core_db::etalon_render::vegetation::LeafEconomicsProfile::eucalyptus_sclerophyll(),
                1.2,
            ),
            0.35,
            0.1,
        );
        let e0 = parse_emf_plane_vec4(args.get("e0"), n_px, default_spec.e0_visible_basis, "e0")?;
        let e1 = parse_emf_plane_vec4(args.get("e1"), n_px, default_spec.e1_bio_optical, "e1")?;
        let e2 = parse_emf_plane_vec4(args.get("e2"), n_px, default_spec.e2_polarimetric_rf, "e2")?;

        let view = EmfSurfacePlanesView::new(width, height, &e0, &e1, &e2, band_mask)
            .with_epistemic_source_class(epistemic_class);
        let mut rgba = vec![0u8; n_px * 4];
        project_emf_planes_to_rgba8_into(&view, &standpoint, &mut rgba)
            .map_err(|e| format!("Standpoint projection failed: {e}"))?;

        let preview_px = [
            u64::from(rgba[0]),
            u64::from(rgba[1]),
            u64::from(rgba[2]),
            u64::from(rgba[3]),
        ];
        let image_handle = self.admit_encoded("rgba8", rgba)?;

        Ok(Value::Record(BTreeMap::from([
            ("image".into(), image_handle),
            ("width".into(), Value::U64(u64::from(width))),
            ("height".into(), Value::U64(u64::from(height))),
            ("standpoint".into(), Value::String(canonical_standpoint.into())),
            ("epistemic_class".into(), Value::String(canonical_epistemic.into())),
            ("band_validity_mask".into(), Value::U64(u64::from(band_mask.bits()))),
            ("required_bands".into(), Value::U64(u64::from(required_mask.bits()))),
            (
                "sample_rgba8".into(),
                Value::List(preview_px.into_iter().map(Value::U64).collect()),
            ),
        ])))
    }

    /// 5. `hypermedia.electromagnetics.solve_canopy_geometric_optical_emf`
    pub(crate) fn solve_canopy_geometric_optical_emf(
        &mut self,
        args: &Args,
    ) -> Result<Value, String> {
        fields(
            args,
            &[
                "lai",
                "clumping_omega",
                "solar_zenith_deg",
                "g_projection",
                "par_leaf_albedo",
                "nir_leaf_albedo",
                "soil_par_albedo",
                "soil_nir_albedo",
            ],
        )?;
        self.charge(16, 1024)?;
        let lai = number(args, "lai", 3.2)?;
        let omega = number(args, "clumping_omega", 0.78)?;
        let zenith_deg = number(args, "solar_zenith_deg", 35.0)?;
        let g_proj = number(args, "g_projection", 0.5)?;
        let w_par = number(args, "par_leaf_albedo", 0.12)?;
        let w_nir = number(args, "nir_leaf_albedo", 0.85)?;
        let r_soil_par = number(args, "soil_par_albedo", 0.15)?;
        let r_soil_nir = number(args, "soil_nir_albedo", 0.25)?;

        if lai < 0.0
            || !(0.05..=1.5).contains(&omega)
            || !(0.0..89.0).contains(&zenith_deg)
            || !(0.1..=1.0).contains(&g_proj)
            || !(0.0..=1.0).contains(&w_par)
            || !(0.0..=1.0).contains(&w_nir)
            || !(0.0..=1.0).contains(&r_soil_par)
            || !(0.0..=1.0).contains(&r_soil_nir)
        {
            return Err("Canopy optical parameters outside physical bounds".into());
        }

        let cos_theta = zenith_deg.to_radians().cos().max(1.0e-4);
        let tau_eff = (g_proj * omega * lai) / cos_theta;
        let gap_prob = (-tau_eff).exp();

        let two_stream_inf = |w: f64| -> f64 {
            let gamma = (1.0 - w).max(0.0).sqrt();
            (1.0 - gamma) / (1.0 + gamma)
        };
        let r_inf_par = two_stream_inf(w_par);
        let r_inf_nir = two_stream_inf(w_nir);

        let canopy_par = (1.0 - gap_prob) * r_inf_par + gap_prob * r_soil_par;
        let canopy_nir = (1.0 - gap_prob) * r_inf_nir + gap_prob * r_soil_nir;
        let canopy_ndvi = (canopy_nir - canopy_par) / (canopy_nir + canopy_par + 1.0e-8);
        let fpar = ((1.0 - gap_prob) * (1.0 - r_inf_par)).clamp(0.0, 1.0);

        Ok(Value::Record(BTreeMap::from([
            ("gap_probability".into(), Value::F64(gap_prob)),
            ("canopy_par_albedo".into(), Value::F64(canopy_par)),
            ("canopy_nir_albedo".into(), Value::F64(canopy_nir)),
            ("canopy_ndvi".into(), Value::F64(canopy_ndvi)),
            ("fpar".into(), Value::F64(fpar)),
            ("optical_depth_effective".into(), Value::F64(tau_eff)),
        ])))
    }

    /// 6. `hypermedia.electromagnetics.evaluate_rf_vegetation_attenuation`
    pub(crate) fn evaluate_rf_vegetation_attenuation(
        &mut self,
        args: &Args,
    ) -> Result<Value, String> {
        fields(
            args,
            &[
                "frequency_ghz",
                "path_depth_m",
                "ewt_g_cm2",
                "in_leaf",
                "a_coeff",
                "b_exp",
                "c_exp",
            ],
        )?;
        self.charge(12, 512)?;
        let freq_ghz = number(args, "frequency_ghz", 2.4)?;
        let depth_m = number(args, "path_depth_m", 12.0)?;
        let ewt = number(args, "ewt_g_cm2", 0.018)?;
        let in_leaf = boolean(args, "in_leaf", true)?;
        let a_coeff = number(args, "a_coeff", if in_leaf { 0.2 } else { 0.1 })?;
        let b_exp = number(args, "b_exp", 0.3)?;
        let c_exp = number(args, "c_exp", 0.6)?;

        if !(0.01..=120.0).contains(&freq_ghz)
            || !(0.0..=5_000.0).contains(&depth_m)
            || !(0.0..=0.5).contains(&ewt)
            || a_coeff < 0.0
        {
            return Err("RF vegetation parameters outside ITU-R P.833 domain".into());
        }

        let water_factor = (ewt / 0.015).clamp(0.1, 4.0);
        let gamma_itu = if depth_m == 0.0 {
            0.0
        } else {
            a_coeff * freq_ghz.powf(b_exp) * depth_m.powf(c_exp) * water_factor
        };
        let specific_db_m = if depth_m > 0.0 {
            gamma_itu / depth_m
        } else {
            0.0
        };
        let linear_tx = 10.0_f64.powf(-gamma_itu / 10.0);

        Ok(Value::Record(BTreeMap::from([
            ("attenuation_db".into(), Value::F64(gamma_itu)),
            ("specific_attenuation_db_per_m".into(), Value::F64(specific_db_m)),
            ("linear_power_transmission".into(), Value::F64(linear_tx)),
            ("water_modulation_factor".into(), Value::F64(water_factor)),
            ("frequency_ghz".into(), Value::F64(freq_ghz)),
            ("path_depth_m".into(), Value::F64(depth_m)),
        ])))
    }

    /// 7. `hypermedia.surface.bind_emf_material_10d`
    pub(crate) fn bind_emf_material_10d(&mut self, args: &Args) -> Result<Value, String> {
        fields(
            args,
            &[
                "material_id",
                "emf_digest_sha256",
                "emf_digest_blake3",
                "validity_mask",
                "epistemic_class",
                "default_standpoint",
            ],
        )?;
        self.charge(32, 2048)?;
        let material_id = match args.get("material_id") {
            Some(v) => integer(v, "material_id")? as u64,
            None => q_hash("urn:qualia:material:default"),
        };
        let digest_bytes = if let Some(v) = args.get("emf_digest_sha256") {
            parse_hex_32(text(v)?, "emf_digest_sha256")?
        } else if let Some(v) = args.get("emf_digest_blake3") {
            parse_hex_32(text(v)?, "emf_digest_blake3")?
        } else {
            Sha256::digest(material_id.to_le_bytes()).into()
        };
        let (epistemic_u8, default_mask, canonical_epistemic) = match args.get("epistemic_class") {
            None => (
                EPISTEMIC_CLASS_EMPIRICAL,
                EmfBandValidityMask::ALL_BIOPHYSICAL.bits() as u8,
                "EMPIRICAL",
            ),
            Some(Value::U64(n)) => (
                u8::try_from(*n).map_err(|_| "epistemic_class out of u8 range")?,
                EmfBandValidityMask::ALL_BIOPHYSICAL.bits() as u8,
                "NUMERIC",
            ),
            Some(v) => match text(v)? {
                "EMPIRICAL" | "CalibratedMeasurement" => (
                    EPISTEMIC_CLASS_EMPIRICAL,
                    EmfBandValidityMask::ALL_BIOPHYSICAL.bits() as u8,
                    "EMPIRICAL",
                ),
                "MODEL_ESTIMATE" | "BIOPHYSICAL_PROSPECT" => (
                    EPISTEMIC_CLASS_MODEL_ESTIMATE,
                    EmfBandValidityMask::ALL_BIOPHYSICAL.bits() as u8,
                    "BIOPHYSICAL_PROSPECT",
                ),
                "VIS_ONLY" | "UpliftedRgbPrior" => (
                    EPISTEMIC_CLASS_MODEL_ESTIMATE,
                    EmfBandValidityMask::VIS_ONLY.bits() as u8,
                    "VIS_ONLY",
                ),
                "HYPOTHESIS" => (
                    EPISTEMIC_CLASS_HYPOTHESIS,
                    EmfBandValidityMask::VIS_ONLY.bits() as u8,
                    "HYPOTHESIS",
                ),
                "COUNTERFACTUAL" => (
                    EPISTEMIC_CLASS_COUNTERFACTUAL,
                    EmfBandValidityMask::VIS_ONLY.bits() as u8,
                    "COUNTERFACTUAL",
                ),
                "FICTIONAL" => (
                    EPISTEMIC_CLASS_FICTIONAL,
                    EmfBandValidityMask::VIS_ONLY.bits() as u8,
                    "FICTIONAL",
                ),
                other => return Err(format!("Unsupported epistemic_class '{other}'")),
            },
        };
        let validity_mask = match args.get("validity_mask") {
            Some(v) => u8::try_from(integer(v, "validity_mask")?)
                .map_err(|_| "validity_mask must fit u8")?,
            None => default_mask,
        };
        if canonical_epistemic == "VIS_ONLY"
            && (u32::from(validity_mask) & !EmfBandValidityMask::VIS_ONLY.bits()) != 0
        {
            return Err("VIS_ONLY material binding cannot declare non-visible bands".into());
        }
        let standpoint_name = args
            .get("default_standpoint")
            .map(text)
            .transpose()?
            .unwrap_or("HumanPhotopicD65");
        let (_, req_mask, canonical_standpoint) =
            parse_standpoint_name(standpoint_name, 0.0, 293.15)?;
        if (u32::from(validity_mask) & req_mask.bits()) != req_mask.bits() {
            return Err(format!(
                "default_standpoint {canonical_standpoint} requires bands {:#x} not present in validity_mask {validity_mask:#x}",
                req_mask.bits()
            ));
        }

        let mut mat = MaterialRecord::legacy_default();
        mat.id = material_id;
        mat.bind_emf_companion(digest_bytes, epistemic_u8, validity_mask);
        let binding: Mat4EmfCompanionBinding = mat
            .to_emf_companion_binding()
            .ok_or("Failed to construct Mat4EmfCompanionBinding")?;

        let needed = mat4_emf_companion_encoded_len(1).ok_or("MEMF size overflow")?;
        let mut memf_bytes = vec![0u8; needed];
        let written = encode_mat4_emf_companion_bindings(&[binding], &mut memf_bytes)
            .map_err(|e| format!("MEMF encode failed: {e}"))?;
        memf_bytes.truncate(written);
        let memf_handle = self.admit_encoded("memf", memf_bytes)?;

        Ok(Value::Record(BTreeMap::from([
            ("binding".into(), memf_handle),
            ("material_id".into(), Value::U64(binding.material_id)),
            ("emf_digest_sha256".into(), Value::String(hex_lower(&binding.emf_companion_blake3))),
            ("validity_mask".into(), Value::U64(u64::from(binding.band_validity_mask))),
            ("epistemic_class".into(), Value::String(canonical_epistemic.into())),
            ("epistemic_code".into(), Value::U64(u64::from(binding.epistemic_class))),
            ("default_standpoint".into(), Value::String(canonical_standpoint.into())),
            ("flags".into(), Value::U64(u64::from(binding.flags))),
        ])))
    }

    /// 8. `hypermedia.surface.synthesize_sggx_microflake_field`
    pub(crate) fn synthesize_sggx_microflake_field(&mut self, args: &Args) -> Result<Value, String> {
        fields(
            args,
            &[
                "tangent",
                "sigma_longitudinal",
                "sigma_transverse",
                "turgor_mpa",
                "view_direction",
            ],
        )?;
        self.charge(16, 1024)?;
        let tangent = match args.get("tangent") {
            Some(v) => vector::<3>(v)?,
            None => [0.0, 1.0, 0.0],
        };
        let t_len = (tangent[0] * tangent[0] + tangent[1] * tangent[1] + tangent[2] * tangent[2])
            .sqrt();
        if t_len <= 1.0e-8 {
            return Err("SGGX fiber tangent must be non-zero".into());
        }
        let w = [tangent[0] / t_len, tangent[1] / t_len, tangent[2] / t_len];
        let sigma_long = number(args, "sigma_longitudinal", 0.25)?;
        let sigma_trans = number(args, "sigma_transverse", 0.75)?;
        let turgor_mpa = number(args, "turgor_mpa", 1.2)?;
        if !(1.0e-3..=2.0).contains(&sigma_long)
            || !(1.0e-3..=2.0).contains(&sigma_trans)
            || !(0.0..=5.0).contains(&turgor_mpa)
        {
            return Err("SGGX roughness or turgor outside physical range".into());
        }

        // Turgor-coupled fiber stiffening: lower turgor widens longitudinal spread toward isotropic.
        let turgor_unit = (turgor_mpa / 1.5).clamp(0.0, 1.0);
        let eff_long = sigma_long + (1.0 - turgor_unit) * 0.35 * (sigma_trans - sigma_long);
        let l_par = eff_long * eff_long;
        let l_perp = sigma_trans * sigma_trans;
        let delta = l_par - l_perp;

        let s_xx = l_perp + delta * w[0] * w[0];
        let s_yy = l_perp + delta * w[1] * w[1];
        let s_zz = l_perp + delta * w[2] * w[2];
        let s_xy = delta * w[0] * w[1];
        let s_xz = delta * w[0] * w[2];
        let s_yz = delta * w[1] * w[2];

        let view = match args.get("view_direction") {
            Some(v) => vector::<3>(v)?,
            None => [0.0, 1.0, 0.0],
        };
        let v_len = (view[0] * view[0] + view[1] * view[1] + view[2] * view[2]).sqrt().max(1.0e-8);
        let vn = [view[0] / v_len, view[1] / v_len, view[2] / v_len];
        let quad = vn[0] * (s_xx * vn[0] + s_xy * vn[1] + s_xz * vn[2])
            + vn[1] * (s_xy * vn[0] + s_yy * vn[1] + s_yz * vn[2])
            + vn[2] * (s_xz * vn[0] + s_yz * vn[1] + s_zz * vn[2]);
        let projected_area = quad.max(0.0).sqrt();

        let minor2 = s_xx * s_yy - s_xy * s_xy;
        let det3 = s_xx * (s_yy * s_zz - s_yz * s_yz)
            - s_xy * (s_xy * s_zz - s_yz * s_xz)
            + s_xz * (s_xy * s_yz - s_yy * s_xz);
        let positive_definite = s_xx > 0.0 && minor2 > 0.0 && det3 > 0.0;

        Ok(Value::Record(BTreeMap::from([
            (
                "sggx_covariance".into(),
                Value::List(
                    [s_xx, s_yy, s_zz, s_xy, s_xz, s_yz]
                        .into_iter()
                        .map(Value::F64)
                        .collect(),
                ),
            ),
            ("s_xx".into(), Value::F64(s_xx)),
            ("s_yy".into(), Value::F64(s_yy)),
            ("s_zz".into(), Value::F64(s_zz)),
            ("s_xy".into(), Value::F64(s_xy)),
            ("s_xz".into(), Value::F64(s_xz)),
            ("s_yz".into(), Value::F64(s_yz)),
            ("projected_area".into(), Value::F64(projected_area)),
            ("positive_definite".into(), Value::Bool(positive_definite)),
        ])))
    }

    /// 9. `hypermedia.surface.transcode_standpoint_compressed_atlas`
    pub(crate) fn transcode_standpoint_compressed_atlas(
        &mut self,
        args: &Args,
    ) -> Result<Value, String> {
        fields(args, &["codec", "width", "height", "rgba8", "rg11"])?;
        let codec = args
            .get("codec")
            .map(text)
            .transpose()?
            .unwrap_or("all");
        let width = count(args, "width", 16, 256)? as u32;
        let height = count(args, "height", 16, 256)? as u32;
        let px = (width as usize) * (height as usize);
        let compressed_len = compressed_16b_byte_len(width, height)
            .ok_or("Atlas dimensions overflow compressed block layout")?;
        self.charge(px * 64, px * 32 + compressed_len * 4)?;

        let rgba8: Vec<u8> = match args.get("rgba8") {
            Some(v) => {
                let res = self.workspace.encoded(v)?;
                if res.bytes.len() != px * 4 {
                    return Err(format!("rgba8 length {} != {}", res.bytes.len(), px * 4));
                }
                res.bytes.clone()
            }
            None => {
                let mut buf = Vec::with_capacity(px * 4);
                for y in 0..height {
                    for x in 0..width {
                        let u = x as f32 / (width.max(2) - 1) as f32;
                        let v = y as f32 / (height.max(2) - 1) as f32;
                        buf.push((40.0 + 140.0 * u).round() as u8);
                        buf.push((90.0 + 130.0 * (0.5 + 0.5 * (v * 3.14159).sin())).round() as u8);
                        buf.push((35.0 + 95.0 * (1.0 - u * v)).round() as u8);
                        buf.push(255);
                    }
                }
                buf
            }
        };

        let rg8: Vec<u8> = rgba8.chunks_exact(4).flat_map(|p| [p[0], p[1]]).collect();
        let rg11: Vec<[u16; 2]> = match args.get("rg11") {
            Some(v) => {
                let items = list(v)?;
                if items.len() != px {
                    return Err(format!("rg11 length {} != {}", items.len(), px));
                }
                items
                    .iter()
                    .map(|p| {
                        let pair = vector::<2>(p)?;
                        Ok([
                            (pair[0].clamp(0.0, 2047.0)).round() as u16,
                            (pair[1].clamp(0.0, 2047.0)).round() as u16,
                        ])
                    })
                    .collect::<Result<Vec<_>, String>>()?
            }
            None => (0..px)
                .map(|i| {
                    let x = (i % width as usize) as f32 / (width.max(2) - 1) as f32;
                    let y = (i / width as usize) as f32 / (height.max(2) - 1) as f32;
                    [
                        ((0.25 + 0.5 * x) * 2047.0).round() as u16,
                        ((0.25 + 0.5 * y) * 2047.0).round() as u16,
                    ]
                })
                .collect(),
        };

        let mut out = BTreeMap::from([
            ("width".into(), Value::U64(u64::from(width))),
            ("height".into(), Value::U64(u64::from(height))),
            ("compressed_block_bytes".into(), Value::U64(compressed_len as u64)),
        ]);

        if codec == "bc3" || codec == "all" {
            let mut bc3 = vec![0u8; compressed_len];
            let bytes_written = encode_bc3_image_into(&rgba8, width, height, &mut bc3)
                .map_err(|e| format!("BC3 encode: {e}"))?;
            let mut dec = vec![0u8; px * 4];
            decode_compressed_image_to_rgba8(
                &bc3[..bytes_written],
                width,
                height,
                CompressedBlockFormat::Bc3Rgba,
                &mut dec,
            )
            .map_err(|e| format!("BC3 decode: {e:?}"))?;
            let psnr = psnr_rgba8(&rgba8, &dec);
            out.insert("bc3_bytes".into(), Value::U64(bytes_written as u64));
            out.insert("bc3_psnr_db".into(), Value::F64(psnr));
            out.insert("bc3".into(), self.admit_encoded("bc3", bc3)?);
        }
        if codec == "etc2" || codec == "all" {
            let mut etc2 = vec![0u8; compressed_len];
            let bytes_written = encode_etc2_rgba8_image_into(&rgba8, width, height, &mut etc2)
                .map_err(|e| format!("ETC2 encode: {e}"))?;
            let mut dec = vec![0u8; px * 4];
            decode_compressed_image_to_rgba8(
                &etc2[..bytes_written],
                width,
                height,
                CompressedBlockFormat::Etc2Rgba,
                &mut dec,
            )
            .map_err(|e| format!("ETC2 decode: {e:?}"))?;
            let psnr = psnr_rgba8(&rgba8, &dec);
            out.insert("etc2_bytes".into(), Value::U64(bytes_written as u64));
            out.insert("etc2_psnr_db".into(), Value::F64(psnr));
            out.insert("etc2".into(), self.admit_encoded("etc2", etc2)?);
        }
        if codec == "bc5" || codec == "all" {
            let mut bc5 = vec![0u8; compressed_len];
            let bytes_written = encode_bc5_image_into(&rg8, width, height, &mut bc5)
                .map_err(|e| format!("BC5 encode: {e}"))?;
            let mut dec = vec![0u8; px * 2];
            decode_bc5_image_into(&bc5[..bytes_written], width, height, &mut dec)
                .map_err(|e| format!("BC5 decode: {e:?}"))?;
            let psnr = psnr_u8_channels(&rg8, &dec, 2, 2);
            out.insert("bc5_bytes".into(), Value::U64(bytes_written as u64));
            out.insert("bc5_psnr_db".into(), Value::F64(psnr));
            out.insert("bc5".into(), self.admit_encoded("bc5", bc5)?);
        }
        if codec == "eac_rg11" || codec == "all" {
            let mut eac = vec![0u8; compressed_len];
            let bytes_written = encode_eac_rg11_image_into(&rg11, width, height, &mut eac)
                .map_err(|e| format!("EAC RG11 encode: {e}"))?;
            let mut dec = vec![[0u16; 2]; px];
            decode_eac_rg11_image_into(&eac[..bytes_written], width, height, &mut dec)
                .map_err(|e| format!("EAC RG11 decode: {e:?}"))?;
            let psnr = psnr_u11_pairs(&rg11, &dec);
            out.insert("eac_rg11_bytes".into(), Value::U64(bytes_written as u64));
            out.insert("eac_rg11_psnr_db".into(), Value::F64(psnr));
            out.insert("eac_rg11".into(), self.admit_encoded("eac_rg11", eac)?);
        }
        if !matches!(codec, "bc3" | "etc2" | "bc5" | "eac_rg11" | "all") {
            return Err(format!("Unsupported codec '{codec}'"));
        }

        Ok(Value::Record(out))
    }

    /// 10. `hypermedia.surface.pack_plane_split_blocks`
    pub(crate) fn pack_plane_split_blocks(&mut self, args: &Args) -> Result<Value, String> {
        fields(args, &["blocks", "block_bytes", "zstd_level"])?;
        let block_bytes = count(args, "block_bytes", 16, 16)?;
        if block_bytes != 8 && block_bytes != 16 {
            return Err("block_bytes must be 8 or 16".into());
        }
        let raw_blocks = self.workspace.encoded(required(args, "blocks")?)?.bytes.clone();
        if raw_blocks.is_empty() || raw_blocks.len() % block_bytes != 0 {
            return Err(format!(
                "blocks byte length {} must be a positive multiple of {block_bytes}",
                raw_blocks.len()
            ));
        }
        #[cfg_attr(target_arch = "wasm32", allow(unused_variables))]
        let zstd_level = args
            .get("zstd_level")
            .map(|v| integer(v, "zstd_level"))
            .transpose()?
            .unwrap_or(3)
            .clamp(1, 19) as i32;
        self.charge(raw_blocks.len() * 4, raw_blocks.len() * 3)?;

        let mut split = vec![0u8; raw_blocks.len()];
        split_block_planes_8b_16b(&raw_blocks, block_bytes, &mut split)
            .map_err(|e| format!("Plane split failed: {e}"))?;
        let mut unsplit = vec![0u8; raw_blocks.len()];
        unsplit_block_planes_8b_16b(&split, block_bytes, &mut unsplit)
            .map_err(|e| format!("Plane unsplit verify failed: {e}"))?;
        if unsplit != raw_blocks {
            return Err("Plane-split round-trip verification mismatch".into());
        }

        #[cfg(not(target_arch = "wasm32"))]
        let compressed = compress_split_blocks_zstd(&raw_blocks, block_bytes, zstd_level)
            .map_err(|e| format!("Plane-split zstd compress failed: {e}"))?;
        #[cfg(not(target_arch = "wasm32"))]
        {
            let roundtrip =
                decompress_split_blocks_zstd(&compressed, block_bytes, raw_blocks.len())
                    .map_err(|e| format!("Plane-split zstd verify failed: {e}"))?;
            if roundtrip != raw_blocks {
                return Err("Plane-split zstd round-trip mismatch".into());
            }
        }
        #[cfg(target_arch = "wasm32")]
        let compressed = split;

        let ratio = raw_blocks.len() as f64 / compressed.len().max(1) as f64;
        let compressed_len = compressed.len();
        let handle = self.admit_encoded("psplit", compressed)?;

        Ok(Value::Record(BTreeMap::from([
            ("packed".into(), handle),
            ("raw_bytes".into(), Value::U64(raw_blocks.len() as u64)),
            ("compressed_bytes".into(), Value::U64(compressed_len as u64)),
            ("compression_ratio".into(), Value::F64(ratio)),
            ("block_bytes".into(), Value::U64(block_bytes as u64)),
            ("roundtrip_verified".into(), Value::Bool(true)),
        ])))
    }

    /// 11. `hypermedia.manifold.compile_two_tier_forest_assembly`
    pub(crate) fn compile_two_tier_forest_assembly(
        &mut self,
        args: &Args,
    ) -> Result<Value, String> {
        fields(
            args,
            &[
                "stand_iri",
                "archetype_iri",
                "archetype_10d",
                "instances",
                "physiological_override",
                "leaf_count",
            ],
        )?;
        let stand_iri = args
            .get("stand_iri")
            .map(text)
            .transpose()?
            .unwrap_or("urn:qualia:stand:two-tier-forest:v1")
            .to_string();
        let archetype_iri = args
            .get("archetype_iri")
            .map(text)
            .transpose()?
            .unwrap_or("urn:qualia:species:leaf-archetype:v1")
            .to_string();

        let leaf_bytes = match args.get("archetype_10d") {
            Some(v) => {
                let res = self.workspace.encoded(v)?;
                if res.kind != "10d" {
                    return Err("archetype_10d must be a .10d resource".into());
                }
                res.bytes.clone()
            }
            None => {
                let leaf_mesh = unit_box_mesh([-0.15, 0.0, -0.15], [0.15, 0.4, 0.15]);
                let raw = compile_mesh_to_10d(&leaf_mesh)
                    .map_err(|e| format!("Leaf proxy .10d compile: {e}"))?;
                upgrade_legacy_10d_to_holographic_v2(
                    &raw,
                    &archetype_iri,
                    1,
                    [0.0, 0.0, 0.0, 0.0, 0.2, 0.0, 0.0, 1.0, 1.0, 0.5],
                )
                .map_err(|e| format!("Leaf proxy HOLO v2 seal: {e}"))?
            }
        };
        let leaf_sha256: [u8; 32] = Sha256::digest(&leaf_bytes).into();
        let mut entity_id = [0u8; 16];
        entity_id.copy_from_slice(&leaf_sha256[..16]);
        let taxon_hash = q_hash(&archetype_iri);

        let instance_count = match args.get("instances") {
            Some(v) => list(v)?.len().clamp(1, 65_536),
            None => count(args, "leaf_count", 16, 65_536)?,
        };
        self.charge(instance_count * 32 + 512, instance_count * 128 + 16_384)?;

        let aref = ArchetypeRefRecord::new(
            ArchetypeDigestAlg::Sha256,
            ArchetypeTargetKind::Archetype10D,
            OVERRIDE_FLAG_COORDS_10D | OVERRIDE_FLAG_PHYSIOLOGICAL_EMF,
            leaf_sha256,
            entity_id,
            taxon_hash,
            0,
        );
        let mut aref_bytes = vec![0u8; ARCHETYPE_REF_RECORD_SIZE];
        encode_archetype_ref_record(&aref, &mut aref_bytes)
            .map_err(|e| format!("AREF encode: {e}"))?;

        let phys = if let Some(ov) = args.get("physiological_override") {
            let rec = record(ov)?;
            fields(
                rec,
                &[
                    "chlorophyll_scale",
                    "turgor_water",
                    "anthocyanin_scorch",
                    "leaf_temp_offset_k",
                ],
            )?;
            PhysiologicalEmfOverride8::from_normalized(
                number(rec, "chlorophyll_scale", 1.0)? as f32,
                number(rec, "turgor_water", 1.0)? as f32,
                number(rec, "anthocyanin_scorch", 0.0)? as f32,
                number(rec, "leaf_temp_offset_k", 0.0)? as f32,
            )
            .map_err(|e| format!("Physiological override: {e}"))?
        } else {
            PhysiologicalEmfOverride8::neutral()
        };
        let iovr_len =
            instance_override_v2_encoded_len(0, true).ok_or("IOVR size overflow")?;
        let mut iovr_bytes = vec![0u8; iovr_len];
        encode_instance_overrides_with_physiology(
            180.0,
            1.0,
            [1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
            Some(phys),
            &[],
            &mut iovr_bytes,
        )
        .map_err(|e| format!("IOVR encode: {e}"))?;

        let mut batch_records = Vec::with_capacity(instance_count);
        for i in 0..instance_count {
            let mut rec = InstanceBatchRecord::default();
            rec.entity_id_hash = q_hash(&format!("{stand_iri}#inst_{i}"));
            rec.proc_seed = (i as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ taxon_hash;
            rec.uniform_scale = 0.85 + 0.3 * ((i % 7) as f32 / 6.0);
            rec.seal_crc32c();
            batch_records.push(rec);
        }
        let inst_len = instance_batch_encoded_len(instance_count).ok_or("INST size overflow")?;
        let mut inst_bytes = vec![0u8; inst_len];
        encode_instance_batch(&batch_records, &mut inst_bytes)
            .map_err(|e| format!("INST encode: {e}"))?;

        let stand_proxy = unit_box_mesh([-8.0, 0.0, -8.0], [8.0, 12.0, 8.0]);
        let stand_raw =
            compile_mesh_to_10d(&stand_proxy).map_err(|e| format!("Stand proxy .10d: {e}"))?;
        let stand_v2 = upgrade_legacy_10d_to_holographic_v2(
            &stand_raw,
            &stand_iri,
            1,
            [0.0, 0.0, 0.0, 0.0, 6.0, 0.0, 0.0, 1.0, 1.0, 0.5],
        )
        .map_err(|e| format!("Stand HOLO v2 seal: {e}"))?;

        let aref_handle = self.admit_encoded("aref", aref_bytes)?;
        let iovr_handle = self.admit_encoded("iovr", iovr_bytes)?;
        let inst_handle = self.admit_encoded("inst", inst_bytes)?;
        let stand_handle = self.admit_encoded("10d", stand_v2)?;

        Ok(Value::Record(BTreeMap::from([
            ("stand_10d".into(), stand_handle),
            ("aref_section".into(), aref_handle),
            ("iovr_section".into(), iovr_handle),
            ("inst_section".into(), inst_handle),
            ("leaf_sha256".into(), Value::String(hex_lower(&leaf_sha256))),
            ("instance_count".into(), Value::U64(instance_count as u64)),
            ("physiological_override_bytes".into(), Value::U64(8)),
            ("stand_iri".into(), Value::String(stand_iri)),
            ("archetype_iri".into(), Value::String(archetype_iri)),
        ])))
    }

    /// 12. `hypermedia.manifold.upgrade_legacy_rgba_10d_to_emf`
    pub(crate) fn upgrade_legacy_rgba_10d_to_emf(&mut self, args: &Args) -> Result<Value, String> {
        fields(args, &["source_10d", "srgb", "rgb", "entity_iri"])?;
        let entity_iri = args
            .get("entity_iri")
            .map(text)
            .transpose()?
            .unwrap_or("urn:qualia:asset:legacy-rgba-upgrade");
        let srgb64 = match args.get("srgb").or_else(|| args.get("rgb")) {
            Some(v) => vector::<3>(v)?,
            None => [0.25, 0.48, 0.18],
        };
        if srgb64.iter().any(|&c| !(0.0..=1.0).contains(&c)) {
            return Err("Legacy sRGB components must lie in [0.0, 1.0]".into());
        }
        let srgb_lin = [srgb64[0] as f32, srgb64[1] as f32, srgb64[2] as f32];
        let coeffs = invert_srgb_to_coeffs(srgb_lin, [0.0, 0.0, 0.0]);

        let raw_10d = match args.get("source_10d") {
            Some(v) => {
                let res = self.workspace.encoded(v)?;
                if res.kind != "10d" {
                    return Err("source_10d must be a .10d resource".into());
                }
                res.bytes.clone()
            }
            None => compile_mesh_to_10d(&unit_box_mesh([-0.5, -0.5, -0.5], [0.5, 0.5, 0.5]))
                .map_err(|e| format!("Legacy proxy .10d compile: {e}"))?,
        };
        self.charge(raw_10d.len() * 2 + 128, raw_10d.len() * 2 + 8192)?;
        let upgraded = upgrade_legacy_10d_to_holographic_v2(
            &raw_10d,
            entity_iri,
            1,
            [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 0.5],
        )
        .map_err(|e| format!("Legacy 10d HOLO v2 upgrade failed: {e}"))?;
        let mut asset_handle = self.admit_encoded("10d", upgraded)?;
        if let Some(src_val) = args.get("source_10d") {
            crate::propagate_textures(src_val, &mut asset_handle);
        }

        Ok(Value::Record(BTreeMap::from([
            ("asset".into(), asset_handle),
            (
                "vis_coeffs".into(),
                f64_3_list([f64::from(coeffs[0]), f64::from(coeffs[1]), f64::from(coeffs[2])]),
            ),
            ("epistemic_class".into(), Value::String("VIS_ONLY".into())),
            (
                "epistemic_source_class".into(),
                Value::String("UpliftedRgbPrior".into()),
            ),
            (
                "band_validity_mask".into(),
                Value::U64(u64::from(EmfBandValidityMask::VIS_ONLY.bits())),
            ),
            ("holo_v2_present".into(), Value::Bool(true)),
            ("uv_valid".into(), Value::Bool(false)),
            ("nir_valid".into(), Value::Bool(false)),
            ("swir_valid".into(), Value::Bool(false)),
            ("lwir_valid".into(), Value::Bool(false)),
        ])))
    }

    /// 13. `hypermedia.geodesy.pack_bayer_horizon_tiles`
    pub(crate) fn pack_bayer_horizon_tiles(&mut self, args: &Args) -> Result<Value, String> {
        fields(
            args,
            &[
                "instances",
                "instance_count",
                "tile_size_m",
                "seed",
                "base_density_falloff_m",
                "min_horizon_dist_m",
                "max_horizon_dist_m",
            ],
        )?;
        let tile_size_m = number(args, "tile_size_m", f64::from(HORIZON_TILE_DEFAULT_SIZE_M))? as f32;
        if !(16.0..=4096.0).contains(&tile_size_m) {
            return Err("tile_size_m must lie in [16.0, 4096.0]".into());
        }
        let seed = integer(args.get("seed").unwrap_or(&Value::U64(0x1357_9BDF)), "seed")? as u32;
        let falloff_m = number(args, "base_density_falloff_m", 2500.0)? as f32;
        let min_dist_m = number(args, "min_horizon_dist_m", 1000.0)? as f32;
        let max_dist_m = number(args, "max_horizon_dist_m", 25_000.0)? as f32;

        let coords: Vec<[f32; 2]> = if let Some(inst_val) = args.get("instances") {
            let items = list(inst_val)?;
            if items.is_empty() || items.len() > 131_072 {
                return Err("instances must contain 1..=131,072 entries".into());
            }
            items
                .iter()
                .map(|v| {
                    let xz = vector::<2>(v)?;
                    Ok([xz[0] as f32, xz[1] as f32])
                })
                .collect::<Result<Vec<_>, String>>()?
        } else {
            let n = count(args, "instance_count", 64, 65_536)?;
            let side = (n as f64).sqrt().ceil() as usize;
            (0..n)
                .map(|i| {
                    let gx = (i % side) as f32;
                    let gz = (i / side) as f32;
                    [gx * 37.0 + 3.5, gz * 37.0 + 7.25]
                })
                .collect()
        };

        self.charge(coords.len() * 16, coords.len() * 32 + 8192)?;

        let mut buckets: BTreeMap<(i32, i32), Vec<[f32; 2]>> = BTreeMap::new();
        for &pt in &coords {
            let tx = (pt[0] / tile_size_m).floor() as i32;
            let tz = (pt[1] / tile_size_m).floor() as i32;
            buckets.entry((tx, tz)).or_default().push(pt);
        }

        let mut tile_records: Vec<HorizonTileRecord64> = Vec::with_capacity(buckets.len());
        let mut tile_summaries: Vec<Value> = Vec::with_capacity(buckets.len());
        let mut first_slot = 0u32;
        for ((tx, tz), mut pts) in buckets {
            let tile = HorizonTileRecord64 {
                tile_origin_xz_and_scale: [
                    tx as f32 * tile_size_m,
                    tz as f32 * tile_size_m,
                    tile_size_m,
                    18.0,
                ],
                elevation_bounds_and_lod: [0.0, 20.0, falloff_m, min_dist_m],
                slab_page_index: 0,
                first_instance_in_page: first_slot,
                max_instance_count: pts.len() as u32,
                species_archetype_mask: 1,
                bayer_permutation_seed: seed ^ ((tx as u32).wrapping_mul(73_856_093) ^ (tz as u32).wrapping_mul(19_349_663)),
                impostor_atlas_base_layer: 0,
                tile_flags: 1,
                canopy_mean_rgba8: 0xFF34_6E2A,
                canopy_nir_swir_packed: 0x00C8_6400,
            };
            sort_tile_instances_bayer_prefix(&tile, &mut pts, |p| *p);
            let top_rank = bayer_prefix_rank_key(&tile, pts[0]);
            let prefix_near = evaluate_horizon_tile_prefix_count(&tile, min_dist_m, max_dist_m);
            let prefix_mid = evaluate_horizon_tile_prefix_count(
                &tile,
                min_dist_m + falloff_m,
                max_dist_m,
            );
            let prefix_far = evaluate_horizon_tile_prefix_count(
                &tile,
                min_dist_m + 3.0 * falloff_m,
                max_dist_m,
            );
            first_slot = first_slot.saturating_add(pts.len() as u32);
            tile_records.push(tile);
            tile_summaries.push(Value::Record(BTreeMap::from([
                ("tile_x".into(), Value::I64(i64::from(tx))),
                ("tile_z".into(), Value::I64(i64::from(tz))),
                ("instance_count".into(), Value::U64(pts.len() as u64)),
                ("top_bayer_rank".into(), Value::U64(top_rank)),
                ("prefix_near".into(), Value::U64(u64::from(prefix_near))),
                ("prefix_mid".into(), Value::U64(u64::from(prefix_mid))),
                ("prefix_far".into(), Value::U64(u64::from(prefix_far))),
            ])));
        }

        let mut raw_tiles = Vec::with_capacity(tile_records.len() * 64);
        for rec in &tile_records {
            raw_tiles.extend_from_slice(bytes_of(rec));
        }
        let tiles_handle = self.admit_encoded("htil", raw_tiles)?;

        Ok(Value::Record(BTreeMap::from([
            ("tile_records".into(), tiles_handle),
            ("tile_count".into(), Value::U64(tile_records.len() as u64)),
            ("total_instances".into(), Value::U64(coords.len() as u64)),
            ("tile_size_m".into(), Value::F64(f64::from(tile_size_m))),
            ("tiles".into(), Value::List(tile_summaries)),
        ])))
    }

    /// 14. `hypermedia.geodesy.build_canopy_shadow_pyramid`
    pub(crate) fn build_canopy_shadow_pyramid(&mut self, args: &Args) -> Result<Value, String> {
        fields(
            args,
            &[
                "canopy_heights_m",
                "grid_size",
                "texel_size_m",
                "sun_direction",
                "extinction_per_m",
            ],
        )?;
        let grid_size = count(args, "grid_size", 32, 256)?;
        if !grid_size.is_power_of_two() {
            return Err("grid_size must be a power of two".into());
        }
        let texel_size_m = number(args, "texel_size_m", 8.0)?;
        if !(0.5..=256.0).contains(&texel_size_m) {
            return Err("texel_size_m must lie in [0.5, 256.0]".into());
        }
        let extinction = number(args, "extinction_per_m", 0.45)?;
        if !(0.0..=10.0).contains(&extinction) {
            return Err("extinction_per_m must lie in [0.0, 10.0]".into());
        }
        let sun = match args.get("sun_direction") {
            Some(v) => vector::<3>(v)?,
            None => [0.5, 0.7, 0.5],
        };
        let s_len = (sun[0] * sun[0] + sun[1] * sun[1] + sun[2] * sun[2]).sqrt();
        if s_len <= 1.0e-6 || sun[1] <= 0.0 {
            return Err("sun_direction must be non-zero with positive +Y elevation".into());
        }
        let sun_dir = [sun[0] / s_len, sun[1] / s_len, sun[2] / s_len];

        let cell_count = grid_size * grid_size;
        self.charge(cell_count * 12, cell_count * 16)?;
        let base_heights: Vec<f32> = match args.get("canopy_heights_m") {
            Some(v) => {
                let items = list(v)?;
                if items.len() != cell_count {
                    return Err(format!("canopy_heights_m len {} != {cell_count}", items.len()));
                }
                items.iter().map(|x| Ok(num(x)? as f32)).collect::<Result<Vec<_>, String>>()?
            }
            None => (0..cell_count)
                .map(|idx| {
                    let x = (idx % grid_size) as f32 / grid_size as f32;
                    let z = (idx / grid_size) as f32 / grid_size as f32;
                    12.0 + 10.0 * (x * std::f32::consts::TAU).sin().abs()
                        * (z * std::f32::consts::TAU).cos().abs()
                })
                .collect(),
        };

        let mut mips: Vec<Vec<f32>> = vec![base_heights];
        let mut dim = grid_size;
        while dim > 1 {
            let next_dim = dim / 2;
            let Some(prev) = mips.last() else {
                break;
            };
            let mut next = vec![0.0f32; next_dim * next_dim];
            for y in 0..next_dim {
                for x in 0..next_dim {
                    let h00 = prev[(2 * y) * dim + (2 * x)];
                    let h10 = prev[(2 * y) * dim + (2 * x + 1)];
                    let h01 = prev[(2 * y + 1) * dim + (2 * x)];
                    let h11 = prev[(2 * y + 1) * dim + (2 * x + 1)];
                    next[y * next_dim + x] = h00.max(h10).max(h01).max(h11);
                }
            }
            mips.push(next);
            dim = next_dim;
        }

        // March directional sun rays from ground height at center quadrant across mip-0 canopy tops.
        let mut tau_sum = 0.0f64;
        let mut samples = 0usize;
        let base = &mips[0];
        let step_m = texel_size_m * 0.5;
        for sy in (grid_size / 4)..(3 * grid_size / 4) {
            for sx in (grid_size / 4)..(3 * grid_size / 4) {
                let mut path_m = 0.0f64;
                for k in 1..=8 {
                    let t_dist = (k as f64) * step_m;
                    let px = sx as f64 + (sun_dir[0] * t_dist) / texel_size_m;
                    let pz = sy as f64 + (sun_dir[2] * t_dist) / texel_size_m;
                    let py = sun_dir[1] * t_dist;
                    let ix = (px.round() as isize).clamp(0, grid_size as isize - 1) as usize;
                    let iz = (pz.round() as isize).clamp(0, grid_size as isize - 1) as usize;
                    if f64::from(base[iz * grid_size + ix]) > py {
                        path_m += step_m;
                    }
                }
                tau_sum += extinction * path_m;
                samples += 1;
            }
        }
        let mean_tau = tau_sum / samples.max(1) as f64;
        let mean_tx = (-mean_tau).exp();
        let max_height = mips.last().and_then(|m| m.first().copied()).unwrap_or(0.0);

        let mut packed = Vec::new();
        let mut mip_dims = Vec::with_capacity(mips.len());
        let mut cur_dim = grid_size;
        for mip in &mips {
            mip_dims.push(Value::U64(cur_dim as u64));
            for &h in mip {
                packed.extend_from_slice(&h.to_le_bytes());
            }
            cur_dim /= 2;
        }
        let pyramid_handle = self.admit_encoded("shpy", packed)?;

        Ok(Value::Record(BTreeMap::from([
            ("pyramid".into(), pyramid_handle),
            ("mip_count".into(), Value::U64(mips.len() as u64)),
            ("mip_dimensions".into(), Value::List(mip_dims)),
            ("base_texel_size_m".into(), Value::F64(texel_size_m)),
            ("max_canopy_height_m".into(), Value::F64(f64::from(max_height))),
            ("mean_optical_depth".into(), Value::F64(mean_tau)),
            ("mean_sun_transmittance".into(), Value::F64(mean_tx)),
        ])))
    }

    /// 15. `qualia.biosphere.couple_ecophysiology_to_emf_override`
    pub(crate) fn couple_ecophysiology_to_emf_override(
        &mut self,
        args: &Args,
    ) -> Result<Value, String> {
        fields(
            args,
            &[
                "soil_moisture",
                "air_temp_k",
                "burn_char",
                "chlorophyll_ug_cm2",
                "water_ewt_g_cm2",
                "dry_matter_lma_g_cm2",
            ],
        )?;
        self.charge(32, 2048)?;
        let moisture = number(args, "soil_moisture", 0.65)? as f32;
        let air_temp_k = number(args, "air_temp_k", 298.15)? as f32;
        let burn_char = number(args, "burn_char", 0.0)? as f32;
        if !(0.0..=1.0).contains(&moisture)
            || !(200.0..=360.0).contains(&air_temp_k)
            || !(0.0..=1.0).contains(&burn_char)
        {
            return Err("Ecophysiology inputs outside physical bounds".into());
        }

        let mut base_params = LeafOpticalBiophysicsParams::from_economics_and_turgor(
            &qualia_core_db::etalon_render::vegetation::LeafEconomicsProfile::eucalyptus_sclerophyll(),
            1.2,
        );
        if let Some(v) = args.get("chlorophyll_ug_cm2") {
            base_params.chlorophyll_ab_ug_cm2 = (num(v)? as f32).clamp(0.0, 150.0);
        }
        if let Some(v) = args.get("water_ewt_g_cm2") {
            base_params.equivalent_water_cm = (num(v)? as f32).clamp(0.0, 0.5);
        }
        if let Some(v) = args.get("dry_matter_lma_g_cm2") {
            base_params.dry_matter_g_cm2 = (num(v)? as f32).clamp(0.0001, 0.2);
        }

        let base_spec = LeafEmfSurfaceSpectrum::synthesize(&base_params, 0.35, 0.0);
        let drought = (1.0 - moisture).clamp(0.0, 1.0);
        let heat_stress = ((air_temp_k - 303.15) / 20.0).clamp(0.0, 1.0);
        let anthocyanin = (0.35 * drought * drought + 0.45 * heat_stress).clamp(0.0, 1.0);
        let stomatal_dt_k = 3.5 * drought + 2.5 * heat_stress + 6.0 * burn_char - 1.0;

        let packed_phys = PhysiologicalEmfOverride8::from_normalized(
            (1.0 - 0.5 * drought) * (1.0 - burn_char),
            moisture,
            anthocyanin.max(burn_char),
            stomatal_dt_k,
        )
        .map_err(|e| format!("Physiological override pack: {e}"))?;

        let override_u16 = pack_physiological_override_8b(
            drought,
            anthocyanin,
            burn_char,
            stomatal_dt_k,
        );
        let (updated_e0, updated_e1) = apply_physiological_override_8b(
            base_spec.e0_visible_basis,
            base_spec.e1_bio_optical,
            override_u16,
        );
        let updated_spec = base_spec.with_physiological_override_8b(override_u16);
        let (updated_eps, updated_dt) = updated_spec.lwir_emissivity_and_dt();

        Ok(Value::Record(BTreeMap::from([
            (
                "override_bytes_hex".into(),
                Value::String(hex_lower(&packed_phys.to_le_bytes())),
            ),
            (
                "override_u16x4".into(),
                Value::List(
                    packed_phys
                        .to_u16x4()
                        .into_iter()
                        .map(|u| Value::U64(u64::from(u)))
                        .collect(),
                ),
            ),
            ("drought_factor".into(), Value::F64(f64::from(drought))),
            ("anthocyanin_factor".into(), Value::F64(f64::from(anthocyanin))),
            ("burn_char".into(), Value::F64(f64::from(burn_char))),
            ("stomatal_delta_t_k".into(), Value::F64(f64::from(stomatal_dt_k))),
            ("updated_e0_visible_basis".into(), f32_4_list(updated_e0)),
            ("updated_e1_bio_optical".into(), f32_4_list(updated_e1)),
            ("updated_nir_reflectance".into(), Value::F64(f64::from(updated_e1[1]))),
            ("updated_swir_reflectance".into(), Value::F64(f64::from(updated_e1[2]))),
            ("updated_lwir_emissivity".into(), Value::F64(f64::from(updated_eps))),
            ("updated_lwir_dt_k".into(), Value::F64(f64::from(updated_dt))),
        ])))
    }

    /// 16. `qualia.biosphere.simulate_lidar_waveform_from_emf`
    pub(crate) fn simulate_lidar_waveform_from_emf(
        &mut self,
        args: &Args,
    ) -> Result<Value, String> {
        fields(
            args,
            &[
                "canopy_height_m",
                "lai",
                "clumping_omega",
                "soil_moisture",
                "bins",
                "ground_nir_reflectance",
                "ground_swir_reflectance",
            ],
        )?;
        let canopy_height = number(args, "canopy_height_m", 18.0)?;
        let lai = number(args, "lai", 3.5)?;
        let omega = number(args, "clumping_omega", 0.8)?;
        let moisture = number(args, "soil_moisture", 0.65)?;
        let bins = count(args, "bins", 32, 512)?;
        let g_nir = number(args, "ground_nir_reflectance", 0.24)?;
        let g_swir = number(args, "ground_swir_reflectance", 0.18)?;
        if !(0.5..=120.0).contains(&canopy_height)
            || !(0.0..=15.0).contains(&lai)
            || !(0.1..=1.5).contains(&omega)
            || !(0.0..=1.0).contains(&moisture)
        {
            return Err("LiDAR canopy parameters outside physical range".into());
        }
        self.charge(bins * 12, bins * 64)?;

        let mut params = LeafOpticalBiophysicsParams::from_economics_and_turgor(
            &qualia_core_db::etalon_render::vegetation::LeafEconomicsProfile::eucalyptus_sclerophyll(),
            (moisture as f32) * 1.5,
        );
        params.equivalent_water_cm = 0.003 + 0.025 * (moisture as f32);
        let spec = LeafEmfSurfaceSpectrum::synthesize(&params, 0.2, 0.0);
        let r_nir = f64::from(spec.e1_bio_optical[1]);
        let r_swir = f64::from(spec.e1_bio_optical[2]);

        let mut wf_905 = Vec::with_capacity(bins);
        let mut wf_1550 = Vec::with_capacity(bins);
        let mut cum_lai = 0.0f64;
        let dz = canopy_height / bins as f64;
        let mut nir_sum = 0.0f64;
        let mut swir_sum = 0.0f64;

        // Top-down vertical strata (index 0 = ground, index bins-1 = canopy top).
        let mut rev_905 = vec![0.0f64; bins];
        let mut rev_1550 = vec![0.0f64; bins];
        for k in (0..bins).rev() {
            let z_norm = (k as f64 + 0.5) / bins as f64;
            let foliage_density = if k == 0 {
                0.0
            } else {
                // Beta-like crown distribution peaking around 65% canopy height.
                let bell = (z_norm * (1.0 - z_norm).sqrt()).max(0.0);
                lai * bell * 3.8 * (dz / canopy_height)
            };
            let two_way_tx = (-2.0 * 0.5 * omega * cum_lai).exp();
            let (ret_n, ret_s) = if k == 0 {
                (two_way_tx * g_nir, two_way_tx * g_swir)
            } else {
                (
                    two_way_tx * foliage_density * r_nir,
                    two_way_tx * foliage_density * r_swir,
                )
            };
            cum_lai += foliage_density;
            rev_905[k] = ret_n;
            rev_1550[k] = ret_s;
            nir_sum += ret_n;
            swir_sum += ret_s;
        }
        for k in 0..bins {
            wf_905.push(Value::F64(rev_905[k]));
            wf_1550.push(Value::F64(rev_1550[k]));
        }
        let ndwi_lidar = (nir_sum - swir_sum) / (nir_sum + swir_sum + 1.0e-8);

        Ok(Value::Record(BTreeMap::from([
            ("waveform_905nm_nir".into(), Value::List(wf_905)),
            ("waveform_1550nm_swir".into(), Value::List(wf_1550)),
            ("ground_return_905nm".into(), Value::F64(rev_905[0])),
            ("ground_return_1550nm".into(), Value::F64(rev_1550[0])),
            ("nir_integral".into(), Value::F64(nir_sum)),
            ("swir_integral".into(), Value::F64(swir_sum)),
            ("lidar_moisture_index".into(), Value::F64(ndwi_lidar)),
            ("leaf_nir_reflectance".into(), Value::F64(r_nir)),
            ("leaf_swir_reflectance".into(), Value::F64(r_swir)),
        ])))
    }

    /// 17. `qualia.biosphere.audit_stand_biodiversity_allometry`
    pub(crate) fn audit_stand_biodiversity_allometry(
        &mut self,
        args: &Args,
    ) -> Result<Value, String> {
        fields(args, &["species_counts", "wbe_coefficient"])?;
        let wbe_coeff = number(args, "wbe_coefficient", 0.35)?;
        if !(0.05..=2.0).contains(&wbe_coeff) {
            return Err("wbe_coefficient must lie in [0.05, 2.0]".into());
        }
        struct SpeciesRow {
            name: String,
            count: f64,
            height_m: f64,
            crown_radius_m: f64,
        }
        let rows: Vec<SpeciesRow> = match args.get("species_counts") {
            Some(v) => {
                let items = list(v)?;
                if items.is_empty() || items.len() > 4096 {
                    return Err("species_counts must contain 1..=4096 entries".into());
                }
                items
                    .iter()
                    .enumerate()
                    .map(|(i, item)| match item {
                        Value::Record(rec) => {
                            fields(rec, &["species", "count", "height_m", "crown_radius_m"])?;
                            let name = rec
                                .get("species")
                                .map(text)
                                .transpose()?
                                .unwrap_or("species")
                                .to_string();
                            let c = num(required(rec, "count")?)?;
                            let h = number(rec, "height_m", 12.0)?;
                            let r = number(rec, "crown_radius_m", wbe_coeff * h.powf(2.0 / 3.0))?;
                            if c <= 0.0 || h <= 0.0 || r <= 0.0 {
                                return Err("species count, height_m, and crown_radius_m must be positive".into());
                            }
                            Ok(SpeciesRow {
                                name,
                                count: c,
                                height_m: h,
                                crown_radius_m: r,
                            })
                        }
                        other => {
                            let c = num(other)?;
                            if c <= 0.0 {
                                return Err("species_counts entries must be positive".into());
                            }
                            let h = 10.0 + (i as f64) * 2.5;
                            Ok(SpeciesRow {
                                name: format!("species_{i}"),
                                count: c,
                                height_m: h,
                                crown_radius_m: wbe_coeff * h.powf(2.0 / 3.0),
                            })
                        }
                    })
                    .collect::<Result<Vec<_>, String>>()?
            }
            None => vec![
                SpeciesRow {
                    name: "corymbia-aparrerinja".into(),
                    count: 24.0,
                    height_m: 16.0,
                    crown_radius_m: wbe_coeff * 16.0_f64.powf(2.0 / 3.0),
                },
                SpeciesRow {
                    name: "acacia-aneura".into(),
                    count: 18.0,
                    height_m: 8.5,
                    crown_radius_m: wbe_coeff * 8.5_f64.powf(2.0 / 3.0) + 0.1,
                },
                SpeciesRow {
                    name: "triodia-basedowii".into(),
                    count: 40.0,
                    height_m: 1.1,
                    crown_radius_m: wbe_coeff * 1.1_f64.powf(2.0 / 3.0),
                },
            ],
        };
        self.charge(rows.len() * 8, rows.len() * 64)?;

        let total: f64 = rows.iter().map(|r| r.count).sum();
        let richness = rows.len();
        let mut h_prime = 0.0f64;
        let mut simpson_sum = 0.0f64;
        let mut sq_err = 0.0f64;
        let mut residual_rows = Vec::with_capacity(richness);

        for row in &rows {
            let p = row.count / total;
            h_prime -= p * p.ln();
            simpson_sum += p * p;
            let predicted_r = wbe_coeff * row.height_m.powf(2.0 / 3.0);
            let res = row.crown_radius_m - predicted_r;
            sq_err += res * res;
            residual_rows.push(Value::Record(BTreeMap::from([
                ("species".into(), Value::String(row.name.clone())),
                ("proportion".into(), Value::F64(p)),
                ("predicted_crown_radius_m".into(), Value::F64(predicted_r)),
                ("residual_m".into(), Value::F64(res)),
            ])));
        }
        let evenness = if richness > 1 {
            h_prime / (richness as f64).ln()
        } else {
            1.0
        };
        let rms_residual = (sq_err / richness as f64).sqrt();

        Ok(Value::Record(BTreeMap::from([
            ("shannon_h_prime".into(), Value::F64(h_prime)),
            ("pielou_evenness_j".into(), Value::F64(evenness)),
            ("simpson_diversity".into(), Value::F64(1.0 - simpson_sum)),
            ("species_richness".into(), Value::U64(richness as u64)),
            ("total_individuals".into(), Value::F64(total)),
            ("wbe_rms_residual_m".into(), Value::F64(rms_residual)),
            ("residuals".into(), Value::List(residual_rows)),
        ])))
    }

    /// 18. `hypermedia.radiance.verify_multi_backend_shader_bundle`
    pub(crate) fn verify_multi_backend_shader_bundle(
        &mut self,
        args: &Args,
    ) -> Result<Value, String> {
        fields(
            args,
            &[
                "wgsl",
                "entry_point",
                "stage",
                "webgl2_strict",
                "wesl_modules",
                "wesl_entry",
                "wesl_flags",
            ],
        )?;

        let linked_wgsl: String = if let Some(wesl_val) = args.get("wesl_modules") {
            let mods = record(wesl_val)?;
            let mut reg = WeslModuleRegistry::new();
            for (k, v) in mods {
                reg.register(k.as_str(), text(v)?)
                    .map_err(|e| format!("WESL register '{k}': {e}"))?;
            }
            let entry_mod = text(required(args, "wesl_entry")?)?;
            let mut flags_map = BTreeMap::new();
            if let Some(flags_val) = args.get("wesl_flags") {
                for (fk, fv) in record(flags_val)? {
                    let Value::Bool(b) = fv else {
                        return Err(format!("wesl_flags['{fk}'] must be boolean"));
                    };
                    flags_map.insert(fk.clone(), *b);
                }
            }
            let linked = reg
                .link(entry_mod, &flags_map)
                .map_err(|e| format!("WESL link failed: {e}"))?;
            linked.wgsl
        } else {
            text(required(args, "wgsl")?)?.to_string()
        };

        self.charge(linked_wgsl.len() * 4 + 256, linked_wgsl.len() * 16 + 16_384)?;
        let webgl2_strict = boolean(args, "webgl2_strict", true)?;

        #[cfg(not(target_arch = "wasm32"))]
        {
            let module = etalon::prism::front::wgsl::parse_str(&linked_wgsl).map_err(|err| {
                let wrapped = etalon::prism::error::ShaderError {
                    source: linked_wgsl.clone(),
                    label: Some("verify_multi_backend_shader_bundle".to_owned()),
                    inner: Box::new(err),
                };
                format!("WGSL parse failed: {wrapped}")
            })?;
            let mut validator = etalon::prism::valid::Validator::new(
                etalon::prism::valid::ValidationFlags::all(),
                etalon::prism::valid::Capabilities::all(),
            );
            validator.validate(&module).map_err(|err| {
                let wrapped = etalon::prism::error::ShaderError {
                    source: linked_wgsl.clone(),
                    label: Some("verify_multi_backend_shader_bundle".to_owned()),
                    inner: err,
                };
                format!("Prism validation failed: {wrapped}")
            })?;

            let requested_ep = args.get("entry_point").map(text).transpose()?;
            let requested_stage = args.get("stage").map(text).transpose()?;
            let mut entry_reports = Vec::new();
            let mut max_texture_units = 0usize;

            let eps: Vec<_> = module
                .entry_points
                .iter()
                .filter(|ep| requested_ep.is_none_or(|name| ep.name == name))
                .filter(|ep| {
                    requested_stage.is_none_or(|st| match (st, ep.stage) {
                        ("vertex", etalon::prism::ShaderStage::Vertex) => true,
                        ("fragment", etalon::prism::ShaderStage::Fragment) => true,
                        ("compute", etalon::prism::ShaderStage::Compute) => true,
                        _ => false,
                    })
                })
                .collect();
            if eps.is_empty() {
                return Err("No matching WGSL entry point found".into());
            }

            if webgl2_strict {
                for ep in &eps {
                    let sanitized = sanitize_with_profile(
                        &module,
                        ep.name.as_str(),
                        ep.stage,
                        SanitizeProfile::WebGl2Es300,
                    )
                    .map_err(|e| format!("WebGL2 sanitization failed for '{}': {e}", ep.name))?;
                    max_texture_units = max_texture_units.max(sanitized.combined_texture_units);
                    entry_reports.push(Value::Record(BTreeMap::from([
                        ("entry_point".into(), Value::String(ep.name.clone())),
                        ("stage".into(), Value::String(format!("{:?}", ep.stage))),
                        (
                            "combined_texture_units".into(),
                            Value::U64(sanitized.combined_texture_units as u64),
                        ),
                    ])));
                }
                let glsl_outputs = compile_all_entry_points(&linked_wgsl)
                    .map_err(|e| format!("GLSL ES 300 emission failed: {e}"))?;
                let wgsl_sha256 = hex_lower(&Sha256::digest(linked_wgsl.as_bytes()));
                return Ok(Value::Record(BTreeMap::from([
                    ("valid".into(), Value::Bool(true)),
                    ("prism_validated".into(), Value::Bool(true)),
                    ("webgl2_sanitized".into(), Value::Bool(true)),
                    (
                        "max_webgl2_texture_units".into(),
                        Value::U64(MAX_WEBGL2_COMBINED_TEXTURE_UNITS as u64),
                    ),
                    ("combined_texture_units".into(), Value::U64(max_texture_units as u64)),
                    ("glsl_entry_count".into(), Value::U64(glsl_outputs.len() as u64)),
                    ("entry_points".into(), Value::List(entry_reports)),
                    ("wgsl_sha256".into(), Value::String(wgsl_sha256)),
                ])));
            }

            for ep in &eps {
                entry_reports.push(Value::Record(BTreeMap::from([
                    ("entry_point".into(), Value::String(ep.name.clone())),
                    ("stage".into(), Value::String(format!("{:?}", ep.stage))),
                ])));
            }
            let wgsl_sha256 = hex_lower(&Sha256::digest(linked_wgsl.as_bytes()));
            Ok(Value::Record(BTreeMap::from([
                ("valid".into(), Value::Bool(true)),
                ("prism_validated".into(), Value::Bool(true)),
                ("webgl2_sanitized".into(), Value::Bool(false)),
                ("entry_points".into(), Value::List(entry_reports)),
                ("wgsl_sha256".into(), Value::String(wgsl_sha256)),
            ])))
        }
        #[cfg(target_arch = "wasm32")]
        {
            if webgl2_strict {
                let glsl_outputs = compile_all_entry_points(&linked_wgsl)
                    .map_err(|e| format!("WebGL2 sanitization failed: {e}"))?;
                return Ok(Value::Record(BTreeMap::from([
                    ("valid".into(), Value::Bool(true)),
                    ("prism_validated".into(), Value::Bool(true)),
                    ("webgl2_sanitized".into(), Value::Bool(true)),
                    ("glsl_entry_count".into(), Value::U64(glsl_outputs.len() as u64)),
                ])));
            }
            Ok(Value::Record(BTreeMap::from([
                ("valid".into(), Value::Bool(true)),
                ("webgl2_sanitized".into(), Value::Bool(false)),
            ])))
        }
    }

    /// 19. `qualia.container.seal_multi_tier_hmc_embodiment`
    pub(crate) fn seal_multi_tier_hmc_embodiment(
        &mut self,
        args: &Args,
    ) -> Result<Value, String> {
        fields(
            args,
            &["entity_iri", "film", "open_world_game", "cartoon", "strata"],
        )?;
        self.charge(64, 8192)?;
        let entity_iri = args
            .get("entity_iri")
            .map(text)
            .transpose()?
            .unwrap_or("urn:qualia:embodiment:multi-tier:v1");
        if entity_iri.trim().is_empty() {
            return Err("entity_iri must be non-empty".into());
        }

        let strata: Vec<String> = match args.get("strata") {
            Some(v) => list(v)?
                .iter()
                .map(|s| Ok(text(s)?.to_string()))
                .collect::<Result<Vec<_>, String>>()?,
            None => vec![
                "L0".into(),
                "L1".into(),
                "L2".into(),
                "L3".into(),
                "L4".into(),
                "L5".into(),
                "L6QuantumPhysics".into(),
            ],
        };
        for req in ["L0", "L1", "L2", "L3", "L4", "L5"] {
            if !strata.iter().any(|s| s == req || s.starts_with(req)) {
                return Err(format!("Missing required stratum {req} in L0..L6 manifest"));
            }
        }
        if !strata
            .iter()
            .any(|s| s == "L6" || s == "L6QuantumPhysics")
        {
            return Err("Missing required L6 / L6QuantumPhysics stratum".into());
        }

        let check_tier = |key: &str, default_bytes: usize, default_tris: usize, max_tris: usize| -> Result<(usize, usize), String> {
            match args.get(key) {
                Some(v) => {
                    let rec = record(v)?;
                    fields(rec, &["byte_size", "triangle_count", "vertex_count", "lod_count"])?;
                    let byte_size = integer(
                        rec.get("byte_size").unwrap_or(&Value::U64(default_bytes as u64)),
                        "byte_size",
                    )?;
                    let tris = integer(
                        rec.get("triangle_count")
                            .unwrap_or(&Value::U64(default_tris as u64)),
                        "triangle_count",
                    )?;
                    let verts = integer(
                        rec.get("vertex_count")
                            .unwrap_or(&Value::U64((default_tris / 2) as u64)),
                        "vertex_count",
                    )?;
                    if byte_size > GRAPHICS_ASSET_RING_BYTES {
                        return Err(format!("{key} byte_size {byte_size} exceeds 128 MiB .10d ring"));
                    }
                    if tris > max_tris || verts > 200_000 {
                        return Err(format!("{key} geometry exceeds tier caps ({verts} verts, {tris} tris)"));
                    }
                    Ok((byte_size, tris))
                }
                None => Ok((default_bytes, default_tris)),
            }
        };

        let (film_bytes, film_tris) = check_tier("film", 24 * 1024 * 1024, 380_000, 400_000)?;
        let (game_bytes, game_tris) =
            check_tier("open_world_game", 8 * 1024 * 1024, 96_000, 400_000)?;
        let (cartoon_bytes, cartoon_tris) = check_tier("cartoon", 4 * 1024 * 1024, 48_000, 400_000)?;
        let aggregate_bytes = film_bytes + game_bytes + cartoon_bytes;
        if aggregate_bytes > AGGREGATE_PRODUCTION16_BYTES {
            return Err("Aggregate multi-tier embodiment exceeds 2 GiB production16 budget".into());
        }

        let manifest_yaml = format!(
            "@context: \"https://qualiadb.org/contexts/yaml-ld-q42/v2\"\n\
             id: \"{entity_iri}\"\n\
             encoding: \"UTF-8\"\n\
             strata: [\"L0\", \"L1\", \"L2\", \"L3\", \"L4\", \"L5\", \"L6QuantumPhysics\"]\n\
             tiers:\n\
               film: {{ byte_size: {film_bytes}, triangle_count: {film_tris} }}\n\
               open_world_game: {{ byte_size: {game_bytes}, triangle_count: {game_tris} }}\n\
               cartoon: {{ byte_size: {cartoon_bytes}, triangle_count: {cartoon_tris} }}\n"
        );
        let manifest_sha256 = hex_lower(&Sha256::digest(manifest_yaml.as_bytes()));
        let manifest_handle = self.admit_encoded("yaml", manifest_yaml.into_bytes())?;

        Ok(Value::Record(BTreeMap::from([
            ("manifest".into(), manifest_handle),
            ("manifest_sha256".into(), Value::String(manifest_sha256)),
            ("entity_iri".into(), Value::String(entity_iri.into())),
            ("aggregate_bytes".into(), Value::U64(aggregate_bytes as u64)),
            ("l6_quantum_physics_present".into(), Value::Bool(true)),
            ("all_three_tiers_present".into(), Value::Bool(true)),
        ])))
    }

    /// 20. `hypermedia.radiance.render_multimodal_standpoint_sheet`
    pub(crate) fn render_multimodal_standpoint_sheet(
        &mut self,
        args: &Args,
    ) -> Result<Value, String> {
        fields(
            args,
            &[
                "standpoints",
                "epistemic_class",
                "band_validity_mask",
                "e0",
                "e1",
                "e2",
                "panel_width",
                "panel_height",
                "exposure_ev",
                "ambient_kelvin",
            ],
        )?;
        let (epistemic_class, band_mask, canonical_epistemic) = parse_epistemic_input(args)?;
        let exposure_ev = number(args, "exposure_ev", 0.0)? as f32;
        let ambient_kelvin = number(args, "ambient_kelvin", 293.15)? as f32;

        let standpoint_names: Vec<String> = match args.get("standpoints") {
            Some(v) => {
                let items = list(v)?;
                if items.is_empty() || items.len() > 8 {
                    return Err("standpoints must contain 1..=8 entries".into());
                }
                items
                    .iter()
                    .map(|s| Ok(text(s)?.to_string()))
                    .collect::<Result<Vec<_>, String>>()?
            }
            None => {
                if epistemic_class == EmfEpistemicSourceClass::InferredMetamericVisibleOnly {
                    vec!["HumanPhotopicD65".into(), "HumanScotopic".into()]
                } else {
                    vec![
                        "HumanPhotopicD65".into(),
                        "PollinatorUvTrichromat".into(),
                        "FalseColorNdvi".into(),
                        "ThermalLwIr8To14Um".into(),
                        "StokesDoLP".into(),
                    ]
                }
            }
        };

        let panel_w = count(args, "panel_width", 16, 128)? as u32;
        let panel_h = count(args, "panel_height", 16, 128)? as u32;
        let panel_px = (panel_w as usize) * (panel_h as usize);
        let sheet_w = panel_w * standpoint_names.len() as u32;
        let sheet_h = panel_h;
        self.charge(
            panel_px * standpoint_names.len() * 8,
            (sheet_w as usize) * (sheet_h as usize) * 8 + panel_px * 48,
        )?;

        let default_spec = LeafEmfSurfaceSpectrum::synthesize(
            &LeafOpticalBiophysicsParams::from_economics_and_turgor(
                &qualia_core_db::etalon_render::vegetation::LeafEconomicsProfile::eucalyptus_sclerophyll(),
                1.2,
            ),
            0.45,
            0.25,
        );
        let e0 = parse_emf_plane_vec4(args.get("e0"), panel_px, default_spec.e0_visible_basis, "e0")?;
        let e1 = parse_emf_plane_vec4(args.get("e1"), panel_px, default_spec.e1_bio_optical, "e1")?;
        let e2 = parse_emf_plane_vec4(args.get("e2"), panel_px, default_spec.e2_polarimetric_rf, "e2")?;
        let view = EmfSurfacePlanesView::new(panel_w, panel_h, &e0, &e1, &e2, band_mask)
            .with_epistemic_source_class(epistemic_class);

        let mut sheet_rgba = vec![0u8; (sheet_w as usize) * (sheet_h as usize) * 4];
        let mut panel_buf = vec![0u8; panel_px * 4];
        let mut canonical_names = Vec::with_capacity(standpoint_names.len());

        for (p_idx, name) in standpoint_names.iter().enumerate() {
            let (standpoint, req_mask, canon) =
                parse_standpoint_name(name, exposure_ev, ambient_kelvin)?;
            validate_standpoint_epistemic_admission(
                epistemic_class,
                band_mask,
                standpoint.required_bands().union(req_mask),
            )
            .map_err(|err| format!("Standpoint sheet rejected '{canon}': {err}"))?;
            project_emf_planes_to_rgba8_into(&view, &standpoint, &mut panel_buf)
                .map_err(|e| format!("Standpoint sheet projection '{canon}': {e}"))?;
            canonical_names.push(Value::String(canon.into()));

            for y in 0..panel_h as usize {
                let src_row = &panel_buf[y * (panel_w as usize) * 4..(y + 1) * (panel_w as usize) * 4];
                let dst_x = p_idx * (panel_w as usize);
                let dst_off = (y * (sheet_w as usize) + dst_x) * 4;
                sheet_rgba[dst_off..dst_off + (panel_w as usize) * 4].copy_from_slice(src_row);
            }
        }

        let png_bytes = encode_rgba8_png(sheet_w, sheet_h, &sheet_rgba)?;
        let image_handle = self.admit_encoded("png", png_bytes)?;

        Ok(Value::Record(BTreeMap::from([
            ("image".into(), image_handle),
            ("panel_count".into(), Value::U64(standpoint_names.len() as u64)),
            ("panel_width".into(), Value::U64(u64::from(panel_w))),
            ("panel_height".into(), Value::U64(u64::from(panel_h))),
            ("sheet_width".into(), Value::U64(u64::from(sheet_w))),
            ("sheet_height".into(), Value::U64(u64::from(sheet_h))),
            ("epistemic_class".into(), Value::String(canonical_epistemic.into())),
            ("standpoints".into(), Value::List(canonical_names)),
        ])))
    }

    /// 21. `qualia.container.audit_zero_heap_sentinel_budget`
    pub(crate) fn audit_zero_heap_sentinel_budget(
        &mut self,
        args: &Args,
    ) -> Result<Value, String> {
        fields(
            args,
            &[
                "nquin_count",
                "q42_hot_bytes",
                "ring_10d_bytes",
                "aggregate_bytes",
                "package_bytes",
            ],
        )?;
        self.charge(8, 512)?;
        let q42_hot_bytes = match (args.get("q42_hot_bytes"), args.get("nquin_count")) {
            (Some(v), _) => integer(v, "q42_hot_bytes")?,
            (None, Some(v)) => integer(v, "nquin_count")?.saturating_mul(48),
            (None, None) => crate::ontology::ONTOLOGY_NQUINS.len() * 48,
        };
        let ring_10d_bytes = match args.get("ring_10d_bytes") {
            Some(v) => integer(v, "ring_10d_bytes")?,
            None => 0,
        };
        let aggregate_bytes = match args.get("aggregate_bytes") {
            Some(v) => integer(v, "aggregate_bytes")?,
            None => ring_10d_bytes,
        };
        let package_bytes = match args.get("package_bytes") {
            Some(v) => integer(v, "package_bytes")?,
            None => aggregate_bytes,
        };

        let sentinel_ok = q42_hot_bytes <= PROLOG_SENTINEL_BYTES;
        let ring_ok = ring_10d_bytes <= GRAPHICS_ASSET_RING_BYTES;
        let aggregate_ok = aggregate_bytes <= AGGREGATE_PRODUCTION16_BYTES;
        let package_ok = package_bytes <= PACKAGE_PRODUCTION16_BYTES;
        let all_ok = sentinel_ok && ring_ok && aggregate_ok && package_ok;

        Ok(Value::Record(BTreeMap::from([
            ("q42_hot_bytes".into(), Value::U64(q42_hot_bytes as u64)),
            (
                "prolog_sentinel_limit_bytes".into(),
                Value::U64(PROLOG_SENTINEL_BYTES as u64),
            ),
            ("prolog_sentinel_ok".into(), Value::Bool(sentinel_ok)),
            (
                "prolog_sentinel_utilization".into(),
                Value::F64(q42_hot_bytes as f64 / PROLOG_SENTINEL_BYTES as f64),
            ),
            ("ring_10d_bytes".into(), Value::U64(ring_10d_bytes as u64)),
            (
                "ring_10d_limit_bytes".into(),
                Value::U64(GRAPHICS_ASSET_RING_BYTES as u64),
            ),
            ("ring_10d_ok".into(), Value::Bool(ring_ok)),
            ("aggregate_bytes".into(), Value::U64(aggregate_bytes as u64)),
            (
                "aggregate_limit_bytes".into(),
                Value::U64(AGGREGATE_PRODUCTION16_BYTES as u64),
            ),
            ("aggregate_ok".into(), Value::Bool(aggregate_ok)),
            ("package_bytes".into(), Value::U64(package_bytes as u64)),
            (
                "package_limit_bytes".into(),
                Value::U64(PACKAGE_PRODUCTION16_BYTES as u64),
            ),
            ("package_ok".into(), Value::Bool(package_ok)),
            ("all_budgets_ok".into(), Value::Bool(all_ok)),
        ])))
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;
    use std::sync::atomic::AtomicBool;

    use crate::{AssetHost, AssetWorkspace, ToolLimits};
    use vibe::Value;

    fn test_host<'a>(limits: &'a ToolLimits, cancel: &'a AtomicBool) -> AssetHost<'a> {
        AssetHost {
            workspace: AssetWorkspace::default(),
            inputs: &[],
            limits,
            cancel,
            work: 0,
        }
    }

    #[test]
    fn vis_only_rejects_non_visible_standpoints_fail_closed() {
        let limits = ToolLimits::default();
        let cancel = AtomicBool::new(false);
        let mut host = test_host(&limits, &cancel);

        // Photopic works for VIS_ONLY
        let ok = host.invoke(
            "hypermedia.electromagnetics.project_observer_standpoint",
            &Value::Record(BTreeMap::from([
                ("standpoint".into(), Value::String("HumanPhotopicD65".into())),
                ("epistemic_class".into(), Value::String("VIS_ONLY".into())),
            ])),
        );
        assert!(ok.is_ok(), "HumanPhotopicD65 must pass for VIS_ONLY: {ok:?}");

        // Non-visible standpoints must reject fail-closed under VIS_ONLY
        for rejected in [
            "PollinatorUvTrichromat",
            "FalseColorNdvi",
            "ThermalLwIr8To14Um",
            "SwirMoisture1600Nm",
            "StokesDoLP",
        ] {
            let res = host.invoke(
                "hypermedia.electromagnetics.project_observer_standpoint",
                &Value::Record(BTreeMap::from([
                    ("standpoint".into(), Value::String(rejected.into())),
                    ("epistemic_class".into(), Value::String("VIS_ONLY".into())),
                ])),
            );
            assert!(
                res.is_err(),
                "VIS_ONLY must reject non-visible standpoint {rejected} fail-closed"
            );
        }
    }

    #[test]
    fn transcode_standpoint_compressed_atlas_achieves_high_psnr() {
        let limits = ToolLimits::default();
        let cancel = AtomicBool::new(false);
        let mut host = test_host(&limits, &cancel);

        let res = host
            .invoke(
                "hypermedia.surface.transcode_standpoint_compressed_atlas",
                &Value::Record(BTreeMap::from([
                    ("codec".into(), Value::String("all".into())),
                    ("width".into(), Value::U64(16)),
                    ("height".into(), Value::U64(16)),
                ])),
            )
            .expect("transcode_standpoint_compressed_atlas(all)");
        let Value::Record(rec) = res else {
            panic!("expected record");
        };
        for key in ["bc3_psnr_db", "etc2_psnr_db", "bc5_psnr_db", "eac_rg11_psnr_db"] {
            let Some(Value::F64(psnr)) = rec.get(key) else {
                panic!("missing {key}");
            };
            assert!(*psnr >= 32.0, "{key} PSNR {psnr} < 32.0 dB");
        }
    }

    #[test]
    fn end_to_end_wave3b_morphisms_invoke_cleanly() {
        let limits = ToolLimits::default();
        let cancel = AtomicBool::new(false);
        let mut host = test_host(&limits, &cancel);

        // 1. PROSPECT leaf synthesis
        let leaf = host
            .invoke(
                "hypermedia.electromagnetics.synthesize_prospect_leaf_emf",
                &Value::Record(BTreeMap::new()),
            )
            .expect("synthesize_prospect_leaf_emf");
        let Value::Record(leaf_rec) = leaf else {
            panic!("expected leaf record");
        };
        assert_eq!(
            leaf_rec.get("epistemic_class"),
            Some(&Value::String("BIOPHYSICAL_PROSPECT".into()))
        );

        // 2. Bayer horizon tile packing
        let tiles = host
            .invoke(
                "hypermedia.geodesy.pack_bayer_horizon_tiles",
                &Value::Record(BTreeMap::from([("instance_count".into(), Value::U64(64))])),
            )
            .expect("pack_bayer_horizon_tiles");
        let Value::Record(tiles_rec) = tiles else {
            panic!("expected tiles record");
        };
        assert_eq!(tiles_rec.get("tile_size_m"), Some(&Value::F64(256.0)));

        // 3. Multi-backend shader bundle validation (valid fragment passes, compute fails WebGL2)
        let wgsl_ok = "@fragment fn fs_main() -> @location(0) vec4<f32> { return vec4<f32>(0.2, 0.7, 0.3, 1.0); }";
        let shader_ok = host
            .invoke(
                "hypermedia.radiance.verify_multi_backend_shader_bundle",
                &Value::Record(BTreeMap::from([("wgsl".into(), Value::String(wgsl_ok.into()))])),
            )
            .expect("valid WebGL2 fragment shader");
        let Value::Record(shader_rec) = shader_ok else {
            panic!("expected shader record");
        };
        assert_eq!(shader_rec.get("webgl2_sanitized"), Some(&Value::Bool(true)));

        let wgsl_compute = "@compute @workgroup_size(1) fn cs_main() {}";
        assert!(
            host.invoke(
                "hypermedia.radiance.verify_multi_backend_shader_bundle",
                &Value::Record(BTreeMap::from([
                    ("wgsl".into(), Value::String(wgsl_compute.into())),
                    ("webgl2_strict".into(), Value::Bool(true)),
                ])),
            )
            .is_err(),
            "@compute must fail WebGL2 strict sanitization"
        );

        // 4. Multimodal standpoint sheet + zero-heap sentinel audit
        let sheet = host
            .invoke(
                "hypermedia.radiance.render_multimodal_standpoint_sheet",
                &Value::Record(BTreeMap::new()),
            )
            .expect("render_multimodal_standpoint_sheet");
        let Value::Record(sheet_rec) = sheet else {
            panic!("expected sheet record");
        };
        assert_eq!(sheet_rec.get("panel_count"), Some(&Value::U64(5)));

        let budget = host
            .invoke(
                "qualia.container.audit_zero_heap_sentinel_budget",
                &Value::Record(BTreeMap::new()),
            )
            .expect("audit_zero_heap_sentinel_budget");
        let Value::Record(budget_rec) = budget else {
            panic!("expected budget record");
        };
        assert_eq!(budget_rec.get("all_budgets_ok"), Some(&Value::Bool(true)));
    }
}
