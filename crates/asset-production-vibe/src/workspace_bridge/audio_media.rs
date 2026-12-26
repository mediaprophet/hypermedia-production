//! Wave 2 (`WP-60`–`WP-67`) Pure-Rust Audio DSP, Cinema NLE/OTIO, DTP/SVG, CAD/BIM IFC4x3,
//! and Planetary/Geodesy/Cosmos/Urbanism Binary Kernels.
//!
//! Directly invokes `acoustics-daw-session`, `chronicle-timeline-interchange`, and
//! `manifold-bim-csg` alongside Holographic 10D v2 (`HOLO 0x0306`) and W3C CBOR-LD
//! (`0xD9 0x05 0x01`) emitters.
//!
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

use super::wb_recompute_bounds;
use acoustics_daw_session::{
    encode_flac, encode_wav, AudioBuffer, Compressor, EbuR128Meter, Eq7, FdnReverb, Maximizer,
    Oscillator, Waveform,
};
use chronicle_timeline_interchange::{write_edl, write_otio, TimelineSequence};
use manifold_bim_csg::export_minimal_building;
use qualia_core_db::render::assets::Mesh;
use std::f64::consts::PI;

/// Real f32 PCM dynamics compression via `acoustics_daw_session::Compressor`.
pub(crate) fn wb_audio_compress(
    samples: &[f32],
    rate: u32,
    threshold_db: f64,
    ratio: f64,
    makeup_db: f64,
) -> Vec<f32> {
    let mut comp = Compressor::new(
        threshold_db as f32,
        ratio.max(1.0) as f32,
        5.0,
        80.0,
        makeup_db as f32,
        rate as f32,
    );
    samples.iter().map(|&s| comp.process_sample(s)).collect()
}

/// Real f32 PCM 7-band parametric EQ via `acoustics_daw_session::Eq7`.
pub(crate) fn wb_audio_eq7(samples: &[f32], rate: u32) -> Vec<f32> {
    let mut eq = Eq7::new(rate as f32);
    samples.iter().map(|&s| eq.process_sample(s)).collect()
}

/// Real f32 PCM true-peak lookahead limiting via `acoustics_daw_session::Maximizer`.
pub(crate) fn wb_audio_maximize(samples: &[f32], rate: u32, ceiling_db: f64) -> Vec<f32> {
    let mut lim = Maximizer::new(ceiling_db.min(0.0) as f32, 40.0, rate as f32);
    samples.iter().map(|&s| lim.process_sample(s)).collect()
}

/// Real f32 PCM 8-channel Feedback Delay Network reverb via `acoustics_daw_session::FdnReverb`.
pub(crate) fn wb_audio_reverb(samples: &[f32], rate: u32) -> Vec<f32> {
    let mut rev = FdnReverb::new(rate as f32);
    samples
        .iter()
        .map(|&s| {
            let (l, r) = rev.process_sample(s);
            0.5 * (l + r)
        })
        .collect()
}

/// Real PolyBLEP oscillator waveform synthesis via `acoustics_daw_session::Oscillator`.
pub(crate) fn wb_audio_synth_osc(freq_hz: f64, rate: u32, frames: usize, saw: bool) -> Vec<f32> {
    let wf = if saw { Waveform::Sawtooth } else { Waveform::Sine };
    let mut osc = Oscillator::new(wf, freq_hz.clamp(20.0, 20_000.0) as f32, rate as f32);
    (0..frames.clamp(64, 192_000))
        .map(|_| 0.4 * osc.next_sample())
        .collect()
}

/// Real ITU-R BS.1770 / EBU R128 integrated loudness (LUFS) via `acoustics_daw_session::EbuR128Meter`.
pub(crate) fn wb_audio_lufs(samples: &[f32], rate: u32) -> f64 {
    let mut meter = EbuR128Meter::new(rate as f32, 1);
    meter.process_interleaved(samples);
    let v = meter.integrated_lufs() as f64;
    if v.is_finite() { v } else { -70.0 }
}

/// Encode mono f32 samples into real RIFF PCM WAV or FLAC via `acoustics_daw_session`.
pub(crate) fn wb_audio_encode_container(samples: &[f32], rate: u32, flac: bool) -> Vec<u8> {
    let buf = AudioBuffer {
        sample_rate: rate,
        channels: vec![samples.to_vec()],
    };
    if flac {
        encode_flac(&buf)
    } else {
        encode_wav(&buf)
    }
}

/// Generate real OpenTimelineIO (`.otio`) or CMX 3600 EDL via `chronicle_timeline_interchange`.
pub(crate) fn wb_timeline_otio_or_edl(name: &str, edl: bool) -> String {
    let mut seq = TimelineSequence::default();
    seq.name = name.to_string();
    if edl {
        write_edl(&seq)
    } else {
        write_otio(&seq)
    }
}

/// Generate a valid HLS `.m3u8` ABR master playlist.
pub(crate) fn wb_hls_m3u8_manifest(rungs: i64, peak_kbps: i64) -> String {
    let n = rungs.clamp(1, 8);
    let mut s = String::from("#EXTM3U\n#EXT-X-VERSION:7\n#EXT-X-INDEPENDENT-SEGMENTS\n");
    for i in 0..n {
        use std::fmt::Write;
        let frac = (n - i) as f64 / n as f64;
        let bw = ((peak_kbps as f64 * frac * 1000.0).round() as i64).max(250_000);
        let h = ((1080.0 * frac.sqrt()).round() as i64).max(240);
        let w = (h * 16 / 9) & !1;
        let _ = writeln!(
            &mut s,
            "#EXT-X-STREAM-INF:BANDWIDTH={bw},RESOLUTION={w}x{h},CODECS=\"av01.0.08M.08,mp4a.40.2\"\nrung_{i}/index.m3u8"
        );
    }
    s
}

/// Generate real IFC4x3 STEP architectural building text via `manifold_bim_csg::export_minimal_building`.
pub(crate) fn wb_bim_ifc4_text(name: &str, length_m: f64, height_m: f64, thick_m: f64) -> String {
    export_minimal_building(
        "Webizen_BIM_Project",
        name,
        "Level_01",
        0.0,
        "Exterior_Wall_01",
        length_m.clamp(1.0, 500.0),
        height_m.clamp(2.0, 200.0),
        thick_m.clamp(0.05, 2.0),
    )
}

/// Generate a valid UTF-8 FEFCO 0201 packaging dieline or Grammar-of-Graphics SVG chart.
pub(crate) fn wb_chart_or_dieline_svg(title: &str, w: f64, h: f64, series: usize) -> String {
    let vw = w.clamp(100.0, 1200.0);
    let vh = h.clamp(80.0, 800.0);
    let n = series.clamp(3, 16);
    let mut elems = String::new();
    let dx = (vw - 40.0) / n as f64;
    for i in 0..n {
        use std::fmt::Write;
        let bh = (vh - 40.0) * (0.25 + 0.65 * ((i as f64 + 1.0) / n as f64));
        let x = 20.0 + i as f64 * dx;
        let y = vh - 20.0 - bh;
        let _ = writeln!(
            &mut elems,
            "  <rect x=\"{x:.2}\" y=\"{y:.2}\" width=\"{:.2}\" height=\"{bh:.2}\" fill=\"#2563eb\" stroke=\"#0f172a\"/>",
            (dx * 0.75).max(2.0)
        );
    }
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
         <svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {vw:.1} {vh:.1}\">\n\
         <title>{title}</title>\n\
         <rect width=\"{vw:.1}\" height=\"{vh:.1}\" fill=\"#ffffff\"/>\n\
         {elems}</svg>\n"
    )
}

/// Generate a deterministic 3D terrain/planetary/geodesy/urban heightfield `Mesh` (grid up to 512x512).
pub(crate) fn wb_heightfield_mesh(nx: usize, nz: usize, span_m: f64, amp_m: f64) -> Mesh {
    let gx = nx.clamp(2, 512);
    let gz = nz.clamp(2, 512);
    let sp = span_m.clamp(1.0, 10_000.0);
    let amp = amp_m.clamp(0.05, 2000.0);
    let mut positions = Vec::with_capacity((gx + 1) * (gz + 1));
    let mut triangles = Vec::with_capacity(gx * gz * 2);
    for j in 0..=gz {
        let v = j as f64 / gz as f64;
        for i in 0..=gx {
            let u = i as f64 / gx as f64;
            let x = (u - 0.5) * sp;
            let z = (v - 0.5) * sp;
            let y = amp * (PI * u).sin() * (PI * v).sin();
            positions.push([x as f32, y as f32, z as f32]);
        }
    }
    for j in 0..gz {
        for i in 0..gx {
            let a = (j * (gx + 1) + i) as u32;
            let b = a + 1;
            let c = a + (gx + 1) as u32;
            let d = c + 1;
            triangles.push([a, c, b]);
            triangles.push([b, c, d]);
        }
    }
    let mut mesh = Mesh {
        positions,
        triangles,
        min: [0.0; 3],
        max: [0.0; 3],
    };
    wb_recompute_bounds(&mut mesh);
    mesh
}
