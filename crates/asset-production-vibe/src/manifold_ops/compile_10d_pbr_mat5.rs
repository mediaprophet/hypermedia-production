//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.
//!
//! MAT5 extended optical BSDF parameter binding for `compile_10d_pbr` (JSON `principled_v2`
//! closure graphs and explicit material records).

use crate::{Args, num, vector};
use qualia_core_db::container_10d::MaterialRecord;
use vibe::Value;

pub(super) const MAT5_MATERIAL_ENTRY_KEYS: &[&str] = &[
    "coat_weight",
    "clearcoat_weight",
    "coat_roughness",
    "clearcoat_roughness",
    "coat_ior",
    "clearcoat_ior",
    "subsurface_weight",
    "subsurface_radius",
    "subsurface_radius_rgb",
    "subsurface_anisotropy",
    "sheen_color",
    "sheen_roughness",
    "anisotropy",
    "anisotropy_strength",
    "anisotropy_rotation",
    "transmission",
    "transmission_weight",
    "ior",
    "attenuation_color",
    "attenuation_distance",
    "thin_walled",
    "thin_film_nm",
    "height_scale",
    "detail_scale_m",
    "detail_normal_strength",
    "detail_roughness_strength",
    "normal_alpha_height",
    "occlusion_red_height",
];

fn parse_json_scalar(
    graph: &serde_json::Value,
    keys: &[&str],
    min: f64,
    max: f64,
    label: &str,
) -> Result<Option<f32>, String> {
    for &key in keys {
        if let Some(val) = graph.get(key) {
            if val.is_null() {
                continue;
            }
            let v = val
                .as_f64()
                .filter(|x| x.is_finite() && (min..=max).contains(x))
                .ok_or_else(|| {
                    format!("Invalid BSDF {label}: expected finite value in [{min}, {max}]")
                })?;
            return Ok(Some(v as f32));
        }
    }
    Ok(None)
}

fn parse_json_vec3(
    graph: &serde_json::Value,
    keys: &[&str],
    min: f64,
    max: f64,
    label: &str,
) -> Result<Option<[f32; 3]>, String> {
    for &key in keys {
        if let Some(val) = graph.get(key) {
            if val.is_null() {
                continue;
            }
            let arr = val
                .as_array()
                .filter(|a| a.len() == 3)
                .ok_or_else(|| format!("Invalid BSDF {label}: expected 3-element array"))?;
            let mut out = [0.0f32; 3];
            for (i, item) in arr.iter().enumerate() {
                let v = item
                    .as_f64()
                    .filter(|x| x.is_finite() && (min..=max).contains(x))
                    .ok_or_else(|| {
                        format!("Invalid BSDF {label}[{i}]: expected finite in [{min}, {max}]")
                    })?;
                out[i] = v as f32;
            }
            return Ok(Some(out));
        }
    }
    Ok(None)
}

/// Apply all optional `MAT5` optical parameters from a `cycles.bsdf.closure/v2` JSON graph onto `mat`.
pub(super) fn apply_bsdf_graph_mat5_fields(
    graph: &serde_json::Value,
    mat: &mut MaterialRecord,
) -> Result<(), String> {
    if let Some(w) = parse_json_scalar(
        graph,
        &["coat_weight", "clearcoat_weight"],
        0.0,
        1.0,
        "coat_weight",
    )? {
        mat.clearcoat_weight = w;
    }
    if let Some(r) = parse_json_scalar(
        graph,
        &["coat_roughness", "clearcoat_roughness"],
        0.0,
        1.0,
        "coat_roughness",
    )? {
        mat.clearcoat_roughness = r;
    } else if mat.clearcoat_weight > 0.0 && mat.clearcoat_roughness == 0.0 {
        mat.clearcoat_roughness = 0.08;
    }
    if let Some(ior) =
        parse_json_scalar(graph, &["coat_ior", "clearcoat_ior"], 1.0, 3.0, "coat_ior")?
    {
        mat.clearcoat_ior = ior;
    }
    if let Some(w) =
        parse_json_scalar(graph, &["subsurface_weight"], 0.0, 1.0, "subsurface_weight")?
    {
        mat.subsurface_weight = w;
    }
    if let Some(rad) = parse_json_vec3(
        graph,
        &["subsurface_radius", "subsurface_radius_rgb"],
        0.0,
        10.0,
        "subsurface_radius",
    )? {
        mat.subsurface_radius_rgb = rad;
    }
    if let Some(g) = parse_json_scalar(
        graph,
        &["subsurface_anisotropy"],
        -0.9,
        0.9,
        "subsurface_anisotropy",
    )? {
        mat.subsurface_anisotropy = g;
    }
    if let Some(c) = parse_json_vec3(graph, &["sheen_color"], 0.0, 1.0, "sheen_color")? {
        mat.sheen_color = c;
    }
    if let Some(r) = parse_json_scalar(graph, &["sheen_roughness"], 0.0, 1.0, "sheen_roughness")? {
        mat.sheen_roughness = r;
    }
    if let Some(a) = parse_json_scalar(
        graph,
        &["anisotropy", "anisotropy_strength"],
        -1.0,
        1.0,
        "anisotropy",
    )? {
        mat.anisotropy_strength = a;
    }
    if let Some(rot) = parse_json_scalar(
        graph,
        &["anisotropy_rotation"],
        -1000.0,
        1000.0,
        "anisotropy_rotation",
    )? {
        mat.anisotropy_rotation = rot;
    }
    if let Some(tw) = parse_json_scalar(
        graph,
        &["transmission_weight", "transmission"],
        0.0,
        1.0,
        "transmission_weight",
    )? {
        mat.transmission_weight = tw;
    }
    if let Some(ior) = parse_json_scalar(graph, &["ior"], 1.0, 3.0, "ior")? {
        mat.ior = ior;
    }
    if let Some(ac) = parse_json_vec3(graph, &["attenuation_color"], 0.0, 1.0, "attenuation_color")?
    {
        mat.attenuation_color = ac;
    }
    if let Some(ad) = parse_json_scalar(
        graph,
        &["attenuation_distance"],
        0.0,
        1_000_000.0,
        "attenuation_distance",
    )? {
        mat.attenuation_distance = ad;
    }
    if let Some(tw) = graph.get("thin_walled") {
        if !tw.is_null() {
            mat.thin_walled = tw
                .as_bool()
                .ok_or("Invalid BSDF thin_walled: expected boolean")?;
        }
    }
    if let Some(tf) = parse_json_scalar(graph, &["thin_film_nm"], 0.0, 3000.0, "thin_film_nm")? {
        mat.thin_film_nm = tf;
    }
    if let Some(hs) = parse_json_scalar(graph, &["height_scale"], 0.0, 0.15, "height_scale")? {
        mat.height_scale = hs;
    }
    if let Some(ds) = parse_json_scalar(graph, &["detail_scale_m"], 0.0, 1000.0, "detail_scale_m")?
    {
        mat.detail_scale_m = ds;
    }
    if let Some(dn) = parse_json_scalar(
        graph,
        &["detail_normal_strength"],
        0.0,
        4.0,
        "detail_normal_strength",
    )? {
        mat.detail_normal_strength = dn;
    }
    if let Some(dr) = parse_json_scalar(
        graph,
        &["detail_roughness_strength"],
        0.0,
        1.0,
        "detail_roughness_strength",
    )? {
        mat.detail_roughness_strength = dr;
    }
    if let Some(nh) = graph.get("normal_alpha_height") {
        if !nh.is_null() {
            mat.normal_alpha_height = nh
                .as_bool()
                .ok_or("Invalid BSDF normal_alpha_height: expected boolean")?;
        }
    }
    if let Some(oh) = graph.get("occlusion_red_height") {
        if !oh.is_null() {
            mat.occlusion_red_height = oh
                .as_bool()
                .ok_or("Invalid BSDF occlusion_red_height: expected boolean")?;
        }
    }
    if mat.normal_alpha_height && mat.occlusion_red_height {
        return Err(
            "MAT5 normal_alpha_height and occlusion_red_height are mutually exclusive".into(),
        );
    }
    Ok(())
}

fn parse_arg_scalar(
    entry: &Args,
    keys: &[&str],
    min: f64,
    max: f64,
    label: &str,
) -> Result<Option<f32>, String> {
    for &key in keys {
        if let Some(val) = entry.get(key) {
            let v = num(val)?;
            if !v.is_finite() || !(min..=max).contains(&v) {
                return Err(format!("Material {label} must be finite in [{min}, {max}]"));
            }
            return Ok(Some(v as f32));
        }
    }
    Ok(None)
}

fn parse_arg_vec3(
    entry: &Args,
    keys: &[&str],
    min: f64,
    max: f64,
    label: &str,
) -> Result<Option<[f32; 3]>, String> {
    for &key in keys {
        if let Some(val) = entry.get(key) {
            let v = vector::<3>(val)?;
            if v.iter().any(|x| !x.is_finite() || !(min..=max).contains(x)) {
                return Err(format!(
                    "Material {label} components must be finite in [{min}, {max}]"
                ));
            }
            return Ok(Some([v[0] as f32, v[1] as f32, v[2] as f32]));
        }
    }
    Ok(None)
}

/// Apply optional direct `MAT5` optical parameters from an explicit `materials` record onto `mat`.
pub(super) fn apply_material_entry_mat5_fields(
    entry: &Args,
    mat: &mut MaterialRecord,
) -> Result<(), String> {
    if let Some(w) = parse_arg_scalar(
        entry,
        &["coat_weight", "clearcoat_weight"],
        0.0,
        1.0,
        "coat_weight",
    )? {
        mat.clearcoat_weight = w;
    }
    if let Some(r) = parse_arg_scalar(
        entry,
        &["coat_roughness", "clearcoat_roughness"],
        0.0,
        1.0,
        "coat_roughness",
    )? {
        mat.clearcoat_roughness = r;
    } else if mat.clearcoat_weight > 0.0 && mat.clearcoat_roughness == 0.0 {
        mat.clearcoat_roughness = 0.08;
    }
    if let Some(ior) =
        parse_arg_scalar(entry, &["coat_ior", "clearcoat_ior"], 1.0, 3.0, "coat_ior")?
    {
        mat.clearcoat_ior = ior;
    }
    if let Some(w) = parse_arg_scalar(entry, &["subsurface_weight"], 0.0, 1.0, "subsurface_weight")?
    {
        mat.subsurface_weight = w;
    }
    if let Some(rad) = parse_arg_vec3(
        entry,
        &["subsurface_radius", "subsurface_radius_rgb"],
        0.0,
        10.0,
        "subsurface_radius",
    )? {
        mat.subsurface_radius_rgb = rad;
    }
    if let Some(g) = parse_arg_scalar(
        entry,
        &["subsurface_anisotropy"],
        -0.9,
        0.9,
        "subsurface_anisotropy",
    )? {
        mat.subsurface_anisotropy = g;
    }
    if let Some(c) = parse_arg_vec3(entry, &["sheen_color"], 0.0, 1.0, "sheen_color")? {
        mat.sheen_color = c;
    }
    if let Some(r) = parse_arg_scalar(entry, &["sheen_roughness"], 0.0, 1.0, "sheen_roughness")? {
        mat.sheen_roughness = r;
    }
    if let Some(a) = parse_arg_scalar(
        entry,
        &["anisotropy", "anisotropy_strength"],
        -1.0,
        1.0,
        "anisotropy",
    )? {
        mat.anisotropy_strength = a;
    }
    if let Some(rot) = parse_arg_scalar(
        entry,
        &["anisotropy_rotation"],
        -1000.0,
        1000.0,
        "anisotropy_rotation",
    )? {
        mat.anisotropy_rotation = rot;
    }
    if let Some(tw) = parse_arg_scalar(
        entry,
        &["transmission_weight", "transmission"],
        0.0,
        1.0,
        "transmission_weight",
    )? {
        mat.transmission_weight = tw;
    }
    if let Some(ior) = parse_arg_scalar(entry, &["ior"], 1.0, 3.0, "ior")? {
        mat.ior = ior;
    }
    if let Some(ac) = parse_arg_vec3(entry, &["attenuation_color"], 0.0, 1.0, "attenuation_color")?
    {
        mat.attenuation_color = ac;
    }
    if let Some(ad) = parse_arg_scalar(
        entry,
        &["attenuation_distance"],
        0.0,
        1_000_000.0,
        "attenuation_distance",
    )? {
        mat.attenuation_distance = ad;
    }
    if let Some(val) = entry.get("thin_walled") {
        let Value::Bool(b) = val else {
            return Err("Material thin_walled must be a boolean".into());
        };
        mat.thin_walled = *b;
    }
    if let Some(tf) = parse_arg_scalar(entry, &["thin_film_nm"], 0.0, 3000.0, "thin_film_nm")? {
        mat.thin_film_nm = tf;
    }
    if let Some(hs) = parse_arg_scalar(entry, &["height_scale"], 0.0, 0.15, "height_scale")? {
        mat.height_scale = hs;
    }
    if let Some(ds) = parse_arg_scalar(entry, &["detail_scale_m"], 0.0, 1000.0, "detail_scale_m")? {
        mat.detail_scale_m = ds;
    }
    if let Some(dn) = parse_arg_scalar(
        entry,
        &["detail_normal_strength"],
        0.0,
        4.0,
        "detail_normal_strength",
    )? {
        mat.detail_normal_strength = dn;
    }
    if let Some(dr) = parse_arg_scalar(
        entry,
        &["detail_roughness_strength"],
        0.0,
        1.0,
        "detail_roughness_strength",
    )? {
        mat.detail_roughness_strength = dr;
    }
    if let Some(val) = entry.get("normal_alpha_height") {
        let Value::Bool(b) = val else {
            return Err("Material normal_alpha_height must be a boolean".into());
        };
        mat.normal_alpha_height = *b;
    }
    if let Some(val) = entry.get("occlusion_red_height") {
        let Value::Bool(b) = val else {
            return Err("Material occlusion_red_height must be a boolean".into());
        };
        mat.occlusion_red_height = *b;
    }
    if mat.normal_alpha_height && mat.occlusion_red_height {
        return Err(
            "Material normal_alpha_height and occlusion_red_height are mutually exclusive".into(),
        );
    }
    Ok(())
}

/// Set `normal_alpha_height` when `height_scale > 0`, a normal map is bound, and no explicit
/// height source flag was already chosen.
pub(super) fn finalize_height_source_flag(mat: &mut MaterialRecord) {
    if mat.height_scale > 0.0
        && mat.normal_texture != [0u8; 32]
        && !mat.normal_alpha_height
        && !mat.occlusion_red_height
    {
        mat.normal_alpha_height = true;
    }
}

/// Copy all `MAT5` optical parameters from `src` onto `dst`.
pub(super) fn copy_mat5_fields(src: &MaterialRecord, dst: &mut MaterialRecord) {
    dst.clearcoat_weight = src.clearcoat_weight;
    dst.clearcoat_roughness = src.clearcoat_roughness;
    dst.clearcoat_ior = src.clearcoat_ior;
    dst.subsurface_weight = src.subsurface_weight;
    dst.subsurface_radius_rgb = src.subsurface_radius_rgb;
    dst.subsurface_anisotropy = src.subsurface_anisotropy;
    dst.sheen_color = src.sheen_color;
    dst.sheen_roughness = src.sheen_roughness;
    dst.anisotropy_strength = src.anisotropy_strength;
    dst.anisotropy_rotation = src.anisotropy_rotation;
    dst.transmission_weight = src.transmission_weight;
    dst.ior = src.ior;
    dst.attenuation_color = src.attenuation_color;
    dst.attenuation_distance = src.attenuation_distance;
    dst.thin_walled = src.thin_walled;
    dst.thin_film_nm = src.thin_film_nm;
    dst.height_scale = src.height_scale;
    dst.detail_scale_m = src.detail_scale_m;
    dst.detail_normal_strength = src.detail_normal_strength;
    dst.detail_roughness_strength = src.detail_roughness_strength;
    dst.normal_alpha_height = src.normal_alpha_height;
    dst.occlusion_red_height = src.occlusion_red_height;
}

/// Bind a calibrated `.m64` + `.emf` [`qualia_core_db::container_10d::WaveMatterPreset`] onto a
/// compiled `MAT5` [`MaterialRecord`] (deriving emergent linear albedo from spectral reflectance)
/// and return the validated [`qualia_core_db::container_10d::Mat5MatterEmfBinding`] for `MM64`
/// sidecar packaging.
pub fn bind_wave_matter_preset_to_mat5(
    preset_name: &str,
    mat: &mut MaterialRecord,
) -> Result<qualia_core_db::container_10d::Mat5MatterEmfBinding, String> {
    let preset = qualia_core_db::container_10d::WaveMatterPreset::by_name(preset_name)
        .ok_or_else(|| format!("Unknown wave-matter constitutive preset `{preset_name}`"))?;
    let derived =
        qualia_core_db::container_10d::material_record_from_wave_matter_preset(mat.id, &preset)
            .map_err(|e| format!("Failed to map preset `{preset_name}` to MAT5 RGB: {e:?}"))?;
    mat.base_color = derived.base_color;
    mat.metallic = derived.metallic;
    mat.roughness = derived.roughness;
    mat.ior = derived.ior;
    Ok(qualia_core_db::container_10d::Mat5MatterEmfBinding::from_preset(mat.id, &preset))
}

#[cfg(test)]
mod tests {
    use super::*;
    use qualia_core_db::container_10d::{
        EmfWaveState, Matter64Record, SubmeshRange, decode_mat5_matter_emf_sidecar_into,
        decode_material_section_into, encode_mat5_matter_emf_sidecar, encode_material_section,
        encoded_len_for_materials, mat5_matter_emf_encoded_len,
    };

    #[test]
    fn bind_wave_matter_preset_roundtrips_mm64_and_preserves_mat5_backward_compat() {
        assert_eq!(core::mem::size_of::<Matter64Record>(), 64);
        assert_eq!(core::mem::size_of::<EmfWaveState>(), 80);

        let mut black = MaterialRecord {
            id: 1,
            clearcoat_weight: 0.45,
            clearcoat_roughness: 0.12,
            ..MaterialRecord::legacy_default()
        };
        let mut white = MaterialRecord {
            id: 2,
            clearcoat_weight: 0.45,
            clearcoat_roughness: 0.12,
            ..MaterialRecord::legacy_default()
        };
        let b_black = bind_wave_matter_preset_to_mat5("carbon_black_enamel_panel", &mut black)
            .expect("bind carbon black preset");
        let b_white = bind_wave_matter_preset_to_mat5("titanium_white_enamel_panel", &mut white)
            .expect("bind titanium white preset");
        assert!(white.base_color[0] > black.base_color[0] * 10.0);
        assert!(b_black.emf_wave_state.solar_band_absorptance > 0.93);
        assert!(b_white.emf_wave_state.solar_band_absorptance < 0.21);

        let mut sidecar = vec![0u8; mat5_matter_emf_encoded_len(2).unwrap()];
        encode_mat5_matter_emf_sidecar(&[b_black, b_white], &mut sidecar).expect("encode MM64");
        let mut decoded = [b_black; 2];
        assert_eq!(
            decode_mat5_matter_emf_sidecar_into(&sidecar, &mut decoded).expect("decode MM64"),
            2
        );
        assert_eq!(decoded, [b_black, b_white]);

        // Existing MAT5 serialization remains 100% backward compatible.
        let ranges = [
            SubmeshRange {
                first_index: 0,
                index_count: 3,
                material_id: 1,
                semantic_id: 1,
            },
            SubmeshRange {
                first_index: 3,
                index_count: 3,
                material_id: 2,
                semantic_id: 2,
            },
        ];
        let mut mat_buf = vec![0u8; encoded_len_for_materials(&[black, white], 2).unwrap()];
        encode_material_section(&[black, white], &ranges, 6, &mut mat_buf).expect("encode MAT5");
        let mut out_mats = [MaterialRecord::legacy_default(); 2];
        let mut out_ranges = ranges;
        decode_material_section_into(&mat_buf, 6, &mut out_mats, &mut out_ranges)
            .expect("decode MAT5");
        assert_eq!(out_mats[0], black);
        assert_eq!(out_mats[1], white);
    }
}
