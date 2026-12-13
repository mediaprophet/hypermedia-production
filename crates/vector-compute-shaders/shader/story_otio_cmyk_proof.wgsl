// Copyright (c) 2026 Timothy Charles Holborn — CC BY-NC-ND 4.0
// VEC-09 / VEC-10 / VEC-16 / VEC-17 / VEC-20 / VEC-21 / VEC-22: 16-Bit Linear HDR (`Rgba16Float`)
// 32-Script MSDF/Slug Typography, .otio Dailies Draw-Over Capsule, Kubelka-Munk Pigment Wash,
// Angled AM Halftone Screen & PDF/X-4 CMYK Total Area Coverage (`TAC <= 300%`) Soft-Proof Shader.

struct StoryOtioCmykParams {
    // xy = width, height; z = msdf_px_range; w = softproof_cmyk_mix (0.0 = HDR, 1.0 = PDF/X-4 proof)
    resolution_msdf_proof: vec4<f32>,
    // xy = stroke_a_uv; zw = stroke_b_uv (.otio dailies review draw-over capsule)
    otio_capsule_ab: vec4<f32>,
    // x = stroke_radius_uv; y = stroke_pressure; z = halftone_lpi; w = max_tac_limit (e.g., 3.0 = 300%)
    otio_halftone_tac: vec4<f32>,
    // xyz = stroke_pigment_k_over_s; w = halftone_mix
    pigment_and_screen: vec4<f32>,
}

@group(0) @binding(0)
var<uniform> params: StoryOtioCmykParams;

@group(0) @binding(1)
var video_hdr_backdrop: texture_2d<f32>;

@group(0) @binding(2)
var msdf_glyph_atlas: texture_2d<f32>;

@group(0) @binding(3)
var hdr_proof_out: texture_storage_2d<rgba16float, write>;

fn median3_f32(a: f32, b: f32, c: f32) -> f32 {
    return max(min(a, b), min(max(a, b), c));
}

fn kubelka_munk_reflectance(k_over_s: vec3<f32>) -> vec3<f32> {
    let r = clamp(k_over_s, vec3<f32>(0.0), vec3<f32>(32.0));
    return clamp(vec3<f32>(1.0) + r - sqrt(r * r + 2.0 * r), vec3<f32>(0.0), vec3<f32>(1.0));
}

fn softproof_cmyk_tac(linear_rgb: vec3<f32>, max_tac: f32) -> vec3<f32> {
    let srgb = clamp(pow(max(linear_rgb, vec3<f32>(0.0)), vec3<f32>(1.0 / 2.2)), vec3<f32>(0.0), vec3<f32>(1.0));
    let k = min(1.0 - srgb.x, min(1.0 - srgb.y, 1.0 - srgb.z)) * 0.85;
    let inv_k = max(1.0 - k, 1.0e-4);
    let cmy = clamp((vec3<f32>(1.0) - srgb - vec3<f32>(k)) / inv_k, vec3<f32>(0.0), vec3<f32>(1.0));
    let tac = cmy.x + cmy.y + cmy.z + k;
    let tac_cap = clamp(max_tac, 1.8, 3.2);
    let cmy_scale = select(1.0, max(tac_cap - k, 0.0) / max(cmy.x + cmy.y + cmy.z, 1.0e-4), tac > tac_cap);
    let cmy_safe = cmy * clamp(cmy_scale, 0.0, 1.0);
    let proof_srgb = clamp((vec3<f32>(1.0) - cmy_safe) * (1.0 - k), vec3<f32>(0.0), vec3<f32>(1.0));
    return pow(proof_srgb, vec3<f32>(2.2));
}

fn halftone_dot(uv_px: vec2<f32>, angle_rad: f32, period_px: f32, ink_density: f32) -> f32 {
    let c = cos(angle_rad);
    let s = sin(angle_rad);
    let rot = vec2<f32>(c * uv_px.x - s * uv_px.y, s * uv_px.x + c * uv_px.y) / max(period_px, 2.0);
    let cell = fract(rot) - vec2<f32>(0.5);
    let r = sqrt(clamp(ink_density, 0.0, 1.0) / 3.14159265);
    return 1.0 - smoothstep(r - 0.06, r + 0.06, length(cell));
}

@compute @workgroup_size(8, 8, 1)
fn main(@builtin(global_invocation_id) gid: vec3<u32>) {
    let w = u32(max(params.resolution_msdf_proof.x, 1.0));
    let h = u32(max(params.resolution_msdf_proof.y, 1.0));
    if gid.x >= w || gid.y >= h {
        return;
    }

    let coord = vec2<i32>(i32(gid.x), i32(gid.y));
    let px_f = vec2<f32>(f32(gid.x), f32(gid.y)) + vec2<f32>(0.5);
    let res_f = vec2<f32>(f32(w), f32(h));
    let uv = px_f / res_f;

    let backdrop = textureLoad(video_hdr_backdrop, coord, 0);
    let msdf_tex = textureLoad(msdf_glyph_atlas, coord, 0);

    // VEC-09 & VEC-10: Multi-channel signed distance glyph coverage
    let sd = median3_f32(msdf_tex.x, msdf_tex.y, msdf_tex.z) - 0.5;
    let glyph_cov = clamp(sd * max(params.resolution_msdf_proof.z, 1.0) + 0.5, 0.0, 1.0) * msdf_tex.w;
    var composed = mix(backdrop.xyz, vec3<f32>(1.15, 1.15, 1.12), glyph_cov);

    // VEC-21 & VEC-17: .otio dailies review grease-pencil capsule with Kubelka-Munk pigment
    let pa = uv - params.otio_capsule_ab.xy;
    let ba = params.otio_capsule_ab.zw - params.otio_capsule_ab.xy;
    let h_seg = clamp(dot(pa, ba) / max(dot(ba, ba), 1.0e-7), 0.0, 1.0);
    let rad = max(params.otio_halftone_tac.x, 0.001) * (0.4 + 0.6 * clamp(params.otio_halftone_tac.y, 0.0, 1.0));
    let aa = max(1.5 / min(res_f.x, res_f.y), 0.0015);
    let stroke_cov = 1.0 - smoothstep(rad - aa, rad + aa, length(pa - ba * h_seg));
    let pigment_rgb = kubelka_munk_reflectance(params.pigment_and_screen.xyz);
    composed = mix(composed, pigment_rgb, stroke_cov * 0.92);

    // VEC-20 & VEC-22: PDF/X-4 CMYK TAC <= 300% soft-proof + angled halftone screen preview
    let proof_rgb = softproof_cmyk_tac(composed, params.otio_halftone_tac.w);
    var final_rgb = mix(composed, proof_rgb, clamp(params.resolution_msdf_proof.w, 0.0, 1.0));

    let period = clamp(res_f.x / max(params.otio_halftone_tac.z, 24.0), 3.0, 24.0);
    let luma = clamp(dot(proof_rgb, vec3<f32>(0.2126, 0.7152, 0.0722)), 0.0, 1.0);
    let dot_k = halftone_dot(px_f, 0.785398, period, 1.0 - luma);
    let screened = mix(vec3<f32>(0.96, 0.95, 0.92), proof_rgb * 1.15, 1.0 - 0.35 * dot_k);
    final_rgb = mix(final_rgb, screened, clamp(params.pigment_and_screen.w, 0.0, 1.0));

    textureStore(hdr_proof_out, coord, vec4<f32>(max(final_rgb, vec3<f32>(0.0)), 1.0));
}
