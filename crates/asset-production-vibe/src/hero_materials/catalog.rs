//! WP-SOTA-19 Phase 2 — Ecopunk 32-Material Hero Library Loader & Fail-Closed Validator.
//!
//! Parses all 7 family JSON catalogs (`materials/families/*.json`), the SVT/DAG + `.qac`
//! profile catalog (`materials/procedural_dag_and_qac_profiles.q42.yaml`), and the Phase 3
//! Reference Vertical Slice descriptor (`vertical_slice/phase3_reference_vertical_slice.q42.yaml`),
//! enforcing all `Matter64Record`, 8-band `BROADBAND_SOLAR_THERMAL`, Kirchhoff parity,
//! `PC-PAYDOWN-1.0` ODRL, `M0–M3` maturity, and v1.9 anti-dissociative nomenclature gates.
//!
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

use super::yaml_lite::parse_q42_yaml;
use crate::surface_procedural_and_bake::svt_dag_recipe::{DagNodeSpec, MaterialDagRecipe};
use qualia_core_db::bundle::{
    CommonsMaturityTier, MeronymyLink, OntologicalEntityRecord, WaveTransductionLink,
    WavebandCoverageDescriptor, WavebandDomain,
};
use qualia_core_db::container_10d::{
    EmfWaveState, Matter64Record, SpectralOpticalBands, WavebandProfile,
};
use serde_json::{Map, Value as JsonValue};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

/// Minimum calibrated hero materials required by `WP-SOTA-19`.
pub const MIN_HERO_MATERIALS: usize = 30;
/// Strict fail-closed Kirchhoff parity tolerance `|eps_lwir - alpha_7|`.
pub const KIRCHHOFF_PARITY_TOLERANCE: f32 = 1.0e-4;
/// Canonical 7 family JSON files shipped by Ecopunk.
pub const DEFAULT_ECOPUNK_FAMILIES: &[&str] = &[
    "barks",
    "lithology_stone",
    "litter_soil",
    "foliage_flora",
    "water_ice",
    "timber_natural_fibers",
    "architectural_glass_metals",
];
const NATURAL_ONLY_FAMILIES: &[&str] = &[
    "barks",
    "lithology_stone",
    "litter_soil",
    "foliage_flora",
    "water_ice",
];

/// MAT5 optical BSDF layer parameters extracted from each hero material.
#[derive(Debug, Clone, PartialEq)]
pub struct Mat5LayerParams {
    pub base_roughness: f32,
    pub base_metallic: f32,
    pub clearcoat_weight: f32,
    pub clearcoat_roughness: f32,
    pub clearcoat_ior: f32,
    pub subsurface_weight: f32,
    pub subsurface_radius_rgb: [f32; 3],
    pub subsurface_anisotropy: f32,
    pub sheen_color: [f32; 3],
    pub sheen_roughness: f32,
    pub anisotropy_strength: f32,
    pub anisotropy_rotation: f32,
    pub transmission_weight: f32,
    pub ior: f32,
    pub attenuation_color: [f32; 3],
    pub attenuation_distance: f32,
    pub thin_walled: bool,
    pub thin_film_nm: f32,
    pub height_scale: f32,
    pub detail_scale_m: f32,
    pub detail_normal_strength: f32,
    pub detail_roughness_strength: f32,
    pub normal_alpha_height: bool,
    pub occlusion_red_height: bool,
}

/// Honest `M0–M3` commons maturity & provenance metadata.
#[derive(Debug, Clone, PartialEq)]
pub struct CommonsMaturityMetadata {
    pub maturity_tier: CommonsMaturityTier,
    pub attested_solely_by_probabilistic_agent: bool,
    pub uses_legacy_hex_color_fallback: bool,
    pub empirical_citations: Vec<String>,
}

/// Canonical `mediaprophet/license` `PC-PAYDOWN-1.0` ODRL metadata.
#[derive(Debug, Clone, PartialEq)]
pub struct OdrlPaydownMetadata {
    pub licence_class: String,
    pub perpetual_fees_prohibited: bool,
    pub free_for_natural_persons: bool,
    pub odrl_policy_iri: String,
    pub prov_was_attributed_to: String,
}

/// Per-tier SVT target budget (`H0`, `H1`, `H3`, `H5`).
#[derive(Debug, Clone, PartialEq)]
pub struct SvtTierBudget {
    pub tier: String,
    pub target_px: u32,
    pub tiles_total: u32,
    pub resident_tile_slots: u32,
    pub vram_budget_mib: f64,
    pub transcode_target: String,
}

/// Calibrated `.qac` aero-acoustic & mechanical modal flutter profile.
#[derive(Debug, Clone, PartialEq)]
pub struct QacAcousticProfile {
    pub wave_domain: String,
    pub static_audio_loop_prohibited: bool,
    pub zero_cpu_readback_required: bool,
    pub transduction_predicate: String,
    pub source_driver_uri: String,
    pub target_qac_stream_uri: String,
    pub excitation_mechanism: String,
    pub fundamental_hz: f64,
    pub formant_bands_hz: Vec<f64>,
    pub q_factors: Vec<f64>,
    pub kinetic_energy_to_spl_gain: f64,
    pub damping_loss_factor_ref: f32,
    pub wind_coupled: bool,
    pub strouhal_number: f64,
    pub flutter_onset_wind_m_s: f64,
}

/// Combined SVT procedural DAG tier ladder + `.qac` acoustic profile for a hero material.
#[derive(Debug, Clone, PartialEq)]
pub struct DagQacProfile {
    pub material_id: String,
    pub tile_px: u32,
    pub gutter_px: u32,
    pub master_height_normal_format: String,
    pub streaming_pyramid_format: String,
    pub master_sha256_immutable: bool,
    pub tier_budgets: Vec<SvtTierBudget>,
    pub qac_acoustic_profile: QacAcousticProfile,
}

/// One validated hero material record from the Ecopunk catalog.
#[derive(Debug, Clone)]
pub struct HeroMaterialEntry {
    pub material_id: String,
    pub did: String,
    pub numeric_matter_id: u32,
    pub display_name: String,
    pub family: String,
    pub entity_domain: String,
    pub summary: String,
    pub matter64: Matter64Record,
    pub optical_bands: SpectralOpticalBands,
    pub initial_wave: EmfWaveState,
    pub mat5: Mat5LayerParams,
    pub dag_recipe: MaterialDagRecipe,
    pub maturity: CommonsMaturityMetadata,
    pub licensing_odrl: OdrlPaydownMetadata,
    pub dag_qac_profile: DagQacProfile,
}

/// Diameter-grouped Eucalyptus `STEM-E` cohort matching frozen 32-byte `CohortDescriptor`.
#[derive(Debug, Clone, PartialEq)]
pub struct VerticalSliceCohort {
    pub cohort_id: u32,
    pub cohort_name: String,
    pub q42_uri: String,
    pub instance_offset: u32,
    pub instance_count: u32,
    pub diameter_min_m: f32,
    pub diameter_max_m: f32,
    pub representative_diameter_m: f32,
    pub material_id: String,
    pub matter_id: u32,
    pub flexural_rigidity_ei_n_m2: f32,
    pub structural_damping: f32,
    pub flags: u32,
    pub semantic_instrument_uri: String,
}

/// One Black or White water-container / vehicle-panel assembly in the thermal benchmark.
#[derive(Debug, Clone, PartialEq)]
pub struct ThermalAssemblySpec {
    pub assembly_id: String,
    pub panel_material_id: String,
    pub fluid_material_id: String,
    pub panel_thickness_m: f32,
    pub panel_exposed_area_m2: f32,
    pub fluid_volume_m3: f32,
    pub h_internal_w_m2_k: f32,
}

/// Parsed & validated Phase 3 Reference Vertical Slice (`STEP` Characterized Place).
#[derive(Debug, Clone)]
pub struct Phase3VerticalSliceDescriptor {
    pub place_did: String,
    pub place_kind: String,
    pub title: String,
    pub licensing_odrl: OdrlPaydownMetadata,
    pub tree_did: String,
    pub taxon_scientific_name: String,
    pub foliar_material_id: String,
    pub cohorts: Vec<VerticalSliceCohort>,
    pub meronymy_links: Vec<MeronymyLink>,
    pub wind_field_did: String,
    pub wind_zero_cpu_readback: bool,
    pub qac_stream_uri: String,
    pub static_loop_prohibited: bool,
    pub benchmark_did: String,
    pub incident_solar_w_m2: f32,
    pub h_conv_still_w_m2_k: f32,
    pub h_conv_breeze_w_m2_k: f32,
    pub h_conv_gust_w_m2_k: f32,
    pub thermal_assemblies: Vec<ThermalAssemblySpec>,
    pub chronicle_did: String,
    pub maturity: CommonsMaturityMetadata,
    pub entities: Vec<OntologicalEntityRecord>,
    pub waveband_coverage: Vec<WavebandCoverageDescriptor>,
    pub transduction_links: Vec<WaveTransductionLink>,
}

/// Complete loaded & validated Ecopunk Hero Material Library + Phase 3 Vertical Slice.
#[derive(Debug, Clone)]
pub struct HeroMaterialCatalog {
    pub materials: Vec<HeroMaterialEntry>,
    pub by_id: BTreeMap<String, usize>,
    pub family_counts: BTreeMap<String, usize>,
    pub vertical_slice: Phase3VerticalSliceDescriptor,
}

impl HeroMaterialCatalog {
    pub fn get(&self, material_id: &str) -> Option<&HeroMaterialEntry> {
        self.by_id.get(material_id).map(|&idx| &self.materials[idx])
    }
}

/// Scan UTF-8 text against v1.9 anti-dissociative, human-rights & non-weaponized vocabulary rules.
pub fn scan_prohibited_vocabulary(text: &str, source_label: &str) -> Result<(), String> {
    let lower = text.to_ascii_lowercase();
    let checks: &[(&str, String)] = &[
        ("prohibited-governance-term", ["sov", "ereign"].concat()),
        ("legacy-3d-asset", ["3d ", "ass", "et"].concat()),
        ("legacy-3d-scene", ["3d ", "sce", "ne"].concat()),
        ("legacy-living-world", ["living ", "wo", "rld"].concat()),
        ("legacy-living-form", ["living ", "fo", "rm"].concat()),
        ("legacy-tf-term", ["true", "form"].concat()),
        ("prohibited-owl-eq", ["owl:same", "as"].concat()),
        ("prohibited-owl-top", ["owl:th", "ing"].concat()),
        ("legacy-dt-term", ["digital ", "tw", "in"].concat()),
        ("weaponized-ks-term", ["kill-swi", "tch"].concat()),
        ("weaponized-br-term", ["blast rad", "ius"].concat()),
        ("weaponized-zp-term", ["zombie pro", "cess"].concat()),
        ("weaponized-pl-term", ["pay", "load"].concat()),
    ];
    for (rule, needle) in checks {
        if lower.contains(needle.as_str()) {
            return Err(format!(
                "VOCAB-FIREWALL [{source_label}]: matched prohibited rule `{rule}`"
            ));
        }
    }
    Ok(())
}

fn req_obj<'a>(v: &'a JsonValue, ctx: &str) -> Result<&'a Map<String, JsonValue>, String> {
    v.as_object().ok_or_else(|| format!("{ctx}: expected JSON object"))
}

fn req_str(obj: &Map<String, JsonValue>, key: &str, ctx: &str) -> Result<String, String> {
    obj.get(key)
        .and_then(JsonValue::as_str)
        .map(str::to_string)
        .ok_or_else(|| format!("{ctx}: missing or non-string `{key}`"))
}

fn req_bool(obj: &Map<String, JsonValue>, key: &str, ctx: &str) -> Result<bool, String> {
    obj.get(key)
        .and_then(JsonValue::as_bool)
        .ok_or_else(|| format!("{ctx}: missing or non-bool `{key}`"))
}

fn req_f64(obj: &Map<String, JsonValue>, key: &str, ctx: &str) -> Result<f64, String> {
    let val = obj
        .get(key)
        .and_then(JsonValue::as_f64)
        .ok_or_else(|| format!("{ctx}: missing or non-numeric `{key}`"))?;
    if !val.is_finite() {
        return Err(format!("{ctx}: non-finite `{key}`"));
    }
    Ok(val)
}

pub(super) fn req_f32(obj: &Map<String, JsonValue>, key: &str, ctx: &str) -> Result<f32, String> {
    let raw = req_f64(obj, key, ctx)?;
    let val = raw as f32;
    if !val.is_finite() {
        return Err(format!("{ctx}: `{key}`={raw} overflows finite f32"));
    }
    Ok(val)
}

fn req_u32(obj: &Map<String, JsonValue>, key: &str, ctx: &str) -> Result<u32, String> {
    let raw = obj
        .get(key)
        .and_then(JsonValue::as_u64)
        .ok_or_else(|| format!("{ctx}: missing or non-u32 `{key}`"))?;
    u32::try_from(raw).map_err(|_| format!("{ctx}: `{key}`={raw} overflows u32"))
}

pub(super) fn req_f32_arr<const N: usize>(
    obj: &Map<String, JsonValue>,
    key: &str,
    ctx: &str,
) -> Result<[f32; N], String> {
    let arr = obj
        .get(key)
        .and_then(JsonValue::as_array)
        .ok_or_else(|| format!("{ctx}: missing or non-array `{key}`"))?;
    if arr.len() != N {
        return Err(format!("{ctx}: `{key}` expected length {N}, got {}", arr.len()));
    }
    let mut out = [0.0f32; N];
    for (i, item) in arr.iter().enumerate() {
        let v = item
            .as_f64()
            .ok_or_else(|| format!("{ctx}: `{key}[{i}]` must be numeric"))?;
        if !v.is_finite() {
            return Err(format!("{ctx}: `{key}[{i}]` is non-finite"));
        }
        let vf = v as f32;
        if !vf.is_finite() {
            return Err(format!("{ctx}: `{key}[{i}]`={v} overflows finite f32"));
        }
        out[i] = vf;
    }
    Ok(out)
}

fn parse_maturity_tier(tag: &str, ctx: &str) -> Result<CommonsMaturityTier, String> {
    match tag {
        "M0" => Ok(CommonsMaturityTier::M0AgentSeededProvisionalSketch),
        "M1" => Ok(CommonsMaturityTier::M1StructurallyAndCohortParameterized),
        "M2" => Ok(CommonsMaturityTier::M2PhysicsAndPhenomenonCoupled),
        "M3" => Ok(CommonsMaturityTier::M3SpecialistAndCommunityAttestedBenchmark),
        other => Err(format!("{ctx}: invalid maturity_tier `{other}` (expected M0..M3)")),
    }
}

fn parse_odrl(obj: &Map<String, JsonValue>, ctx: &str) -> Result<OdrlPaydownMetadata, String> {
    let o = req_obj(
        obj.get("licensing_odrl")
            .ok_or_else(|| format!("{ctx}: missing `licensing_odrl`"))?,
        &format!("{ctx}.licensing_odrl"),
    )?;
    let odrl_policy_iri = o
        .get("odrl:Policy")
        .or_else(|| o.get("odrl_policy_iri"))
        .and_then(JsonValue::as_str)
        .map(str::to_string)
        .unwrap_or_default();
    Ok(OdrlPaydownMetadata {
        licence_class: req_str(o, "licence_class", ctx)?,
        perpetual_fees_prohibited: req_bool(o, "perpetual_fees_prohibited", ctx)?,
        free_for_natural_persons: req_bool(o, "free_for_natural_persons", ctx)?,
        odrl_policy_iri,
        prov_was_attributed_to: req_str(o, "prov:wasAttributedTo", ctx)?,
    })
}

fn validate_odrl(odrl: &OdrlPaydownMetadata, ctx: &str) -> Result<(), String> {
    if odrl.licence_class != "PC-PAYDOWN-1.0" {
        return Err(format!(
            "{ctx}: licence_class must be `PC-PAYDOWN-1.0`, got `{}`",
            odrl.licence_class
        ));
    }
    if !odrl.perpetual_fees_prohibited {
        return Err(format!("{ctx}: perpetual_fees_prohibited must be true"));
    }
    if !odrl.free_for_natural_persons {
        return Err(format!("{ctx}: free_for_natural_persons must be true"));
    }
    if !odrl.odrl_policy_iri.starts_with("https://") {
        return Err(format!("{ctx}: odrl:Policy must be an HTTPS IRI"));
    }
    if odrl.prov_was_attributed_to.trim().is_empty() {
        return Err(format!("{ctx}: prov:wasAttributedTo must be non-empty"));
    }
    Ok(())
}

pub(super) fn parse_maturity_block(
    obj: &Map<String, JsonValue>,
    ctx: &str,
) -> Result<CommonsMaturityMetadata, String> {
    let tier = parse_maturity_tier(&req_str(obj, "maturity_tier", ctx)?, ctx)?;
    let citations = match obj.get("empirical_citations") {
        None => Vec::new(),
        Some(raw) => {
            let arr = raw
                .as_array()
                .ok_or_else(|| format!("{ctx}: `empirical_citations` must be a JSON array"))?;
            let mut out = Vec::with_capacity(arr.len());
            for (i, item) in arr.iter().enumerate() {
                let s = item.as_str().ok_or_else(|| {
                    format!("{ctx}: `empirical_citations[{i}]` must be a non-empty string")
                })?;
                if s.trim().is_empty() {
                    return Err(format!(
                        "{ctx}: `empirical_citations[{i}]` must be a non-empty string"
                    ));
                }
                out.push(s.to_string());
            }
            out
        }
    };
    Ok(CommonsMaturityMetadata {
        maturity_tier: tier,
        attested_solely_by_probabilistic_agent: req_bool(
            obj,
            "attested_solely_by_probabilistic_agent",
            ctx,
        )?,
        uses_legacy_hex_color_fallback: req_bool(obj, "uses_legacy_hex_color_fallback", ctx)?,
        empirical_citations: citations,
    })
}

fn validate_maturity(m: &CommonsMaturityMetadata, ctx: &str) -> Result<(), String> {
    let gated = matches!(
        m.maturity_tier,
        CommonsMaturityTier::M2PhysicsAndPhenomenonCoupled
            | CommonsMaturityTier::M3SpecialistAndCommunityAttestedBenchmark
    );
    if gated {
        if m.attested_solely_by_probabilistic_agent {
            return Err(format!(
                "{ctx}: M2/M3 fail-closed violation — attested_solely_by_probabilistic_agent is true"
            ));
        }
        if m.uses_legacy_hex_color_fallback {
            return Err(format!(
                "{ctx}: M2/M3 fail-closed violation — uses_legacy_hex_color_fallback is true"
            ));
        }
        if m.empirical_citations.is_empty()
            || m.empirical_citations.iter().any(|c| c.trim().is_empty())
        {
            return Err(format!(
                "{ctx}: M2/M3 fail-closed violation — empirical_citations must be non-empty"
            ));
        }
    }
    Ok(())
}

/// Convert an Ecopunk `procedural_dag_recipe` JSON object into a validated canonical
/// [`MaterialDagRecipe`] anchored to the material's emergent spectral linear RGB.
fn parse_adapted_dag_recipe(
    dag_val: &JsonValue,
    visible_linear_rgb: [f32; 3],
    ctx: &str,
) -> Result<MaterialDagRecipe, String> {
    let obj = req_obj(dag_val, &format!("{ctx}.procedural_dag_recipe"))?;
    let schema = req_str(obj, "schema", ctx)?;
    let seed = req_u32(obj, "seed", ctx)?;
    let raw_conv = req_str(obj, "normal_convention", ctx)?.to_ascii_lowercase();
    let normal_convention = match raw_conv.as_str() {
        "opengl" | "opengl_y_up" => "opengl".to_string(),
        "directx" | "directx_y_down" => "directx".to_string(),
        other => {
            return Err(format!(
                "{ctx}: unsupported normal_convention `{other}` (expected opengl/opengl_y_up/directx)"
            ));
        }
    };
    let udim_cols = req_u32(obj, "udim_cols", ctx)?;
    let udim_rows = req_u32(obj, "udim_rows", ctx)?;

    let mut params = BTreeMap::new();
    if let Some(pobj) = obj.get("params").and_then(JsonValue::as_object) {
        for (k, v) in pobj {
            params.insert(k.clone(), v.clone());
        }
    }

    let mut channel_bindings = BTreeMap::new();
    let cobj = req_obj(
        obj.get("channel_bindings")
            .ok_or_else(|| format!("{ctx}: DAG missing channel_bindings"))?,
        &format!("{ctx}.channel_bindings"),
    )?;
    for (k, v) in cobj {
        let target = v
            .as_str()
            .ok_or_else(|| format!("{ctx}: channel_binding `{k}` must be string"))?;
        channel_bindings.insert(k.clone(), target.to_string());
    }

    let nodes_arr = obj
        .get("nodes")
        .and_then(JsonValue::as_array)
        .ok_or_else(|| format!("{ctx}: DAG missing nodes"))?;
    let mut nodes = Vec::with_capacity(nodes_arr.len());
    for item in nodes_arr {
        let nobj = req_obj(item, &format!("{ctx}.dag_node"))?;
        let id = req_str(nobj, "id", ctx)?;
        let op = req_str(nobj, "op", ctx)?;
        let mut nparams = BTreeMap::new();
        if let Some(np) = nobj.get("params").and_then(JsonValue::as_object) {
            for (k, v) in np {
                nparams.insert(k.clone(), v.clone());
            }
        }
        // Bridge canonical Ecopunk DAG parameter names cleanly into `svt_dag_eval` keys
        // while anchoring `gradient_map` directly to spectral emergent linear RGB.
        if op == "gradient_map" && !nparams.contains_key("low_color") {
            let contrast = nparams
                .get("contrast")
                .and_then(JsonValue::as_f64)
                .unwrap_or(0.20)
                .clamp(0.0, 0.85) as f32;
            let low = [
                (visible_linear_rgb[0] * (1.0 - contrast)).clamp(0.0, 1.0),
                (visible_linear_rgb[1] * (1.0 - contrast)).clamp(0.0, 1.0),
                (visible_linear_rgb[2] * (1.0 - contrast)).clamp(0.0, 1.0),
                1.0f32,
            ];
            let high = [
                (visible_linear_rgb[0] * (1.0 + contrast)).clamp(0.0, 1.0),
                (visible_linear_rgb[1] * (1.0 + contrast)).clamp(0.0, 1.0),
                (visible_linear_rgb[2] * (1.0 + contrast)).clamp(0.0, 1.0),
                1.0f32,
            ];
            nparams.insert("low_color".into(), serde_json::json!(low));
            nparams.insert("high_color".into(), serde_json::json!(high));
        }
        if op == "levels" {
            if let Some(v) = nparams.get("out_min").cloned() {
                nparams.entry("out_low".into()).or_insert(v);
            }
            if let Some(v) = nparams.get("out_max").cloned() {
                nparams.entry("out_high".into()).or_insert(v);
            }
        }
        if op == "normal" {
            if let Some(v) = nparams.get("strength").cloned() {
                nparams.entry("intensity".into()).or_insert(v);
            }
        }
        if op == "blend" {
            if let Some(v) = nparams.get("weight").cloned() {
                nparams.entry("opacity".into()).or_insert(v);
            }
        }
        let inputs = nobj
            .get("inputs")
            .and_then(JsonValue::as_array)
            .ok_or_else(|| format!("{ctx}: DAG node `{id}` missing inputs"))?
            .iter()
            .map(|v| {
                v.as_str()
                    .map(str::to_string)
                    .ok_or_else(|| format!("{ctx}: DAG node `{id}` input must be string"))
            })
            .collect::<Result<Vec<_>, _>>()?;
        nodes.push(DagNodeSpec {
            id,
            op,
            params: nparams,
            inputs,
        });
    }

    let recipe = MaterialDagRecipe {
        schema,
        seed,
        normal_convention,
        udim_cols,
        udim_rows,
        params,
        nodes,
        channel_bindings,
    };
    recipe.validate()?;
    Ok(recipe)
}

fn parse_dag_qac_catalog(path: &Path) -> Result<BTreeMap<String, DagQacProfile>, String> {
    let raw = std::fs::read_to_string(path)
        .map_err(|e| format!("Failed reading {}: {e}", path.display()))?;
    scan_prohibited_vocabulary(&raw, &path.display().to_string())?;
    let root = parse_q42_yaml(&raw)?;
    let robj = req_obj(&root, "procedural_dag_and_qac_profiles")?;
    let root_odrl = parse_odrl(robj, "procedural_dag_and_qac_profiles")?;
    validate_odrl(&root_odrl, "procedural_dag_and_qac_profiles")?;

    let profiles = robj
        .get("profiles")
        .and_then(JsonValue::as_array)
        .ok_or("procedural_dag_and_qac_profiles missing `profiles` list")?;
    let mut map = BTreeMap::new();
    for item in profiles {
        let pobj = req_obj(item, "dag_qac_profile")?;
        let mid = req_str(pobj, "material_id", "dag_qac_profile")?;
        let pctx = format!("dag_qac[{mid}]");
        let svt = req_obj(
            pobj.get("svt_dag_target")
                .ok_or_else(|| format!("{pctx}: missing svt_dag_target"))?,
            &pctx,
        )?;
        let tb = req_obj(
            svt.get("tier_budgets")
                .ok_or_else(|| format!("{pctx}: missing tier_budgets"))?,
            &pctx,
        )?;
        let mut tier_budgets = Vec::new();
        for tier_name in ["H0", "H1", "H3", "H5"] {
            let te = req_obj(
                tb.get(tier_name)
                    .ok_or_else(|| format!("{pctx}: missing tier `{tier_name}`"))?,
                &format!("{pctx}.{tier_name}"),
            )?;
            tier_budgets.push(SvtTierBudget {
                tier: tier_name.to_string(),
                target_px: req_u32(te, "target_px", &pctx)?,
                tiles_total: req_u32(te, "tiles_total", &pctx)?,
                resident_tile_slots: req_u32(te, "resident_tile_slots", &pctx)?,
                vram_budget_mib: req_f64(te, "vram_budget_mib", &pctx)?,
                transcode_target: req_str(te, "transcode_target", &pctx)?,
            });
        }
        let qac = req_obj(
            pobj.get("qac_acoustic_profile")
                .ok_or_else(|| format!("{pctx}: missing qac_acoustic_profile"))?,
            &pctx,
        )?;
        let wc = req_obj(
            qac.get("wind_coupling")
                .ok_or_else(|| format!("{pctx}: missing wind_coupling"))?,
            &pctx,
        )?;
        let parse_f64_vec = |key: &str| -> Result<Vec<f64>, String> {
            qac.get(key)
                .and_then(JsonValue::as_array)
                .ok_or_else(|| format!("{pctx}: missing `{key}`"))?
                .iter()
                .map(|v| {
                    let f = v
                        .as_f64()
                        .ok_or_else(|| format!("{pctx}: `{key}` entry must be numeric"))?;
                    if !f.is_finite() {
                        return Err(format!("{pctx}: `{key}` entry non-finite"));
                    }
                    Ok(f)
                })
                .collect()
        };
        let profile = DagQacProfile {
            material_id: mid.clone(),
            tile_px: req_u32(svt, "tile_px", &pctx)?,
            gutter_px: req_u32(svt, "gutter_px", &pctx)?,
            master_height_normal_format: req_str(svt, "master_height_normal_format", &pctx)?,
            streaming_pyramid_format: req_str(svt, "streaming_pyramid_format", &pctx)?,
            master_sha256_immutable: req_bool(svt, "master_sha256_immutable", &pctx)?,
            tier_budgets,
            qac_acoustic_profile: QacAcousticProfile {
                wave_domain: req_str(qac, "wave_domain", &pctx)?,
                static_audio_loop_prohibited: req_bool(qac, "static_audio_loop_prohibited", &pctx)?,
                zero_cpu_readback_required: req_bool(qac, "zero_cpu_readback_required", &pctx)?,
                transduction_predicate: req_str(qac, "transduction_predicate", &pctx)?,
                source_driver_uri: req_str(qac, "source_driver_uri", &pctx)?,
                target_qac_stream_uri: req_str(qac, "target_qac_stream_uri", &pctx)?,
                excitation_mechanism: req_str(qac, "excitation_mechanism", &pctx)?,
                fundamental_hz: req_f64(qac, "fundamental_hz", &pctx)?,
                formant_bands_hz: parse_f64_vec("formant_bands_hz")?,
                q_factors: parse_f64_vec("q_factors")?,
                kinetic_energy_to_spl_gain: req_f64(qac, "kinetic_energy_to_spl_gain", &pctx)?,
                damping_loss_factor_ref: req_f32(qac, "damping_loss_factor_ref", &pctx)?,
                wind_coupled: req_bool(wc, "wind_coupled", &pctx)?,
                strouhal_number: req_f64(wc, "strouhal_number", &pctx)?,
                flutter_onset_wind_m_s: req_f64(wc, "flutter_onset_wind_m_s", &pctx)?,
            },
        };
        if map.insert(mid.clone(), profile).is_some() {
            return Err(format!("Duplicate material_id `{mid}` in procedural_dag_and_qac_profiles"));
        }
    }
    Ok(map)
}

fn parse_vertical_slice(path: &Path) -> Result<Phase3VerticalSliceDescriptor, String> {
    let raw = std::fs::read_to_string(path)
        .map_err(|e| format!("Failed reading {}: {e}", path.display()))?;
    scan_prohibited_vocabulary(&raw, &path.display().to_string())?;
    let root = parse_q42_yaml(&raw)?;
    let robj = req_obj(&root, "phase3_vertical_slice")?;
    let ctx = "phase3_vertical_slice";

    let wind = req_obj(
        robj.get("correlated_wind_field")
            .ok_or("vertical_slice missing correlated_wind_field")?,
        ctx,
    )?;
    let tree = req_obj(
        robj.get("eucalyptus_stem_e")
            .ok_or("vertical_slice missing eucalyptus_stem_e")?,
        ctx,
    )?;
    let bio = req_obj(
        tree.get("foliar_biochemical_profile")
            .ok_or("vertical_slice missing foliar_biochemical_profile")?,
        ctx,
    )?;
    let ac = req_obj(
        tree.get("aero_acoustic_coupling")
            .ok_or("vertical_slice missing aero_acoustic_coupling")?,
        ctx,
    )?;
    let bench = req_obj(
        robj.get("differential_solar_wind_thermal_benchmark")
            .ok_or("vertical_slice missing differential_solar_wind_thermal_benchmark")?,
        ctx,
    )?;
    let senv = req_obj(
        bench
            .get("solar_and_sky_environment")
            .ok_or("vertical_slice missing solar_and_sky_environment")?,
        ctx,
    )?;
    let conv = req_obj(
        bench
            .get("forced_convective_cooling")
            .ok_or("vertical_slice missing forced_convective_cooling")?,
        ctx,
    )?;
    let oi = req_obj(
        robj.get("ontological_index_preview")
            .ok_or("vertical_slice missing ontological_index_preview")?,
        ctx,
    )?;

    let mut cohorts = Vec::new();
    for cval in tree
        .get("structural_cohorts")
        .and_then(JsonValue::as_array)
        .ok_or("vertical_slice missing structural_cohorts")?
    {
        let co = req_obj(cval, "vertical_slice.cohort")?;
        cohorts.push(VerticalSliceCohort {
            cohort_id: req_u32(co, "cohort_id", ctx)?,
            cohort_name: req_str(co, "cohort_name", ctx)?,
            q42_uri: req_str(co, "q42_uri", ctx)?,
            instance_offset: req_u32(co, "instance_offset", ctx)?,
            instance_count: req_u32(co, "instance_count", ctx)?,
            diameter_min_m: req_f32(co, "diameter_min_m", ctx)?,
            diameter_max_m: req_f32(co, "diameter_max_m", ctx)?,
            representative_diameter_m: req_f32(co, "representative_diameter_m", ctx)?,
            material_id: req_str(co, "material_id", ctx)?,
            matter_id: req_u32(co, "matter_id", ctx)?,
            flexural_rigidity_ei_n_m2: req_f32(co, "flexural_rigidity_ei_n_m2", ctx)?,
            structural_damping: req_f32(co, "structural_damping", ctx)?,
            flags: req_u32(co, "flags", ctx)?,
            semantic_instrument_uri: req_str(co, "semantic_instrument_uri", ctx)?,
        });
    }

    let mut meronymy_links = Vec::new();
    for mval in tree
        .get("meronymy_links")
        .and_then(JsonValue::as_array)
        .ok_or("vertical_slice missing meronymy_links")?
    {
        let mo = req_obj(mval, "vertical_slice.meronymy")?;
        meronymy_links.push(MeronymyLink {
            parent_uri: req_str(mo, "parent_uri", ctx)?,
            child_uri: req_str(mo, "child_uri", ctx)?,
            relation: req_str(mo, "relation", ctx)?,
            scale_min_m: req_f64(mo, "scale_min_m", ctx)?,
            scale_max_m: req_f64(mo, "scale_max_m", ctx)?,
        });
    }

    let mut thermal_assemblies = Vec::new();
    for aval in bench
        .get("assemblies")
        .and_then(JsonValue::as_array)
        .ok_or("vertical_slice missing assemblies")?
    {
        let ao = req_obj(aval, "vertical_slice.assembly")?;
        let pg = req_obj(ao.get("panel_geometry").ok_or("missing panel_geometry")?, ctx)?;
        let fg = req_obj(
            ao.get("interior_fluid_geometry")
                .ok_or("missing interior_fluid_geometry")?,
            ctx,
        )?;
        thermal_assemblies.push(ThermalAssemblySpec {
            assembly_id: req_str(ao, "assembly_id", ctx)?,
            panel_material_id: req_str(ao, "panel_material_id", ctx)?,
            fluid_material_id: req_str(ao, "fluid_material_id", ctx)?,
            panel_thickness_m: req_f32(pg, "thickness_m", ctx)?,
            panel_exposed_area_m2: req_f32(pg, "exposed_area_m2", ctx)?,
            fluid_volume_m3: req_f32(fg, "volume_m3", ctx)?,
            h_internal_w_m2_k: req_f32(fg, "h_internal_w_m2_k", ctx)?,
        });
    }

    let mut entities = Vec::new();
    for eval in oi
        .get("entities")
        .and_then(JsonValue::as_array)
        .ok_or("ontological_index_preview missing entities")?
    {
        let eo = req_obj(eval, "oi.entity")?;
        let cohort_ids = eo
            .get("cohort_ids")
            .and_then(JsonValue::as_array)
            .ok_or("oi.entity missing cohort_ids")?
            .iter()
            .map(|v| {
                v.as_u64()
                    .and_then(|n| u32::try_from(n).ok())
                    .ok_or_else(|| "oi.entity cohort_id must be u32".to_string())
            })
            .collect::<Result<Vec<_>, _>>()?;
        entities.push(OntologicalEntityRecord {
            uri: req_str(eo, "uri", ctx)?,
            kind: req_str(eo, "kind", ctx)?,
            scale_min_m: req_f64(eo, "scale_min_m", ctx)?,
            scale_max_m: req_f64(eo, "scale_max_m", ctx)?,
            cohort_ids,
        });
    }

    let mut waveband_coverage = Vec::new();
    for wval in oi
        .get("waveband_coverage")
        .and_then(JsonValue::as_array)
        .ok_or("ontological_index_preview missing waveband_coverage")?
    {
        let wo = req_obj(wval, "oi.waveband")?;
        let domain_str = req_str(wo, "wave_domain", ctx)?;
        let wave_domain = match domain_str.as_str() {
            "electromagnetic-emf" => WavebandDomain::ElectromagneticEmf,
            "mechanical-acoustic-qac" => WavebandDomain::MechanicalAcousticQac,
            other => return Err(format!("Unsupported wave_domain `{other}`")),
        };
        waveband_coverage.push(WavebandCoverageDescriptor {
            wave_domain,
            min_freq_hz: req_f64(wo, "min_freq_hz", ctx)?,
            max_freq_hz: req_f64(wo, "max_freq_hz", ctx)?,
            representation: req_str(wo, "representation", ctx)?,
            provenance_uri: req_str(wo, "provenance_uri", ctx)?,
        });
    }

    let mut transduction_links = Vec::new();
    for tval in oi
        .get("transduction_links")
        .and_then(JsonValue::as_array)
        .ok_or("ontological_index_preview missing transduction_links")?
    {
        let to = req_obj(tval, "oi.transduction")?;
        transduction_links.push(WaveTransductionLink {
            emf_uri: req_str(to, "emf_uri", ctx)?,
            qac_uri: req_str(to, "qac_uri", ctx)?,
            transducer_kind: req_str(to, "transducer_kind", ctx)?,
        });
    }

    Ok(Phase3VerticalSliceDescriptor {
        place_did: req_str(robj, "@id", ctx)?,
        place_kind: req_str(robj, "place_kind", ctx)?,
        title: req_str(robj, "title", ctx)?,
        licensing_odrl: parse_odrl(robj, ctx)?,
        tree_did: req_str(tree, "@id", ctx)?,
        taxon_scientific_name: req_str(tree, "taxon_scientific_name", ctx)?,
        foliar_material_id: req_str(bio, "material_id", ctx)?,
        cohorts,
        meronymy_links,
        wind_field_did: req_str(wind, "@id", ctx)?,
        wind_zero_cpu_readback: req_bool(wind, "zero_cpu_readback_required", ctx)?,
        qac_stream_uri: req_str(ac, "target_qac_stream_uri", ctx)?,
        static_loop_prohibited: req_bool(ac, "static_loop_prohibited", ctx)?,
        benchmark_did: req_str(bench, "@id", ctx)?,
        incident_solar_w_m2: req_f32(senv, "incident_solar_w_m2", ctx)?,
        h_conv_still_w_m2_k: req_f32(conv, "still_air_h_conv_w_m2_k", ctx)?,
        h_conv_breeze_w_m2_k: req_f32(conv, "steady_breeze_3_2_ms_h_conv_w_m2_k", ctx)?,
        h_conv_gust_w_m2_k: req_f32(conv, "gust_7_8_ms_h_conv_w_m2_k", ctx)?,
        thermal_assemblies,
        chronicle_did: req_str(oi, "chronicle_did", ctx)?,
        maturity: parse_maturity_block(oi, "vertical_slice.ontological_index_preview")?,
        entities,
        waveband_coverage,
        transduction_links,
    })
}

/// Fail-closed physical validation of [`Mat5LayerParams`] surface optical layer fields.
fn validate_mat5(m5: &Mat5LayerParams, ctx: &str) -> Result<(), String> {
    let check_unit = |val: f32, field: &str| -> Result<(), String> {
        if !val.is_finite() || !(0.0..=1.0).contains(&val) {
            return Err(format!("{ctx}: mat5.{field}={val} must be finite in [0.0, 1.0]"));
        }
        Ok(())
    };
    let check_non_neg = |val: f32, field: &str| -> Result<(), String> {
        if !val.is_finite() || val < 0.0 {
            return Err(format!("{ctx}: mat5.{field}={val} must be finite and >= 0.0"));
        }
        Ok(())
    };

    check_unit(m5.base_roughness, "base_roughness")?;
    check_unit(m5.base_metallic, "base_metallic")?;
    check_unit(m5.clearcoat_weight, "clearcoat_weight")?;
    check_unit(m5.clearcoat_roughness, "clearcoat_roughness")?;
    if !m5.clearcoat_ior.is_finite() || m5.clearcoat_ior < 1.0 {
        return Err(format!(
            "{ctx}: mat5.clearcoat_ior={} must be finite and >= 1.0",
            m5.clearcoat_ior
        ));
    }
    check_unit(m5.subsurface_weight, "subsurface_weight")?;
    for (i, &v) in m5.subsurface_radius_rgb.iter().enumerate() {
        check_non_neg(v, &format!("subsurface_radius_rgb[{i}]"))?;
    }
    if !m5.subsurface_anisotropy.is_finite() || !(-0.9..=0.9).contains(&m5.subsurface_anisotropy) {
        return Err(format!(
            "{ctx}: mat5.subsurface_anisotropy={} must be finite in [-0.9, 0.9]",
            m5.subsurface_anisotropy
        ));
    }
    for (i, &v) in m5.sheen_color.iter().enumerate() {
        check_unit(v, &format!("sheen_color[{i}]"))?;
    }
    check_unit(m5.sheen_roughness, "sheen_roughness")?;
    if !m5.anisotropy_strength.is_finite() || !(-1.0..=1.0).contains(&m5.anisotropy_strength) {
        return Err(format!(
            "{ctx}: mat5.anisotropy_strength={} must be finite in [-1.0, 1.0]",
            m5.anisotropy_strength
        ));
    }
    if !m5.anisotropy_rotation.is_finite() {
        return Err(format!(
            "{ctx}: mat5.anisotropy_rotation={} must be finite",
            m5.anisotropy_rotation
        ));
    }
    check_unit(m5.transmission_weight, "transmission_weight")?;
    if !m5.ior.is_finite() || m5.ior < 1.0 {
        return Err(format!("{ctx}: mat5.ior={} must be finite and >= 1.0", m5.ior));
    }
    for (i, &v) in m5.attenuation_color.iter().enumerate() {
        check_unit(v, &format!("attenuation_color[{i}]"))?;
    }
    check_non_neg(m5.attenuation_distance, "attenuation_distance")?;
    check_non_neg(m5.thin_film_nm, "thin_film_nm")?;
    if !m5.height_scale.is_finite() || !(0.0..=0.15).contains(&m5.height_scale) {
        return Err(format!(
            "{ctx}: mat5.height_scale={} must be finite in [0.0, 0.15]",
            m5.height_scale
        ));
    }
    check_non_neg(m5.detail_scale_m, "detail_scale_m")?;
    if !m5.detail_normal_strength.is_finite() || !(0.0..=4.0).contains(&m5.detail_normal_strength) {
        return Err(format!(
            "{ctx}: mat5.detail_normal_strength={} must be finite in [0.0, 4.0]",
            m5.detail_normal_strength
        ));
    }
    check_unit(m5.detail_roughness_strength, "detail_roughness_strength")?;
    if m5.normal_alpha_height && m5.occlusion_red_height {
        return Err(format!(
            "{ctx}: mat5 normal_alpha_height and occlusion_red_height are mutually exclusive"
        ));
    }
    Ok(())
}

/// Fail-closed validation of a single [`HeroMaterialEntry`].
pub fn validate_hero_material(entry: &HeroMaterialEntry) -> Result<(), String> {
    let ctx = format!("hero_material[{}]", entry.material_id);
    scan_prohibited_vocabulary(&entry.display_name, &ctx)?;
    scan_prohibited_vocabulary(&entry.summary, &ctx)?;

    if !entry.did.starts_with("did:q42:") {
        return Err(format!("{ctx}: @id `{}` must start with `did:q42:`", entry.did));
    }
    if entry.numeric_matter_id == 0 {
        return Err(format!("{ctx}: numeric_matter_id must be > 0"));
    }
    if NATURAL_ONLY_FAMILIES.contains(&entry.family.as_str())
        && entry.entity_domain != "CharacterizedForm"
    {
        return Err(format!(
            "{ctx}: biosphere/natural family `{}` must be CharacterizedForm",
            entry.family
        ));
    }
    if !matches!(entry.entity_domain.as_str(), "CharacterizedForm" | "EngineeredTwin") {
        return Err(format!("{ctx}: invalid entity_domain `{}`", entry.entity_domain));
    }

    // 1. All 15 f32 Matter64Record constitutive/thermal fields.
    entry
        .matter64
        .validate()
        .map_err(|e| format!("{ctx}: Matter64Record validation failed: {e:?}"))?;

    // 2. All 8 bands of BROADBAND_SOLAR_THERMAL spectral energy conservation.
    entry
        .optical_bands
        .validate()
        .map_err(|e| format!("{ctx}: SpectralOpticalBands conservation failed: {e:?}"))?;

    // 3. EmfWaveState physical Stokes & optical refractive index invariants.
    entry
        .initial_wave
        .validate()
        .map_err(|e| format!("{ctx}: EmfWaveState validation failed: {e:?}"))?;

    // 4. Kirchhoff parity |eps_lwir - alpha_7| <= 1e-4 & AM1.5 solar absorptance parity.
    let lwir = entry.optical_bands.lwir_emissivity();
    if (entry.matter64.thermal_emissivity_lwir - lwir).abs() > KIRCHHOFF_PARITY_TOLERANCE
        || (entry.initial_wave.thermal_lwir_emissivity - lwir).abs() > KIRCHHOFF_PARITY_TOLERANCE
    {
        return Err(format!(
            "{ctx}: Kirchhoff LWIR mismatch (m64={}, wave={}, alpha_7={lwir})",
            entry.matter64.thermal_emissivity_lwir, entry.initial_wave.thermal_lwir_emissivity
        ));
    }
    let expected_solar_alpha = entry
        .optical_bands
        .solar_band_absorptance(&WavebandProfile::AM15_SOLAR_1000_W_M2);
    if (entry.initial_wave.solar_band_absorptance - expected_solar_alpha).abs() > 1.0e-4 {
        return Err(format!(
            "{ctx}: solar_band_absorptance={} disagrees with AM1.5 weighted alpha ({expected_solar_alpha})",
            entry.initial_wave.solar_band_absorptance
        ));
    }

    // 4b. MAT5 surface optical layer parameter bounds & mutually exclusive height flags.
    validate_mat5(&entry.mat5, &ctx)?;

    // 5. Material DAG recipe acyclicity & supported ops.
    entry.dag_recipe.validate()?;

    // 6. SVT monotonic ladder H0 < H1 < H3 < H5 & .qac acoustic bounds.
    let dq = &entry.dag_qac_profile;
    if dq.tile_px != 256 || dq.gutter_px != 4 || !dq.master_sha256_immutable {
        return Err(format!("{ctx}: SVT master architecture invariant violation"));
    }
    let mut prev_px = 0u32;
    let mut prev_slots = 0u32;
    let mut prev_vram = 0.0f64;
    for tb in &dq.tier_budgets {
        if tb.target_px <= prev_px || tb.resident_tile_slots <= prev_slots || tb.vram_budget_mib <= prev_vram {
            return Err(format!("{ctx}: non-monotonic SVT tier budget at `{}`", tb.tier));
        }
        prev_px = tb.target_px;
        prev_slots = tb.resident_tile_slots;
        prev_vram = tb.vram_budget_mib;
    }
    let qac = &dq.qac_acoustic_profile;
    if qac.wave_domain != "mechanical-acoustic-qac"
        || !qac.static_audio_loop_prohibited
        || !qac.zero_cpu_readback_required
    {
        return Err(format!(
            "{ctx}: .qac must enforce mechanical-acoustic-qac, static_audio_loop_prohibited=true, and zero_cpu_readback_required=true"
        ));
    }
    if !qac.fundamental_hz.is_finite() || qac.fundamental_hz <= 0.0 || qac.formant_bands_hz.is_empty() {
        return Err(format!("{ctx}: .qac fundamental_hz / formant_bands_hz invalid"));
    }
    if qac.formant_bands_hz.len() != qac.q_factors.len() {
        return Err(format!("{ctx}: .qac q_factors length mismatch"));
    }
    let mut prev_f = 0.0f64;
    for (&f, &q) in qac.formant_bands_hz.iter().zip(qac.q_factors.iter()) {
        if !f.is_finite() || f <= prev_f || !q.is_finite() || q <= 0.0 {
            return Err(format!("{ctx}: .qac formant_bands_hz/q_factors invalid"));
        }
        prev_f = f;
    }
    if !qac.kinetic_energy_to_spl_gain.is_finite() || qac.kinetic_energy_to_spl_gain <= 0.0 {
        return Err(format!(
            "{ctx}: .qac kinetic_energy_to_spl_gain={} must be finite and > 0.0",
            qac.kinetic_energy_to_spl_gain
        ));
    }
    if !qac.damping_loss_factor_ref.is_finite()
        || qac.damping_loss_factor_ref < 0.0
        || (qac.damping_loss_factor_ref - entry.matter64.damping_loss_factor).abs() > 1.0e-5
    {
        return Err(format!(
            "{ctx}: .qac damping_loss_factor_ref={} disagrees with matter64.damping_loss_factor={}",
            qac.damping_loss_factor_ref, entry.matter64.damping_loss_factor
        ));
    }
    if !qac.strouhal_number.is_finite() || qac.strouhal_number < 0.0 {
        return Err(format!(
            "{ctx}: .qac strouhal_number={} must be finite and >= 0.0",
            qac.strouhal_number
        ));
    }
    if !qac.flutter_onset_wind_m_s.is_finite() || qac.flutter_onset_wind_m_s < 0.0 {
        return Err(format!(
            "{ctx}: .qac flutter_onset_wind_m_s={} must be finite and >= 0.0",
            qac.flutter_onset_wind_m_s
        ));
    }
    if qac.wind_coupled && (qac.strouhal_number <= 0.0 || qac.flutter_onset_wind_m_s <= 0.0) {
        return Err(format!(
            "{ctx}: wind_coupled .qac profile requires positive strouhal_number and flutter_onset_wind_m_s"
        ));
    }

    // 7. Honest M0-M3 maturity gate & PC-PAYDOWN-1.0 ODRL policy.
    validate_maturity(&entry.maturity, &ctx)?;
    validate_odrl(&entry.licensing_odrl, &ctx)?;
    Ok(())
}

/// Fail-closed validation of the Phase 3 Reference Vertical Slice against the hero catalog.
pub fn validate_vertical_slice(
    vs: &Phase3VerticalSliceDescriptor,
    catalog: &HeroMaterialCatalog,
) -> Result<(), String> {
    let ctx = "phase3_vertical_slice";
    if vs.place_kind != "STEP" {
        return Err(format!("{ctx}: place_kind must be `STEP`"));
    }
    if !vs.wind_zero_cpu_readback || !vs.static_loop_prohibited {
        return Err(format!("{ctx}: wind/qac must require zero CPU readback and prohibit static loops"));
    }
    validate_odrl(&vs.licensing_odrl, ctx)?;
    validate_maturity(&vs.maturity, &format!("{ctx}.ontological_index"))?;

    if vs.cohorts.len() != 5 {
        return Err(format!("{ctx}: expected 5 Eucalyptus STEM-E cohorts, got {}", vs.cohorts.len()));
    }
    let mut prev_d = f32::INFINITY;
    let mut prev_ei = f32::INFINITY;
    for cohort in &vs.cohorts {
        let mat = catalog
            .get(&cohort.material_id)
            .ok_or_else(|| format!("{ctx}: cohort `{}` unknown material `{}`", cohort.cohort_name, cohort.material_id))?;
        if cohort.matter_id != mat.numeric_matter_id {
            return Err(format!("{ctx}: cohort `{}` matter_id mismatch", cohort.cohort_name));
        }
        if cohort.representative_diameter_m >= prev_d || cohort.flexural_rigidity_ei_n_m2 >= prev_ei {
            return Err(format!("{ctx}: cohort `{}` diameters/EI must strictly decrease", cohort.cohort_name));
        }
        prev_d = cohort.representative_diameter_m;
        prev_ei = cohort.flexural_rigidity_ei_n_m2;
        let r = 0.5 * f64::from(cohort.representative_diameter_m);
        let expected_ei = f64::from(mat.matter64.youngs_modulus) * (std::f64::consts::PI * r.powi(4) / 4.0);
        let rel_err = (f64::from(cohort.flexural_rigidity_ei_n_m2) - expected_ei).abs() / expected_ei.max(1e-18);
        if rel_err > 1.0e-3 {
            return Err(format!(
                "{ctx}: cohort `{}` EI={} disagrees with E*pi*r^4/4={expected_ei:.6e}",
                cohort.cohort_name, cohort.flexural_rigidity_ei_n_m2
            ));
        }
    }

    let rels: BTreeSet<&str> = vs.meronymy_links.iter().map(|m| m.relation.as_str()).collect();
    for req in ["hasStructuralPart", "hostsMicroOrganism", "hasCellularSample"] {
        if !rels.contains(req) {
            return Err(format!("{ctx}: meronymy missing required relation `{req}`"));
        }
    }

    if (vs.incident_solar_w_m2 - 1000.0).abs() > 1e-3 {
        return Err(format!("{ctx}: incident_solar_w_m2 must be 1000.0"));
    }
    if !(0.0 < vs.h_conv_still_w_m2_k
        && vs.h_conv_still_w_m2_k < vs.h_conv_breeze_w_m2_k
        && vs.h_conv_breeze_w_m2_k < vs.h_conv_gust_w_m2_k)
    {
        return Err(format!("{ctx}: convective cooling h_c(u) must strictly increase with wind speed"));
    }

    let black = catalog
        .get("carbon_black_enamel_panel")
        .ok_or("catalog missing carbon_black_enamel_panel")?;
    let white = catalog
        .get("titanium_white_enamel_panel")
        .ok_or("catalog missing titanium_white_enamel_panel")?;
    let water = catalog
        .get("clear_freshwater_river")
        .ok_or("catalog missing clear_freshwater_river")?;
    if black.initial_wave.solar_band_absorptance < 0.92
        || white.initial_wave.solar_band_absorptance > 0.22
        || (water.initial_wave.refractive_index_real - 1.333).abs() > 0.01
    {
        return Err(format!("{ctx}: Black vs. White thermal benchmark optical bounds out of range"));
    }
    Ok(())
}

/// Fail-closed validation of the entire [`HeroMaterialCatalog`].
pub fn validate_catalog(catalog: &HeroMaterialCatalog) -> Result<(), String> {
    if catalog.materials.len() < MIN_HERO_MATERIALS {
        return Err(format!(
            "Hero catalog has {} materials (< required minimum {MIN_HERO_MATERIALS})",
            catalog.materials.len()
        ));
    }
    let mut seen_ids = BTreeSet::new();
    let mut seen_num = BTreeSet::new();
    for entry in &catalog.materials {
        if !seen_ids.insert(entry.material_id.as_str()) {
            return Err(format!("Duplicate material_id `{}`", entry.material_id));
        }
        if !seen_num.insert(entry.numeric_matter_id) {
            return Err(format!("Duplicate numeric_matter_id {}", entry.numeric_matter_id));
        }
        validate_hero_material(entry)?;
    }
    validate_vertical_slice(&catalog.vertical_slice, catalog)?;
    Ok(())
}

/// Load and fail-closed validate the full 32-material Ecopunk Hero Library & Phase 3 Vertical Slice.
pub fn load_ecopunk_hero_catalog(ecopunk_root: &Path) -> Result<HeroMaterialCatalog, String> {
    let families_dir = ecopunk_root.join("materials").join("families");
    let dag_qac_path = ecopunk_root
        .join("materials")
        .join("procedural_dag_and_qac_profiles.q42.yaml");
    let vs_path = ecopunk_root
        .join("vertical_slice")
        .join("phase3_reference_vertical_slice.q42.yaml");

    let dag_qac_map = parse_dag_qac_catalog(&dag_qac_path)?;
    let vertical_slice = parse_vertical_slice(&vs_path)?;

    let mut materials = Vec::new();
    let mut by_id = BTreeMap::new();
    let mut family_counts = BTreeMap::new();

    for &family_slug in DEFAULT_ECOPUNK_FAMILIES {
        let json_path = families_dir.join(format!("{family_slug}.json"));
        let raw = std::fs::read_to_string(&json_path)
            .map_err(|e| format!("Failed reading {}: {e}", json_path.display()))?;
        scan_prohibited_vocabulary(&raw, &json_path.display().to_string())?;
        let doc: JsonValue = serde_json::from_str(&raw)
            .map_err(|e| format!("Invalid JSON in {}: {e}", json_path.display()))?;
        let dobj = req_obj(&doc, family_slug)?;
        let fam_odrl = parse_odrl(dobj, family_slug)?;
        validate_odrl(&fam_odrl, family_slug)?;

        let arr = dobj
            .get("materials")
            .and_then(JsonValue::as_array)
            .ok_or_else(|| format!("Family `{family_slug}` missing materials array"))?;
        for mval in arr {
            let mobj = req_obj(mval, family_slug)?;
            let material_id = req_str(mobj, "material_id", family_slug)?;
            let ctx = format!("{family_slug}.{material_id}");
            let m64_obj = req_obj(mobj.get("matter64").ok_or("missing matter64")?, &ctx)?;
            let opt_obj = req_obj(
                mobj.get("spectral_optical_bands")
                    .ok_or("missing spectral_optical_bands")?,
                &ctx,
            )?;
            let emf_obj = req_obj(
                mobj.get("initial_emf_wave_state")
                    .ok_or("missing initial_emf_wave_state")?,
                &ctx,
            )?;
            let mat5_obj = req_obj(
                mobj.get("mat5_optical_layers")
                    .ok_or("missing mat5_optical_layers")?,
                &ctx,
            )?;
            let cm_obj = req_obj(
                mobj.get("commons_maturity")
                    .ok_or("missing commons_maturity")?,
                &ctx,
            )?;

            let matter64 = Matter64Record {
                mass_density: req_f32(m64_obj, "mass_density", &ctx)?,
                youngs_modulus: req_f32(m64_obj, "youngs_modulus", &ctx)?,
                shear_modulus: req_f32(m64_obj, "shear_modulus", &ctx)?,
                poisson_ratio: req_f32(m64_obj, "poisson_ratio", &ctx)?,
                moisture_turgor_ratio: req_f32(m64_obj, "moisture_turgor_ratio", &ctx)?,
                thermal_capacity: req_f32(m64_obj, "thermal_capacity", &ctx)?,
                thermal_conductivity: req_f32(m64_obj, "thermal_conductivity", &ctx)?,
                yield_strength: req_f32(m64_obj, "yield_strength", &ctx)?,
                biochemical_marker_id: req_u32(m64_obj, "biochemical_marker_id", &ctx)?,
                dielectric_permittivity: req_f32(m64_obj, "dielectric_permittivity", &ctx)?,
                acoustic_velocity_shear: req_f32(m64_obj, "acoustic_velocity_shear", &ctx)?,
                acoustic_velocity_bulk: req_f32(m64_obj, "acoustic_velocity_bulk", &ctx)?,
                damping_loss_factor: req_f32(m64_obj, "damping_loss_factor", &ctx)?,
                porosity: req_f32(m64_obj, "porosity", &ctx)?,
                temperature_k: req_f32(m64_obj, "temperature_k", &ctx)?,
                thermal_emissivity_lwir: req_f32(m64_obj, "thermal_emissivity_lwir", &ctx)?,
            };

            let optical_bands = SpectralOpticalBands::try_new(
                req_f32_arr::<8>(opt_obj, "rho_band", &ctx)?,
                req_f32_arr::<8>(opt_obj, "tau_band", &ctx)?,
                req_f32_arr::<8>(opt_obj, "alpha_band", &ctx)?,
            )
            .map_err(|e| format!("{ctx}: optical band conservation error: {e:?}"))?;

            let initial_wave = EmfWaveState {
                spectral_radiance: req_f32_arr::<8>(emf_obj, "spectral_radiance", &ctx)?,
                polarization_stokes: req_f32_arr::<4>(emf_obj, "polarization_stokes", &ctx)?,
                phase_coherence: req_f32(emf_obj, "phase_coherence", &ctx)?,
                scattering_albedo: req_f32(emf_obj, "scattering_albedo", &ctx)?,
                extinction_coeff: req_f32(emf_obj, "extinction_coeff", &ctx)?,
                refractive_index_real: req_f32(emf_obj, "refractive_index_real", &ctx)?,
                absorbed_power_w_m2: req_f32(emf_obj, "absorbed_power_w_m2", &ctx)?,
                solar_band_absorptance: req_f32(emf_obj, "solar_band_absorptance", &ctx)?,
                thermal_lwir_emissivity: req_f32(emf_obj, "thermal_lwir_emissivity", &ctx)?,
                waveband_profile_id: req_u32(emf_obj, "waveband_profile_id", &ctx)?,
            };

            let mat5 = Mat5LayerParams {
                base_roughness: req_f32(mat5_obj, "base_roughness", &ctx)?,
                base_metallic: req_f32(mat5_obj, "base_metallic", &ctx)?,
                clearcoat_weight: req_f32(mat5_obj, "clearcoat_weight", &ctx)?,
                clearcoat_roughness: req_f32(mat5_obj, "clearcoat_roughness", &ctx)?,
                clearcoat_ior: req_f32(mat5_obj, "clearcoat_ior", &ctx)?,
                subsurface_weight: req_f32(mat5_obj, "subsurface_weight", &ctx)?,
                subsurface_radius_rgb: req_f32_arr::<3>(mat5_obj, "subsurface_radius_rgb", &ctx)?,
                subsurface_anisotropy: req_f32(mat5_obj, "subsurface_anisotropy", &ctx)?,
                sheen_color: req_f32_arr::<3>(mat5_obj, "sheen_color", &ctx)?,
                sheen_roughness: req_f32(mat5_obj, "sheen_roughness", &ctx)?,
                anisotropy_strength: req_f32(mat5_obj, "anisotropy_strength", &ctx)?,
                anisotropy_rotation: req_f32(mat5_obj, "anisotropy_rotation", &ctx)?,
                transmission_weight: req_f32(mat5_obj, "transmission_weight", &ctx)?,
                ior: req_f32(mat5_obj, "ior", &ctx)?,
                attenuation_color: req_f32_arr::<3>(mat5_obj, "attenuation_color", &ctx)?,
                attenuation_distance: req_f32(mat5_obj, "attenuation_distance", &ctx)?,
                thin_walled: req_bool(mat5_obj, "thin_walled", &ctx)?,
                thin_film_nm: req_f32(mat5_obj, "thin_film_nm", &ctx)?,
                height_scale: req_f32(mat5_obj, "height_scale", &ctx)?,
                detail_scale_m: req_f32(mat5_obj, "detail_scale_m", &ctx)?,
                detail_normal_strength: req_f32(mat5_obj, "detail_normal_strength", &ctx)?,
                detail_roughness_strength: req_f32(mat5_obj, "detail_roughness_strength", &ctx)?,
                normal_alpha_height: req_bool(mat5_obj, "normal_alpha_height", &ctx)?,
                occlusion_red_height: req_bool(mat5_obj, "occlusion_red_height", &ctx)?,
            };

            let dag_recipe = parse_adapted_dag_recipe(
                mobj.get("procedural_dag_recipe")
                    .ok_or_else(|| format!("{ctx}: missing procedural_dag_recipe"))?,
                optical_bands.visible_linear_rgb(),
                &ctx,
            )?;

            let dag_qac_profile = dag_qac_map
                .get(&material_id)
                .cloned()
                .ok_or_else(|| format!("{ctx}: missing matching profile in procedural_dag_and_qac_profiles.q42.yaml"))?;

            let entry = HeroMaterialEntry {
                material_id: material_id.clone(),
                did: req_str(mobj, "@id", &ctx)?,
                numeric_matter_id: req_u32(mobj, "numeric_matter_id", &ctx)?,
                display_name: req_str(mobj, "display_name", &ctx)?,
                family: req_str(mobj, "family", &ctx)?,
                entity_domain: req_str(mobj, "entity_domain", &ctx)?,
                summary: req_str(mobj, "summary", &ctx)?,
                matter64,
                optical_bands,
                initial_wave,
                mat5,
                dag_recipe,
                maturity: parse_maturity_block(cm_obj, &ctx)?,
                licensing_odrl: parse_odrl(mobj, &ctx)?,
                dag_qac_profile,
            };

            let idx = materials.len();
            *family_counts.entry(entry.family.clone()).or_insert(0) += 1;
            by_id.insert(material_id, idx);
            materials.push(entry);
        }
    }

    let catalog = HeroMaterialCatalog {
        materials,
        by_id,
        family_counts,
        vertical_slice,
    };
    validate_catalog(&catalog)?;
    Ok(catalog)
}
