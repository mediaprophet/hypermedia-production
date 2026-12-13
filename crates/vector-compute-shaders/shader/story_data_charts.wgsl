// Copyright (c) 2026 Timothy Charles Holborn — CC BY-NC-ND 4.0
// VEC-08 / VEC-12 / VEC-13 / VEC-14 / VEC-15: 16-Bit Linear HDR (`Rgba16Float`)
// Oklab Coons Mesh, Grammar-of-Graphics Confidence Ribbon, Conserved Sankey Flow,
// Choropleth Isolines, and Diegetic 3D Perspective Card Compute Shader.

struct StoryDataChartsParams {
    // xy = width, height; z = time_s; w = ign_dither_amp
    resolution_time_dither: vec4<f32>,
    // xy = plot_min_uv; zw = plot_max_uv
    plot_bounds_uv: vec4<f32>,
    // x = series_amp; y = confidence_half_band; z = sankey_y0; w = sankey_y1
    series_sankey_cfg: vec4<f32>,
    // x = sankey_width; y = isoline_interval; z = card_tilt_rad; w = overlay_opacity
    isoline_card_cfg: vec4<f32>,
}

@group(0) @binding(0)
var<uniform> params: StoryDataChartsParams;

@group(0) @binding(1)
var video_hdr_backdrop: texture_2d<f32>;

@group(0) @binding(2)
var hdr_chart_out: texture_storage_2d<rgba16float, write>;

fn linear_srgb_to_oklab_chart(c_in: vec3<f32>) -> vec3<f32> {
    let c = max(c_in, vec3<f32>(0.0));
    let l = pow(dot(c, vec3<f32>(0.41222147, 0.53633254, 0.05144599)), 1.0 / 3.0);
    let m = pow(dot(c, vec3<f32>(0.21190350, 0.68069955, 0.10739696)), 1.0 / 3.0);
    let s = pow(dot(c, vec3<f32>(0.08830246, 0.28171884, 0.62997870)), 1.0 / 3.0);
    let lms = vec3<f32>(l, m, s);
    return vec3<f32>(
        dot(lms, vec3<f32>(0.21045426, 0.79361779, -0.00407205)),
        dot(lms, vec3<f32>(1.97799850, -2.42859221, 0.45059371)),
        dot(lms, vec3<f32>(0.02590404, 0.78277177, -0.80867577))
    );
}

fn oklab_to_linear_srgb_chart(lab: vec3<f32>) -> vec3<f32> {
    let l_ = dot(lab, vec3<f32>(1.0, 0.39633778, 0.21580376));
    let m_ = dot(lab, vec3<f32>(1.0, -0.10556135, -0.06385417));
    let s_ = dot(lab, vec3<f32>(1.0, -0.08948418, -1.29148555));
    let lms = vec3<f32>(l_ * l_ * l_, m_ * m_ * m_, s_ * s_ * s_);
    return max(
        vec3<f32>(
            dot(lms, vec3<f32>(4.07674166, -3.30771159, 0.23096993)),
            dot(lms, vec3<f32>(-1.26843800, 2.60975740, -0.34131940)),
            dot(lms, vec3<f32>(-0.00419609, -0.70341861, 1.70761470))
        ),
        vec3<f32>(0.0)
    );
}

@compute @workgroup_size(8, 8, 1)
fn main(@builtin(global_invocation_id) gid: vec3<u32>) {
    let w = u32(max(params.resolution_time_dither.x, 1.0));
    let h = u32(max(params.resolution_time_dither.y, 1.0));
    if gid.x >= w || gid.y >= h {
        return;
    }

    let coord = vec2<i32>(i32(gid.x), i32(gid.y));
    let px_f = vec2<f32>(f32(gid.x), f32(gid.y)) + vec2<f32>(0.5);
    let res_f = vec2<f32>(f32(w), f32(h));
    let uv = px_f / res_f;
    let backdrop = textureLoad(video_hdr_backdrop, coord, 0);

    // VEC-15: Diegetic perspective warp for 3D-anchored data card
    let p_min = params.plot_bounds_uv.xy;
    let p_max = max(params.plot_bounds_uv.zw, p_min + vec2<f32>(1.0e-3));
    let raw_local = (uv - p_min) / (p_max - p_min);
    let tilt = clamp(params.isoline_card_cfg.z, -0.45, 0.45);
    let persp_denom = max(1.0 + tilt * (raw_local.x - 0.5), 0.25);
    let card_uv = vec2<f32>(
        0.5 + (raw_local.x - 0.5) / persp_denom,
        0.5 + (raw_local.y - 0.5) / persp_denom
    );
    let in_card = step(0.0, card_uv.x) * (1.0 - step(1.0, card_uv.x))
        * step(0.0, card_uv.y) * (1.0 - step(1.0, card_uv.y));

    // VEC-08: Perceptual Oklab bilinear/Coons card substrate + IGN dithering
    let c00 = linear_srgb_to_oklab_chart(vec3<f32>(0.02, 0.04, 0.07));
    let c10 = linear_srgb_to_oklab_chart(vec3<f32>(0.03, 0.08, 0.13));
    let c01 = linear_srgb_to_oklab_chart(vec3<f32>(0.01, 0.06, 0.09));
    let c11 = linear_srgb_to_oklab_chart(vec3<f32>(0.05, 0.11, 0.16));
    let cu = clamp(card_uv, vec2<f32>(0.0), vec2<f32>(1.0));
    let lab_bg = mix(mix(c00, c10, cu.x), mix(c01, c11, cu.x), cu.y);
    let ign = fract(52.9829189 * fract(dot(px_f, vec2<f32>(0.06711056, 0.00583715)))) - 0.5;
    var card_rgb = max(oklab_to_linear_srgb_chart(lab_bg) + vec3<f32>(ign * params.resolution_time_dither.w), vec3<f32>(0.0));

    // VEC-14: Choropleth scalar field & anti-aliased isoline contour
    let field_val = 0.5 + 0.35 * sin(cu.x * 6.2831853 + params.resolution_time_dither.z * 0.4) * cos(cu.y * 4.712389);
    let iso_step = max(params.isoline_card_cfg.y, 0.05);
    let phase = abs(fract(field_val / iso_step + 0.5) - 0.5);
    let aa_px = max(1.5 / min(res_f.x, res_f.y), 0.002);
    let isoline = 1.0 - smoothstep(0.0, aa_px * 8.0, phase);
    card_rgb = card_rgb + vec3<f32>(0.04, 0.18, 0.24) * isoline * 0.45;

    // VEC-13 (Sankey): Conserved alluvial flow ribbon
    let t_sankey = cu.x * cu.x * (3.0 - 2.0 * cu.x);
    let sankey_center = mix(params.series_sankey_cfg.z, params.series_sankey_cfg.w, t_sankey);
    let sankey_half_w = 0.5 * max(params.isoline_card_cfg.x, 0.01);
    let sankey_cov = 1.0 - smoothstep(sankey_half_w - aa_px * 2.0, sankey_half_w + aa_px * 2.0, abs(cu.y - sankey_center));
    card_rgb = mix(card_rgb, vec3<f32>(0.08, 0.52, 0.46), sankey_cov * 0.42);

    // VEC-12: Scientific mean curve + 95% epistemic confidence interval ribbon
    let y_mean = 0.5 + params.series_sankey_cfg.x * sin(cu.x * 5.2 + 0.4) * exp(-0.35 * cu.x);
    let ci_half = max(params.series_sankey_cfg.y, 0.005) * (1.0 + 0.6 * cu.x);
    let in_ribbon = 1.0 - smoothstep(ci_half - aa_px * 2.0, ci_half + aa_px * 2.0, abs(cu.y - y_mean));
    let on_curve = 1.0 - smoothstep(aa_px * 1.2, aa_px * 3.2, abs(cu.y - y_mean));
    card_rgb = mix(card_rgb, vec3<f32>(0.18, 0.68, 0.96), in_ribbon * 0.28);
    card_rgb = card_rgb + vec3<f32>(0.42, 1.15, 1.45) * on_curve;

    let alpha = in_card * clamp(params.isoline_card_cfg.w, 0.0, 1.0);
    let out_rgb = mix(backdrop.xyz, card_rgb, alpha);
    let out_a = clamp(backdrop.w + alpha * (1.0 - backdrop.w), 0.0, 1.0);
    textureStore(hdr_chart_out, coord, vec4<f32>(out_rgb, out_a));
}
