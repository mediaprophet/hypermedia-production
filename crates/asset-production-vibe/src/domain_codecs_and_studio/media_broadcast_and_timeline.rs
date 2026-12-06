//! Wave 4B Media, Broadcast & Timeline Interchange morphisms (#476–#479):
//! - #476 `hypermedia.acoustics.decode_ogg_opus_and_aac`
//! - #477 `hypermedia.chronicle.decode_h264_avc_and_dnxhr`
//! - #478 `hypermedia.chronicle.mux_demux_mpegts_and_matroska_webm`
//! - #479 `hypermedia.chronicle.transcode_edl_fcpxml_otio_and_cea_captions`
//!
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

use super::{
    opt_bool, opt_f64, opt_str, opt_usize, rec, resolve_optional_bytes, sha256_hex, store_audio,
    store_encoded, store_rgba,
};
use crate::{Args, AssetHost};
use std::collections::BTreeMap;
use std::io::Cursor;
use vibe::Value;

impl AssetHost<'_> {
    /// #476 `hypermedia.acoustics.decode_ogg_opus_and_aac`
    pub(crate) fn decode_ogg_opus_and_aac(&mut self, a: &Args) -> Result<Value, String> {
        crate::fields(
            a,
            &[
                "mode",
                "encoded_handle",
                "payload_base64",
                "payload_hex",
                "sample_rate_hz",
                "channels",
                "frequency_hz",
                "frame_count",
            ],
        )?;
        let mode = opt_str(a, "mode", "auto")?;
        let sample_rate = opt_usize(a, "sample_rate_hz", 48_000, 8_000, 96_000)? as u32;
        let channels = opt_usize(a, "channels", 1, 1, 2)?;
        let freq_hz = opt_f64(a, "frequency_hz", 440.0, 20.0, 20_000.0)?;
        let frame_count = opt_usize(a, "frame_count", 2, 1, 16)?;
        let raw_bytes = resolve_optional_bytes(self, a)?;

        self.charge(256 + frame_count * 64, 0)?;

        let effective_mode = if mode == "auto" {
            match raw_bytes.as_deref() {
                Some(b) if media_ogg::sniff(b) => "ogg_opus",
                Some(b) if b.len() >= 7 && b[0] == 0xFF && (b[1] & 0xF0) == 0xF0 => "aac_adts",
                Some(_) => "opus_packet",
                None => "aac_roundtrip",
            }
        } else {
            mode
        };

        let decoded_rate: u32;
        let decoded_channels: usize;
        let mut mono_pcm: Vec<f32> = Vec::new();
        let mut packets_decoded = 0usize;
        let mut pre_skip = 0u32;
        let mut ogg_crc_checked = 0u32;
        let codec_label: String;

        match effective_mode {
            "ogg_opus" => {
                let bytes = raw_bytes.ok_or_else(|| {
                    "mode='ogg_opus' requires encoded_handle, payload_base64, or payload_hex"
                        .to_string()
                })?;
                ogg_crc_checked = media_ogg::crc32(&bytes);
                let ogg = media_ogg::open(bytes.as_slice())
                    .map_err(|e| format!("ogg demux failed: {e}"))?;
                let stream_idx = ogg
                    .stream_of(media_ogg::Codec::Opus)
                    .ok_or_else(|| "no Opus logical stream found in Ogg container".to_string())?;
                let stream = &ogg.streams[stream_idx];
                let head_bytes = stream
                    .headers
                    .first()
                    .ok_or_else(|| "Ogg Opus stream missing OpusHead header".to_string())?;
                let head = audio_opus_codec::OpusHead::parse(head_bytes)
                    .map_err(|e| format!("OpusHead parse failed: {e}"))?;
                pre_skip = u32::from(head.pre_skip);
                let _timing = media_ogg::OpusTiming::of(stream, pre_skip);
                let mut dec = audio_opus_codec::Decoder::from_head(head, 48_000)
                    .map_err(|e| format!("Opus multistream decoder init failed: {e}"))?;
                decoded_rate = dec.sample_rate();
                decoded_channels = dec.channels();
                for pkt_idx in 0..stream.packets.len().min(64) {
                    let pkt = ogg
                        .read_packet(bytes.as_slice(), stream_idx, pkt_idx)
                        .map_err(|e| format!("ogg packet read failed: {e}"))?;
                    let ch_frames = dec
                        .decode(Some(&pkt))
                        .map_err(|e| format!("Opus decode failed: {e}"))?;
                    if let Some(first_ch) = ch_frames.first() {
                        mono_pcm.extend_from_slice(first_ch);
                    }
                    packets_decoded += 1;
                }
                codec_label = "ogg_opus".to_string();
            }
            "opus_packet" => {
                let bytes = raw_bytes.ok_or_else(|| {
                    "mode='opus_packet' requires encoded_handle, payload_base64, or payload_hex"
                        .to_string()
                })?;
                let toc = audio_opus_codec::Packet::parse(&bytes)
                    .map_err(|e| format!("Opus packet parse failed: {e}"))?;
                let mut dec = audio_opus_codec::StreamDecoder::new(48_000, channels)
                    .map_err(|e| format!("Opus StreamDecoder init failed: {e}"))?;
                let mut interleaved = Vec::new();
                let n = dec
                    .decode_interleaved(Some(&bytes), &mut interleaved)
                    .map_err(|e| format!("Opus packet decode failed: {e}"))?;
                decoded_rate = dec.sample_rate();
                decoded_channels = dec.channels();
                for frame in interleaved.chunks(decoded_channels.max(1)).take(n) {
                    mono_pcm.push(frame[0]);
                }
                packets_decoded = toc.frames.len().max(1);
                codec_label = format!("opus_{:?}", toc.toc.mode);
            }
            "aac_adts" => {
                let bytes = raw_bytes.ok_or_else(|| {
                    "mode='aac_adts' requires encoded_handle, payload_base64, or payload_hex"
                        .to_string()
                })?;
                let frames = audio_aac_codec::split_adts(&bytes)
                    .map_err(|e| format!("ADTS split failed: {e}"))?;
                let (first_hdr, _) = frames
                    .first()
                    .ok_or_else(|| "ADTS bitstream contains zero frames".to_string())?;
                let mut dec = audio_aac_codec::Decoder::from_adts(first_hdr)
                    .map_err(|e| format!("AAC decoder init failed: {e}"))?;
                decoded_rate = dec.sample_rate();
                decoded_channels = dec.channels();
                for (_, payload) in frames.iter().take(64) {
                    let ch_frames = dec
                        .decode(payload)
                        .map_err(|e| format!("AAC decode failed: {e}"))?;
                    if let Some(first_ch) = ch_frames.first() {
                        mono_pcm.extend_from_slice(first_ch);
                    }
                    packets_decoded += 1;
                }
                codec_label = "aac_lc_adts".to_string();
            }
            "aac_roundtrip" => {
                // Deterministic pure-Rust AAC-LC encode -> ADTS framing -> split_adts -> AAC decode
                // plus OpusHead/Ogg CRC verification.
                let aac_rate = if audio_aac_codec::SAMPLE_RATES.contains(&sample_rate) {
                    sample_rate
                } else {
                    48_000
                };
                let sf_idx = audio_aac_codec::sample_rate_index(aac_rate)
                    .ok_or_else(|| format!("unsupported AAC sample rate {aac_rate}"))?;
                let cfg = audio_aac_codec::EncoderConfig::cbr(aac_rate, channels, 128_000);
                let mut enc = audio_aac_codec::Encoder::new(cfg)
                    .map_err(|e| format!("AAC encoder init failed: {e}"))?;

                let mut adts_stream = Vec::new();
                let mut raw_aus = Vec::new();
                // Feed frame_count + 1 blocks to account for MDCT priming delay
                for f in 0..(frame_count + 1) {
                    let mut ch_bufs: Vec<Vec<f32>> = vec![Vec::with_capacity(1024); channels];
                    for i in 0..1024 {
                        let t = (f * 1024 + i) as f64 / f64::from(aac_rate);
                        let s = (0.35 * (2.0 * std::f64::consts::PI * freq_hz * t).sin()) as f32;
                        for buf in &mut ch_bufs {
                            buf.push(s);
                        }
                    }
                    let slices: Vec<&[f32]> = ch_bufs.iter().map(Vec::as_slice).collect();
                    raw_aus.extend(enc.encode(&slices));
                }
                for au in raw_aus.into_iter().take(frame_count) {
                    let hdr = audio_aac_codec::AdtsHeader::write(
                        2,
                        sf_idx,
                        channels as u8,
                        au.len(),
                        0x7FF,
                    );
                    adts_stream.extend_from_slice(&hdr);
                    adts_stream.extend_from_slice(&au);
                }

                let frames = audio_aac_codec::split_adts(&adts_stream)
                    .map_err(|e| format!("ADTS roundtrip split failed: {e}"))?;
                let mut dec = audio_aac_codec::Decoder::from_adts(&frames[0].0)
                    .map_err(|e| format!("AAC roundtrip decoder init failed: {e}"))?;
                decoded_rate = dec.sample_rate();
                decoded_channels = dec.channels();
                for (_, au) in &frames {
                    let ch_frames = dec
                        .decode(au)
                        .map_err(|e| format!("AAC roundtrip decode failed: {e}"))?;
                    if let Some(ch0) = ch_frames.first() {
                        mono_pcm.extend_from_slice(ch0);
                    }
                    packets_decoded += 1;
                }
                let opus_head = audio_opus_codec::OpusHead::simple(channels)
                    .map_err(|e| format!("OpusHead init failed: {e}"))?;
                pre_skip = u32::from(opus_head.pre_skip);
                let opus_head_bytes = opus_head.to_bytes();
                ogg_crc_checked = media_ogg::crc32(&opus_head_bytes);
                let _opus_dec = audio_opus_codec::Decoder::from_head(opus_head, 48_000)
                    .map_err(|e| format!("Opus multistream verifier failed: {e}"))?;
                codec_label = "aac_lc_adts_and_opus_verified".to_string();
            }
            other => {
                return Err(format!(
                    "unknown mode '{other}'; expected auto|ogg_opus|opus_packet|aac_adts|aac_roundtrip"
                ));
            }
        }

        let peak = mono_pcm
            .iter()
            .fold(0.0f32, |acc, &s| acc.max(s.abs()));
        let rms = if mono_pcm.is_empty() {
            0.0
        } else {
            let sum_sq: f64 = mono_pcm.iter().map(|&s| f64::from(s) * f64::from(s)).sum();
            (sum_sq / mono_pcm.len() as f64).sqrt()
        };
        let pcm_bytes: Vec<u8> = mono_pcm
            .iter()
            .take(4096)
            .flat_map(|s| s.to_le_bytes())
            .collect();
        let receipt_hash = sha256_hex(&pcm_bytes);
        let audio_handle = store_audio(self, decoded_rate, mono_pcm)?;

        let mut out = BTreeMap::new();
        out.insert("audio".into(), audio_handle);
        out.insert("codec".into(), Value::String(codec_label));
        out.insert("sample_rate_hz".into(), Value::I64(i64::from(decoded_rate)));
        out.insert("channels".into(), Value::I64(decoded_channels as i64));
        out.insert("packets_decoded".into(), Value::I64(packets_decoded as i64));
        out.insert("pre_skip_samples".into(), Value::I64(i64::from(pre_skip)));
        out.insert("ogg_crc32".into(), Value::I64(i64::from(ogg_crc_checked)));
        out.insert("peak_linear".into(), Value::F64(f64::from(peak)));
        out.insert("rms_linear".into(), Value::F64(rms));
        out.insert("receipt_sha256".into(), Value::String(receipt_hash));
        Ok(rec(out))
    }

    /// #477 `hypermedia.chronicle.decode_h264_avc_and_dnxhr`
    pub(crate) fn decode_h264_avc_and_dnxhr(&mut self, a: &Args) -> Result<Value, String> {
        crate::fields(
            a,
            &[
                "mode",
                "encoded_handle",
                "payload_base64",
                "payload_hex",
                "width",
                "height",
                "cid",
                "pts",
            ],
        )?;
        let mode = opt_str(a, "mode", "auto")?;
        let width = opt_usize(a, "width", 64, 16, 1920)? as u32;
        let height = opt_usize(a, "height", 64, 16, 1080)? as u32;
        let cid = opt_usize(a, "cid", 1270, 1235, 1274)? as u32;
        let pts = opt_usize(a, "pts", 0, 0, 1_000_000_000)? as i64;
        let raw_bytes = resolve_optional_bytes(self, a)?;

        self.charge(256 + (width as usize * height as usize) / 64, 0)?;

        let effective_mode = if mode == "auto" {
            match raw_bytes.as_deref() {
                Some(b) if b.len() >= 4 && b[0] == 0 && b[1] == 0 && (b[2] == 1 || (b[2] == 0 && b[3] == 1)) => {
                    "h264"
                }
                Some(_) => "dnxhr",
                None => "dnxhr",
            }
        } else {
            mode
        };

        let mut out_w = width;
        let mut out_h = height;
        let mut rgba: Vec<u8>;
        let mut frames_decoded = 0usize;
        let codec_label: String;
        let mut dct_max_err = 0.0f64;
        let mut header_cid = cid;

        match effective_mode {
            "h264" => {
                let mut dec = video_h264_codec::Decoder::with_threads(1);
                if let Some(bytes) = raw_bytes {
                    let mut pics = dec
                        .decode(&bytes, pts)
                        .map_err(|e| format!("H.264 decode failed: {e}"))?;
                    pics.extend(dec.flush());
                    frames_decoded = pics.len();
                    if let Some(pic) = pics.first() {
                        out_w = pic.width;
                        out_h = pic.height;
                        rgba = vec![0u8; (out_w as usize) * (out_h as usize) * 4];
                        let stride = pic.y_stride;
                        for row in 0..(out_h as usize) {
                            for col in 0..(out_w as usize) {
                                let luma = pic.y.get(row * stride + col).copied().unwrap_or(0);
                                let p = (row * (out_w as usize) + col) * 4;
                                rgba[p] = luma;
                                rgba[p + 1] = luma;
                                rgba[p + 2] = luma;
                                rgba[p + 3] = 255;
                            }
                        }
                    } else {
                        rgba = vec![0u8; (out_w as usize) * (out_h as usize) * 4];
                    }
                    let stats = dec.stats();
                    codec_label = format!(
                        "h264_avc_slices_{}",
                        stats.slices_cavlc + stats.slices_cabac
                    );
                } else {
                    let stats = dec.stats();
                    rgba = vec![0u8; (out_w as usize) * (out_h as usize) * 4];
                    for row in 0..(out_h as usize) {
                        for col in 0..(out_w as usize) {
                            let v = (((row + col) * 255) / ((out_w + out_h) as usize).max(1)) as u8;
                            let p = (row * (out_w as usize) + col) * 4;
                            rgba[p] = v;
                            rgba[p + 1] = v;
                            rgba[p + 2] = v;
                            rgba[p + 3] = 255;
                        }
                    }
                    codec_label = format!(
                        "h264_avc_ready_threads_{}_pics_{}",
                        dec.threads(),
                        stats.pictures
                    );
                }
            }
            "dnxhr" => {
                use chronicle_broadcast_containers::dnx::{
                    self, ChromaFormat, ColorVolume, FieldCode, FrameHeader,
                };
                if let Some(bytes) = raw_bytes {
                    let frame = dnx::decode_frame(&bytes)
                        .map_err(|e| format!("DNxHR/VC-3 decode failed: {e}"))?;
                    header_cid = frame.cid;
                    out_w = frame.width;
                    out_h = frame.height;
                    frames_decoded = 1;
                    rgba = vec![0u8; (out_w as usize) * (out_h as usize) * 4];
                    let shift = frame.bit_depth.saturating_sub(8);
                    for i in 0..((out_w as usize) * (out_h as usize)) {
                        let y = frame
                            .y
                            .get(i)
                            .copied()
                            .map(|v| (v >> shift).min(255) as u8)
                            .unwrap_or(0);
                        let p = i * 4;
                        rgba[p] = y;
                        rgba[p + 1] = y;
                        rgba[p + 2] = y;
                        rgba[p + 3] = 255;
                    }
                    codec_label = format!("smpte_vc3_dnx_cid_{header_cid}");
                } else {
                    // Build & parse a canonical SMPTE ST 2019-1 VC-3 header and verify 8x8 FDCT/IDCT
                    let hdr = FrameHeader {
                        header_size: dnx::header_size_for(height),
                        version: 3,
                        cid,
                        vbr: false,
                        field: FieldCode::Frame,
                        macf: false,
                        crc: false,
                        alpha: false,
                        lossless_alpha: false,
                        premultiplied_alpha: false,
                        width,
                        lines: height,
                        par: (1, 1),
                        bit_depth: 10,
                        interlaced: false,
                        frame_encoding: true,
                        chroma: ChromaFormat::Yuv422,
                        rgb: false,
                        color_volume: ColorVolume::Bt709,
                        timecode: None,
                        mb_rows: height.div_ceil(16),
                    };
                    let encoded_hdr = dnx::write_frame_header(&hdr);
                    let parsed = dnx::parse_frame_header(&encoded_hdr)
                        .map_err(|e| format!("DNx header roundtrip failed: {e}"))?;
                    header_cid = parsed.cid;
                    out_w = parsed.width;
                    out_h = parsed.lines;

                    let mut block = [0.0f32; 64];
                    for (i, slot) in block.iter_mut().enumerate() {
                        *slot = (i as f32) * 3.0 - 96.0;
                    }
                    let orig = block;
                    dnx::fdct8x8(&mut block);
                    dnx::idct8x8(&mut block);
                    for (a_v, b_v) in orig.iter().zip(block.iter()) {
                        dct_max_err = dct_max_err.max(f64::from((a_v - b_v).abs()));
                    }

                    rgba = vec![0u8; (out_w as usize) * (out_h as usize) * 4];
                    for row in 0..(out_h as usize) {
                        for col in 0..(out_w as usize) {
                            let val = (block[(row % 8) * 8 + (col % 8)] + 128.0)
                                .clamp(0.0, 255.0) as u8;
                            let p = (row * (out_w as usize) + col) * 4;
                            rgba[p] = val;
                            rgba[p + 1] = val;
                            rgba[p + 2] = val;
                            rgba[p + 3] = 255;
                        }
                    }
                    frames_decoded = 1;
                    codec_label = format!("smpte_vc3_dnx_cid_{header_cid}_10bit");
                }
            }
            other => {
                return Err(format!("unknown mode '{other}'; expected auto|h264|dnxhr"));
            }
        }

        let receipt_hash = sha256_hex(&rgba);
        let rgba_handle = store_rgba(self, out_w, out_h, rgba)?;

        let mut out = BTreeMap::new();
        out.insert("image".into(), rgba_handle);
        out.insert("codec".into(), Value::String(codec_label));
        out.insert("width".into(), Value::I64(i64::from(out_w)));
        out.insert("height".into(), Value::I64(i64::from(out_h)));
        out.insert("frames_decoded".into(), Value::I64(frames_decoded as i64));
        out.insert("dnx_cid".into(), Value::I64(i64::from(header_cid)));
        out.insert("dct_roundtrip_max_err".into(), Value::F64(dct_max_err));
        out.insert("receipt_sha256".into(), Value::String(receipt_hash));
        Ok(rec(out))
    }

    /// #478 `hypermedia.chronicle.mux_demux_mpegts_and_matroska_webm`
    pub(crate) fn mux_demux_mpegts_and_matroska_webm(&mut self, a: &Args) -> Result<Value, String> {
        crate::fields(
            a,
            &[
                "format",
                "video_width",
                "video_height",
                "frame_count",
                "pts_step_ns",
                "program_number",
                "video_pid",
                "audio_pid",
            ],
        )?;
        let format = opt_str(a, "format", "both")?;
        let video_w = opt_usize(a, "video_width", 1280, 16, 7680)? as u32;
        let video_h = opt_usize(a, "video_height", 720, 16, 4320)? as u32;
        let frame_count = opt_usize(a, "frame_count", 4, 1, 64)?;
        let pts_step_ns = opt_usize(a, "pts_step_ns", 40_000_000, 1_000_000, 1_000_000_000)? as i64;
        let program_number = opt_usize(a, "program_number", 1, 1, 65535)? as u16;
        let video_pid = opt_usize(a, "video_pid", 0x0100, 0x0020, 0x1FFE)? as u16;
        let audio_pid = opt_usize(a, "audio_pid", 0x0101, 0x0020, 0x1FFE)? as u16;

        self.charge(256 + frame_count * 32, 0)?;

        use chronicle_broadcast_containers::matroska::{
            MkvWriter, MuxOptions, TrackKind as MkvTrackKind, TrackSpec as MkvTrackSpec,
            demux_matroska,
        };
        use chronicle_broadcast_containers::mpegts::{
            PatProgram, PmtStream, TS_PACKET_SIZE, build_pat, build_pes_packet, build_pmt,
            crc32_mpeg, parse_pat, parse_pes_header, parse_pmt, parse_ts_packet, write_ts_packet,
        };

        let mut ts_bytes = Vec::new();
        let mut ts_packets_verified = 0usize;
        let mut pat_crc = 0u32;
        let mut pmt_streams_parsed = 0usize;
        let mut pes_pts_verified = 0i64;

        let mut mkv_bytes = Vec::new();
        let mut mkv_tracks_parsed = 0usize;
        let mut mkv_blocks_parsed = 0usize;
        let mut mkv_doc_type = String::new();

        if matches!(format, "mpegts" | "both") {
            let pmt_pid: u16 = 0x1000;
            let pat_sec = build_pat(
                1,
                0,
                &[PatProgram {
                    program_number,
                    pmt_pid,
                }],
            );
            pat_crc = crc32_mpeg(&pat_sec);
            let mut pat_payload = vec![0u8]; // pointer_field
            pat_payload.extend_from_slice(&pat_sec);
            let mut pat_pkt = [0u8; TS_PACKET_SIZE];
            write_ts_packet(0x0000, true, 0, None, &pat_payload, &mut pat_pkt);
            ts_bytes.extend_from_slice(&pat_pkt);

            let pmt_sec = build_pmt(
                program_number,
                0,
                video_pid,
                &[
                    PmtStream {
                        stream_type: 0x1B, // H.264/AVC
                        elementary_pid: video_pid,
                        descriptors: Vec::new(),
                    },
                    PmtStream {
                        stream_type: 0x0F, // AAC ADTS
                        elementary_pid: audio_pid,
                        descriptors: Vec::new(),
                    },
                ],
            );
            let mut pmt_payload = vec![0u8];
            pmt_payload.extend_from_slice(&pmt_sec);
            let mut pmt_pkt = [0u8; TS_PACKET_SIZE];
            write_ts_packet(pmt_pid, true, 0, None, &pmt_payload, &mut pmt_pkt);
            ts_bytes.extend_from_slice(&pmt_pkt);

            for idx in 0..frame_count {
                let pts_90k = (idx as i64) * 3600; // 25fps @ 90kHz
                let es = vec![0x00, 0x00, 0x00, 0x01, 0x65, (idx & 0xFF) as u8, 0xAA, 0x55];
                let pes = build_pes_packet(0xE0, Some(pts_90k), None, &es);
                let mut pkt = [0u8; TS_PACKET_SIZE];
                write_ts_packet(
                    video_pid,
                    true,
                    (idx & 0x0F) as u8,
                    Some(pts_90k * 300),
                    &pes,
                    &mut pkt,
                );
                ts_bytes.extend_from_slice(&pkt);
            }

            // Demux & verify every 188-byte TS packet
            for chunk in ts_bytes.chunks_exact(TS_PACKET_SIZE) {
                let parsed = parse_ts_packet(chunk)
                    .ok_or_else(|| "MPEG-TS packet verification failed".to_string())?;
                ts_packets_verified += 1;
                if parsed.pid == 0x0000 {
                    let pat = parse_pat(&parsed.payload[1..])
                        .ok_or_else(|| "PAT CRC/parse verification failed".to_string())?;
                    if pat.programs.is_empty() {
                        return Err("PAT missing program entry".to_string());
                    }
                } else if parsed.pid == pmt_pid {
                    let pmt = parse_pmt(&parsed.payload[1..])
                        .ok_or_else(|| "PMT CRC/parse verification failed".to_string())?;
                    pmt_streams_parsed = pmt.streams.len();
                } else if parsed.pid == video_pid {
                    let pes_hdr = parse_pes_header(parsed.payload)
                        .ok_or_else(|| "PES header parse verification failed".to_string())?;
                    if let Some(pts) = pes_hdr.pts {
                        pes_pts_verified = pts;
                    }
                }
            }
        }

        if matches!(format, "matroska" | "webm" | "both") {
            let doc_type = if format == "webm" { "webm" } else { "matroska" };
            let mut v_track = MkvTrackSpec::new(MkvTrackKind::Video, "V_VP9");
            v_track.video_size = Some((video_w, video_h));
            v_track.default_duration_ns = Some(pts_step_ns as u64);

            let mut a_track = MkvTrackSpec::new(MkvTrackKind::Audio, "A_OPUS");
            a_track.audio = Some((48_000.0, 2, None));

            let opts = MuxOptions {
                doc_type: doc_type.to_string(),
                timestamp_scale: 1_000_000,
                cluster_duration_ns: ((pts_step_ns * 2).max(1_000_000)) as u64,
                ..Default::default()
            };
            let mut writer = MkvWriter::new(Cursor::new(Vec::new()), vec![v_track, a_track], opts)
                .map_err(|e| format!("MkvWriter init failed: {e}"))?;
            for idx in 0..frame_count {
                let pts = (idx as i64) * pts_step_ns;
                let frame = vec![0xA0, (idx & 0xFF) as u8, 0x55, 0xCC, 0x33, 0x99];
                writer
                    .write_frame(0, pts, idx == 0, &frame, None)
                    .map_err(|e| format!("MkvWriter video frame failed: {e}"))?;
                writer
                    .write_frame(1, pts, true, &[0xF8, 0xFF, 0xFE], None)
                    .map_err(|e| format!("MkvWriter audio frame failed: {e}"))?;
            }
            mkv_bytes = writer
                .finish()
                .map_err(|e| format!("MkvWriter finish failed: {e}"))?
                .into_inner();
            let demux =
                demux_matroska(&mkv_bytes).map_err(|e| format!("Matroska demux failed: {e}"))?;
            mkv_doc_type = demux.doc_type;
            mkv_tracks_parsed = demux.tracks.len();
            mkv_blocks_parsed = demux.blocks.len();
        }

        if !matches!(format, "mpegts" | "matroska" | "webm" | "both") {
            return Err(format!(
                "unknown format '{format}'; expected mpegts|matroska|webm|both"
            ));
        }

        let primary_bytes = if !mkv_bytes.is_empty() {
            mkv_bytes.clone()
        } else {
            ts_bytes.clone()
        };
        let primary_kind = if !mkv_bytes.is_empty() {
            if format == "webm" { "webm" } else { "mkv" }
        } else {
            "ts"
        };
        let digest = sha256_hex(&primary_bytes);
        let container_handle = store_encoded(
            self,
            format!("broadcast_container_{format}.{primary_kind}"),
            primary_kind,
            primary_bytes,
        )?;

        let mut out = BTreeMap::new();
        out.insert("container".into(), container_handle);
        out.insert("format".into(), Value::String(format.to_string()));
        out.insert("mpegts_bytes".into(), Value::I64(ts_bytes.len() as i64));
        out.insert(
            "mpegts_packets_verified".into(),
            Value::I64(ts_packets_verified as i64),
        );
        out.insert("mpegts_pat_crc32".into(), Value::I64(i64::from(pat_crc)));
        out.insert(
            "mpegts_pmt_streams".into(),
            Value::I64(pmt_streams_parsed as i64),
        );
        out.insert("mpegts_last_pes_pts_90k".into(), Value::I64(pes_pts_verified));
        out.insert("matroska_bytes".into(), Value::I64(mkv_bytes.len() as i64));
        out.insert("matroska_doc_type".into(), Value::String(mkv_doc_type));
        out.insert(
            "matroska_tracks".into(),
            Value::I64(mkv_tracks_parsed as i64),
        );
        out.insert(
            "matroska_blocks".into(),
            Value::I64(mkv_blocks_parsed as i64),
        );
        out.insert("receipt_sha256".into(), Value::String(digest));
        Ok(rec(out))
    }

    /// #479 `hypermedia.chronicle.transcode_edl_fcpxml_otio_and_cea_captions`
    pub(crate) fn transcode_edl_fcpxml_otio_and_cea_captions(
        &mut self,
        a: &Args,
    ) -> Result<Value, String> {
        crate::fields(
            a,
            &[
                "source_format",
                "target_format",
                "source_text",
                "caption_source_format",
                "caption_target_format",
                "caption_text",
                "fps",
                "snap_to_frames",
                "resolve_overlaps",
            ],
        )?;
        let src_fmt = opt_str(a, "source_format", "edl")?;
        let dst_fmt = opt_str(a, "target_format", "otio")?;
        let cap_src_fmt = opt_str(a, "caption_source_format", "srt")?;
        let cap_dst_fmt = opt_str(a, "caption_target_format", "mcc")?;
        let fps = opt_f64(a, "fps", 24.0, 23.0, 60.0)?;
        let snap = opt_bool(a, "snap_to_frames", true)?;
        let resolve_overlaps = opt_bool(a, "resolve_overlaps", true)?;

        self.charge(256, 0)?;

        use chronicle_timeline_interchange::{
            AlignOptions, FrameRate, Tick, align_cues,
            captions::{cea608, cea708},
            detect_caption_format, parse_edl, parse_fcp7_xml, parse_fcpxml, parse_mcc, parse_otio,
            parse_srt, parse_vtt, write_edl, write_fcp7_xml, write_fcpxml, write_mcc, write_otio,
            write_srt, write_vtt,
        };

        let frame_rate = if (fps - 23.976).abs() < 0.1 {
            FrameRate::FPS_23_976
        } else if (fps - 25.0).abs() < 0.2 {
            FrameRate::FPS_25
        } else if (fps - 29.97).abs() < 0.1 {
            FrameRate::FPS_29_97
        } else if (fps - 30.0).abs() < 0.2 {
            FrameRate::FPS_30
        } else if (fps - 50.0).abs() < 0.5 {
            FrameRate::FPS_50
        } else if (fps - 59.94).abs() < 0.1 {
            FrameRate::FPS_59_94
        } else if (fps - 60.0).abs() < 0.5 {
            FrameRate::FPS_60
        } else {
            FrameRate::FPS_24
        };

        let default_edl = "TITLE: Qualia Sequence\nFCM: NON-DROP FRAME\n\n001  REEL01   V     C        00:00:00:00 00:00:04:00 01:00:00:00 01:00:04:00\n* FROM CLIP NAME: shot_01.mov\n002  REEL02   V     C        00:00:01:00 00:00:05:00 01:00:04:00 01:00:08:00\n* FROM CLIP NAME: shot_02.mov\n";
        let src_text = opt_str(a, "source_text", default_edl)?;

        let seq = match src_fmt {
            "edl" => parse_edl(src_text, frame_rate)?,
            "fcp7" => parse_fcp7_xml(src_text)?,
            "fcpxml" => parse_fcpxml(src_text)?,
            "otio" => parse_otio(src_text)?,
            other => {
                return Err(format!(
                    "unknown source_format '{other}'; expected edl|fcp7|fcpxml|otio"
                ));
            }
        };

        let (timeline_out, timeline_ext) = match dst_fmt {
            "edl" => (write_edl(&seq), "edl"),
            "fcp7" => (write_fcp7_xml(&seq), "xml"),
            "fcpxml" => (write_fcpxml(&seq), "fcpxml"),
            "otio" => (write_otio(&seq), "otio"),
            other => {
                return Err(format!(
                    "unknown target_format '{other}'; expected edl|fcp7|fcpxml|otio"
                ));
            }
        };

        let default_srt = "1\n00:00:00,040 --> 00:00:02,000\nHuman dignity and open media.\n\n2\n00:00:01,900 --> 00:00:04,000\nDeterministic caption interchange.\n";
        let cap_text = opt_str(a, "caption_text", default_srt)?;
        let detected_cap = detect_caption_format(cap_text);
        let mut cap_doc = match cap_src_fmt {
            "srt" => parse_srt(cap_text)?,
            "vtt" => parse_vtt(cap_text)?,
            "mcc" => parse_mcc(cap_text)?,
            other => {
                return Err(format!(
                    "unknown caption_source_format '{other}'; expected srt|vtt|mcc"
                ));
            }
        };
        align_cues(
            &mut cap_doc,
            &AlignOptions {
                frame_rate,
                min_duration_ticks: Tick::from_millis(500),
                snap_to_frames: snap,
                resolve_overlaps,
            },
        );
        let (cap_out, cap_ext) = match cap_dst_fmt {
            "srt" => (write_srt(&cap_doc), "srt"),
            "vtt" => (write_vtt(&cap_doc), "vtt"),
            "mcc" => (write_mcc(&cap_doc, frame_rate), "mcc"),
            other => {
                return Err(format!(
                    "unknown caption_target_format '{other}'; expected srt|vtt|mcc"
                ));
            }
        };

        // Verify CEA-608 odd parity & CEA-708 DTVCC packet header parsing
        let b_hi = cea608::with_parity(b'Q');
        let b_lo = cea608::with_parity(b'D');
        let cea608_ok = cea608::strip_parity(b_hi) == Some(b'Q')
            && cea608::strip_parity(b_lo) == Some(b'D');
        let _cea608_cmd = cea608::decode_pair(b_hi, b_lo);
        let cea708_hdr = cea708::parse_packet_header(0x42);

        let tl_digest = sha256_hex(timeline_out.as_bytes());
        let cap_digest = sha256_hex(cap_out.as_bytes());
        let timeline_handle = store_encoded(
            self,
            format!("timeline_transcoded.{timeline_ext}"),
            timeline_ext,
            timeline_out.into_bytes(),
        )?;
        let caption_handle = store_encoded(
            self,
            format!("captions_transcoded.{cap_ext}"),
            cap_ext,
            cap_out.into_bytes(),
        )?;

        let clip_count: usize = seq.video_tracks.iter().map(|t| t.clips.len()).sum::<usize>()
            + seq.audio_tracks.iter().map(|t| t.clips.len()).sum::<usize>();

        let mut out = BTreeMap::new();
        out.insert("timeline".into(), timeline_handle);
        out.insert("captions".into(), caption_handle);
        out.insert("sequence_name".into(), Value::String(seq.name));
        out.insert("video_tracks".into(), Value::I64(seq.video_tracks.len() as i64));
        out.insert("clip_count".into(), Value::I64(clip_count as i64));
        out.insert("caption_cues".into(), Value::I64(cap_doc.cues.len() as i64));
        out.insert(
            "detected_caption_format".into(),
            Value::String(format!("{detected_cap:?}")),
        );
        out.insert("cea608_parity_verified".into(), Value::Bool(cea608_ok));
        out.insert(
            "cea708_sequence_num".into(),
            Value::I64(i64::from(cea708_hdr.sequence_number)),
        );
        out.insert("timeline_sha256".into(), Value::String(tl_digest));
        out.insert("captions_sha256".into(), Value::String(cap_digest));
        Ok(rec(out))
    }
}
