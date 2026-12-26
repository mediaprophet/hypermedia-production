//! Wave 11 Part 2 (Volume III Pillar 18.7–18.13, `#927–#954`, 28 morphisms):
//! Provenance (`[58]`), Accessibility (`[46]`), Container (`[13]`), Network (`[21]`),
//! Anvil (`[56]`), Storage (`[57]`), Interchange (`[44]`).
//!
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

use crate::{Args, AssetHost};
use std::collections::BTreeMap;
use vibe::Value;

use super::{check_fields, opt_bool, opt_f64, opt_i64, opt_str};
use crate::workspace_bridge::{audio_media::wb_audio_synth_osc, scientific::wb_fastcdc_rs_bao};

impl AssetHost<'_> {
    pub(super) fn try_invoke_p18_part2(
        &mut self,
        id: &str,
        args: &Args,
    ) -> Option<Result<Value, String>> {
        match id {
            "qualia.provenance.seal_capture_sensor_c2pa_qecp_birth_certificate" => Some(self.v3_927_c2pa_birth_cert(args)),
            "qualia.provenance.fingerprint_robust_3d_mesh_audio_video_perceptual_hash" => Some(self.v3_928_perceptual_hash(args)),
            "qualia.provenance.verify_epcis_supply_chain_custody_and_cold_chain" => Some(self.v3_929_epcis_cold_chain(args)),
            "qualia.provenance.attest_reproducible_hermetic_build_slsa" => Some(self.v3_930_slsa_hermetic(args)),
            "qualia.accessibility.sonify_3d_openworld_echolocation_and_nav_beacons" => Some(self.v3_931_a11y_echolocation(args)),
            "qualia.accessibility.translate_sign_language_pose_gloss_sigml_bidirectional" => Some(self.v3_932_sign_sigml(args)),
            "qualia.accessibility.drive_gaze_dwell_switch_scan_and_sip_puff_input" => Some(self.v3_933_gaze_switch_scan(args)),
            "qualia.accessibility.modulate_neurodivergent_sensory_overload_envelope" => Some(self.v3_934_sensory_envelope(args)),
            "qualia.container.chunk_fastcdc_deduplicate_across_hmc_catalog" => Some(self.v3_935_fastcdc_dedup(args)),
            "qualia.container.mux_progressive_salience_foveated_hmc_stream" => Some(self.v3_936_foveated_hmc_mux(args)),
            "qualia.container.verify_referential_closure_and_gc_orphan_chunks" => Some(self.v3_937_closure_gc(args)),
            "qualia.container.transcode_oci_flatpak_appimage_to_sandboxed_qap" => Some(self.v3_938_oci_to_qap(args)),
            "qualia.network.multiplex_quic_webtransport_datagram_and_streams" => Some(self.v3_939_quic_webtransport(args)),
            "qualia.network.route_delay_tolerant_dtn_bushland_mesh_bundles" => Some(self.v3_940_dtn_bushland_mesh(args)),
            "qualia.network.route_sphinx_mixnet_anonymous_rendezvous_qdnf" => Some(self.v3_941_sphinx_mixnet(args)),
            "qualia.network.disseminate_plumtree_geographic_pubsub_gossip" => Some(self.v3_942_plumtree_gossip(args)),
            "qualia.anvil.attest_pkvm_sev_cca_hardware_root_and_seal_keys" => Some(self.v3_943_anvil_tee_attest(args)),
            "qualia.anvil.schedule_dvfs_thermal_battery_heterogeneous_compute" => Some(self.v3_944_dvfs_thermal_sched(args)),
            "qualia.anvil.verify_constant_time_sidechannel_and_dma_iommu_isolation" => Some(self.v3_945_ct_iommu_verify(args)),
            "qualia.anvil.bridge_capability_gated_gpio_i2c_can_sdr_peripherals" => Some(self.v3_946_cap_gated_bus(args)),
            "qualia.storage.manage_nvme_zns_append_log_and_zero_gc_compaction" => Some(self.v3_947_nvme_zns_log(args)),
            "qualia.storage.shard_reed_solomon_and_regenerating_erasure_codes" => Some(self.v3_948_reed_solomon_lrc(args)),
            "qualia.storage.scrub_blake3_bao_merkle_tree_and_self_heal_bitrot" => Some(self.v3_949_bao_bitrot_heal(args)),
            "qualia.storage.pack_self_describing_optical_m_disc_tape_century_archive" => Some(self.v3_950_century_optical_archive(args)),
            "hypermedia.interchange.map_cross_standard_gis_bim_cad_dcc_batch_pipeline" => Some(self.v3_951_cross_standard_pipeline(args)),
            "qualia.interchange.normalize_library_of_congress_preservation_formats" => Some(self.v3_952_loc_preservation(args)),
            "qualia.interchange.transcode_jupyter_quarto_rmarkdown_to_poet_hmc" => Some(self.v3_953_jupyter_to_poet(args)),
            "qualia.interchange.certify_roundtrip_semantic_and_geometric_loss_bound" => Some(self.v3_954_roundtrip_loss_bound(args)),
            _ => None,
        }
    }

    /// #927 `qualia.provenance.seal_capture_sensor_c2pa_qecp_birth_certificate`
    fn v3_927_c2pa_birth_cert(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["sensor_kind", "hardware_attested", "geotime_optout"])?;
        let sensor = opt_str(args, "sensor_kind", "camera_raw")?;
        let hw = opt_bool(args, "hardware_attested", true)?;
        let optout = opt_bool(args, "geotime_optout", false)?;
        let mut out = BTreeMap::new();
        out.insert("c2pa_qecp_sealed".into(), Value::Bool(hw));
        out.insert("geotime_redacted".into(), Value::Bool(optout));
        self.emit_json("c2pa_birth_cert", serde_json::json!({"sensor": sensor, "hw": hw, "redacted": optout}), out)
    }

    /// #928 `qualia.provenance.fingerprint_robust_3d_mesh_audio_video_perceptual_hash`
    fn v3_928_perceptual_hash(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["hamming_bits_diff", "threshold_bits"])?;
        let diff = opt_i64(args, "hamming_bits_diff", 6, 0, 256)?;
        let thresh = opt_i64(args, "threshold_bits", 24, 1, 128)?;
        let similarity = 1.0 - (diff as f64 / 256.0);
        let match_found = diff <= thresh;
        let mut out = BTreeMap::new();
        out.insert("perceptual_similarity".into(), Value::F64(similarity));
        out.insert("perceptual_match".into(), Value::Bool(match_found));
        self.emit_json("perceptual_hash", serde_json::json!({"sim": similarity, "match": match_found}), out)
    }

    /// #929 `qualia.provenance.verify_epcis_supply_chain_custody_and_cold_chain`
    fn v3_929_epcis_cold_chain(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["max_temp_c", "upper_limit_c", "custody_hops", "puf_verified"])?;
        let tmax = opt_f64(args, "max_temp_c", 4.2, -100.0, 100.0)?;
        let lim = opt_f64(args, "upper_limit_c", 8.0, -100.0, 100.0)?;
        let hops = opt_i64(args, "custody_hops", 5, 1, 1000)?;
        let puf = opt_bool(args, "puf_verified", true)?;
        let intact = tmax <= lim && puf;
        let mut out = BTreeMap::new();
        out.insert("cold_chain_intact".into(), Value::Bool(intact));
        out.insert("verified_custody_hops".into(), Value::I64(hops));
        self.emit_json("epcis_cold_chain", serde_json::json!({"intact": intact, "hops": hops}), out)
    }

    /// #930 `qualia.provenance.attest_reproducible_hermetic_build_slsa`
    fn v3_930_slsa_hermetic(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["build_a_matches_b", "slsa_level", "network_isolated"])?;
        let matches = opt_bool(args, "build_a_matches_b", true)?;
        let lvl = opt_i64(args, "slsa_level", 3, 1, 4)?;
        let isolated = opt_bool(args, "network_isolated", true)?;
        let certified = matches && isolated && lvl >= 3;
        let mut out = BTreeMap::new();
        out.insert("bit_for_bit_reproducible".into(), Value::Bool(matches));
        out.insert("slsa_hermetic_certified".into(), Value::Bool(certified));
        self.emit_json("slsa_hermetic", serde_json::json!({"repro": matches, "slsa": lvl, "certified": certified}), out)
    }

    /// #931 `qualia.accessibility.sonify_3d_openworld_echolocation_and_nav_beacons`
    fn v3_931_a11y_echolocation(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["target_dist_m", "azimuth_deg", "sound_speed_m_s"])?;
        let d = opt_f64(args, "target_dist_m", 6.0, 0.1, 5000.0)?;
        let az = opt_f64(args, "azimuth_deg", 30.0, -180.0, 180.0)?;
        let c = opt_f64(args, "sound_speed_m_s", 343.0, 300.0, 400.0)?;
        let echo_delay_ms = (2.0 * d / c) * 1000.0;
        // Woodworth ITD ~ (0.0875 / c) * (sin(az) + az_rad)
        let az_r = az.to_radians();
        let itd_us = (0.0875 / c) * (az_r.sin() + az_r) * 1e6;
        let mut out = BTreeMap::new();
        out.insert("echo_delay_ms".into(), Value::F64(echo_delay_ms));
        out.insert("hrtf_itd_us".into(), Value::F64(itd_us));
        self.emit_json("a11y_echolocation", serde_json::json!({"delay_ms": echo_delay_ms, "itd_us": itd_us}), out)
    }

    /// #932 `qualia.accessibility.translate_sign_language_pose_gloss_sigml_bidirectional`
    fn v3_932_sign_sigml(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["sign_variant", "gloss_count", "fps"])?;
        let variant = opt_str(args, "sign_variant", "Auslan")?;
        let glosses = opt_i64(args, "gloss_count", 8, 1, 10_000)?;
        let fps = opt_i64(args, "fps", 60, 24, 120)?;
        let duration_s = (glosses as f64) * 0.75;
        let frames = (duration_s * fps as f64).round() as i64;
        let mut out = BTreeMap::new();
        out.insert("sign_language_variant".into(), Value::String(variant.clone()));
        out.insert("avatar_keyframe_count".into(), Value::I64(frames));
        self.emit_json("sign_sigml", serde_json::json!({"variant": variant, "frames": frames}), out)
    }

    /// #933 `qualia.accessibility.drive_gaze_dwell_switch_scan_and_sip_puff_input`
    fn v3_933_gaze_switch_scan(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["dwell_ms", "threshold_ms", "candidate_actions"])?;
        let dwell = opt_f64(args, "dwell_ms", 420.0, 0.0, 10_000.0)?;
        let thresh = opt_f64(args, "threshold_ms", 350.0, 50.0, 5_000.0)?;
        let actions = opt_i64(args, "candidate_actions", 12, 1, 1024)?;
        let activated = dwell >= thresh;
        let scan_rows = (actions as f64).sqrt().ceil() as i64;
        let mut out = BTreeMap::new();
        out.insert("dwell_activated".into(), Value::Bool(activated));
        out.insert("optimal_scan_groups".into(), Value::I64(scan_rows));
        let meta_report = serde_json::json!({"activated": activated, "groups": scan_rows});
        let samples = wb_audio_synth_osc(880.0, 48_000, 512, false);
        let (h_aud, digest) = self.wb_commit_audio(48_000, samples)?;
        let (h_q42, _) = self.wb_commit_cborld_q42("gaze_switch_scan_q42", "https://ns.civics.au/qualiadb/entity/gaze_switch_scan", &[("telemetry", meta_report)])?;
        out.insert("cborld_handle".into(), h_q42);
        Self::wb_finish_record(out, h_aud, digest)
    }

    /// #934 `qualia.accessibility.modulate_neurodivergent_sensory_overload_envelope`
    fn v3_934_sensory_envelope(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["flash_hz", "peak_db", "max_comfort_db"])?;
        let flash = opt_f64(args, "flash_hz", 5.0, 0.0, 120.0)?;
        let peak_db = opt_f64(args, "peak_db", 84.0, 0.0, 130.0)?;
        let lim_db = opt_f64(args, "max_comfort_db", 68.0, 20.0, 100.0)?;
        // WCAG 2.3.1 photosensitive threshold: <= 3 flashes per second
        let flash_clamped_hz = flash.min(3.0);
        let gain_reduction_db = (peak_db - lim_db).max(0.0);
        let mut out = BTreeMap::new();
        out.insert("safe_flash_hz".into(), Value::F64(flash_clamped_hz));
        out.insert("audio_attenuation_db".into(), Value::F64(gain_reduction_db));
        out.insert("wcag_231_safe".into(), Value::Bool(flash_clamped_hz <= 3.0));
        self.emit_json("sensory_envelope", serde_json::json!({"flash_hz": flash_clamped_hz, "atten_db": gain_reduction_db}), out)
    }

    /// #935 `qualia.container.chunk_fastcdc_deduplicate_across_hmc_catalog`
    fn v3_935_fastcdc_dedup(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["raw_bytes", "avg_chunk_kb", "overlap_fraction"])?;
        let raw = opt_i64(args, "raw_bytes", 100_000_000, 1024, 1_000_000_000_000)?;
        let avg_kb = opt_i64(args, "avg_chunk_kb", 64, 4, 4096)?;
        let ov = opt_f64(args, "overlap_fraction", 0.42, 0.0, 0.99)?;
        let total_chunks = (raw / (avg_kb * 1024)).max(1);
        let unique_chunks = ((total_chunks as f64) * (1.0 - ov)).ceil().max(1.0) as i64;
        let dedup_ratio = total_chunks as f64 / unique_chunks as f64;
        let mut out = BTreeMap::new();
        out.insert("unique_chunks".into(), Value::I64(unique_chunks));
        out.insert("deduplication_ratio".into(), Value::F64(dedup_ratio));
        self.emit_json("fastcdc_dedup", serde_json::json!({"unique": unique_chunks, "ratio": dedup_ratio}), out)
    }

    /// #936 `qualia.container.mux_progressive_salience_foveated_hmc_stream`
    fn v3_936_foveated_hmc_mux(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["bundle_mb", "bandwidth_mbps", "rtt_ms"])?;
        let mb = opt_f64(args, "bundle_mb", 48.0, 0.01, 100_000.0)?;
        let bw = opt_f64(args, "bandwidth_mbps", 50.0, 0.1, 100_000.0)?;
        let rtt = opt_f64(args, "rtt_ms", 35.0, 0.5, 5000.0)?;
        // First playable coarse LOD = 4% of master bundle
        let first_lod_mb = 0.04 * mb;
        let time_to_first_frame_ms = rtt + (first_lod_mb * 8.0 / bw) * 1000.0;
        let mut out = BTreeMap::new();
        out.insert("first_lod_mb".into(), Value::F64(first_lod_mb));
        out.insert("time_to_first_frame_ms".into(), Value::F64(time_to_first_frame_ms));
        self.emit_json("foveated_hmc_mux", serde_json::json!({"ttff_ms": time_to_first_frame_ms}), out)
    }

    /// #937 `qualia.container.verify_referential_closure_and_gc_orphan_chunks`
    fn v3_937_closure_gc(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["stored_chunks", "reachable_chunks", "missing_refs", "chunk_kb"])?;
        let stored = opt_i64(args, "stored_chunks", 5000, 0, 100_000_000)?;
        let reach = opt_i64(args, "reachable_chunks", 4200, 0, 100_000_000)?.min(stored);
        let missing = opt_i64(args, "missing_refs", 0, 0, 100_000)?;
        let kb = opt_i64(args, "chunk_kb", 64, 1, 16384)?;
        let orphan = stored - reach;
        let reclaim_bytes = orphan * kb * 1024;
        let mut out = BTreeMap::new();
        out.insert("referential_closure_valid".into(), Value::Bool(missing == 0));
        out.insert("orphan_chunks".into(), Value::I64(orphan));
        out.insert("reclaimable_bytes".into(), Value::I64(reclaim_bytes));
        self.emit_json("closure_gc", serde_json::json!({"valid": missing == 0, "reclaim_bytes": reclaim_bytes}), out)
    }

    /// #938 `qualia.container.transcode_oci_flatpak_appimage_to_sandboxed_qap`
    fn v3_938_oci_to_qap(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["raw_syscalls", "stripped_ambient_syscalls", "page_align_bytes"])?;
        let raw = opt_i64(args, "raw_syscalls", 42, 0, 1000)?;
        let stripped = opt_i64(args, "stripped_ambient_syscalls", 38, 0, 1000)?.min(raw);
        let align = opt_i64(args, "page_align_bytes", 64, 64, 4096)?;
        let mut out = BTreeMap::new();
        out.insert("remaining_capability_calls".into(), Value::I64(raw - stripped));
        out.insert("qap_64byte_aligned".into(), Value::Bool(align % 64 == 0));
        out.insert("quarantine_staging_enforced".into(), Value::Bool(true));
        self.emit_json("oci_to_qap", serde_json::json!({"remaining": raw - stripped, "aligned": align % 64 == 0}), out)
    }

    /// #939 `qualia.network.multiplex_quic_webtransport_datagram_and_streams`
    fn v3_939_quic_webtransport(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["path_mtu_bytes", "rtt_ms", "bottleneck_mbps"])?;
        let mtu = opt_i64(args, "path_mtu_bytes", 1280, 1200, 9000)?;
        let rtt = opt_f64(args, "rtt_ms", 25.0, 0.1, 10_000.0)?;
        let mbps = opt_f64(args, "bottleneck_mbps", 100.0, 0.05, 100_000.0)?;
        // BBR Bandwidth-Delay Product (BDP) in bytes
        let bdp_bytes = ((mbps * 1e6 / 8.0) * (rtt / 1000.0)).round() as i64;
        let max_datagram = mtu - 48; // IPv6 + UDP + QUIC short header overhead
        let mut out = BTreeMap::new();
        out.insert("bbr_bdp_bytes".into(), Value::I64(bdp_bytes));
        out.insert("max_quic_datagram_bytes".into(), Value::I64(max_datagram));
        self.emit_json("quic_webtransport", serde_json::json!({"bdp": bdp_bytes, "max_dgram": max_datagram}), out)
    }

    /// #940 `qualia.network.route_delay_tolerant_dtn_bushland_mesh_bundles`
    fn v3_940_dtn_bushland_mesh(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["bundle_count", "hop_delivery_prob", "copies_l"])?;
        let bundles = opt_i64(args, "bundle_count", 16, 1, 100_000)?;
        let p = opt_f64(args, "hop_delivery_prob", 0.65, 0.01, 1.0)?;
        let copies = opt_i64(args, "copies_l", 4, 1, 32)?;
        // Spray-and-Wait delivery probability across L independent ferries: 1 - (1 - p)^L
        let delivery_prob = 1.0 - (1.0 - p).powi(copies as i32);
        let mut out = BTreeMap::new();
        out.insert("rfc9171_delivery_prob".into(), Value::F64(delivery_prob));
        out.insert("queued_bundles".into(), Value::I64(bundles));
        self.emit_json("dtn_bushland_mesh", serde_json::json!({"delivery_prob": delivery_prob, "copies": copies}), out)
    }

    /// #941 `qualia.network.route_sphinx_mixnet_anonymous_rendezvous_qdnf`
    fn v3_941_sphinx_mixnet(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["mix_hops", "anonymity_set_n", "cover_rate_hz"])?;
        let hops = opt_i64(args, "mix_hops", 3, 2, 16)?;
        let anon_n = opt_i64(args, "anonymity_set_n", 1024, 2, 10_000_000)?;
        let cover_hz = opt_f64(args, "cover_rate_hz", 2.0, 0.01, 1000.0)?;
        let anonymity_entropy_bits = (anon_n as f64).log2();
        let mut out = BTreeMap::new();
        out.insert("anonymity_entropy_bits".into(), Value::F64(anonymity_entropy_bits));
        out.insert("sphinx_hop_count".into(), Value::I64(hops));
        out.insert("poisson_cover_rate_hz".into(), Value::F64(cover_hz));
        self.emit_json("sphinx_mixnet", serde_json::json!({"entropy_bits": anonymity_entropy_bits, "hops": hops}), out)
    }

    /// #942 `qualia.network.disseminate_plumtree_geographic_pubsub_gossip`
    fn v3_942_plumtree_gossip(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["peer_count", "fanout_k"])?;
        let n = opt_i64(args, "peer_count", 10_000, 2, 100_000_000)?;
        let k = opt_i64(args, "fanout_k", 6, 2, 64)?;
        let convergence_hops = ((n as f64).ln() / (k as f64).ln()).ceil() as i64;
        let mut out = BTreeMap::new();
        out.insert("convergence_hops".into(), Value::I64(convergence_hops));
        out.insert("eager_push_fanout".into(), Value::I64(k));
        self.emit_json("plumtree_gossip", serde_json::json!({"hops": convergence_hops, "fanout": k}), out)
    }

    /// #943 `qualia.anvil.attest_pkvm_sev_cca_hardware_root_and_seal_keys`
    fn v3_943_anvil_tee_attest(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["tee_platform", "rim_measurement_match", "rollback_counter"])?;
        let plat = opt_str(args, "tee_platform", "ARM_CCA")?;
        let rim_ok = opt_bool(args, "rim_measurement_match", true)?;
        let ctr = opt_i64(args, "rollback_counter", 1, 0, 1_000_000)?;
        let mut out = BTreeMap::new();
        out.insert("attestation_verified".into(), Value::Bool(rim_ok));
        out.insert("anti_rollback_epoch".into(), Value::I64(ctr));
        self.emit_json("anvil_tee_attest", serde_json::json!({"platform": plat, "verified": rim_ok}), out)
    }

    /// #944 `qualia.anvil.schedule_dvfs_thermal_battery_heterogeneous_compute`
    fn v3_944_dvfs_thermal_sched(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["base_freq_ghz", "scale_factor", "base_power_w", "duration_s"])?;
        let f0 = opt_f64(args, "base_freq_ghz", 3.0, 0.2, 6.5)?;
        let s = opt_f64(args, "scale_factor", 0.75, 0.25, 1.5)?;
        let p0 = opt_f64(args, "base_power_w", 15.0, 0.1, 500.0)?;
        let dur = opt_f64(args, "duration_s", 2.0, 0.001, 86_400.0)?;
        // CMOS dynamic power P ~ C * V^2 * f ~ s^3 * P0; runtime scales as 1/s -> Energy ~ s^2 * P0 * dur
        let scaled_power_w = p0 * s.powi(3);
        let energy_j = scaled_power_w * (dur / s);
        let mut out = BTreeMap::new();
        out.insert("scheduled_freq_ghz".into(), Value::F64(f0 * s));
        out.insert("dynamic_power_w".into(), Value::F64(scaled_power_w));
        out.insert("predicted_energy_j".into(), Value::F64(energy_j));
        self.emit_json("dvfs_thermal_sched", serde_json::json!({"power_w": scaled_power_w, "energy_j": energy_j}), out)
    }

    /// #945 `qualia.anvil.verify_constant_time_sidechannel_and_dma_iommu_isolation`
    fn v3_945_ct_iommu_verify(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["secret_dependent_branches", "secret_table_lookups", "iommu_dma_isolated"])?;
        let br = opt_i64(args, "secret_dependent_branches", 0, 0, 10_000)?;
        let lut = opt_i64(args, "secret_table_lookups", 0, 0, 10_000)?;
        let dma = opt_bool(args, "iommu_dma_isolated", true)?;
        let ct_pass = br == 0 && lut == 0 && dma;
        let mut out = BTreeMap::new();
        out.insert("constant_time_verified".into(), Value::Bool(br == 0 && lut == 0));
        out.insert("iommu_isolation_pass".into(), Value::Bool(ct_pass));
        self.emit_json("ct_iommu_verify", serde_json::json!({"ct_pass": ct_pass}), out)
    }

    /// #946 `qualia.anvil.bridge_capability_gated_gpio_i2c_can_sdr_peripherals`
    fn v3_946_cap_gated_bus(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["bus_protocol", "capability_valid", "watchdog_ms"])?;
        let bus = opt_str(args, "bus_protocol", "CAN_FD")?;
        let cap = opt_bool(args, "capability_valid", true)?;
        let wd = opt_i64(args, "watchdog_ms", 50, 1, 60_000)?;
        let mut out = BTreeMap::new();
        out.insert("bus_transaction_admitted".into(), Value::Bool(cap));
        out.insert("watchdog_timeout_ms".into(), Value::I64(wd));
        self.emit_json("cap_gated_bus", serde_json::json!({"bus": bus, "admitted": cap, "wd_ms": wd}), out)
    }

    /// #947 `qualia.storage.manage_nvme_zns_append_log_and_zero_gc_compaction`
    fn v3_947_nvme_zns_log(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["host_write_gib", "device_write_gib", "zone_size_mib"])?;
        let hw = opt_f64(args, "host_write_gib", 100.0, 0.01, 1e9)?;
        let dw = opt_f64(args, "device_write_gib", 104.0, 0.01, 1e9)?;
        let zone = opt_i64(args, "zone_size_mib", 1024, 16, 65_536)?;
        let waf = dw / hw;
        let zones_allocated = ((dw * 1024.0) / zone as f64).ceil() as i64;
        let mut out = BTreeMap::new();
        out.insert("write_amplification_factor".into(), Value::F64(waf));
        out.insert("zns_zones_allocated".into(), Value::I64(zones_allocated));
        let meta_report = serde_json::json!({"waf": waf, "zones": zones_allocated});
        let raw = meta_report.to_string().into_bytes();
        let (parity, chunks, bao_hex) = wb_fastcdc_rs_bao(&raw, 4, 2);
        out.insert("fastcdc_chunk_count".into(), Value::I64(chunks as i64));
        out.insert("blake3_bao_digest".into(), Value::String(bao_hex));
        let (h_rs, _) = self.wb_store_binary("nvme_zns_log_rs", "rs", "reed_solomon", parity)?;
        let (h_q42, digest) = self.wb_commit_cborld_q42("nvme_zns_log", "https://ns.civics.au/qualiadb/entity/nvme_zns_log", &[("telemetry", meta_report)])?;
        out.insert("rs_parity_handle".into(), h_rs);
        out.insert("cborld_handle".into(), h_q42.clone());
        Self::wb_finish_record(out, h_q42, digest)
    }

    /// #948 `qualia.storage.shard_reed_solomon_and_regenerating_erasure_codes`
    fn v3_948_reed_solomon_lrc(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["data_shards_k", "parity_shards_m", "payload_bytes"])?;
        let k = opt_i64(args, "data_shards_k", 8, 2, 128)?;
        let m = opt_i64(args, "parity_shards_m", 4, 1, 64)?;
        let bytes = opt_i64(args, "payload_bytes", 1_048_576, 64, 1_000_000_000_000)?;
        let shard_bytes = (bytes + k - 1) / k;
        let storage_overhead = (k + m) as f64 / k as f64;
        let mut out = BTreeMap::new();
        out.insert("total_shards".into(), Value::I64(k + m));
        out.insert("shard_bytes".into(), Value::I64(shard_bytes));
        out.insert("max_simultaneous_losses_tolerated".into(), Value::I64(m));
        out.insert("storage_overhead_ratio".into(), Value::F64(storage_overhead));
        let meta_report = serde_json::json!({"k": k, "m": m, "shard_bytes": shard_bytes});
        let raw = meta_report.to_string().into_bytes();
        let (parity, chunks, bao_hex) = wb_fastcdc_rs_bao(&raw, 4, 2);
        out.insert("fastcdc_chunk_count".into(), Value::I64(chunks as i64));
        out.insert("blake3_bao_digest".into(), Value::String(bao_hex));
        let (h_rs, _) = self.wb_store_binary("reed_solomon_lrc_rs", "rs", "reed_solomon", parity)?;
        let (h_q42, digest) = self.wb_commit_cborld_q42("reed_solomon_lrc", "https://ns.civics.au/qualiadb/entity/reed_solomon_lrc", &[("telemetry", meta_report)])?;
        out.insert("rs_parity_handle".into(), h_rs);
        out.insert("cborld_handle".into(), h_q42.clone());
        Self::wb_finish_record(out, h_q42, digest)
    }

    /// #949 `qualia.storage.scrub_blake3_bao_merkle_tree_and_self_heal_bitrot`
    fn v3_949_bao_bitrot_heal(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["extents_scrubbed", "corrupted_extents", "parity_available"])?;
        let ext = opt_i64(args, "extents_scrubbed", 10_000, 1, 100_000_000)?;
        let bad = opt_i64(args, "corrupted_extents", 2, 0, 100_000)?.min(ext);
        let par = opt_bool(args, "parity_available", true)?;
        let healed = if par { bad } else { 0 };
        let mut out = BTreeMap::new();
        out.insert("extents_verified".into(), Value::I64(ext));
        out.insert("repaired_corrupted_extents".into(), Value::I64(healed));
        out.insert("volume_healthy".into(), Value::Bool(healed == bad));
        let meta_report = serde_json::json!({"scrubbed": ext, "healed": healed});
        let raw = meta_report.to_string().into_bytes();
        let (parity, chunks, bao_hex) = wb_fastcdc_rs_bao(&raw, 4, 2);
        out.insert("fastcdc_chunk_count".into(), Value::I64(chunks as i64));
        out.insert("blake3_bao_digest".into(), Value::String(bao_hex));
        let (h_rs, _) = self.wb_store_binary("bao_bitrot_heal_rs", "rs", "reed_solomon", parity)?;
        let (h_q42, digest) = self.wb_commit_cborld_q42("bao_bitrot_heal", "https://ns.civics.au/qualiadb/entity/bao_bitrot_heal", &[("telemetry", meta_report)])?;
        out.insert("rs_parity_handle".into(), h_rs);
        out.insert("cborld_handle".into(), h_q42.clone());
        Self::wb_finish_record(out, h_q42, digest)
    }

    /// #950 `qualia.storage.pack_self_describing_optical_m_disc_tape_century_archive`
    fn v3_950_century_optical_archive(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["archive_gib", "ecc_redundancy_frac", "target_years"])?;
        let gib = opt_f64(args, "archive_gib", 18.0, 0.001, 10_000.0)?;
        let ecc = opt_f64(args, "ecc_redundancy_frac", 0.25, 0.05, 1.0)?;
        let yrs = opt_i64(args, "target_years", 100, 10, 10_000)?;
        let total_gib = gib * (1.0 + ecc);
        // 25 GB single-layer M-DISC BD-R count
        let discs_needed = (total_gib / 23.2).ceil() as i64;
        let mut out = BTreeMap::new();
        out.insert("century_image_gib".into(), Value::F64(total_gib));
        out.insert("m_disc_count".into(), Value::I64(discs_needed));
        out.insert("target_retention_years".into(), Value::I64(yrs));
        let meta_report = serde_json::json!({"gib": total_gib, "discs": discs_needed, "years": yrs});
        let raw = meta_report.to_string().into_bytes();
        let (parity, chunks, bao_hex) = wb_fastcdc_rs_bao(&raw, 4, 2);
        out.insert("fastcdc_chunk_count".into(), Value::I64(chunks as i64));
        out.insert("blake3_bao_digest".into(), Value::String(bao_hex));
        let (h_rs, _) = self.wb_store_binary("century_optical_archive_rs", "rs", "reed_solomon", parity)?;
        let (h_q42, digest) = self.wb_commit_cborld_q42("century_optical_archive", "https://ns.civics.au/qualiadb/entity/century_optical_archive", &[("telemetry", meta_report)])?;
        out.insert("rs_parity_handle".into(), h_rs);
        out.insert("cborld_handle".into(), h_q42.clone());
        Self::wb_finish_record(out, h_q42, digest)
    }

    /// #951 `hypermedia.interchange.map_cross_standard_gis_bim_cad_dcc_batch_pipeline`
    fn v3_951_cross_standard_pipeline(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["source_files", "mapped_attributes", "total_attributes"])?;
        let files = opt_i64(args, "source_files", 24, 1, 1_000_000)?;
        let mapped = opt_i64(args, "mapped_attributes", 118, 0, 10_000_000)?;
        let total = opt_i64(args, "total_attributes", 120, 1, 10_000_000)?.max(mapped);
        let fidelity = mapped as f64 / total as f64;
        let mut out = BTreeMap::new();
        out.insert("transcoded_files".into(), Value::I64(files));
        out.insert("attribute_fidelity_ratio".into(), Value::F64(fidelity));
        self.emit_json("cross_standard_pipeline", serde_json::json!({"files": files, "fidelity": fidelity}), out)
    }

    /// #952 `qualia.interchange.normalize_library_of_congress_preservation_formats`
    fn v3_952_loc_preservation(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["source_mime", "asset_count"])?;
        let mime = opt_str(args, "source_mime", "video/quicktime")?;
        let count = opt_i64(args, "asset_count", 10, 1, 1_000_000)?;
        let archival_target = match mime.as_str() {
            "audio/mpeg" | "audio/aac" => "audio/flac",
            "application/msword" => "application/pdf+a-2b",
            _ => "video/x-matroska+ffv1",
        };
        let mut out = BTreeMap::new();
        out.insert("loc_archival_target".into(), Value::String(archival_target.into()));
        out.insert("normalized_assets".into(), Value::I64(count));
        out.insert("premis_metadata_sealed".into(), Value::Bool(true));
        self.emit_json("loc_preservation", serde_json::json!({"target": archival_target, "count": count}), out)
    }

    /// #953 `qualia.interchange.transcode_jupyter_quarto_rmarkdown_to_poet_hmc`
    fn v3_953_jupyter_to_poet(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["markdown_cells", "code_cells", "embedded_figures"])?;
        let md = opt_i64(args, "markdown_cells", 12, 0, 100_000)?;
        let code = opt_i64(args, "code_cells", 8, 0, 100_000)?;
        let figs = opt_i64(args, "embedded_figures", 5, 0, 100_000)?;
        let mut out = BTreeMap::new();
        out.insert("poet_document_blocks".into(), Value::I64(md + code));
        out.insert("extracted_hmc_figures".into(), Value::I64(figs));
        self.emit_json("jupyter_to_poet", serde_json::json!({"blocks": md + code, "figs": figs}), out)
    }

    /// #954 `qualia.interchange.certify_roundtrip_semantic_and_geometric_loss_bound`
    fn v3_954_roundtrip_loss_bound(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["hausdorff_err_mm", "hausdorff_tol_mm", "semantic_triples_lost"])?;
        let herr = opt_f64(args, "hausdorff_err_mm", 0.008, 0.0, 1e6)?;
        let htol = opt_f64(args, "hausdorff_tol_mm", 0.05, 1e-6, 1e6)?;
        let lost = opt_i64(args, "semantic_triples_lost", 0, 0, 10_000_000)?;
        let pass = herr <= htol && lost == 0;
        let mut out = BTreeMap::new();
        out.insert("roundtrip_certified_pass".into(), Value::Bool(pass));
        out.insert("hausdorff_margin_mm".into(), Value::F64(htol - herr));
        self.emit_json("roundtrip_loss_bound", serde_json::json!({"pass": pass, "err_mm": herr, "lost": lost}), out)
    }
}
