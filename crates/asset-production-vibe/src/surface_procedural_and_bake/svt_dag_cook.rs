// Copyright (c) 2026 Timothy Charles Holborn. Licensed under CC BY-NC-ND 4.0
//! On-demand target-density Procedural Material DAG tile cooker (`O(tile_size^2)` RAM)
//! for WP-SOTA-13 Tiled Sparse Virtual Texturing (`512^2`..`16384^2` + UDIM).

use super::svt_dag_eval::{json_f32, EvalCtx};
use super::svt_dag_recipe::{DagNodeSpec, HardwareDensityTier, MaterialDagRecipe};
use super::svt_ktx2::{
    is_valid_svt_tile_size, VK_FORMAT_R8G8B8A8_SRGB, VK_FORMAT_R8G8B8A8_UNORM,
};
use super::{clamp01, linear_to_srgb, luma_linear, u8_from_unit};
use std::collections::BTreeMap;

pub use super::svt_dag_recipe::{
    vibe_value_to_json, HardwareDensityTier as SvtDensityTier, MATERIAL_DAG_SCHEMA_V1,
};
pub use super::svt_pyramid_cook::{
    cook_exr_16bit_layer, cook_svt_ktx2_pyramid, cook_svt_ktx2_tier_pyramid_set,
    CookedTierKtx2Pyramid, ALL_HARDWARE_DENSITY_TIERS,
};

const MAX_HALO: i32 = 24;

/// Bounded tile request inside a `(virtual_width x virtual_height)` UDIM virtual texture.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SvtTileRequest {
    pub virtual_width: u32,
    pub virtual_height: u32,
    pub mip: u32,
    pub tile_x: u32,
    pub tile_y: u32,
    pub tile_size: u32,
    pub udim_u: u32,
    pub udim_v: u32,
}

impl SvtTileRequest {
    pub fn for_tier(tier: HardwareDensityTier, mip: u32, tile_x: u32, tile_y: u32) -> Self {
        let res = tier.target_resolution();
        Self {
            virtual_width: res,
            virtual_height: res,
            mip,
            tile_x,
            tile_y,
            tile_size: tier.default_tile_size(),
            udim_u: 0,
            udim_v: 0,
        }
    }
}

/// Cooked PBR channels for a single bounded SVT tile.
#[derive(Debug, Clone)]
pub struct CookedSvtTile {
    pub width: u32,
    pub height: u32,
    pub mip: u32,
    pub mip_width: u32,
    pub mip_height: u32,
    pub tile_x: u32,
    pub tile_y: u32,
    pub udim_u: u32,
    pub udim_v: u32,
    /// sRGB RGBA8 base color (`A = 255`).
    pub albedo_rgba8: Vec<[u8; 4]>,
    /// Tangent-space normal RGB with linear height packed in `.a` (`MAT5_FLAG_NORMAL_ALPHA_HEIGHT`).
    pub normal_height_rgba8: Vec<[u8; 4]>,
    /// Packed PBR ORM (`R = AO`, `G = Roughness`, `B = Metallic`, `A = 255`).
    pub orm_rgba8: Vec<[u8; 4]>,
    /// Linear RGBA f32 (`RGB = linear albedo/HDR`, `A = height`) for 16-bit OpenEXR 2.0 encoding.
    pub linear_hdr_rgba: Vec<[f32; 4]>,
    /// Raw evaluated RGBA f32 buffers for named channel bindings (`albedo`, `normal`, etc.).
    pub channel_buffers: BTreeMap<String, Vec<[f32; 4]>>,
}

/// Target PBR channel selector when encoding an SVT KTX2 pyramid.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SvtPbrChannel {
    Albedo,
    NormalHeight,
    Orm,
}

impl SvtPbrChannel {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Albedo => "albedo",
            Self::NormalHeight => "normal_height",
            Self::Orm => "orm",
        }
    }

    pub fn vk_format(self) -> u32 {
        match self {
            Self::Albedo => VK_FORMAT_R8G8B8A8_SRGB,
            Self::NormalHeight | Self::Orm => VK_FORMAT_R8G8B8A8_UNORM,
        }
    }
}

struct ApronBuffer {
    origin_x: i32,
    origin_y: i32,
    w: usize,
    h: usize,
    px: Vec<[f32; 4]>,
}

impl ApronBuffer {
    #[inline]
    fn get(&self, gx: i32, gy: i32) -> Option<[f32; 4]> {
        let lx = gx - self.origin_x;
        let ly = gy - self.origin_y;
        if lx >= 0 && ly >= 0 && (lx as usize) < self.w && (ly as usize) < self.h {
            Some(self.px[ly as usize * self.w + lx as usize])
        } else {
            None
        }
    }
}

/// Evaluate a single bounded SVT tile `(mip, tile_x, tile_y, tile_size)` from a canonical
/// `MaterialDagRecipe` in `O(tile_size^2)` memory with zero tile-seam discontinuity.
pub fn cook_dag_tile(
    recipe: &MaterialDagRecipe,
    req: &SvtTileRequest,
) -> Result<CookedSvtTile, String> {
    let order = recipe.validate()?;
    if req.virtual_width == 0
        || req.virtual_height == 0
        || req.virtual_width > 16_384
        || req.virtual_height > 16_384
    {
        return Err("SvtTileRequest virtual dimensions must be within 1..=16384".into());
    }
    if !is_valid_svt_tile_size(req.tile_size) {
        return Err("SvtTileRequest tile_size must be 64, 128, or 256".into());
    }
    if req.mip > 15 {
        return Err("SvtTileRequest mip exceeds maximum (15)".into());
    }
    if req.udim_u >= recipe.udim_cols || req.udim_v >= recipe.udim_rows {
        return Err(format!(
            "SvtTileRequest UDIM ({},{}) out of recipe grid ({}x{})",
            req.udim_u, req.udim_v, recipe.udim_cols, recipe.udim_rows
        ));
    }

    let mip_w = (req.virtual_width >> req.mip).max(1);
    let mip_h = (req.virtual_height >> req.mip).max(1);
    let x0 = req.tile_x.checked_mul(req.tile_size).ok_or("tile_x overflow")?;
    let y0 = req.tile_y.checked_mul(req.tile_size).ok_or("tile_y overflow")?;
    if x0 >= mip_w || y0 >= mip_h {
        return Err(format!(
            "SvtTileRequest tile ({},{}) out of bounds for mip {} ({}x{}, tile_size={})",
            req.tile_x, req.tile_y, req.mip, mip_w, mip_h, req.tile_size
        ));
    }
    let out_w = req.tile_size.min(mip_w - x0);
    let out_h = req.tile_size.min(mip_h - y0);

    let mut by_id: BTreeMap<&str, &DagNodeSpec> = BTreeMap::new();
    for node in &recipe.nodes {
        by_id.insert(node.id.as_str(), node);
    }

    // Reverse topological halo computation so stencil ops (`normal`, `blur`) stay bit-exact across seams.
    let mut halos: BTreeMap<&str, i32> = BTreeMap::new();
    for id in order.iter().rev() {
        let h_cur = halos.get(id.as_str()).copied().unwrap_or(0);
        if let Some(node) = by_id.get(id.as_str()).copied() {
            let extra = match node.op.as_str() {
                "normal" => 1,
                "blur" | "directional_blur" => {
                    json_f32(&node.params, &recipe.params, "radius", 1.0).clamp(1.0, 8.0) as i32
                }
                "warp" => 1,
                _ => 0,
            };
            let need = (h_cur + extra).min(MAX_HALO);
            for dep in &node.inputs {
                let entry = halos.entry(dep.as_str()).or_insert(0);
                if need > *entry {
                    *entry = need;
                }
            }
        }
    }

    let ctx = EvalCtx {
        recipe,
        by_id,
        mip_w,
        mip_h,
        udim_u: req.udim_u,
        udim_v: req.udim_v,
        nyquist: (mip_w.min(mip_h) / 2).max(2) as i32,
    };

    let du = 1.0 / f64::from(mip_w);
    let dv = 1.0 / f64::from(mip_h);
    let mut evaluated: BTreeMap<String, ApronBuffer> = BTreeMap::new();

    for id in &order {
        let node = ctx.by_id[id.as_str()];
        let h_pad = halos.get(id.as_str()).copied().unwrap_or(0);
        let ox = x0 as i32 - h_pad;
        let oy = y0 as i32 - h_pad;
        let bw = (out_w as i32 + 2 * h_pad) as usize;
        let bh = (out_h as i32 + 2 * h_pad) as usize;
        let mut px = vec![[0.0f32; 4]; bw * bh];

        for ly in 0..bh {
            let gy = oy + ly as i32;
            for lx in 0..bw {
                let gx = ox + lx as i32;
                let (u, v) = ctx.uv_for(gx, gy);
                let sample_fn = |idx: usize, su: f64, sv: f64| -> [f32; 4] {
                    let Some(dep_id) = node.inputs.get(idx) else {
                        return [0.5, 0.5, 0.5, 1.0];
                    };
                    if let Some(buf) = evaluated.get(dep_id) {
                        let sgx_f = (su - f64::from(req.udim_u)) * f64::from(mip_w);
                        let sgy_f = (sv - f64::from(req.udim_v)) * f64::from(mip_h);
                        let sgx = sgx_f.round() as i32;
                        let sgy = sgy_f.round() as i32;
                        if (sgx_f - f64::from(sgx)).abs() < 1e-4
                            && (sgy_f - f64::from(sgy)).abs() < 1e-4
                        {
                            if let Some(val) = buf.get(sgx, sgy) {
                                return val;
                            }
                        }
                    }
                    ctx.eval_point(dep_id, su, sv, 0)
                };
                px[ly * bw + lx] = ctx.eval_op(node, u, v, du, dv, sample_fn);
            }
        }
        evaluated.insert(
            id.clone(),
            ApronBuffer {
                origin_x: ox,
                origin_y: oy,
                w: bw,
                h: bh,
                px,
            },
        );
    }

    let extract_tile = |buf: &ApronBuffer| -> Vec<[f32; 4]> {
        let mut out = Vec::with_capacity((out_w * out_h) as usize);
        for ty in 0..out_h as i32 {
            for tx in 0..out_w as i32 {
                out.push(
                    buf.get(x0 as i32 + tx, y0 as i32 + ty)
                        .unwrap_or([0.5, 0.5, 0.5, 1.0]),
                );
            }
        }
        out
    };

    let mut channel_buffers = BTreeMap::new();
    for (usage, node_id) in &recipe.channel_bindings {
        if let Some(buf) = evaluated.get(node_id) {
            channel_buffers.insert(usage.clone(), extract_tile(buf));
        }
    }
    if channel_buffers.is_empty() {
        if let Some(last) = order.last().and_then(|id| evaluated.get(id)) {
            channel_buffers.insert("albedo".to_string(), extract_tile(last));
        }
    }

    let find_chan = |names: &[&str]| -> Option<&Vec<[f32; 4]>> {
        for name in names {
            if let Some(b) = channel_buffers.get(*name) {
                return Some(b);
            }
        }
        None
    };

    let n = (out_w * out_h) as usize;
    let albedo_src = find_chan(&["albedo", "base_color", "baseColor", "color"])
        .or_else(|| channel_buffers.values().next());
    let normal_src = find_chan(&["normal", "normal_height", "normals"]);
    let height_src = find_chan(&["height", "displacement", "bump"]);
    let orm_src = find_chan(&["orm", "occlusion_roughness_metallic"]);
    let ao_src = find_chan(&["ao", "ambient_occlusion", "occlusion"]);
    let rough_src = find_chan(&["roughness", "rough"]);
    let metal_src = find_chan(&["metallic", "metalness", "metal"]);

    let mut albedo_rgba8 = Vec::with_capacity(n);
    let mut normal_height_rgba8 = Vec::with_capacity(n);
    let mut orm_rgba8 = Vec::with_capacity(n);
    let mut linear_hdr_rgba = Vec::with_capacity(n);

    for i in 0..n {
        let a = albedo_src.map(|b| b[i]).unwrap_or([0.5, 0.5, 0.5, 1.0]);
        let h_val = height_src
            .map(|b| clamp01(b[i][0]))
            .or_else(|| normal_src.map(|b| clamp01(b[i][3])))
            .unwrap_or_else(|| clamp01(luma_linear([a[0], a[1], a[2]])));
        let nrm = normal_src.map(|b| b[i]).unwrap_or([0.5, 0.5, 1.0, h_val]);

        let (ao, rough, metal) = if let Some(orm) = orm_src {
            (orm[i][0], orm[i][1], orm[i][2])
        } else {
            (
                ao_src.map(|b| b[i][0]).unwrap_or(1.0),
                rough_src.map(|b| b[i][0]).unwrap_or(0.65),
                metal_src.map(|b| b[i][0]).unwrap_or(0.0),
            )
        };

        albedo_rgba8.push([
            u8_from_unit(linear_to_srgb(a[0])),
            u8_from_unit(linear_to_srgb(a[1])),
            u8_from_unit(linear_to_srgb(a[2])),
            255,
        ]);
        normal_height_rgba8.push([
            u8_from_unit(nrm[0]),
            u8_from_unit(nrm[1]),
            u8_from_unit(nrm[2]),
            u8_from_unit(h_val),
        ]);
        orm_rgba8.push([u8_from_unit(ao), u8_from_unit(rough), u8_from_unit(metal), 255]);
        linear_hdr_rgba.push([a[0], a[1], a[2], h_val]);
    }

    Ok(CookedSvtTile {
        width: out_w,
        height: out_h,
        mip: req.mip,
        mip_width: mip_w,
        mip_height: mip_h,
        tile_x: req.tile_x,
        tile_y: req.tile_y,
        udim_u: req.udim_u,
        udim_v: req.udim_v,
        albedo_rgba8,
        normal_height_rgba8,
        orm_rgba8,
        linear_hdr_rgba,
        channel_buffers,
    })
}
