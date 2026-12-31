// Copyright (c) 2026 Timothy Charles Holborn. Licensed under CC BY-NC-ND 4.0
//! Resident SVT KTX2 v2.0 mip pyramid and lossless 16-bit OpenEXR 2.0 layer
//! cookers backed by bounded `O(tile_size^2)` tiles, wire-compatible with `etalon-render`.

use super::svt_dag_cook::{cook_dag_tile, SvtPbrChannel, SvtTileRequest};
use super::svt_dag_recipe::{HardwareDensityTier, MaterialDagRecipe};
use super::svt_exr::encode_openexr2_rgba16f;
use super::svt_ktx2::{
    decode_and_validate_svt_ktx2, encode_svt_ktx2, is_valid_svt_tile_size, SvtKtx2HeaderInfo,
    SvtKtx2Metadata, SVT_MAX_VIRTUAL_DIM,
};
use super::u8_from_unit;

/// Canonical ordered `H0..H6` hardware density tier ladder.
pub const ALL_HARDWARE_DENSITY_TIERS: [HardwareDensityTier; 7] = [
    HardwareDensityTier::H0,
    HardwareDensityTier::H1,
    HardwareDensityTier::H2,
    HardwareDensityTier::H3,
    HardwareDensityTier::H4,
    HardwareDensityTier::H5,
    HardwareDensityTier::H6,
];

/// Validated smallest-mip-first KTX2 pyramid cooked for one hardware density tier (`H0..H6`).
#[derive(Debug, Clone)]
pub struct CookedTierKtx2Pyramid {
    pub tier: HardwareDensityTier,
    pub channel: SvtPbrChannel,
    pub bytes: Vec<u8>,
    pub header: SvtKtx2HeaderInfo,
}

fn downsample_rgba8_2x(
    w: u32,
    h: u32,
    src: &[[u8; 4]],
    is_normal_height: bool,
) -> (u32, u32, Vec<[u8; 4]>) {
    let nw = (w / 2).max(1);
    let nh = (h / 2).max(1);
    let mut dst = Vec::with_capacity((nw * nh) as usize);
    for y in 0..nh {
        for x in 0..nw {
            let mut acc = [0u32; 4];
            let mut cnt = 0u32;
            for dy in 0..2 {
                let sy = (y * 2 + dy).min(h - 1);
                for dx in 0..2 {
                    let sx = (x * 2 + dx).min(w - 1);
                    let p = src[(sy * w + sx) as usize];
                    for c in 0..4 {
                        acc[c] += u32::from(p[c]);
                    }
                    cnt += 1;
                }
            }
            if is_normal_height {
                let nx = (acc[0] as f32 / (cnt as f32 * 255.0)) * 2.0 - 1.0;
                let ny = (acc[1] as f32 / (cnt as f32 * 255.0)) * 2.0 - 1.0;
                let nz = (acc[2] as f32 / (cnt as f32 * 255.0)) * 2.0 - 1.0;
                let len = (nx * nx + ny * ny + nz * nz).sqrt().max(1e-5);
                dst.push([
                    u8_from_unit((nx / len) * 0.5 + 0.5),
                    u8_from_unit((ny / len) * 0.5 + 0.5),
                    u8_from_unit((nz / len) * 0.5 + 0.5),
                    (acc[3] / cnt) as u8,
                ]);
            } else {
                dst.push([
                    (acc[0] / cnt) as u8,
                    (acc[1] / cnt) as u8,
                    (acc[2] / cnt) as u8,
                    (acc[3] / cnt) as u8,
                ]);
            }
        }
    }
    (nw, nh, dst)
}

fn build_svt_mip_levels(
    recipe: &MaterialDagRecipe,
    base_res: u32,
    tile_size: u32,
    channel: SvtPbrChannel,
) -> Result<Vec<Vec<u8>>, String> {
    if base_res == 0 || base_res > 2048 || !base_res.is_power_of_two() {
        return Err("Resident KTX2 pyramid base_res must be a power of two within 1..=2048".into());
    }
    if !is_valid_svt_tile_size(tile_size) {
        return Err("SVT KTX2 tile_size must be 64, 128, or 256".into());
    }
    let tiles_per_side = base_res.div_ceil(tile_size);
    let mut base_px = vec![[0u8; 4]; (base_res * base_res) as usize];

    for ty in 0..tiles_per_side {
        for tx in 0..tiles_per_side {
            let tile = cook_dag_tile(
                recipe,
                &SvtTileRequest {
                    virtual_width: base_res,
                    virtual_height: base_res,
                    mip: 0,
                    tile_x: tx,
                    tile_y: ty,
                    tile_size,
                    udim_u: 0,
                    udim_v: 0,
                },
            )?;
            let src = match channel {
                SvtPbrChannel::Albedo => &tile.albedo_rgba8,
                SvtPbrChannel::NormalHeight => &tile.normal_height_rgba8,
                SvtPbrChannel::Orm => &tile.orm_rgba8,
            };
            for py in 0..tile.height {
                let dst_y = ty * tile_size + py;
                for px in 0..tile.width {
                    let dst_x = tx * tile_size + px;
                    base_px[(dst_y * base_res + dst_x) as usize] =
                        src[(py * tile.width + px) as usize];
                }
            }
        }
    }

    let mut mip_levels = Vec::new();
    let mut cur_w = base_res;
    let mut cur_h = base_res;
    let mut cur_px = base_px;
    loop {
        let mut flat = Vec::with_capacity(cur_px.len() * 4);
        for p in &cur_px {
            flat.extend_from_slice(p);
        }
        mip_levels.push(flat);
        if cur_w == 1 && cur_h == 1 {
            break;
        }
        let (nw, nh, next_px) =
            downsample_rgba8_2x(cur_w, cur_h, &cur_px, channel == SvtPbrChannel::NormalHeight);
        cur_w = nw;
        cur_h = nh;
        cur_px = next_px;
    }
    Ok(mip_levels)
}

fn encode_svt_tier_from_mips(
    recipe: &MaterialDagRecipe,
    base_res: u32,
    target_virtual_width: u32,
    target_virtual_height: u32,
    tile_size: u32,
    tier_profile: &str,
    channel: SvtPbrChannel,
    dag_sha256: &str,
    mip_levels: &[Vec<u8>],
) -> Result<Vec<u8>, String> {
    if target_virtual_width == 0
        || target_virtual_height == 0
        || target_virtual_width > SVT_MAX_VIRTUAL_DIM
        || target_virtual_height > SVT_MAX_VIRTUAL_DIM
    {
        return Err("SVT target virtual dimensions must be within 1..=16384".into());
    }
    let meta = SvtKtx2Metadata {
        vk_format: channel.vk_format(),
        base_width: base_res,
        base_height: base_res,
        tile_size,
        virtual_width: base_res,
        virtual_height: base_res,
        udim_cols: recipe.udim_cols,
        udim_rows: recipe.udim_rows,
        target_virtual_width: Some(target_virtual_width),
        target_virtual_height: Some(target_virtual_height),
        tier_profile: tier_profile.to_string(),
        dag_sha256: Some(dag_sha256.to_string()),
        channel: Some(channel.as_str().to_string()),
    };
    encode_svt_ktx2(&meta, mip_levels)
}

/// Cook a resident KTX2 v2.0 SVT mip pyramid (`base_res` down to `1x1`) in bounded tiles.
/// Sets `qualia.svt.virtual_width = base_res` and `qualia.svt.virtual_height = base_res` for
/// strict `etalon-render::parse_svt_ktx2_spec` wire compatibility, while recording any higher
/// target virtual resolution in `qualia.svt.target_virtual_width` / `target_virtual_height`.
pub fn cook_svt_ktx2_pyramid(
    recipe: &MaterialDagRecipe,
    base_res: u32,
    target_virtual_width: u32,
    target_virtual_height: u32,
    tile_size: u32,
    tier_profile: &str,
    channel: SvtPbrChannel,
) -> Result<Vec<u8>, String> {
    let mip_levels = build_svt_mip_levels(recipe, base_res, tile_size, channel)?;
    let dag_sha256 = recipe.sha256_hex()?;
    encode_svt_tier_from_mips(
        recipe,
        base_res,
        target_virtual_width,
        target_virtual_height,
        tile_size,
        tier_profile,
        channel,
        &dag_sha256,
        &mip_levels,
    )
}

/// Cook a lossless 16-bit half-float (`RGBA16F`) OpenEXR 2.0 master layer (`RGB = linear albedo`,
/// `A = linear height`) in bounded tiles without full-resolution intermediate DAG allocations.
pub fn cook_exr_16bit_layer(
    recipe: &MaterialDagRecipe,
    width: u32,
    height: u32,
    tile_size: u32,
    udim_u: u32,
    udim_v: u32,
) -> Result<Vec<u8>, String> {
    if width == 0 || height == 0 || width > 2048 || height > 2048 {
        return Err("Cooked OpenEXR layer dimensions must be within 1..=2048".into());
    }
    if !is_valid_svt_tile_size(tile_size) {
        return Err("Cooked OpenEXR tile_size must be 64, 128, or 256".into());
    }
    let tiles_x = width.div_ceil(tile_size);
    let tiles_y = height.div_ceil(tile_size);
    let mut linear = vec![[0.0f32; 4]; (width * height) as usize];

    for ty in 0..tiles_y {
        for tx in 0..tiles_x {
            let tile = cook_dag_tile(
                recipe,
                &SvtTileRequest {
                    virtual_width: width,
                    virtual_height: height,
                    mip: 0,
                    tile_x: tx,
                    tile_y: ty,
                    tile_size,
                    udim_u,
                    udim_v,
                },
            )?;
            for py in 0..tile.height {
                let dst_y = ty * tile_size + py;
                for px in 0..tile.width {
                    let dst_x = tx * tile_size + px;
                    linear[(dst_y * width + dst_x) as usize] =
                        tile.linear_hdr_rgba[(py * tile.width + px) as usize];
                }
            }
        }
    }
    encode_openexr2_rgba16f(width, height, &linear)
}

/// Cook validated smallest-mip-first KTX2 v2.0 SVT pyramids across the supplied `H0..H6`
/// hardware density tiers (`target_virtual_width`/`height` bound per tier profile).
pub fn cook_svt_ktx2_tier_pyramid_set(
    recipe: &MaterialDagRecipe,
    tiers: &[HardwareDensityTier],
    base_res: u32,
    tile_size: u32,
    channel: SvtPbrChannel,
) -> Result<Vec<CookedTierKtx2Pyramid>, String> {
    if tiers.is_empty() {
        return Err("cook_svt_ktx2_tier_pyramid_set requires at least one hardware density tier".into());
    }
    let mip_levels = build_svt_mip_levels(recipe, base_res, tile_size, channel)?;
    let dag_sha256 = recipe.sha256_hex()?;
    let mut out = Vec::with_capacity(tiers.len());
    for &tier in tiers {
        let target_res = tier.target_resolution();
        let bytes = encode_svt_tier_from_mips(
            recipe,
            base_res,
            target_res,
            target_res,
            tile_size,
            tier.tier_profile(),
            channel,
            &dag_sha256,
            &mip_levels,
        )?;
        let header = decode_and_validate_svt_ktx2(&bytes)?;
        if !header.smallest_mip_first {
            return Err(format!(
                "Cooked KTX2 pyramid for tier {} violated smallest-mip-first order",
                tier.as_str()
            ));
        }
        out.push(CookedTierKtx2Pyramid {
            tier,
            channel,
            bytes,
            header,
        });
    }
    Ok(out)
}

