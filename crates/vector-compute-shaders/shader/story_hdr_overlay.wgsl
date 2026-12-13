// Copyright (c) 2026 Timothy Charles Holborn — CC BY-NC-ND 4.0
// VEC-07 / VEC-13 / VEC-24: 16-Bit Linear HDR (`Rgba16Float` ACEScg / Rec.2020)
// Vector-Over-Video Compositor, TTML Karaoke Lower-Third Wipe & C2PA/QECP Disclosure Aura.

struct StoryHdrOverlayParams {
    // xy = target_width, target_height; z = time_s; w = qecp_nonce_phase
    resolution_time_phase: vec4<f32>,
    // x = playhead_norm; y = word_start_norm; z = word_end_norm; w = aura_enable (0.0 or 1.0)
    karaoke_and_aura: vec4<f32>,
    // xy = lower_third_min_uv; zw = lower_third_max_uv
    caption_box_uv: vec4<f32>,
}

@group(0) @binding(0)
var<uniform> params: StoryHdrOverlayParams;

@group(0) @binding(1)
var video_hdr_backdrop: texture_2d<f32>;

@group(0) @binding(2)
var vector_hdr_layer: texture_2d<f32>;

@group(0) @binding(3)
var hdr_composite_out: texture_storage_2d<rgba16float, write>;

const TAU_F32: f32 = 6.28318530718;

@compute @workgroup_size(8, 8, 1)
fn main(@builtin(global_invocation_id) gid: vec3<u32>) {
    let w = u32(max(params.resolution_time_phase.x, 1.0));
    let h = u32(max(params.resolution_time_phase.y, 1.0));
    if gid.x >= w || gid.y >= h {
        return;
    }

    let coord = vec2<i32>(i32(gid.x), i32(gid.y));
    let uv = (vec2<f32>(f32(gid.x), f32(gid.y)) + vec2<f32>(0.5)) / vec2<f32>(f32(w), f32(h));

    let backdrop = textureLoad(video_hdr_backdrop, coord, 0);
    let vec_premult = textureLoad(vector_hdr_layer, coord, 0);

    // VEC-13: Branchless TTML word-level karaoke highlight boost inside caption bounding box
    let box_min = params.caption_box_uv.xy;
    let box_max = max(params.caption_box_uv.zw, box_min + vec2<f32>(1.0e-4));
    let in_x = step(box_min.x, uv.x) * (1.0 - step(box_max.x, uv.x));
    let in_y = step(box_min.y, uv.y) * (1.0 - step(box_max.y, uv.y));
    let in_caption = in_x * in_y;
    let glyph_u = clamp((uv.x - box_min.x) / (box_max.x - box_min.x), 0.0, 1.0);
    let word_prog = clamp(
        (params.karaoke_and_aura.x - params.karaoke_and_aura.y)
            / max(params.karaoke_and_aura.z - params.karaoke_and_aura.y, 1.0e-4),
        0.0,
        1.0
    );
    let karaoke_wipe = (1.0 - smoothstep(word_prog - 0.02, word_prog + 0.02, glyph_u)) * in_caption;
    let highlighted_vec = vec4<f32>(
        vec_premult.xyz * (1.0 + 0.35 * karaoke_wipe),
        vec_premult.w
    );

    // VEC-07: Scene-referred 16-bit linear HDR Porter-Duff SrcOver (preserves > 1.0 nit highlights)
    let inv_a = clamp(1.0 - highlighted_vec.w, 0.0, 1.0);
    var out_rgb = max(highlighted_vec.xyz + backdrop.xyz * inv_a, vec3<f32>(0.0));
    var out_a = clamp(highlighted_vec.w + backdrop.w * inv_a, 0.0, 1.0);

    // VEC-24: Phase-locked C2PA / QECP provenance disclosure aura along viewport rim
    let border_d = min(min(uv.x, 1.0 - uv.x), min(uv.y, 1.0 - uv.y));
    let rim = (1.0 - smoothstep(0.002, 0.012, border_d)) * clamp(params.karaoke_and_aura.w, 0.0, 1.0);
    let wave = 0.5 + 0.5 * cos(TAU_F32 * (uv.x + uv.y - 0.35 * params.resolution_time_phase.z) + params.resolution_time_phase.w);
    let aura_rgb = mix(vec3<f32>(0.05, 0.62, 0.88), vec3<f32>(0.16, 0.88, 0.56), wave) * rim;
    out_rgb = out_rgb * (1.0 - rim * 0.65) + aura_rgb;
    out_a = clamp(out_a + rim * 0.65 * (1.0 - out_a), 0.0, 1.0);

    textureStore(hdr_composite_out, coord, vec4<f32>(out_rgb, out_a));
}
