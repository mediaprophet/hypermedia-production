//! Wave 15 Atomic Radiance & Image Codec Primitives (18 morphisms, `#1,187–#1,204`).
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

use super::{check_fields, finish, opt_bool, opt_f64, opt_i64};
use crate::workspace_bridge::{
    codecs::{
        wb_decode_ktx2_rgba, wb_decode_openexr2, wb_decode_tiff_rgba, wb_encode_ktx2_spec,
        wb_encode_openexr2, wb_encode_tiff_rgba,
    },
    imaging::{
        wb_blur_or_sharpen_rgba, wb_chroma_key_rgba, wb_encode_png, wb_focus_stack_laplacian_rgba,
        wb_grade_curves_hsl_rgba, wb_quantize_dither_rgba, wb_resample_rgba,
        wb_sobel_normal_ao_rgba, wb_ssim_psnr_rgba, wb_synthesize_sky_rgba,
    },
};
use crate::{graphics::Rgba, Args, Artifact, AssetHost};
use std::collections::BTreeMap;
use vibe::Value;

impl AssetHost<'_> {
    pub(super) fn try_w15_radiance_codecs(
        &mut self,
        id: &str,
        args: &Args,
    ) -> Option<Result<Value, String>> {
        match id {
            "hypermedia.radiance.encode_openexr" => Some(self.w15_encode_openexr(args)),
            "hypermedia.radiance.decode_openexr" => Some(self.w15_decode_openexr(args)),
            "hypermedia.radiance.encode_ktx2" => Some(self.w15_encode_ktx2(args)),
            "hypermedia.radiance.decode_ktx2" => Some(self.w15_decode_ktx2(args)),
            "hypermedia.radiance.encode_tiff" => Some(self.w15_encode_tiff(args)),
            "hypermedia.radiance.decode_tiff" => Some(self.w15_decode_tiff(args)),
            "hypermedia.radiance.resample_lanczos" => Some(self.w15_resample(args, "lanczos3")),
            "hypermedia.radiance.resample_catmull_rom" => Some(self.w15_resample(args, "catmull_rom")),
            "hypermedia.radiance.gaussian_blur" => Some(self.w15_blur_or_sharp(args, false)),
            "hypermedia.radiance.unsharp_mask" => Some(self.w15_blur_or_sharp(args, true)),
            "hypermedia.radiance.focus_stack_laplacian" => Some(self.w15_focus_stack(args)),
            "hypermedia.radiance.chroma_key_despill" => Some(self.w15_chroma_key(args)),
            "hypermedia.radiance.quantize_octree_palette" => Some(self.w15_quantize(args)),
            "hypermedia.radiance.grade_levels_curves" => Some(self.w15_levels(args)),
            "hypermedia.radiance.grade_hsl_shift" => Some(self.w15_hsl(args)),
            "hypermedia.radiance.compute_ssim_psnr" => Some(self.w15_ssim_psnr(args)),
            "hypermedia.radiance.synthesize_rayleigh_sky" => Some(self.w15_sky(args)),
            "hypermedia.radiance.compute_luma_histogram" => Some(self.w15_histogram(args)),
            _ => None,
        }
    }

    fn w15_encode_openexr(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["rgba", "srgb_to_linear"])?;
        let srgb = opt_bool(args, "srgb_to_linear", true)?;
        let img = self.wb_rgba_or_synth(args, "rgba", 64, 64)?;
        let bytes = wb_encode_openexr2(&img, srgb)?;
        let mut out = BTreeMap::new();
        out.insert("format".into(), Value::String("openexr_2_rgba16f".into()));
        out.insert("bytes".into(), Value::I64(bytes.len() as i64));
        let (h, d) = self.wb_store_binary("w15_exr", "exr", "exr", bytes)?;
        finish(out, h, d)
    }

    fn w15_decode_openexr(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["source", "linear_to_srgb"])?;
        let l2s = opt_bool(args, "linear_to_srgb", true)?;
        let bytes = if let Some(s) = args.get("source") {
            match self.workspace.get(s)? {
                Artifact::Encoded(r) => r.bytes.clone(),
                _ => return Err("source must be an encoded OpenEXR resource".into()),
            }
        } else {
            let synth = self.wb_rgba_or_synth(args, "source", 32, 32)?;
            wb_encode_openexr2(&synth, true)?
        };
        let img = wb_decode_openexr2(&bytes, l2s)?;
        let mut out = BTreeMap::new();
        out.insert("width".into(), Value::I64(img.width as i64));
        out.insert("height".into(), Value::I64(img.height as i64));
        let (h, d) = self.wb_commit_rgba(img)?;
        finish(out, h, d)
    }

    fn w15_encode_ktx2(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["rgba", "srgb"])?;
        let srgb = opt_bool(args, "srgb", true)?;
        let img = self.wb_rgba_or_synth(args, "rgba", 64, 64)?;
        let bytes = wb_encode_ktx2_spec(&img, srgb);
        let mut out = BTreeMap::new();
        out.insert("format".into(), Value::String("ktx2_v2_dfd92".into()));
        out.insert("bytes".into(), Value::I64(bytes.len() as i64));
        let (h, d) = self.wb_store_binary("w15_ktx2", "ktx2", "ktx2", bytes)?;
        finish(out, h, d)
    }

    fn w15_decode_ktx2(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["source"])?;
        let bytes = if let Some(s) = args.get("source") {
            match self.workspace.get(s)? {
                Artifact::Encoded(r) => r.bytes.clone(),
                _ => return Err("source must be an encoded KTX2 resource".into()),
            }
        } else {
            let synth = self.wb_rgba_or_synth(args, "source", 32, 32)?;
            wb_encode_ktx2_spec(&synth, true)
        };
        let img = wb_decode_ktx2_rgba(&bytes)?;
        let mut out = BTreeMap::new();
        out.insert("width".into(), Value::I64(img.width as i64));
        out.insert("height".into(), Value::I64(img.height as i64));
        let (h, d) = self.wb_commit_rgba(img)?;
        finish(out, h, d)
    }

    fn w15_encode_tiff(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["rgba"])?;
        let img = self.wb_rgba_or_synth(args, "rgba", 64, 64)?;
        let bytes = wb_encode_tiff_rgba(&img);
        let mut out = BTreeMap::new();
        out.insert("format".into(), Value::String("tiff_6_rgba8".into()));
        out.insert("bytes".into(), Value::I64(bytes.len() as i64));
        let (h, d) = self.wb_store_binary("w15_tiff", "tiff", "tiff", bytes)?;
        finish(out, h, d)
    }

    fn w15_decode_tiff(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["source"])?;
        let bytes = if let Some(s) = args.get("source") {
            match self.workspace.get(s)? {
                Artifact::Encoded(r) => r.bytes.clone(),
                _ => return Err("source must be an encoded TIFF resource".into()),
            }
        } else {
            let synth = self.wb_rgba_or_synth(args, "source", 32, 32)?;
            wb_encode_tiff_rgba(&synth)
        };
        let img = wb_decode_tiff_rgba(&bytes)?;
        let mut out = BTreeMap::new();
        out.insert("width".into(), Value::I64(img.width as i64));
        out.insert("height".into(), Value::I64(img.height as i64));
        let (h, d) = self.wb_commit_rgba(img)?;
        finish(out, h, d)
    }

    fn w15_resample(&mut self, args: &Args, kernel: &str) -> Result<Value, String> {
        check_fields(args, &["rgba", "width_px", "height_px"])?;
        let src = self.wb_rgba_or_synth(args, "rgba", 64, 64)?;
        let w = opt_i64(args, "width_px", (src.width * 2) as i64, 1, 4_096)? as u32;
        let h = opt_i64(args, "height_px", (src.height * 2) as i64, 1, 4_096)? as u32;
        let dst = wb_resample_rgba(&src, w, h, kernel);
        let mut out = BTreeMap::new();
        out.insert("kernel".into(), Value::String(kernel.into()));
        out.insert("width_px".into(), Value::I64(dst.width as i64));
        out.insert("height_px".into(), Value::I64(dst.height as i64));
        let (hnd, d) = self.wb_commit_rgba(dst)?;
        finish(out, hnd, d)
    }

    fn w15_blur_or_sharp(&mut self, args: &Args, sharpen: bool) -> Result<Value, String> {
        check_fields(args, &["rgba", "radius_px"])?;
        let src = self.wb_rgba_or_synth(args, "rgba", 64, 64)?;
        let r = opt_f64(args, "radius_px", 2.0, 0.5, 128.0)?;
        let dst = wb_blur_or_sharpen_rgba(&src, r, sharpen);
        let mut out = BTreeMap::new();
        out.insert("radius_px".into(), Value::F64(r));
        out.insert("mode".into(), Value::String(if sharpen { "unsharp_mask" } else { "gaussian_blur" }.into()));
        let (hnd, d) = self.wb_commit_rgba(dst)?;
        finish(out, hnd, d)
    }

    fn w15_focus_stack(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["brackets", "rgba"])?;
        let stack: Vec<Rgba> = if let Some(v) = args.get("brackets") {
            let items = crate::list(v)?;
            if items.is_empty() || items.len() > 64 {
                return Err("brackets requires 1..=64 RGBA handles".into());
            }
            items.iter().map(|i| self.rgba(i).cloned()).collect::<Result<_, _>>()?
        } else {
            let a = self.wb_rgba_or_synth(args, "rgba", 64, 64)?;
            let b = wb_blur_or_sharpen_rgba(&a, 2.0, true);
            vec![a, b]
        };
        let count = stack.len() as i64;
        let fused = wb_focus_stack_laplacian_rgba(&stack)?;
        let mut out = BTreeMap::new();
        out.insert("fused_bracket_count".into(), Value::I64(count));
        let (hnd, d) = self.wb_commit_rgba(fused)?;
        finish(out, hnd, d)
    }

    fn w15_chroma_key(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["rgba", "despill"])?;
        let src = self.wb_rgba_or_synth(args, "rgba", 64, 64)?;
        let desp = opt_f64(args, "despill", 0.75, 0.0, 1.0)?;
        let (res, mean_a) = wb_chroma_key_rgba(&src, desp);
        let mut out = BTreeMap::new();
        out.insert("mean_alpha".into(), Value::F64(mean_a));
        let (hnd, d) = self.wb_commit_rgba(res)?;
        finish(out, hnd, d)
    }

    fn w15_quantize(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["rgba", "max_colors", "dither"])?;
        let src = self.wb_rgba_or_synth(args, "rgba", 64, 64)?;
        let mc = opt_i64(args, "max_colors", 32, 2, 256)? as usize;
        let dither = opt_bool(args, "dither", true)?;
        let (res, pal_n) = wb_quantize_dither_rgba(&src, mc, dither);
        let mut out = BTreeMap::new();
        out.insert("palette_size".into(), Value::I64(pal_n as i64));
        let (hnd, d) = self.wb_commit_rgba(res)?;
        finish(out, hnd, d)
    }

    fn w15_levels(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["rgba", "black_point", "white_point", "gamma"])?;
        let src = self.wb_rgba_or_synth(args, "rgba", 64, 64)?;
        let bp = opt_f64(args, "black_point", 0.02, 0.0, 0.9)?;
        let wp = opt_f64(args, "white_point", 0.98, 0.1, 1.0)?;
        let g = opt_f64(args, "gamma", 1.0, 0.1, 10.0)?;
        let res = wb_grade_curves_hsl_rgba(&src, bp, wp, g, 0.0, 1.0, 0.0);
        let mut out = BTreeMap::new();
        out.insert("gamma".into(), Value::F64(g));
        let (hnd, d) = self.wb_commit_rgba(res)?;
        finish(out, hnd, d)
    }

    fn w15_hsl(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["rgba", "hue_shift_deg", "sat_scale", "lum_shift"])?;
        let src = self.wb_rgba_or_synth(args, "rgba", 64, 64)?;
        let dh = opt_f64(args, "hue_shift_deg", 12.0, -180.0, 180.0)?;
        let s = opt_f64(args, "sat_scale", 1.1, 0.0, 4.0)?;
        let l = opt_f64(args, "lum_shift", 0.0, -1.0, 1.0)?;
        let res = wb_grade_curves_hsl_rgba(&src, 0.0, 1.0, 1.0, dh, s, l);
        let mut out = BTreeMap::new();
        out.insert("hue_shift_deg".into(), Value::F64(dh));
        let (hnd, d) = self.wb_commit_rgba(res)?;
        finish(out, hnd, d)
    }

    fn w15_ssim_psnr(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["reference", "candidate"])?;
        let a = self.wb_rgba_or_synth(args, "reference", 64, 64)?;
        let b = if args.contains_key("candidate") {
            self.wb_rgba_or_synth(args, "candidate", 64, 64)?
        } else {
            a.clone()
        };
        let (ssim, psnr) = wb_ssim_psnr_rgba(&a, &b);
        let png = wb_encode_png(&b)?;
        let mut out = BTreeMap::new();
        out.insert("ssim".into(), Value::F64(ssim));
        out.insert("psnr_db".into(), Value::F64(psnr));
        let (hnd, d) = self.wb_store_binary("w15_ssim", "png", "png", png)?;
        finish(out, hnd, d)
    }

    fn w15_sky(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["width_px", "height_px", "sun_elev_deg", "turbidity"])?;
        let w = opt_i64(args, "width_px", 256, 1, 4_096)? as u32;
        let h = opt_i64(args, "height_px", 128, 1, 2_048)? as u32;
        let el = opt_f64(args, "sun_elev_deg", 28.0, -15.0, 90.0)?;
        let tb = opt_f64(args, "turbidity", 2.5, 1.0, 10.0)?;
        let sky = wb_synthesize_sky_rgba(w, h, el, tb);
        let mut out = BTreeMap::new();
        out.insert("width_px".into(), Value::I64(sky.width as i64));
        out.insert("height_px".into(), Value::I64(sky.height as i64));
        let (hnd, d) = self.wb_commit_rgba(sky)?;
        finish(out, hnd, d)
    }

    fn w15_histogram(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["rgba", "bins"])?;
        let src = self.wb_rgba_or_synth(args, "rgba", 64, 64)?;
        let bins = opt_i64(args, "bins", 16, 4, 256)? as usize;
        let mut hist = vec![0u64; bins];
        for px in &src.pixels {
            let l = (0.2126 * px[0] as f64 + 0.7152 * px[1] as f64 + 0.0722 * px[2] as f64) / 255.0;
            let idx = ((l * bins as f64).floor() as usize).min(bins - 1);
            hist[idx] += 1;
        }
        let mut out = BTreeMap::new();
        out.insert("pixel_count".into(), Value::I64(src.pixels.len() as i64));
        out.insert("bins".into(), Value::List(hist.iter().map(|&c| Value::U64(c)).collect()));
        let normal = wb_sobel_normal_ao_rgba(&src, 1.0);
        let (hnd, d) = self.wb_commit_rgba(normal)?;
        finish(out, hnd, d)
    }
}
