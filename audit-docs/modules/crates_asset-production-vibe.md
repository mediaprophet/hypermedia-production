# `crates/asset-production-vibe`

> **GENERATED — do not edit.** Regenerate with `audit docs`.
>
> **Agent verification protocol:** before implementing, renaming, or claiming
> a function/module does not exist, grep `FUNCTIONS.md` (and the relevant
> `modules/*.md`) for the name or related terms. If it appears here, it exists
> at the listed `path:line` — read the source before writing anything new.
> Absence from this index means absence from the codebase as of the
> generation timestamp, not a guess.


_Acoustics 32-Bus AudioServer mixing DAG & PGA spatializer,
Discourse telemetry inspection & fiduciary RID verification,
and Chronicle locked-delta-t deterministic movie capture & 60 Hz PGA motor spatial sync.

Grounded in UDHR Art. 12, 18, 19, 27 and ICCPR Art. 17, 19 for informatics fiduciary
provenance, deterministic multimedia synchronization, and spatial audio reproduction._

| function | arity | location | domains | doc |
|---|---|---|---|---|
| `impl Grid::cells` | 1 | `crates/asset-production-vibe/src/acoustics_continuum_wave.rs:38` | - |  |
| `impl Grid::axes` | 1 | `crates/asset-production-vibe/src/acoustics_continuum_wave.rs:42` | - |  |
| `impl Grid::native_cell` | 2 | `crates/asset-production-vibe/src/acoustics_continuum_wave.rs:47` | - |  |
| `impl Grid::native_of_x_fast` | 2 | `crates/asset-production-vibe/src/acoustics_continuum_wave.rs:56` | - |  |
| `impl Solver::step` | 1 | `crates/asset-production-vibe/src/acoustics_continuum_wave.rs:75` | - |  |
| `impl Solver::inject` | 3 | `crates/asset-production-vibe/src/acoustics_continuum_wave.rs:82` | - |  |
| `impl Solver::pressure` | 2 | `crates/asset-production-vibe/src/acoustics_continuum_wave.rs:93` | - |  |
| `impl Solver::quantity` | 1 | `crates/asset-production-vibe/src/acoustics_continuum_wave.rs:102` | - |  |
| `impl Solver::planes` | 1 | `crates/asset-production-vibe/src/acoustics_continuum_wave.rs:109` | - |  |
| `impl Solver::speed` | 1 | `crates/asset-production-vibe/src/acoustics_continuum_wave.rs:127` | - |  |
| `impl Solver::field` | 2 | `crates/asset-production-vibe/src/acoustics_continuum_wave.rs:134` | - |  |
| `impl AssetHost<'_>::solve_continuum_wave_3d` | 2 | `crates/asset-production-vibe/src/acoustics_continuum_wave.rs:160` | numerics |  |
| `grid` | 1 | `crates/asset-production-vibe/src/acoustics_continuum_wave.rs:265` | - |  |
| `create_solver` | 6 | `crates/asset-production-vibe/src/acoustics_continuum_wave.rs:281` | - |  |
| `fluid_boundary` | 2 | `crates/asset-production-vibe/src/acoustics_continuum_wave.rs:361` | - |  |
| `probe_indices` | 2 | `crates/asset-production-vibe/src/acoustics_continuum_wave.rs:390` | - |  |
| `parse_sources` | 3 | `crates/asset-production-vibe/src/acoustics_continuum_wave.rs:400` | - |  |
| `read_field` | 4 | `crates/asset-production-vibe/src/acoustics_continuum_wave.rs:436` | - |  |
| `amplitude` | 1 | `crates/asset-production-vibe/src/acoustics_continuum_wave.rs:470` | - |  |
| `number` | 5 | `crates/asset-production-vibe/src/acoustics_continuum_wave.rs:477` | - |  |
| `bounded_integer` | 4 | `crates/asset-production-vibe/src/acoustics_continuum_wave.rs:488` | - |  |
| `impl AssetHost<'_>::route_bus_dag` | 2 | `crates/asset-production-vibe/src/acoustics_discourse_chronicle_ext/acoustics_bus_spatial.rs:10` | - |  |
| `impl AssetHost<'_>::spatialize_pga_zone` | 2 | `crates/asset-production-vibe/src/acoustics_discourse_chronicle_ext/acoustics_bus_spatial.rs:338` | - |  |
| `host` | 2 | `crates/asset-production-vibe/src/acoustics_discourse_chronicle_ext/acoustics_bus_spatial.rs:463` | - |  |
| `insert_tone` | 4 | `crates/asset-production-vibe/src/acoustics_discourse_chronicle_ext/acoustics_bus_spatial.rs:473` | - |  |
| `peak` | 2 | `crates/asset-production-vibe/src/acoustics_discourse_chronicle_ext/acoustics_bus_spatial.rs:481` | - |  |
| `test_route_bus_dag_master_is_non_silent_object` | 0 | `crates/asset-production-vibe/src/acoustics_discourse_chronicle_ext/acoustics_bus_spatial.rs:489` | - |  |
| `test_spatialize_pga_zone_inverse_distance_object` | 0 | `crates/asset-production-vibe/src/acoustics_discourse_chronicle_ext/acoustics_bus_spatial.rs:541` | - |  |
| `quantize_pga_motor` | 4 | `crates/asset-production-vibe/src/acoustics_discourse_chronicle_ext/discourse_chronicle.rs:13` | - | Quantizes an 8-float PGA motor state (position [x,y,z], rotation [qx,qy,qz,qw], sequence, entity_id) |
| `impl AssetHost<'_>::inspect_engine_telemetry` | 2 | `crates/asset-production-vibe/src/acoustics_discourse_chronicle_ext/discourse_chronicle.rs:98` | - |  |
| `impl AssetHost<'_>::verify_fiduciary_rid` | 2 | `crates/asset-production-vibe/src/acoustics_discourse_chronicle_ext/discourse_chronicle.rs:205` | - |  |
| `impl AssetHost<'_>::capture_deterministic_movie` | 2 | `crates/asset-production-vibe/src/acoustics_discourse_chronicle_ext/discourse_chronicle.rs:275` | - |  |
| `impl AssetHost<'_>::sync_spatial_motors` | 2 | `crates/asset-production-vibe/src/acoustics_discourse_chronicle_ext/discourse_chronicle.rs:338` | - |  |
| `schroeder_reverb` | 3 | `crates/asset-production-vibe/src/acoustics_discourse_chronicle_ext/mod.rs:20` | - | Deterministic 4-comb, 2-allpass Schroeder reverberator tail generator. |
| `apply_antipop_ramp_down` | 1 | `crates/asset-production-vibe/src/acoustics_discourse_chronicle_ext/mod.rs:86` | - | Applies a 64-sample anti-pop lookahead cosine ramp down to zero. |
| `apply_dsp_compressor` | 3 | `crates/asset-production-vibe/src/acoustics_discourse_chronicle_ext/mod.rs:100` | - | Soft-knee compressor / limiter insert. |
| `impl AssetHost<'_>::acoustics_discourse_chronicle_ext_op` | 3 | `crates/asset-production-vibe/src/acoustics_discourse_chronicle_ext/mod.rs:120` | - | Categorical operations dispatch for acoustics, discourse, and chronicle extensions. |
| `create_test_host` | 4 | `crates/asset-production-vibe/src/acoustics_discourse_chronicle_ext/mod.rs:173` | - |  |
| `test_route_bus_dag_3_buses` | 0 | `crates/asset-production-vibe/src/acoustics_discourse_chronicle_ext/mod.rs:189` | - |  |
| `test_route_bus_dag_cycle_detection` | 0 | `crates/asset-production-vibe/src/acoustics_discourse_chronicle_ext/mod.rs:275` | - |  |
| `test_spatialize_pga_zone` | 0 | `crates/asset-production-vibe/src/acoustics_discourse_chronicle_ext/mod.rs:312` | - |  |
| `test_inspect_engine_telemetry` | 0 | `crates/asset-production-vibe/src/acoustics_discourse_chronicle_ext/mod.rs:366` | - |  |
| `test_verify_fiduciary_rid` | 0 | `crates/asset-production-vibe/src/acoustics_discourse_chronicle_ext/mod.rs:390` | - |  |
| `test_capture_deterministic_movie` | 0 | `crates/asset-production-vibe/src/acoustics_discourse_chronicle_ext/mod.rs:435` | - |  |
| `test_sync_spatial_motors` | 0 | `crates/asset-production-vibe/src/acoustics_discourse_chronicle_ext/mod.rs:475` | - |  |
| `impl AssetHost<'_>::acoustics_ext` | 3 | `crates/asset-production-vibe/src/acoustics_ops.rs:9` | - | Categorical operations dispatch for the `acoustics` category extensions. |
| `impl AssetHost<'_>::filter_biquad` | 2 | `crates/asset-production-vibe/src/acoustics_ops.rs:31` | - | Audio EQ Cookbook biquad IIR filter (lowpass, highpass, bandpass, notch, peaking). |
| `impl AssetHost<'_>::mix_tracks` | 2 | `crates/asset-production-vibe/src/acoustics_ops.rs:98` | numerics | Multi-track audio mixer with linear fade envelopes and master gain. |
| `impl AssetHost<'_>::encode_aac` | 2 | `crates/asset-production-vibe/src/acoustics_ops.rs:249` | - | AAC-LC CBR audio encoding with ADTS framing, or canonical QAC v1 (`qac\0\0\0\0\0` v1) |
| `test_host` | 2 | `crates/asset-production-vibe/src/acoustics_ops.rs:337` | - |  |
| `synth_tone` | 2 | `crates/asset-production-vibe/src/acoustics_ops.rs:347` | - |  |
| `test_encode_aac_qac_v1_canonical_and_metadata` | 0 | `crates/asset-production-vibe/src/acoustics_ops.rs:358` | - |  |
| `test_encode_aac_preserves_default_aac_and_rejects_unknown_format` | 0 | `crates/asset-production-vibe/src/acoustics_ops.rs:407` | - |  |
| `integrated_lufs_bs1770` | 2 | `crates/asset-production-vibe/src/acoustics_rf_kriging_cpm.rs:8` | - | ITU-R BS.1770-4 / EBU R128 gated integrated LUFS. |
| `impl AssetHost<'_>::schedule_cpm_evm_montecarlo` | 2 | `crates/asset-production-vibe/src/acoustics_rf_kriging_cpm.rs:63` | - | 138: `hypermedia.kinetics.schedule_cpm_evm_montecarlo` |
| `impl AssetHost<'_>::analyze_ebu_r128_camelot_daw` | 2 | `crates/asset-production-vibe/src/acoustics_rf_kriging_cpm.rs:141` | - | 139: `hypermedia.acoustics.analyze_ebu_r128_camelot_daw` |
| `impl AssetHost<'_>::kriging_variogram_morphometry` | 2 | `crates/asset-production-vibe/src/acoustics_rf_kriging_cpm.rs:254` | - | 141: `hypermedia.geodesy.kriging_variogram_morphometry` |
| `host` | 2 | `crates/asset-production-vibe/src/acoustics_rf_kriging_cpm.rs:373` | - |  |
| `test_ebu_r128_loudness_object_not_floor` | 0 | `crates/asset-production-vibe/src/acoustics_rf_kriging_cpm.rs:384` | - |  |
| `test_analyze_ebu_r128_camelot_daw_verifies_qac_canonical_and_preservation` | 0 | `crates/asset-production-vibe/src/acoustics_rf_kriging_cpm.rs:418` | - |  |
| `test_analyze_ebu_r128_camelot_daw_rejects_corrupt_or_non_qac_handle` | 0 | `crates/asset-production-vibe/src/acoustics_rf_kriging_cpm.rs:489` | - |  |
| `retained` | 2 | `crates/asset-production-vibe/src/acoustics_synthesis_mastering.rs:12` | - |  |
| `impl AssetHost<'_>::solve_inverse_rir_prb_and_bss` | 2 | `crates/asset-production-vibe/src/acoustics_synthesis_mastering/inverse.rs:19` | numerics |  |
| `typed_mono` | 2 | `crates/asset-production-vibe/src/acoustics_synthesis_mastering/inverse.rs:203` | - |  |
| `pcm_hash` | 2 | `crates/asset-production-vibe/src/acoustics_synthesis_mastering/inverse.rs:219` | - |  |
| `dot` | 2 | `crates/asset-production-vibe/src/acoustics_synthesis_mastering/inverse.rs:230` | - |  |
| `impl Convolution<'_>::forward` | 3 | `crates/asset-production-vibe/src/acoustics_synthesis_mastering/inverse.rs:240` | - |  |
| `impl Convolution<'_>::adjoint` | 3 | `crates/asset-production-vibe/src/acoustics_synthesis_mastering/inverse.rs:252` | - |  |
| `impl Convolution<'_>::fit` | 4 | `crates/asset-production-vibe/src/acoustics_synthesis_mastering/inverse.rs:258` | - |  |
| `impl AssetHost<'_>::master_opus_flac_and_stems` | 2 | `crates/asset-production-vibe/src/acoustics_synthesis_mastering/master.rs:21` | - |  |
| `optional_gate` | 4 | `crates/asset-production-vibe/src/acoustics_synthesis_mastering/master.rs:185` | - |  |
| `measure` | 5 | `crates/asset-production-vibe/src/acoustics_synthesis_mastering/master.rs:193` | - |  |
| `encode_flac` | 3 | `crates/asset-production-vibe/src/acoustics_synthesis_mastering/master.rs:266` | - |  |
| `crc8` | 1 | `crates/asset-production-vibe/src/acoustics_synthesis_mastering/master.rs:309` | - |  |
| `crc16` | 1 | `crates/asset-production-vibe/src/acoustics_synthesis_mastering/master.rs:320` | - |  |
| `impl Duration::checked` | 2 | `crates/asset-production-vibe/src/acoustics_synthesis_mastering/score.rs:27` | - |  |
| `impl Duration::ticks` | 1 | `crates/asset-production-vibe/src/acoustics_synthesis_mastering/score.rs:37` | - |  |
| `impl Duration::from_ticks` | 1 | `crates/asset-production-vibe/src/acoustics_synthesis_mastering/score.rs:42` | - |  |
| `impl Duration::musicxml_type` | 1 | `crates/asset-production-vibe/src/acoustics_synthesis_mastering/score.rs:57` | - |  |
| `impl AssetHost<'_>::transcode_musicxml_and_mei_scores` | 2 | `crates/asset-production-vibe/src/acoustics_synthesis_mastering/score.rs:89` | - |  |
| `impl AssetHost<'_>::score_receipt` | 4 | `crates/asset-production-vibe/src/acoustics_synthesis_mastering/score.rs:184` | - |  |
| `preflight` | 1 | `crates/asset-production-vibe/src/acoustics_synthesis_mastering/score.rs:206` | - |  |
| `elements` | 1 | `crates/asset-production-vibe/src/acoustics_synthesis_mastering/score.rs:282` | - |  |
| `children_allowed` | 2 | `crates/asset-production-vibe/src/acoustics_synthesis_mastering/score.rs:289` | - |  |
| `attrs_allowed` | 2 | `crates/asset-production-vibe/src/acoustics_synthesis_mastering/score.rs:304` | - |  |
| `optional` | 2 | `crates/asset-production-vibe/src/acoustics_synthesis_mastering/score.rs:318` | - |  |
| `one` | 2 | `crates/asset-production-vibe/src/acoustics_synthesis_mastering/score.rs:327` | - |  |
| `content` | 1 | `crates/asset-production-vibe/src/acoustics_synthesis_mastering/score.rs:331` | - |  |
| `attr` | 2 | `crates/asset-production-vibe/src/acoustics_synthesis_mastering/score.rs:339` | - |  |
| `integer` | 1 | `crates/asset-production-vibe/src/acoustics_synthesis_mastering/score.rs:345` | - |  |
| `meter` | 2 | `crates/asset-production-vibe/src/acoustics_synthesis_mastering/score.rs:351` | - |  |
| `tempo` | 1 | `crates/asset-production-vibe/src/acoustics_synthesis_mastering/score.rs:358` | - |  |
| `step` | 1 | `crates/asset-production-vibe/src/acoustics_synthesis_mastering/score.rs:372` | - |  |
| `pitch` | 3 | `crates/asset-production-vibe/src/acoustics_synthesis_mastering/score.rs:379` | - |  |
| `push_pitch` | 2 | `crates/asset-production-vibe/src/acoustics_synthesis_mastering/score.rs:391` | - |  |
| `read_musicxml` | 1 | `crates/asset-production-vibe/src/acoustics_synthesis_mastering/score.rs:406` | - |  |
| `read_musicxml_note` | 2 | `crates/asset-production-vibe/src/acoustics_synthesis_mastering/score.rs:505` | - |  |
| `read_mei` | 1 | `crates/asset-production-vibe/src/acoustics_synthesis_mastering/score.rs:600` | - |  |
| `sole_child` | 2 | `crates/asset-production-vibe/src/acoustics_synthesis_mastering/score.rs:704` | - |  |
| `read_mei_note` | 3 | `crates/asset-production-vibe/src/acoustics_synthesis_mastering/score.rs:710` | graph |  |
| `leaf` | 2 | `crates/asset-production-vibe/src/acoustics_synthesis_mastering/score.rs:756` | - |  |
| `musicxml_note` | 4 | `crates/asset-production-vibe/src/acoustics_synthesis_mastering/score.rs:760` | - |  |
| `write_musicxml` | 1 | `crates/asset-production-vibe/src/acoustics_synthesis_mastering/score.rs:788` | - |  |
| `change_accidental` | 2 | `crates/asset-production-vibe/src/acoustics_synthesis_mastering/score.rs:831` | - |  |
| `mei_note` | 2 | `crates/asset-production-vibe/src/acoustics_synthesis_mastering/score.rs:838` | - |  |
| `write_mei` | 1 | `crates/asset-production-vibe/src/acoustics_synthesis_mastering/score.rs:854` | - |  |
| `impl Default for Zone::default` | 0 | `crates/asset-production-vibe/src/acoustics_synthesis_mastering/sf2.rs:63` | - |  |
| `impl Zone::merged` | 2 | `crates/asset-production-vibe/src/acoustics_synthesis_mastering/sf2.rs:72` | - |  |
| `impl Zone::signed` | 3 | `crates/asset-production-vibe/src/acoustics_synthesis_mastering/sf2.rs:83` | - |  |
| `impl Zone::range` | 2 | `crates/asset-production-vibe/src/acoustics_synthesis_mastering/sf2.rs:89` | - |  |
| `impl AssetHost<'_>::synthesize_midi_sf2` | 2 | `crates/asset-production-vibe/src/acoustics_synthesis_mastering/sf2.rs:98` | - |  |
| `parse_notes` | 1 | `crates/asset-production-vibe/src/acoustics_synthesis_mastering/sf2.rs:243` | - |  |
| `note` | 4 | `crates/asset-production-vibe/src/acoustics_synthesis_mastering/sf2.rs:262` | physics |  |
| `parse_midi` | 3 | `crates/asset-production-vibe/src/acoustics_synthesis_mastering/sf2.rs:279` | - |  |
| `parse_soundfont` | 3 | `crates/asset-production-vibe/src/acoustics_synthesis_mastering/sf2.rs:392` | - |  |
| `chunk` | 3 | `crates/asset-production-vibe/src/acoustics_synthesis_mastering/sf2.rs:471` | - |  |
| `table` | 4 | `crates/asset-production-vibe/src/acoustics_synthesis_mastering/sf2.rs:501` | - |  |
| `zones` | 6 | `crates/asset-production-vibe/src/acoustics_synthesis_mastering/sf2.rs:514` | - |  |
| `region` | 4 | `crates/asset-production-vibe/src/acoustics_synthesis_mastering/sf2.rs:589` | - |  |
| `intersect` | 2 | `crates/asset-production-vibe/src/acoustics_synthesis_mastering/sf2.rs:659` | - |  |
| `accepts` | 2 | `crates/asset-production-vibe/src/acoustics_synthesis_mastering/sf2.rs:663` | - |  |
| `sample_step` | 4 | `crates/asset-production-vibe/src/acoustics_synthesis_mastering/sf2.rs:668` | - |  |
| `render_extent` | 3 | `crates/asset-production-vibe/src/acoustics_synthesis_mastering/sf2.rs:683` | - |  |
| `envelope` | 2 | `crates/asset-production-vibe/src/acoustics_synthesis_mastering/sf2.rs:694` | - |  |
| `render_voice` | 6 | `crates/asset-production-vibe/src/acoustics_synthesis_mastering/sf2.rs:712` | - |  |
| `le16` | 2 | `crates/asset-production-vibe/src/acoustics_synthesis_mastering/sf2.rs:763` | - |  |
| `le32` | 2 | `crates/asset-production-vibe/src/acoustics_synthesis_mastering/sf2.rs:766` | - |  |
| `impl AssetHost<'_>::synthesize_articulatory_speech_and_holosonic` | 2 | `crates/asset-production-vibe/src/acoustics_synthesis_mastering/tract.rs:38` | - |  |
| `read_keyframes` | 2 | `crates/asset-production-vibe/src/acoustics_synthesis_mastering/tract.rs:223` | - |  |
| `position` | 1 | `crates/asset-production-vibe/src/acoustics_synthesis_mastering/tract.rs:281` | - |  |
| `render_tube` | 4 | `crates/asset-production-vibe/src/acoustics_synthesis_mastering/tract.rs:289` | - |  |
| `seal_pcm` | 5 | `crates/asset-production-vibe/src/acoustics_synthesis_mastering/tract.rs:350` | - |  |
| `impl DfmAabb::from_tri` | 3 | `crates/asset-production-vibe/src/additive_and_cam_fabrication.rs:51` | - |  |
| `impl DfmAabb::empty` | 0 | `crates/asset-production-vibe/src/additive_and_cam_fabrication.rs:67` | - |  |
| `impl DfmAabb::union` | 2 | `crates/asset-production-vibe/src/additive_and_cam_fabrication.rs:75` | - |  |
| `impl DfmAabb::overlaps` | 2 | `crates/asset-production-vibe/src/additive_and_cam_fabrication.rs:91` | - |  |
| `impl DfmAabb::extent` | 1 | `crates/asset-production-vibe/src/additive_and_cam_fabrication.rs:101` | - |  |
| `impl DfmAabb::ray_hit` | 4 | `crates/asset-production-vibe/src/additive_and_cam_fabrication.rs:109` | 3d |  |
| `impl DfmBvh::build` | 3 | `crates/asset-production-vibe/src/additive_and_cam_fabrication.rs:144` | - |  |
| `impl DfmBvh::build_rec` | 8 | `crates/asset-production-vibe/src/additive_and_cam_fabrication.rs:172` | - |  |
| `impl DfmBvh::disjoint_self_intersections` | 4 | `crates/asset-production-vibe/src/additive_and_cam_fabrication.rs:267` | - |  |
| `impl DfmBvh::raycast_closest` | 5 | `crates/asset-production-vibe/src/additive_and_cam_fabrication.rs:336` | - |  |
| `impl DfmBvh::winding_number` | 4 | `crates/asset-production-vibe/src/additive_and_cam_fabrication.rs:392` | - |  |
| `count_trapped_cavities` | 2 | `crates/asset-production-vibe/src/additive_and_cam_fabrication.rs:429` | - |  |
| `impl AssetHost<'_>::certify_dfm_manifold` | 2 | `crates/asset-production-vibe/src/additive_and_cam_fabrication.rs:508` | - |  |
| `thickness_probes_bvh` | 4 | `crates/asset-production-vibe/src/additive_and_cam_fabrication.rs:654` | - |  |
| `check_closed_shell` | 2 | `crates/asset-production-vibe/src/additive_and_cam_fabrication.rs:676` | computational geometry |  |
| `mesh_handle` | 2 | `crates/asset-production-vibe/src/additive_and_cam_fabrication.rs:704` | computational geometry |  |
| `mesh_output` | 3 | `crates/asset-production-vibe/src/additive_and_cam_fabrication.rs:731` | computational geometry |  |
| `bounded_number` | 5 | `crates/asset-production-vibe/src/additive_and_cam_fabrication.rs:761` | - |  |
| `positive_vector` | 4 | `crates/asset-production-vibe/src/additive_and_cam_fabrication.rs:780` | - |  |
| `bounds` | 1 | `crates/asset-production-vibe/src/additive_and_cam_fabrication.rs:788` | - |  |
| `point` | 1 | `crates/asset-production-vibe/src/additive_and_cam_fabrication.rs:800` | - |  |
| `sub` | 2 | `crates/asset-production-vibe/src/additive_and_cam_fabrication.rs:803` | - |  |
| `add` | 2 | `crates/asset-production-vibe/src/additive_and_cam_fabrication.rs:806` | - |  |
| `mul` | 2 | `crates/asset-production-vibe/src/additive_and_cam_fabrication.rs:809` | - |  |
| `cross` | 2 | `crates/asset-production-vibe/src/additive_and_cam_fabrication.rs:812` | - |  |
| `dot` | 2 | `crates/asset-production-vibe/src/additive_and_cam_fabrication.rs:815` | - |  |
| `norm` | 1 | `crates/asset-production-vibe/src/additive_and_cam_fabrication.rs:818` | - |  |
| `append_octa_sphere_subdiv` | 6 | `crates/asset-production-vibe/src/additive_and_cam_fabrication.rs:828` | - |  |
| `certify_dfm_manifold_scales_above_2048_faces_via_bvh_and_detects_cavities` | 0 | `crates/asset-production-vibe/src/additive_and_cam_fabrication.rs:898` | - |  |
| `impl AssetHost<'_>::orient_nest_tree_support` | 2 | `crates/asset-production-vibe/src/additive_and_cam_fabrication/bed.rs:33` | - |  |
| `fibonacci_and_canonical_up_directions` | 1 | `crates/asset-production-vibe/src/additive_and_cam_fabrication/bed.rs:330` | - |  |
| `tangent_frame` | 1 | `crates/asset-production-vibe/src/additive_and_cam_fabrication/bed.rs:352` | - |  |
| `score_up_direction` | 6 | `crates/asset-production-vibe/src/additive_and_cam_fabrication/bed.rs:365` | - |  |
| `canonical_24_poses` | 5 | `crates/asset-production-vibe/src/additive_and_cam_fabrication/bed.rs:399` | - |  |
| `end_xy` | 2 | `crates/asset-production-vibe/src/additive_and_cam_fabrication/bed.rs:467` | - |  |
| `better` | 2 | `crates/asset-production-vibe/src/additive_and_cam_fabrication/bed.rs:471` | - |  |
| `fibonacci_so3_eliminates_diagonal_overhang_impossible_in_24_cube_orientations` | 0 | `crates/asset-production-vibe/src/additive_and_cam_fabrication/bed.rs:487` | - |  |
| `impl AssetHost<'_>::plan_cnc_subtractive_multiaxis` | 2 | `crates/asset-production-vibe/src/additive_and_cam_fabrication/cam_preview.rs:14` | - |  |
| `impl AssetHost<'_>::invert_flux_balance_and_rates` | 2 | `crates/asset-production-vibe/src/additive_and_cam_fabrication/flux_network.rs:21` | - |  |
| `impl AssetHost<'_>::invert_directed_incidence_flow` | 2 | `crates/asset-production-vibe/src/additive_and_cam_fabrication/flux_network.rs:31` | - |  |
| `exact_flow` | 2 | `crates/asset-production-vibe/src/additive_and_cam_fabrication/flux_network.rs:235` | - |  |
| `relation` | 1 | `crates/asset-production-vibe/src/additive_and_cam_fabrication/flux_network.rs:243` | - |  |
| `integer_fact` | 4 | `crates/asset-production-vibe/src/additive_and_cam_fabrication/flux_network.rs:247` | graph |  |
| `impl AssetHost<'_>::inverse_normalized_exchange` | 2 | `crates/asset-production-vibe/src/additive_and_cam_fabrication/flux_network/exchange.rs:30` | - |  |
| `literal` | 3 | `crates/asset-production-vibe/src/additive_and_cam_fabrication/flux_network/exchange.rs:188` | - |  |
| `read_sample` | 2 | `crates/asset-production-vibe/src/additive_and_cam_fabrication/flux_network/exchange.rs:199` | - |  |
| `exchange_table` | 2 | `crates/asset-production-vibe/src/additive_and_cam_fabrication/flux_network/exchange.rs:212` | - |  |
| `exchange_sheet` | 1 | `crates/asset-production-vibe/src/additive_and_cam_fabrication/flux_network/exchange.rs:239` | - |  |
| `impl AssetHost<'_>::split_joinery_assembly` | 2 | `crates/asset-production-vibe/src/additive_and_cam_fabrication/joinery.rs:28` | - |  |
| `check_box` | 1 | `crates/asset-production-vibe/src/additive_and_cam_fabrication/joinery.rs:195` | computational geometry |  |
| `extruded_profile` | 6 | `crates/asset-production-vibe/src/additive_and_cam_fabrication/joinery.rs:240` | computational geometry |  |
| `mesh_digest` | 1 | `crates/asset-production-vibe/src/additive_and_cam_fabrication/joinery.rs:300` | computational geometry |  |
| `impl AssetHost<'_>::synth_tpms_lattice` | 2 | `crates/asset-production-vibe/src/additive_and_cam_fabrication/lattice.rs:31` | - |  |
| `grid_size` | 1 | `crates/asset-production-vibe/src/additive_and_cam_fabrication/lattice.rs:236` | - |  |
| `impl Tpms::value_gradient` | 2 | `crates/asset-production-vibe/src/additive_and_cam_fabrication/lattice.rs:248` | - |  |
| `box_distance` | 2 | `crates/asset-production-vibe/src/additive_and_cam_fabrication/lattice.rs:271` | - |  |
| `impl DatumFrame::local` | 2 | `crates/asset-production-vibe/src/additive_and_cam_fabrication/metrology.rs:26` | - |  |
| `impl DatumFrame::world` | 2 | `crates/asset-production-vibe/src/additive_and_cam_fabrication/metrology.rs:30` | - |  |
| `impl AssetHost<'_>::certify_cmm_metrology_gdt` | 2 | `crates/asset-production-vibe/src/additive_and_cam_fabrication/metrology.rs:38` | - |  |
| `measured_point` | 1 | `crates/asset-production-vibe/src/additive_and_cam_fabrication/metrology.rs:218` | - |  |
| `datum_probes` | 1 | `crates/asset-production-vibe/src/additive_and_cam_fabrication/metrology.rs:228` | - |  |
| `datum_frame` | 1 | `crates/asset-production-vibe/src/additive_and_cam_fabrication/metrology.rs:242` | - |  |
| `decision` | 3 | `crates/asset-production-vibe/src/additive_and_cam_fabrication/metrology.rs:266` | - |  |
| `impl AssetHost<'_>::export_print_package` | 2 | `crates/asset-production-vibe/src/additive_and_cam_fabrication/package.rs:38` | - |  |
| `parse_print_part` | 3 | `crates/asset-production-vibe/src/additive_and_cam_fabrication/package.rs:197` | - |  |
| `parse_part_transform` | 1 | `crates/asset-production-vibe/src/additive_and_cam_fabrication/package.rs:301` | - |  |
| `parse_rgba8` | 1 | `crates/asset-production-vibe/src/additive_and_cam_fabrication/package.rs:341` | - |  |
| `xml_escape` | 1 | `crates/asset-production-vibe/src/additive_and_cam_fabrication/package.rs:376` | - |  |
| `build_multipart_3mf_bytes` | 1 | `crates/asset-production-vibe/src/additive_and_cam_fabrication/package.rs:391` | - |  |
| `evidence` | 3 | `crates/asset-production-vibe/src/additive_and_cam_fabrication/package.rs:498` | - |  |
| `export_print_package_emits_multipart_3mf_with_colorgroup_and_build_transforms` | 0 | `crates/asset-production-vibe/src/additive_and_cam_fabrication/package.rs:526` | - |  |
| `impl AssetHost<'_>::slice_and_toolpath` | 2 | `crates/asset-production-vibe/src/additive_and_cam_fabrication/slice.rs:53` | - |  |
| `clear_sample_level` | 3 | `crates/asset-production-vibe/src/additive_and_cam_fabrication/slice.rs:369` | 3d |  |
| `point_in_poly` | 2 | `crates/asset-production-vibe/src/additive_and_cam_fabrication/slice.rs:384` | - |  |
| `layer_point_is_solid` | 2 | `crates/asset-production-vibe/src/additive_and_cam_fabrication/slice.rs:404` | - |  |
| `qualify_and_extract_loops` | 1 | `crates/asset-production-vibe/src/additive_and_cam_fabrication/slice.rs:419` | - |  |
| `rasterize` | 6 | `crates/asset-production-vibe/src/additive_and_cam_fabrication/slice.rs:551` | 2d |  |
| `encode_mask` | 3 | `crates/asset-production-vibe/src/additive_and_cam_fabrication/slice.rs:591` | - |  |
| `add_box` | 5 | `crates/asset-production-vibe/src/additive_and_cam_fabrication/slice.rs:613` | - |  |
| `slice_detects_downward_open_suction_cup_and_peel_force` | 0 | `crates/asset-production-vibe/src/additive_and_cam_fabrication/slice.rs:657` | physics |  |
| `impl AssetHost<'_>::solve_m64_thermochem_electro` | 2 | `crates/asset-production-vibe/src/additive_and_cam_fabrication/thermal.rs:20` | numerics |  |
| `retained_matter` | 2 | `crates/asset-production-vibe/src/additive_and_cam_fabrication/thermal.rs:178` | - |  |
| `impl AssetHost<'_>::step_fspm_vascular_and_leaf` | 2 | `crates/asset-production-vibe/src/anatomy_and_botany_mechanics/fspm_vascular_and_phyllotaxis.rs:21` | - |  |
| `impl AssetHost<'_>::amplify_terminal_phyllotaxis` | 2 | `crates/asset-production-vibe/src/anatomy_and_botany_mechanics/fspm_vascular_and_phyllotaxis.rs:216` | - |  |
| `impl AssetHost<'_>::populate_allometric_vascular_c1` | 2 | `crates/asset-production-vibe/src/anatomy_and_botany_mechanics/fspm_vascular_and_phyllotaxis.rs:363` | - |  |
| `impl PartialOrd for OrdF64::partial_cmp` | 2 | `crates/asset-production-vibe/src/anatomy_and_botany_mechanics/hair_and_pelage_grooming.rs:38` | - |  |
| `impl Ord for OrdF64::cmp` | 2 | `crates/asset-production-vibe/src/anatomy_and_botany_mechanics/hair_and_pelage_grooming.rs:44` | - |  |
| `impl Ord for GeodesicState::cmp` | 2 | `crates/asset-production-vibe/src/anatomy_and_botany_mechanics/hair_and_pelage_grooming.rs:57` | - |  |
| `impl PartialOrd for GeodesicState::partial_cmp` | 2 | `crates/asset-production-vibe/src/anatomy_and_botany_mechanics/hair_and_pelage_grooming.rs:68` | - |  |
| `impl ScalpGeodesicIndex::build` | 2 | `crates/asset-production-vibe/src/anatomy_and_botany_mechanics/hair_and_pelage_grooming.rs:81` | - |  |
| `impl ScalpGeodesicIndex::query_three_neighbors` | 4 | `crates/asset-production-vibe/src/anatomy_and_botany_mechanics/hair_and_pelage_grooming.rs:175` | 3d, graph | Gathers up to `GEODESIC_K = 3` nearest chart-connected guides in the geodesic |
| `impl AssetHost<'_>::groom_hair_and_pelage` | 2 | `crates/asset-production-vibe/src/anatomy_and_botany_mechanics/hair_and_pelage_grooming.rs:226` | - |  |
| `simulate_pelage_xpbd_eulerian` | 10 | `crates/asset-production-vibe/src/anatomy_and_botany_mechanics/hair_and_pelage_grooming.rs:425` | physics, 3d | Steps all strands unconditionally with XPBD stretch + 2-hop bend-twist + scalp LRA tethers |
| `make_two_triangle_scalp_mesh` | 0 | `crates/asset-production-vibe/src/anatomy_and_botany_mechanics/hair_and_pelage_grooming.rs:728` | computational geometry |  |
| `multi_triangle_geodesic_scalp_and_4096_strand_eulerian_xpbd_stability` | 0 | `crates/asset-production-vibe/src/anatomy_and_botany_mechanics/hair_and_pelage_grooming.rs:763` | - |  |
| `impl AssetHost<'_>::synthesize_invertebrate_and_ergonomic_10d` | 2 | `crates/asset-production-vibe/src/anatomy_and_botany_mechanics/invertebrate_and_ergonomic_10d.rs:19` | - | Shell prototypes place their origin at the hinge midpoint, with local X along |
| `impl Tree::read` | 1 | `crates/asset-production-vibe/src/anatomy_and_botany_mechanics/mod.rs:40` | graph |  |
| `absolute_iri` | 1 | `crates/asset-production-vibe/src/anatomy_and_botany_mechanics/mod.rs:103` | semantics |  |
| `read_plant` | 1 | `crates/asset-production-vibe/src/anatomy_and_botany_mechanics/mod.rs:116` | - |  |
| `plant_state` | 1 | `crates/asset-production-vibe/src/anatomy_and_botany_mechanics/mod.rs:187` | - |  |
| `append_tube` | 7 | `crates/asset-production-vibe/src/anatomy_and_botany_mechanics/mod.rs:231` | 3d |  |
| `branches` | 2 | `crates/asset-production-vibe/src/anatomy_and_botany_mechanics/mod.rs:268` | - |  |
| `polar_frame` | 1 | `crates/asset-production-vibe/src/anatomy_and_botany_mechanics/mod.rs:275` | 3d |  |
| `rotate_x_to` | 1 | `crates/asset-production-vibe/src/anatomy_and_botany_mechanics/mod.rs:285` | 3d |  |
| `tapered_capsule` | 7 | `crates/asset-production-vibe/src/anatomy_and_botany_mechanics/mod.rs:303` | 3d |  |
| `point_bounds` | 1 | `crates/asset-production-vibe/src/anatomy_and_botany_mechanics/mod.rs:319` | 3d |  |
| `extract_closed` | 4 | `crates/asset-production-vibe/src/anatomy_and_botany_mechanics/mod.rs:331` | 3d |  |
| `make_mesh` | 2 | `crates/asset-production-vibe/src/anatomy_and_botany_mechanics/mod.rs:437` | computational geometry |  |
| `mesh` | 2 | `crates/asset-production-vibe/src/anatomy_and_botany_mechanics/mod.rs:469` | computational geometry |  |
| `surface_patch` | 3 | `crates/asset-production-vibe/src/anatomy_and_botany_mechanics/mod.rs:476` | computational geometry |  |
| `resample_by_length` | 2 | `crates/asset-production-vibe/src/anatomy_and_botany_mechanics/mod.rs:540` | 3d |  |
| `bounded` | 5 | `crates/asset-production-vibe/src/anatomy_and_botany_mechanics/mod.rs:566` | - |  |
| `pack_position` | 1 | `crates/asset-production-vibe/src/anatomy_and_botany_mechanics/mod.rs:575` | 3d |  |
| `add` | 2 | `crates/asset-production-vibe/src/anatomy_and_botany_mechanics/mod.rs:583` | 3d |  |
| `sub` | 2 | `crates/asset-production-vibe/src/anatomy_and_botany_mechanics/mod.rs:586` | 3d |  |
| `scale` | 2 | `crates/asset-production-vibe/src/anatomy_and_botany_mechanics/mod.rs:589` | 3d |  |
| `dot` | 2 | `crates/asset-production-vibe/src/anatomy_and_botany_mechanics/mod.rs:592` | 3d |  |
| `norm` | 1 | `crates/asset-production-vibe/src/anatomy_and_botany_mechanics/mod.rs:595` | 3d |  |
| `unit` | 1 | `crates/asset-production-vibe/src/anatomy_and_botany_mechanics/mod.rs:598` | 3d |  |
| `cross` | 2 | `crates/asset-production-vibe/src/anatomy_and_botany_mechanics/mod.rs:602` | 3d |  |
| `impl AssetHost<'_>::synthesize_sigml_sign_language_avatar` | 2 | `crates/asset-production-vibe/src/anatomy_and_botany_mechanics/sigml_sign_language_avatar.rs:12` | - |  |
| `impl AssetHost<'_>::validate_topological_body` | 2 | `crates/asset-production-vibe/src/anatomy_and_botany_mechanics/topological_body_validation.rs:9` | graph |  |
| `impl AssetHost<'_>::bind_enthesis_and_retinaculum` | 2 | `crates/asset-production-vibe/src/anatomy_and_botany_mechanics/topological_body_validation.rs:172` | - |  |
| `impl Ktx2CookSemantic::vk_format` | 1 | `crates/asset-production-vibe/src/asset_upgrader/ktx2_hmc_cooker.rs:36` | - |  |
| `impl Ktx2CookSemantic::as_tag` | 1 | `crates/asset-production-vibe/src/asset_upgrader/ktx2_hmc_cooker.rs:43` | - |  |
| `cooked_ktx2_hmc_key` | 1 | `crates/asset-production-vibe/src/asset_upgrader/ktx2_hmc_cooker.rs:55` | - | Canonical HMC entry key for a cooked KTX2 mip pyramid grouped by logical texture SHA-256 |
| `is_canonical_hmc_ktx2_key` | 1 | `crates/asset-production-vibe/src/asset_upgrader/ktx2_hmc_cooker.rs:60` | - | Return `true` if `key` is a canonical `.hmc` KTX2 texture entry key (`textures/svt/...` or `textures/ktx2/...`). |
| `is_cookable_raster_entry` | 4 | `crates/asset-production-vibe/src/asset_upgrader/ktx2_hmc_cooker.rs:65` | - | Return `true` if `key` / `kind` is an embedded raster PNG/JPEG candidate (excluding unreferenced showcase screenshots). |
| `collect_10d_material_texture_semantics` | 2 | `crates/asset-production-vibe/src/asset_upgrader/ktx2_hmc_cooker.rs:109` | 3d | Inspect `.10d` `MAT4`/`MAT5` material records to map referenced texture SHA-256 digests to their [`Ktx2CookSemantic`]. |
| `infer_cook_semantic` | 3 | `crates/asset-production-vibe/src/asset_upgrader/ktx2_hmc_cooker.rs:180` | semantics | Infer [`Ktx2CookSemantic`] from entry key and decoded RGBA8 alpha statistics when unreferenced. |
| `srgb_to_linear` | 1 | `crates/asset-production-vibe/src/asset_upgrader/ktx2_hmc_cooker.rs:209` | numerics |  |
| `linear_to_srgb_u8` | 1 | `crates/asset-production-vibe/src/asset_upgrader/ktx2_hmc_cooker.rs:219` | numerics |  |
| `downsample_one_mip` | 9 | `crates/asset-production-vibe/src/asset_upgrader/ktx2_hmc_cooker.rs:229` | semantics |  |
| `encode_rgba8_ktx2_mip_pyramid` | 5 | `crates/asset-production-vibe/src/asset_upgrader/ktx2_hmc_cooker.rs:367` | semantics |  |
| `cook_png_or_jpeg_to_ktx2_pyramid` | 6 | `crates/asset-production-vibe/src/asset_upgrader/ktx2_hmc_cooker.rs:463` | semantics | Decode a PNG or JPEG byte buffer, generate its full RGBA8 mip chain (preserving alpha-cutoff |
| `impl Default for EpistemicUpgradePolicy::default` | 0 | `crates/asset-production-vibe/src/asset_upgrader/mod.rs:50` | - |  |
| `impl EpistemicUpgradePolicy::honest_m0_provisional` | 0 | `crates/asset-production-vibe/src/asset_upgrader/mod.rs:54` | - |  |
| `impl EpistemicUpgradePolicy::honest_m1_provisional` | 0 | `crates/asset-production-vibe/src/asset_upgrader/mod.rs:63` | - |  |
| `impl EpistemicUpgradePolicy::validate` | 1 | `crates/asset-production-vibe/src/asset_upgrader/mod.rs:73` | - | Fail-closed check forbidding fabrication of `M2`/`M3` without verified citations & stewardship. |
| `impl UpgradeAuditReport::to_json_value` | 1 | `crates/asset-production-vibe/src/asset_upgrader/mod.rs:110` | - |  |
| `impl fmt::Display for AssetUpgradeError::fmt` | 2 | `crates/asset-production-vibe/src/asset_upgrader/mod.rs:148` | - |  |
| `sha256_bytes` | 1 | `crates/asset-production-vibe/src/asset_upgrader/mod.rs:152` | - |  |
| `encode_hex` | 1 | `crates/asset-production-vibe/src/asset_upgrader/mod.rs:154` | - |  |
| `sha256_hex` | 1 | `crates/asset-production-vibe/src/asset_upgrader/mod.rs:164` | - |  |
| `is_safe_relative_entry_key` | 1 | `crates/asset-production-vibe/src/asset_upgrader/mod.rs:167` | - | Fail-closed path-traversal guard for embedded archive/bundle entry keys. |
| `resolve_deepest_ancestor` | 1 | `crates/asset-production-vibe/src/asset_upgrader/mod.rs:176` | - |  |
| `ensure_distinct_paths` | 2 | `crates/asset-production-vibe/src/asset_upgrader/mod.rs:206` | - |  |
| `write_atomic_distinct` | 3 | `crates/asset-production-vibe/src/asset_upgrader/mod.rs:214` | - | Write `bytes` atomically via PID + monotonic `.upgrade.tmp` + rename while protecting `protected` paths. |
| `write_qar_cold_archive_backup` | 3 | `crates/asset-production-vibe/src/asset_upgrader/mod.rs:234` | - | Preserve exact pre-upgrade original bytes inside a `.qar`-compatible cold-archive envelope. |
| `impl TempTestDir::new` | 1 | `crates/asset-production-vibe/src/asset_upgrader/tests.rs:37` | - |  |
| `impl TempTestDir::join` | 2 | `crates/asset-production-vibe/src/asset_upgrader/tests.rs:47` | - |  |
| `impl Drop for TempTestDir::drop` | 1 | `crates/asset-production-vibe/src/asset_upgrader/tests.rs:53` | - |  |
| `build_legacy_mat4_10d` | 0 | `crates/asset-production-vibe/src/asset_upgrader/tests.rs:58` | 3d |  |
| `build_store_zip` | 1 | `crates/asset-production-vibe/src/asset_upgrader/tests.rs:85` | - | Build a minimal valid Store-method ZIP (`PK\x03\x04`) in memory for test fixtures. |
| `verify_qar_backup_preserves_original` | 2 | `crates/asset-production-vibe/src/asset_upgrader/tests.rs:141` | - |  |
| `asset_upgrader_roundtrip_and_provenance_probe` | 0 | `crates/asset-production-vibe/src/asset_upgrader/tests.rs:152` | - |  |
| `asset_upgrader_fail_closed_adversarial_probes` | 0 | `crates/asset-production-vibe/src/asset_upgrader/tests.rs:305` | - |  |
| `wp49_hmc_cooks_png_ktx2_upgrades_m64_and_rebinds_flora_lod_txvr` | 0 | `crates/asset-production-vibe/src/asset_upgrader/tests.rs:401` | - |  |
| `impl Default for Upgrade10dOptions::default` | 0 | `crates/asset-production-vibe/src/asset_upgrader/upgrade_10d.rs:57` | - |  |
| `validate_container_and_inspect` | 1 | `crates/asset-production-vibe/src/asset_upgrader/upgrade_10d.rs:94` | - |  |
| `strip_skeletal_animation_section` | 1 | `crates/asset-production-vibe/src/asset_upgrader/upgrade_10d.rs:193` | - |  |
| `upgrade_materials_section_to_mat5` | 2 | `crates/asset-production-vibe/src/asset_upgrader/upgrade_10d.rs:234` | computational geometry, 3d | Upgrade a legacy `MAT1`–`MAT4` section inside a validated `.10d` to canonical `MAT5` |
| `validate_existing_mm64_sidecar` | 1 | `crates/asset-production-vibe/src/asset_upgrader/upgrade_10d.rs:319` | - |  |
| `build_provisional_uncalibrated_mm64` | 1 | `crates/asset-production-vibe/src/asset_upgrader/upgrade_10d.rs:334` | - |  |
| `upgrade_10d_bytes` | 2 | `crates/asset-production-vibe/src/asset_upgrader/upgrade_10d.rs:354` | - | Upgrade legacy `.10d` bytes deterministically and fail-closed. |
| `upgrade_10d_file` | 4 | `crates/asset-production-vibe/src/asset_upgrader/upgrade_10d.rs:515` | - | Upgrade a `.10d` file on disk atomically with optional `.qar`-compatible cold-archive backup. |
| `impl HmcInputFormat::as_tag` | 1 | `crates/asset-production-vibe/src/asset_upgrader/upgrade_hmc.rs:52` | - |  |
| `impl Default for UpgradeHmcOptions::default` | 0 | `crates/asset-production-vibe/src/asset_upgrader/upgrade_hmc.rs:76` | - |  |
| `infer_m64_slug_from_key` | 2 | `crates/asset-production-vibe/src/asset_upgrader/upgrade_hmc.rs:91` | - |  |
| `is_lod_10d_key` | 1 | `crates/asset-production-vibe/src/asset_upgrader/upgrade_hmc.rs:110` | - |  |
| `is_aboveground_flora_lod_key` | 1 | `crates/asset-production-vibe/src/asset_upgrader/upgrade_hmc.rs:119` | - |  |
| `detect_hmc_input_format` | 1 | `crates/asset-production-vibe/src/asset_upgrader/upgrade_hmc.rs:133` | - |  |
| `read_u16_le` | 2 | `crates/asset-production-vibe/src/asset_upgrader/upgrade_hmc.rs:151` | - |  |
| `read_u32_le` | 2 | `crates/asset-production-vibe/src/asset_upgrader/upgrade_hmc.rs:156` | - |  |
| `ieee_crc32` | 1 | `crates/asset-production-vibe/src/asset_upgrader/upgrade_hmc.rs:161` | - |  |
| `checked_zip_add` | 3 | `crates/asset-production-vibe/src/asset_upgrader/upgrade_hmc.rs:170` | - |  |
| `extract_legacy_zip_bounded` | 1 | `crates/asset-production-vibe/src/asset_upgrader/upgrade_hmc.rs:175` | - |  |
| `infer_entry_kind` | 1 | `crates/asset-production-vibe/src/asset_upgrader/upgrade_hmc.rs:278` | - |  |
| `strip_10d_suffix_ci` | 1 | `crates/asset-production-vibe/src/asset_upgrader/upgrade_hmc.rs:289` | - |  |
| `extract_qbdl_entries` | 1 | `crates/asset-production-vibe/src/asset_upgrader/upgrade_hmc.rs:297` | - |  |
| `upgrade_hmc_bytes` | 2 | `crates/asset-production-vibe/src/asset_upgrader/upgrade_hmc.rs:313` | - |  |
| `upgrade_hmc_file` | 4 | `crates/asset-production-vibe/src/asset_upgrader/upgrade_hmc.rs:650` | - |  |
| `impl ManifestFormat::from_path` | 1 | `crates/asset-production-vibe/src/asset_upgrader/upgrade_manifest.rs:46` | - |  |
| `impl ManifestFormat::as_tag` | 1 | `crates/asset-production-vibe/src/asset_upgrader/upgrade_manifest.rs:57` | - |  |
| `impl ManifestSubjectDomain::ontological_entity_kind` | 1 | `crates/asset-production-vibe/src/asset_upgrader/upgrade_manifest.rs:75` | - |  |
| `impl Default for ManifestUpgradeOptions::default` | 0 | `crates/asset-production-vibe/src/asset_upgrader/upgrade_manifest.rs:94` | - |  |
| `validate_subject_iri` | 1 | `crates/asset-production-vibe/src/asset_upgrader/upgrade_manifest.rs:114` | semantics |  |
| `escape_quoted_literal` | 1 | `crates/asset-production-vibe/src/asset_upgrader/upgrade_manifest.rs:129` | - |  |
| `contains_natural_person_marker` | 1 | `crates/asset-production-vibe/src/asset_upgrader/upgrade_manifest.rs:145` | - |  |
| `check_natural_person_ontology_guard` | 1 | `crates/asset-production-vibe/src/asset_upgrader/upgrade_manifest.rs:153` | semantics |  |
| `replace_all_counted` | 3 | `crates/asset-production-vibe/src/asset_upgrader/upgrade_manifest.rs:169` | - |  |
| `replace_case_insensitive_phrase` | 3 | `crates/asset-production-vibe/src/asset_upgrader/upgrade_manifest.rs:177` | - |  |
| `upgrade_manifest_text` | 2 | `crates/asset-production-vibe/src/asset_upgrader/upgrade_manifest.rs:199` | - | Deterministically upgrade a `.q42.yaml` or `.n3` manifest string fail-closed. |
| `upgrade_manifest_file` | 4 | `crates/asset-production-vibe/src/asset_upgrader/upgrade_manifest.rs:366` | - | Upgrade a `.q42.yaml` or `.n3` manifest file on disk atomically with optional `.qar` cold-archive backup. |
| `impl AssetHost<'_>::solve_adjoint_inverse_morphism` | 2 | `crates/asset-production-vibe/src/autodiff_inverse_fitting.rs:52` | numerics |  |
| `parse_parameter` | 1 | `crates/asset-production-vibe/src/autodiff_inverse_fitting.rs:155` | - |  |
| `parse_expression` | 2 | `crates/asset-production-vibe/src/autodiff_inverse_fitting.rs:167` | - |  |
| `parse_observation` | 2 | `crates/asset-production-vibe/src/autodiff_inverse_fitting.rs:205` | - |  |
| `evaluate` | 4 | `crates/asset-production-vibe/src/autodiff_inverse_fitting.rs:215` | - |  |
| `projected_gradient` | 3 | `crates/asset-production-vibe/src/autodiff_inverse_fitting.rs:258` | - |  |
| `numbers` | 1 | `crates/asset-production-vibe/src/autodiff_inverse_fitting.rs:272` | - |  |
| `impl AssetHost<'_>::step_arthropod_gait_and_cuticle_emf` | 2 | `crates/asset-production-vibe/src/biosphere_forge_and_provenance/articulation_and_funga.rs:31` | - | #461 `qualia.biosphere.step_arthropod_gait_and_cuticle_emf` |
| `impl AssetHost<'_>::admit_skl2_enthesis_and_lineage_weights` | 2 | `crates/asset-production-vibe/src/biosphere_forge_and_provenance/articulation_and_funga.rs:176` | - | #462 `qualia.anatomy.admit_skl2_enthesis_and_lineage_weights` |
| `impl AssetHost<'_>::weld_multibranch_sdf_collar_junction` | 2 | `crates/asset-production-vibe/src/biosphere_forge_and_provenance/articulation_and_funga.rs:307` | - | #463 `hypermedia.manifold.weld_multibranch_sdf_collar_junction` |
| `impl AssetHost<'_>::grow_mycelium_anastomosis_and_bioluminescence` | 2 | `crates/asset-production-vibe/src/biosphere_forge_and_provenance/articulation_and_funga.rs:449` | - | #464 `qualia.biosphere.grow_mycelium_anastomosis_and_bioluminescence` |
| `impl AssetHost<'_>::step_slime_mold_splash_cup_and_lichen` | 2 | `crates/asset-production-vibe/src/biosphere_forge_and_provenance/articulation_and_funga.rs:589` | - | #465 `qualia.biosphere.step_slime_mold_splash_cup_and_lichen` |
| `impl AssetHost<'_>::evaluate_hydrometeor_icing_and_nakaya_snow` | 2 | `crates/asset-production-vibe/src/biosphere_forge_and_provenance/atmosphere_hydro_and_fire.rs:32` | - | #466 `qualia.environment.evaluate_hydrometeor_icing_and_nakaya_snow` |
| `impl AssetHost<'_>::evaluate_orographic_wind_and_canopy_fsi` | 2 | `crates/asset-production-vibe/src/biosphere_forge_and_provenance/atmosphere_hydro_and_fire.rs:137` | - | #467 `qualia.environment.evaluate_orographic_wind_and_canopy_fsi` |
| `impl AssetHost<'_>::couple_hydro_capillary_intertidal_and_wakes` | 2 | `crates/asset-production-vibe/src/biosphere_forge_and_provenance/atmosphere_hydro_and_fire.rs:272` | - | #468 `qualia.environment.couple_hydro_capillary_intertidal_and_wakes` |
| `impl AssetHost<'_>::evaluate_atmo_electricity_aeolian_and_halos` | 2 | `crates/asset-production-vibe/src/biosphere_forge_and_provenance/atmosphere_hydro_and_fire.rs:391` | - | #469 `qualia.environment.evaluate_atmo_electricity_aeolian_and_halos` |
| `impl AssetHost<'_>::step_pyro_botany_serotiny_and_pyrocumulus` | 2 | `crates/asset-production-vibe/src/biosphere_forge_and_provenance/atmosphere_hydro_and_fire.rs:529` | - | #470 `qualia.biosphere.step_pyro_botany_serotiny_and_pyrocumulus` |
| `opt_str` | 3 | `crates/asset-production-vibe/src/biosphere_forge_and_provenance/mod.rs:19` | - |  |
| `opt_f32` | 5 | `crates/asset-production-vibe/src/biosphere_forge_and_provenance/mod.rs:26` | - |  |
| `opt_f64` | 5 | `crates/asset-production-vibe/src/biosphere_forge_and_provenance/mod.rs:43` | - |  |
| `opt_usize` | 5 | `crates/asset-production-vibe/src/biosphere_forge_and_provenance/mod.rs:60` | - |  |
| `opt_vec2_f32` | 3 | `crates/asset-production-vibe/src/biosphere_forge_and_provenance/mod.rs:79` | 2d |  |
| `opt_vec3_f32` | 3 | `crates/asset-production-vibe/src/biosphere_forge_and_provenance/mod.rs:89` | 3d |  |
| `f32_vec2` | 1 | `crates/asset-production-vibe/src/biosphere_forge_and_provenance/mod.rs:99` | 2d |  |
| `f32_vec3` | 1 | `crates/asset-production-vibe/src/biosphere_forge_and_provenance/mod.rs:103` | 3d |  |
| `f32_slice` | 1 | `crates/asset-production-vibe/src/biosphere_forge_and_provenance/mod.rs:111` | - |  |
| `rec` | 1 | `crates/asset-production-vibe/src/biosphere_forge_and_provenance/mod.rs:115` | - |  |
| `store_encoded` | 4 | `crates/asset-production-vibe/src/biosphere_forge_and_provenance/mod.rs:119` | - |  |
| `store_mesh` | 3 | `crates/asset-production-vibe/src/biosphere_forge_and_provenance/mod.rs:135` | computational geometry |  |
| `sha256_hex` | 1 | `crates/asset-production-vibe/src/biosphere_forge_and_provenance/mod.rs:161` | - |  |
| `emf_cell_to_value` | 1 | `crates/asset-production-vibe/src/biosphere_forge_and_provenance/mod.rs:171` | - |  |
| `impl AssetHost<'_>::step_pedology_thixotropy_cracks_and_bioturbation` | 2 | `crates/asset-production-vibe/src/biosphere_forge_and_provenance/pedology_fauna_ecology_and_provenance.rs:39` | - | #471 `qualia.biosphere.step_pedology_thixotropy_cracks_and_bioturbation` |
| `impl AssetHost<'_>::step_fauna_cpg_respiration_lwir_and_magnetoreception` | 2 | `crates/asset-production-vibe/src/biosphere_forge_and_provenance/pedology_fauna_ecology_and_provenance.rs:152` | - | #472 `qualia.biosphere.step_fauna_cpg_respiration_lwir_and_magnetoreception` |
| `impl AssetHost<'_>::step_ecological_trampling_epizoochory_and_horizons` | 2 | `crates/asset-production-vibe/src/biosphere_forge_and_provenance/pedology_fauna_ecology_and_provenance.rs:307` | - | #473 `qualia.biosphere.step_ecological_trampling_epizoochory_and_horizons` |
| `impl AssetHost<'_>::compile_taxa_catalog_and_holosonic_sector` | 2 | `crates/asset-production-vibe/src/biosphere_forge_and_provenance/pedology_fauna_ecology_and_provenance.rs:547` | - | #474 `qualia.biosphere.compile_taxa_catalog_and_holosonic_sector` |
| `impl AssetHost<'_>::compile_my_agents_10d_cbld_lineage` | 2 | `crates/asset-production-vibe/src/biosphere_forge_and_provenance/pedology_fauna_ecology_and_provenance.rs:717` | - | #475 `qualia.provenance.compile_my_agents_10d_cbld_lineage` |
| `invoke` | 2 | `crates/asset-production-vibe/src/biosphere_forge_and_provenance/tests.rs:10` | - |  |
| `as_rec` | 1 | `crates/asset-production-vibe/src/biosphere_forge_and_provenance/tests.rs:23` | - |  |
| `wave_4a_arthropod_gait_and_cuticle_emf_happy_and_fail_closed` | 0 | `crates/asset-production-vibe/src/biosphere_forge_and_provenance/tests.rs:31` | - |  |
| `wave_4a_skl2_enthesis_admission_and_lineage_remap` | 0 | `crates/asset-production-vibe/src/biosphere_forge_and_provenance/tests.rs:61` | - |  |
| `wave_4a_multibranch_sdf_collar_weld_and_growth` | 0 | `crates/asset-production-vibe/src/biosphere_forge_and_provenance/tests.rs:94` | - |  |
| `wave_4a_mycelium_and_slime_mold_lichen` | 0 | `crates/asset-production-vibe/src/biosphere_forge_and_provenance/tests.rs:119` | - |  |
| `wave_4a_environment_hydrometeor_wind_hydro_atmo_pyro` | 0 | `crates/asset-production-vibe/src/biosphere_forge_and_provenance/tests.rs:142` | - |  |
| `wave_4a_pedology_fauna_ecology_taxa_and_my_agents_provenance` | 0 | `crates/asset-production-vibe/src/biosphere_forge_and_provenance/tests.rs:198` | - |  |
| `closed_oriented` | 2 | `crates/asset-production-vibe/src/boolean_conforming.rs:5` | - |  |
| `conforming_union` | 7 | `crates/asset-production-vibe/src/boolean_conforming.rs:30` | computational geometry, economics | Caller must supply the existing mesh/work/byte budgets; no provider cap is raised. |
| `topology_postcondition_requires_closed_opposite_edge_pairs` | 0 | `crates/asset-production-vibe/src/boolean_conforming.rs:63` | graph |  |
| `crossing_closed_tetrahedra_produce_one_closed_union` | 0 | `crates/asset-production-vibe/src/boolean_conforming.rs:72` | - |  |
| `impl AssetHost<'_>::retopologize_quad` | 2 | `crates/asset-production-vibe/src/cad_brep_and_sculpting.rs:23` | - |  |
| `source_mesh` | 2 | `crates/asset-production-vibe/src/cad_brep_and_sculpting.rs:189` | computational geometry |  |
| `material_slots` | 1 | `crates/asset-production-vibe/src/cad_brep_and_sculpting.rs:218` | computational geometry |  |
| `protected` | 2 | `crates/asset-production-vibe/src/cad_brep_and_sculpting.rs:241` | computational geometry |  |
| `indices` | 1 | `crates/asset-production-vibe/src/cad_brep_and_sculpting.rs:247` | - |  |
| `sorted_edge` | 2 | `crates/asset-production-vibe/src/cad_brep_and_sculpting.rs:256` | graph |  |
| `point` | 1 | `crates/asset-production-vibe/src/cad_brep_and_sculpting.rs:259` | - |  |
| `dot` | 2 | `crates/asset-production-vibe/src/cad_brep_and_sculpting.rs:262` | - |  |
| `cross` | 2 | `crates/asset-production-vibe/src/cad_brep_and_sculpting.rs:265` | - |  |
| `sub` | 2 | `crates/asset-production-vibe/src/cad_brep_and_sculpting.rs:272` | - |  |
| `add` | 2 | `crates/asset-production-vibe/src/cad_brep_and_sculpting.rs:275` | - |  |
| `mul` | 2 | `crates/asset-production-vibe/src/cad_brep_and_sculpting.rs:278` | - |  |
| `length` | 1 | `crates/asset-production-vibe/src/cad_brep_and_sculpting.rs:281` | - |  |
| `normalized` | 1 | `crates/asset-production-vibe/src/cad_brep_and_sculpting.rs:285` | - |  |
| `face_normal` | 1 | `crates/asset-production-vibe/src/cad_brep_and_sculpting.rs:294` | 3d |  |
| `impl AssetHost<'_>::build_cluster_dag_and_impostor` | 2 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/cluster.rs:49` | - |  |
| `impl AssetHost<'_>::cluster_foliage_aggregate_lods` | 2 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/cluster.rs:279` | - |  |
| `mesh_leaf` | 3 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/cluster.rs:284` | computational geometry, semantics |  |
| `read_materials` | 2 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/cluster.rs:363` | - |  |
| `bindings` | 4 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/cluster.rs:396` | - |  |
| `semantic_slot` | 2 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/cluster.rs:440` | semantics |  |
| `meshlets` | 4 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/cluster.rs:451` | computational geometry, 3d |  |
| `write_meshlet` | 4 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/cluster.rs:497` | - |  |
| `enclosing_sphere` | 1 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/cluster.rs:528` | - |  |
| `validate_draw_streams` | 4 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/cluster.rs:548` | computational geometry |  |
| `append_sections` | 6 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/cluster.rs:645` | - |  |
| `impl OrganComponentClass::as_str` | 1 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/cluster/foliage_aggregate.rs:81` | - |  |
| `impl OrganInstanceRecord::from_local_pga_motor` | 6 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/cluster/foliage_aggregate.rs:113` | - |  |
| `impl OrganInstanceRecord::rotate_vector` | 2 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/cluster/foliage_aggregate.rs:150` | - |  |
| `impl OrganInstanceRecord::transform_point` | 2 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/cluster/foliage_aggregate.rs:166` | - |  |
| `impl Default for FoliageLodSpec::default` | 0 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/cluster/foliage_aggregate.rs:250` | - |  |
| `impl FoliageAggregateLodBuilder::build_from_assembly` | 3 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/cluster/foliage_aggregate.rs:278` | - |  |
| `impl FoliageAggregateLodBuilder::build_from_mesh` | 8 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/cluster/foliage_aggregate.rs:463` | computational geometry |  |
| `impl OrthoSilhouette::new` | 2 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/cluster/foliage_aggregate.rs:692` | - |  |
| `impl OrthoSilhouette::clear` | 1 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/cluster/foliage_aggregate.rs:707` | - |  |
| `impl OrthoSilhouette::project_axis` | 3 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/cluster/foliage_aggregate.rs:712` | - |  |
| `impl OrthoSilhouette::rasterize_triangle` | 4 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/cluster/foliage_aggregate.rs:723` | 2d |  |
| `impl OrthoSilhouette::mean_coverage` | 1 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/cluster/foliage_aggregate.rs:774` | - |  |
| `validate_spec` | 1 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/cluster/foliage_aggregate.rs:784` | - |  |
| `validate_mesh_buffers` | 5 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/cluster/foliage_aggregate.rs:815` | computational geometry |  |
| `extract_mesh_components` | 7 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/cluster/foliage_aggregate.rs:844` | computational geometry |  |
| `build_tier_from_assembly` | 9 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/cluster/foliage_aggregate.rs:1062` | - |  |
| `accumulate_cell` | 12 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/cluster/foliage_aggregate.rs:1444` | - |  |
| `card_quad_corners` | 4 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/cluster/foliage_aggregate.rs:1534` | - |  |
| `append_cards_to_lod_mesh` | 6 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/cluster/foliage_aggregate.rs:1560` | computational geometry |  |
| `cluster_woody_stems` | 5 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/cluster/foliage_aggregate.rs:1591` | - |  |
| `realize_bounded_mesh` | 3 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/cluster/foliage_aggregate.rs:1762` | computational geometry |  |
| `cluster_lod_mesh_vertices` | 2 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/cluster/foliage_aggregate.rs:1816` | computational geometry |  |
| `cluster_mesh_vertices_with_uv_quadrants` | 6 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/cluster/foliage_aggregate.rs:1836` | computational geometry |  |
| `filter_degenerate_and_compact` | 1 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/cluster/foliage_aggregate.rs:1946` | computational geometry |  |
| `sort_triangles_by_class` | 1 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/cluster/foliage_aggregate.rs:2013` | computational geometry |  |
| `verify_uv_quadrants_preserved` | 1 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/cluster/foliage_aggregate.rs:2034` | computational geometry |  |
| `uv_quadrant` | 1 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/cluster/foliage_aggregate.rs:2058` | - |  |
| `normal_octant` | 1 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/cluster/foliage_aggregate.rs:2083` | 3d |  |
| `normalize_rotor` | 1 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/cluster/foliage_aggregate.rs:2088` | - |  |
| `normalize3` | 1 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/cluster/foliage_aggregate.rs:2098` | - |  |
| `build_tangent_frame` | 2 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/cluster/foliage_aggregate.rs:2108` | - |  |
| `splitmix64` | 1 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/cluster/foliage_aggregate.rs:2140` | - |  |
| `uf_find` | 2 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/cluster/foliage_aggregate.rs:2149` | - |  |
| `uf_union` | 3 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/cluster/foliage_aggregate.rs:2159` | - |  |
| `resolve_tri_material_slots` | 3 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/cluster/foliage_aggregate.rs:2167` | - |  |
| `bbox_corners` | 2 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/cluster/foliage_aggregate.rs:2187` | - |  |
| `crown_sphere` | 2 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/cluster/foliage_aggregate.rs:2200` | - |  |
| `padded_raster_bounds` | 3 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/cluster/foliage_aggregate.rs:2216` | - |  |
| `coverage_relative_error` | 2 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/cluster/foliage_aggregate.rs:2229` | - |  |
| `cover_stats` | 1 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/cluster/foliage_aggregate.rs:2237` | - |  |
| `compute_vertex_normals` | 1 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/cluster/foliage_aggregate.rs:2250` | computational geometry, 3d |  |
| `synthesize_planar_uv0` | 1 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/cluster/foliage_aggregate.rs:2272` | computational geometry |  |
| `cluster_foliage_aggregate_lods_impl` | 2 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/cluster/foliage_aggregate.rs:2286` | - |  |
| `material_has_any_texture` | 1 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/cluster/foliage_aggregate.rs:2617` | - |  |
| `is_foliar_material` | 1 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/cluster/foliage_aggregate.rs:2625` | - |  |
| `extract_flora_material_donors` | 2 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/cluster/foliage_aggregate.rs:2629` | - |  |
| `extract_assembly_material_donors` | 1 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/cluster/foliage_aggregate.rs:2670` | - |  |
| `copy_donor_texture_slots` | 2 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/cluster/foliage_aggregate.rs:2687` | - |  |
| `synthesize_orthogonal_tangents` | 1 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/cluster/foliage_aggregate.rs:2707` | - |  |
| `seal_foliage_lod_10d` | 5 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/cluster/foliage_aggregate.rs:2727` | computational geometry, semantics |  |
| `seal_foliage_lod_10d_with_donors` | 7 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/cluster/foliage_aggregate.rs:2737` | computational geometry, semantics |  |
| `build_foliage_materials_and_ranges_with_donors` | 3 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/cluster/foliage_aggregate.rs:2817` | computational geometry |  |
| `append_cdag_and_cover_field` | 8 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/cluster/foliage_aggregate.rs:2896` | computational geometry |  |
| `build_foliage_cdag_nodes` | 6 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/cluster/foliage_aggregate.rs:3044` | computational geometry |  |
| `encode_mesh_bin_streams` | 1 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/cluster/foliage_aggregate.rs:3139` | computational geometry |  |
| `decode_assembly_from_10d_and_args` | 4 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/cluster/foliage_aggregate.rs:3171` | - |  |
| `decode_assembly_from_args` | 4 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/cluster/foliage_aggregate.rs:3298` | - |  |
| `decode_archetype_list` | 3 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/cluster/foliage_aggregate.rs:3387` | - |  |
| `make_foliage_leaf_archetype` | 0 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/cluster/foliage_aggregate.rs:3523` | - |  |
| `make_stem_archetype` | 0 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/cluster/foliage_aggregate.rs:3590` | - |  |
| `build_instanced_crown` | 1 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/cluster/foliage_aggregate.rs:3656` | - |  |
| `aref_inst_crown_over_500k_effective_tris_reduces_to_lod5_within_2_percent_silhouette` | 0 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/cluster/foliage_aggregate.rs:3702` | - |  |
| `disconnected_canopy_mesh_classifies_stems_vs_cards_and_preserves_uv_quadrants` | 0 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/cluster/foliage_aggregate.rs:3757` | computational geometry |  |
| `host_op_seals_10d_holo_from_aref_inst_tensor_population` | 0 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/cluster/foliage_aggregate.rs:3819` | - |  |
| `validate_impostor_rayquery_wgsl` | 0 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/cluster/impostor.rs:241` | 3d | Parse and validate [`IMPOSTOR_ORTHO_RAYQUERY_WGSL`] with Etalon's Prism |
| `validate_impostor_rayquery_wgsl` | 0 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/cluster/impostor.rs:266` | - |  |
| `impl TextureRgba8::sample_bilinear` | 2 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/cluster/impostor.rs:331` | - |  |
| `impl OrganMaterialEmf::from_biophysics` | 5 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/cluster/impostor.rs:370` | - | Construct a constitutive biophysical leaf material directly from [`LeafOpticalBiophysicsParams`]. |
| `impl OrganMaterialEmf::biophysical_bark` | 2 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/cluster/impostor.rs:403` | numerics | Construct a constitutive biophysical woody bark/stem material (low transmittance, lignified). |
| `impl OrganMaterialEmf::from_material_record` | 2 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/cluster/impostor.rs:440` | - | Construct a visible-only EMF uplift from a `.10d` `MaterialRecord`. |
| `impl OrganArchetypeBlas::build` | 4 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/cluster/impostor.rs:541` | computational geometry, 3d | Build a compact Level-1 BVH over `mesh` triangles and material slots. |
| `impl OrganArchetypeBlas::memory_bytes` | 1 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/cluster/impostor.rs:621` | - |  |
| `impl TwoLevelOrganBvh::build` | 3 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/cluster/impostor.rs:661` | - | Construct the Level-2 TLAS over `instances` referencing `archetypes`. |
| `impl TwoLevelOrganBvh::estimated_memory_bytes` | 1 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/cluster/impostor.rs:754` | - | Total host RAM footprint across Level-1 BLAS + Level-2 TLAS + instance & material tables. |
| `impl TwoLevelOrganBvh::effective_triangle_count` | 1 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/cluster/impostor.rs:769` | - | Effective total triangle count represented across all TLAS organ instances. |
| `impl TwoLevelOrganBvh::intersect_closest` | 5 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/cluster/impostor.rs:781` | 3d |  |
| `impl TwoLevelOrganBvh::intersect_instance` | 7 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/cluster/impostor.rs:886` | 3d |  |
| `impl TwoLevelOrganBvh::intersect_occluded` | 5 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/cluster/impostor.rs:1072` | 3d |  |
| `impl TwoLevelOrganBvh::instance_occluded` | 6 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/cluster/impostor.rs:1152` | 3d |  |
| `impl TwoLevelOrganBvh::cone_sky_visibility` | 4 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/cluster/impostor.rs:1262` | - |  |
| `impl Default for EmfImpostorBakeConfig::default` | 0 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/cluster/impostor.rs:1304` | - |  |
| `textured` | 1 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/cluster/impostor.rs:1346` | - | Legacy compatibility check for static `cluster.rs` leaf inputs. |
| `bake` | 6 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/cluster/impostor.rs:1363` | computational geometry | Backward-compatible `IMPO` v1 baker invoked by `cluster.rs`, powered by |
| `bake_two_level_emf_impostor_v2` | 2 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/cluster/impostor.rs:1505` | 3d | Core 6-plane (`G0`, `G1`, `G2`, `E0`, `E1`, `E2`) orthographic BVH ray-traced baker |
| `evaluate_holdout_silhouette_and_psnr` | 4 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/cluster/impostor.rs:1998` | - | Evaluate off-grid holdout angles from a sealed `IMPO` v2 `.10d` against ground-truth `bvh`. |
| `impl AssetHost<'_>::bake_raytraced_emf_impostor_10d` | 2 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/cluster/impostor.rs:2192` | - | Bake a Two-Level BLAS/TLAS multi-band EMF orthographic `IMPO` v2 section, |
| `impl AssetHost<'_>::verify_impostor_silhouette_psnr` | 2 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/cluster/impostor.rs:2283` | - | Verify off-grid holdout silhouette IoU and decoded `G0` depth/coverage PSNR on a baked `.10d`. |
| `impl AssetHost<'_>::bake_and_inject_impostor_on_bytes` | 4 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/cluster/impostor.rs:2385` | - | Helper invoked directly by `leaf_assembly_sealer.rs` and `bake_raytraced_emf_impostor_10d`. |
| `impl AssetHost<'_>::bake_and_attach_emf_impostor_for_assembly` | 8 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/cluster/impostor.rs:2407` | - | Private-module-safe wrapper invoked by `leaf_assembly_sealer.rs` when `bake_emf_impostor` is enabled. |
| `baked_metrics_record` | 2 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/cluster/impostor.rs:2433` | - |  |
| `hex_encode_lower` | 1 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/cluster/impostor.rs:2482` | - |  |
| `read_10d_bytes_arg` | 2 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/cluster/impostor.rs:2491` | - |  |
| `build_bvh_from_10d_container` | 3 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/cluster/impostor.rs:2508` | computational geometry | Extract a [`TwoLevelOrganBvh`] from either a monolithic `.10d` mesh OR an `AREF`/`INST`/`IOVR` assembly. |
| `decode_single_archetype_blas` | 3 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/cluster/impostor.rs:2651` | - |  |
| `convert_iovr_phys_to_leaf_8b` | 1 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/cluster/impostor.rs:2711` | - |  |
| `decompose_pga_motor` | 1 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/cluster/impostor.rs:2722` | - | Convert `[s, e23, e31, e12, e01, e02, e03, e0123]` into normalized `[qx, qy, qz, qw]` and `[tx, ty, tz]`. |
| `mat3_to_quat` | 3 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/cluster/impostor.rs:2752` | - |  |
| `build_compact_bvh` | 1 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/cluster/impostor.rs:2789` | - |  |
| `build_bvh_rec` | 4 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/cluster/impostor.rs:2799` | - |  |
| `safe_recip` | 1 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/cluster/impostor.rs:2878` | - |  |
| `intersect_aabb` | 6 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/cluster/impostor.rs:2891` | computational geometry |  |
| `moller_trumbore` | 7 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/cluster/impostor.rs:2915` | - |  |
| `quat_rotate` | 2 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/cluster/impostor.rs:2950` | - |  |
| `quat_rotate_conj` | 2 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/cluster/impostor.rs:2964` | - |  |
| `transform_aabb` | 5 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/cluster/impostor.rs:2969` | computational geometry |  |
| `evaluate_material_alpha` | 4 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/cluster/impostor.rs:3010` | - |  |
| `sample_material_albedo` | 4 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/cluster/impostor.rs:3028` | - |  |
| `evaluate_hit_spectrum` | 5 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/cluster/impostor.rs:3051` | - |  |
| `dot3` | 2 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/cluster/impostor.rs:3076` | - |  |
| `cross3` | 2 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/cluster/impostor.rs:3081` | - |  |
| `mul3` | 2 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/cluster/impostor.rs:3090` | - |  |
| `length3` | 1 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/cluster/impostor.rs:3095` | - |  |
| `normalize3` | 1 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/cluster/impostor.rs:3100` | - |  |
| `compute_tight_crop_dimensions` | 6 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/cluster/impostor.rs:3109` | - |  |
| `view_frame_from_oct_uv` | 5 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/cluster/impostor.rs:3157` | - |  |
| `frame_from_dir` | 5 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/cluster/impostor.rs:3169` | - |  |
| `build_visibility_cones` | 4 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/cluster/impostor.rs:3194` | - |  |
| `aa_pattern` | 1 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/cluster/impostor.rs:3216` | - |  |
| `dilate_depth_margin` | 5 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/cluster/impostor.rs:3239` | - |  |
| `dilate_vec2_margin` | 5 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/cluster/impostor.rs:3278` | 2d |  |
| `dilate_vec4_margin` | 5 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/cluster/impostor.rs:3318` | - |  |
| `dilate_e0_margin` | 5 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/cluster/impostor.rs:3359` | - |  |
| `unorm8` | 1 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/cluster/impostor.rs:3410` | - |  |
| `unorm11` | 1 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/cluster/impostor.rs:3415` | - |  |
| `encode_rg_plane` | 5 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/cluster/impostor.rs:3419` | - |  |
| `encode_rg_pairs_plane` | 4 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/cluster/impostor.rs:3454` | - |  |
| `encode_g2_texel` | 1 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/cluster/impostor.rs:3466` | - |  |
| `encode_e0_texel` | 1 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/cluster/impostor.rs:3471` | - |  |
| `encode_e1_texel` | 1 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/cluster/impostor.rs:3481` | - |  |
| `encode_rgba_plane` | 5 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/cluster/impostor.rs:3490` | - |  |
| `pack_plane_payload` | 2 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/cluster/impostor.rs:3518` | - |  |
| `pack_plane_payload` | 2 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/cluster/impostor.rs:3528` | - |  |
| `unpack_plane_payload` | 1 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/cluster/impostor.rs:3532` | - |  |
| `decode_g0_to_float` | 4 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/cluster/impostor.rs:3556` | - |  |
| `sample_parallax_impostor_g0` | 13 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/cluster/impostor.rs:3602` | 3d |  |
| `bilinear_tile` | 9 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/cluster/impostor.rs:3690` | - |  |
| `build_companion_emf_v4` | 4 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/cluster/impostor.rs:3725` | - |  |
| `leaf_card_archetype_mesh` | 1 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/cluster/impostor.rs:3849` | computational geometry |  |
| `phyllotactic_instances` | 2 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/cluster/impostor.rs:3874` | - |  |
| `two_level_bvh_supports_250k_instances_2m_tris_under_50_mib_and_bakes_500k_crown` | 0 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/cluster/impostor.rs:3912` | - |  |
| `lifts_legacy_material_limits_and_distinguishes_epistemic_srgb_uplift` | 0 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/cluster/impostor.rs:4027` | - |  |
| `wgsl_rayquery_impostor_baker_validates_with_prism` | 0 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/cluster/impostor.rs:4147` | - |  |
| `impl AssetHost<'_>::export_step_ap242_brep` | 2 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/faceted_step.rs:26` | - |  |
| `impl AssetHost<'_>::step_cad_brep` | 2 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/faceted_step.rs:100` | - |  |
| `read_step_handle_mesh` | 2 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/faceted_step.rs:170` | computational geometry |  |
| `valid_part_identity` | 1 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/faceted_step.rs:183` | - |  |
| `geometry_tolerance` | 1 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/faceted_step.rs:192` | - |  |
| `read_authored_leaf` | 2 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/faceted_step.rs:200` | computational geometry |  |
| `check_size` | 2 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/faceted_step.rs:252` | - |  |
| `validate_manifold_shells` | 3 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/faceted_step.rs:271` | - | Validates closed, consistently oriented 2-manifold triangle shells (concave, genus >= 0, |
| `shell_winding_number` | 4 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/faceted_step.rs:431` | - |  |
| `validate_convex_shell` | 3 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/faceted_step.rs:457` | computational geometry | Preserved convex single-shell gate for compatibility with existing callers (`voronoi.rs`). |
| `plain_mesh` | 2 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/faceted_step.rs:552` | computational geometry |  |
| `plane_basis` | 1 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/faceted_step.rs:595` | - |  |
| `signed_area_2d_on_plane` | 5 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/faceted_step.rs:606` | - |  |
| `point_in_loop_2d` | 6 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/faceted_step.rs:619` | - |  |
| `extract_shell_planar_brep_faces` | 4 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/faceted_step.rs:645` | - | Groups adjacent coplanar triangles within one shell into N-gon `ADVANCED_FACE` patches |
| `write_manifold_step` | 5 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/faceted_step.rs:841` | - |  |
| `get_or_emit_edge_curve` | 7 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/faceted_step.rs:972` | graph |  |
| `emit_loop_bound` | 7 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/faceted_step.rs:1005` | graph |  |
| `emit_manifold_shell` | 8 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/faceted_step.rs:1034` | graph |  |
| `impl StepWriter::row` | 2 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/faceted_step.rs:1099` | - |  |
| `references` | 1 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/faceted_step.rs:1108` | - |  |
| `read_step` | 3 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/faceted_step.rs:1122` | - |  |
| `extract_step_loop_cartesian_ids` | 2 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/faceted_step.rs:1388` | - |  |
| `signed_area_2d_pts` | 4 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/faceted_step.rs:1465` | - |  |
| `triangulate_step_face_with_holes` | 7 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/faceted_step.rs:1476` | computational geometry |  |
| `verify_step_roundtrip` | 4 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/faceted_step.rs:1609` | - |  |
| `entity` | 3 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/faceted_step.rs:1648` | - |  |
| `xyz` | 4 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/faceted_step.rs:1658` | - |  |
| `step_entities_without_strings` | 1 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/faceted_step.rs:1679` | - |  |
| `cad_length_scale` | 2 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/faceted_step.rs:1711` | - |  |
| `step_receipt` | 5 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/faceted_step.rs:1768` | - |  |
| `append_box` | 5 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/faceted_step.rs:1806` | - |  |
| `build_concave_l_bracket` | 0 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/faceted_step.rs:1848` | - |  |
| `export_and_import_concave_and_voided_multishell_manifold_solid_brep` | 0 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/faceted_step.rs:1889` | - |  |
| `impl AssetHost<'_>::sculpt_multires` | 2 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/mesh_brush.rs:29` | - |  |
| `valid_optional_attributes` | 2 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/mesh_brush.rs:302` | - |  |
| `decode_stroke` | 1 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/mesh_brush.rs:306` | - |  |
| `subdivide` | 1 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/mesh_brush.rs:368` | - |  |
| `midpoint_index` | 3 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/mesh_brush.rs:393` | graph |  |
| `append_midpoint` | 3 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/mesh_brush.rs:420` | - |  |
| `vertex_normals` | 2 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/mesh_brush.rs:428` | 3d |  |
| `orient` | 3 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/mesh_brush.rs:440` | - |  |
| `bounds` | 1 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/mesh_brush.rs:444` | - |  |
| `impl AssetHost<'_>::fracture_voronoi_3d` | 2 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/voronoi.rs:45` | computational geometry |  |
| `clip_shell` | 5 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/voronoi.rs:311` | 3d |  |
| `triangulate` | 7 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/voronoi.rs:383` | computational geometry |  |
| `glue_constraints` | 2 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/voronoi.rs:519` | - |  |
| `planar_axes` | 1 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/voronoi.rs:547` | 3d |  |
| `centroid` | 1 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/voronoi.rs:557` | - |  |
| `seal_mesh` | 5 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/voronoi.rs:564` | computational geometry, semantics |  |
| `textured` | 1 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/voronoi.rs:623` | - |  |
| `fracture_identity` | 5 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/voronoi.rs:636` | - |  |
| `fragment_ranges` | 2 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/voronoi.rs:660` | semantics |  |
| `coordinates` | 1 | `crates/asset-production-vibe/src/cad_brep_and_sculpting/voronoi.rs:677` | - |  |
| `impl AuthoredGraph<'_>::view` | 1 | `crates/asset-production-vibe/src/categorical_graph_limits.rs:38` | graph |  |
| `impl AuthoredMap::view` | 1 | `crates/asset-production-vibe/src/categorical_graph_limits.rs:52` | - |  |
| `impl AssetHost<'_>::compute_pushout_pullback_and_kan_extension` | 2 | `crates/asset-production-vibe/src/categorical_graph_limits.rs:72` | - |  |
| `problem` | 1 | `crates/asset-production-vibe/src/categorical_graph_limits.rs:263` | - |  |
| `trim` | 3 | `crates/asset-production-vibe/src/categorical_graph_limits.rs:267` | graph |  |
| `valid_iri` | 1 | `crates/asset-production-vibe/src/categorical_graph_limits.rs:272` | semantics |  |
| `authored_graph` | 2 | `crates/asset-production-vibe/src/categorical_graph_limits.rs:284` | graph |  |
| `index` | 1 | `crates/asset-production-vibe/src/categorical_graph_limits.rs:339` | - |  |
| `authored_map` | 2 | `crates/asset-production-vibe/src/categorical_graph_limits.rs:344` | - |  |
| `diagram_iri` | 4 | `crates/asset-production-vibe/src/categorical_graph_limits.rs:358` | semantics |  |
| `name` | 2 | `crates/asset-production-vibe/src/categorical_graph_limits.rs:370` | - |  |
| `impl Cell::token` | 1 | `crates/asset-production-vibe/src/categorical_graph_limits.rs:406` | - |  |
| `impl Cell::iri` | 3 | `crates/asset-production-vibe/src/categorical_graph_limits.rs:412` | graph, semantics |  |
| `authored_output` | 3 | `crates/asset-production-vibe/src/categorical_graph_limits.rs:417` | graph |  |
| `impl Witness::value` | 2 | `crates/asset-production-vibe/src/categorical_graph_limits.rs:464` | - |  |
| `map` | 2 | `crates/asset-production-vibe/src/categorical_graph_limits.rs:465` | - |  |
| `graph_receipt` | 7 | `crates/asset-production-vibe/src/categorical_graph_limits.rs:507` | graph |  |
| `record_graph` | 4 | `crates/asset-production-vibe/src/categorical_graph_limits.rs:596` | graph |  |
| `impl AssetHost<'_>::chronicle_op` | 3 | `crates/asset-production-vibe/src/chronicle_ops.rs:13` | - |  |
| `impl AssetHost<'_>::mux_mp4` | 2 | `crates/asset-production-vibe/src/chronicle_ops.rs:29` | - |  |
| `impl AssetHost<'_>::decode_mp4_frame` | 2 | `crates/asset-production-vibe/src/chronicle_ops.rs:113` | - |  |
| `impl AssetHost<'_>::produce_locked_dt_maps` | 4 | `crates/asset-production-vibe/src/chronicle_ops.rs:180` | - | Locked-dt ProRes + OTIO + Matroska + fiduciary hash-chain maps. |
| `locked_dt_frame_rate` | 1 | `crates/asset-production-vibe/src/chronicle_ops.rs:409` | - |  |
| `rgba_to_prores` | 1 | `crates/asset-production-vibe/src/chronicle_ops.rs:424` | - |  |
| `fnv1a_hex` | 1 | `crates/asset-production-vibe/src/chronicle_ops.rs:450` | - |  |
| `nal` | 2 | `crates/asset-production-vibe/src/chronicle_ops.rs:459` | - |  |
| `build_sps` | 3 | `crates/asset-production-vibe/src/chronicle_ops.rs:465` | - |  |
| `build_pps` | 0 | `crates/asset-production-vibe/src/chronicle_ops.rs:508` | - |  |
| `encode_idr_ipcm_frame` | 4 | `crates/asset-production-vibe/src/chronicle_ops.rs:529` | - |  |
| `mp4_box` | 2 | `crates/asset-production-vibe/src/chronicle_ops.rs:592` | - |  |
| `mp4_full_box` | 4 | `crates/asset-production-vibe/src/chronicle_ops.rs:601` | - |  |
| `build_avc_mp4` | 7 | `crates/asset-production-vibe/src/chronicle_ops.rs:612` | - |  |
| `host` | 3 | `crates/asset-production-vibe/src/chronicle_ops.rs:820` | - |  |
| `solid_frame` | 2 | `crates/asset-production-vibe/src/chronicle_ops.rs:834` | - |  |
| `encoded` | 2 | `crates/asset-production-vibe/src/chronicle_ops.rs:848` | - |  |
| `chronicle_mux_mp4_origin_still_returns_mp4` | 0 | `crates/asset-production-vibe/src/chronicle_ops.rs:853` | - |  |
| `muxed_media_timing_is_exact_at_integer_and_ntsc_rates` | 0 | `crates/asset-production-vibe/src/chronicle_ops.rs:871` | - |  |
| `chronicle_locked_dt_movie_otio_ledger_objects` | 0 | `crates/asset-production-vibe/src/chronicle_ops.rs:893` | - |  |
| `frame_rate` | 3 | `crates/asset-production-vibe/src/chronicle_sequence.rs:7` | - | The shared timeline owner normalizes rational rates; reject invalid values |
| `impl AssetHost<'_>::capture_png_sequence` | 2 | `crates/asset-production-vibe/src/chronicle_sequence.rs:24` | - |  |
| `final_sequence_uses_exact_ntsc_timing_and_preserves_png16_resource_leaves` | 0 | `crates/asset-production-vibe/src/chronicle_sequence.rs:89` | - |  |
| `bounded` | 5 | `crates/asset-production-vibe/src/civics_infrastructure_ops.rs:25` | - |  |
| `least_squares` | 4 | `crates/asset-production-vibe/src/civics_infrastructure_ops.rs:37` | - |  |
| `table_receipt` | 4 | `crates/asset-production-vibe/src/civics_infrastructure_ops.rs:57` | graph | Caller precharges scenario work and scratch before forming the table. A stable |
| `numeric_row` | 1 | `crates/asset-production-vibe/src/civics_infrastructure_ops.rs:117` | - |  |
| `impl AssetHost<'_>::calibrate_icvfx_led_volume_stage` | 2 | `crates/asset-production-vibe/src/civics_infrastructure_ops/calibration.rs:8` | - |  |
| `impl AssetHost<'_>::solve_boltzmann_radiation_and_bateman` | 2 | `crates/asset-production-vibe/src/civics_infrastructure_ops/chemistry_diagnostics.rs:12` | numerics | Classroom model for abstract populations A → B → C. No physical species, |
| `impl AssetHost<'_>::solve_atmospheric_photochemistry_dispersion` | 2 | `crates/asset-production-vibe/src/civics_infrastructure_ops/chemistry_diagnostics.rs:85` | numerics | Evaluates an observed ambient NO/NO₂/O₃ snapshot against the Leighton |
| `impl ParameterForm::convert` | 3 | `crates/asset-production-vibe/src/civics_infrastructure_ops/circuit.rs:20` | - |  |
| `scalar` | 1 | `crates/asset-production-vibe/src/civics_infrastructure_ops/circuit.rs:43` | - |  |
| `spectral_norm` | 1 | `crates/asset-production-vibe/src/civics_infrastructure_ops/circuit.rs:54` | - |  |
| `touchstone` | 1 | `crates/asset-production-vibe/src/civics_infrastructure_ops/circuit.rs:65` | - |  |
| `spice_scalar` | 1 | `crates/asset-production-vibe/src/civics_infrastructure_ops/circuit.rs:155` | - |  |
| `spice_node` | 2 | `crates/asset-production-vibe/src/civics_infrastructure_ops/circuit.rs:179` | graph |  |
| `solve_dc` | 1 | `crates/asset-production-vibe/src/civics_infrastructure_ops/circuit.rs:195` | numerics |  |
| `impl AssetHost<'_>::transcode_eda_spice_touchstone_odb` | 2 | `crates/asset-production-vibe/src/civics_infrastructure_ops/circuit.rs:344` | - |  |
| `impl Op::eval` | 2 | `crates/asset-production-vibe/src/civics_infrastructure_ops/control.rs:18` | - |  |
| `bit` | 1 | `crates/asset-production-vibe/src/civics_infrastructure_ops/control.rs:29` | - |  |
| `impl AssetHost<'_>::bridge_iec61131_plc_and_ros2_hil` | 2 | `crates/asset-production-vibe/src/civics_infrastructure_ops/control.rs:38` | - |  |
| `impl Material::read` | 1 | `crates/asset-production-vibe/src/civics_infrastructure_ops/cure.rs:23` | - |  |
| `impl Material::rates` | 3 | `crates/asset-production-vibe/src/civics_infrastructure_ops/cure.rs:64` | - |  |
| `impl Material::advance` | 4 | `crates/asset-production-vibe/src/civics_infrastructure_ops/cure.rs:77` | - |  |
| `impl State::advance` | 4 | `crates/asset-production-vibe/src/civics_infrastructure_ops/cure.rs:94` | - |  |
| `impl AssetHost<'_>::simulate_molding_casting_and_composites` | 2 | `crates/asset-production-vibe/src/civics_infrastructure_ops/cure.rs:114` | physics |  |
| `add` | 2 | `crates/asset-production-vibe/src/civics_infrastructure_ops/harness.rs:9` | - |  |
| `sub` | 2 | `crates/asset-production-vibe/src/civics_infrastructure_ops/harness.rs:13` | - |  |
| `scale` | 2 | `crates/asset-production-vibe/src/civics_infrastructure_ops/harness.rs:17` | - |  |
| `norm` | 1 | `crates/asset-production-vibe/src/civics_infrastructure_ops/harness.rs:21` | - |  |
| `dot` | 2 | `crates/asset-production-vibe/src/civics_infrastructure_ops/harness.rs:25` | - |  |
| `cross` | 2 | `crates/asset-production-vibe/src/civics_infrastructure_ops/harness.rs:29` | - |  |
| `impl AssetHost<'_>::route_pcb_and_wire_harness` | 2 | `crates/asset-production-vibe/src/civics_infrastructure_ops/harness.rs:45` | - |  |
| `impl AssetHost<'_>::solve_hydraulic_pipe_and_stormwater` | 2 | `crates/asset-production-vibe/src/civics_infrastructure_ops/hydraulics.rs:23` | numerics |  |
| `impl ODEFunction for TwoReservoirCapture::derivatives` | 3 | `crates/asset-production-vibe/src/civics_infrastructure_ops/mass_balance.rs:21` | - |  |
| `analytical_reference` | 1 | `crates/asset-production-vibe/src/civics_infrastructure_ops/mass_balance.rs:30` | - | The reversible pair has eigenvalues `-1 ± sqrt(1/2)`. Account for the |
| `impl AssetHost<'_>::solve_pbpk_pd_adme_clearance` | 2 | `crates/asset-production-vibe/src/civics_infrastructure_ops/mass_balance.rs:41` | numerics | Benchmark a fixed two-reservoir exchange with one irreversible capture sink. |
| `impl Storage::read` | 1 | `crates/asset-production-vibe/src/civics_infrastructure_ops/microgrid.rs:18` | - |  |
| `impl Storage::dispatch` | 3 | `crates/asset-production-vibe/src/civics_infrastructure_ops/microgrid.rs:39` | - |  |
| `impl AssetHost<'_>::solve_microgrid_and_lca_commons` | 2 | `crates/asset-production-vibe/src/civics_infrastructure_ops/microgrid.rs:61` | numerics |  |
| `matrix` | 2 | `crates/asset-production-vibe/src/civics_infrastructure_ops/piezo.rs:9` | numerics |  |
| `check_positive_definite` | 3 | `crates/asset-production-vibe/src/civics_infrastructure_ops/piezo.rs:27` | - |  |
| `stress_driven_strain` | 3 | `crates/asset-production-vibe/src/civics_infrastructure_ops/piezo.rs:63` | - |  |
| `dot` | 2 | `crates/asset-production-vibe/src/civics_infrastructure_ops/piezo.rs:89` | - |  |
| `impl AssetHost<'_>::solve_piezoelectric_multiferroic_coupling` | 2 | `crates/asset-production-vibe/src/civics_infrastructure_ops/piezo.rs:94` | numerics |  |
| `impl Vehicle::stop_time` | 3 | `crates/asset-production-vibe/src/civics_infrastructure_ops/traffic.rs:16` | physics |  |
| `impl Vehicle::position` | 3 | `crates/asset-production-vibe/src/civics_infrastructure_ops/traffic.rs:24` | physics |  |
| `minimum_gap` | 4 | `crates/asset-production-vibe/src/civics_infrastructure_ops/traffic.rs:30` | - |  |
| `impl AssetHost<'_>::solve_multimodal_transit_and_crowd` | 2 | `crates/asset-production-vibe/src/civics_infrastructure_ops/traffic.rs:57` | numerics |  |
| `impl AssetHost<'_>::dispatch_wgsl_forge` | 2 | `crates/asset-production-vibe/src/compute_wgsl_forge.rs:22` | - |  |
| `read_tensor` | 2 | `crates/asset-production-vibe/src/compute_wgsl_forge.rs:97` | - |  |
| `validate_shape` | 2 | `crates/asset-production-vibe/src/compute_wgsl_forge.rs:127` | - |  |
| `bounded_scalar` | 1 | `crates/asset-production-vibe/src/compute_wgsl_forge.rs:140` | - |  |
| `tensor_digest` | 2 | `crates/asset-production-vibe/src/compute_wgsl_forge.rs:148` | - |  |
| `dispatch_gpu` | 4 | `crates/asset-production-vibe/src/compute_wgsl_forge.rs:162` | - |  |
| `dispatch_gpu` | 4 | `crates/asset-production-vibe/src/compute_wgsl_forge.rs:172` | - |  |
| `int_arg` | 4 | `crates/asset-production-vibe/src/continuum_multiphysics.rs:26` | - |  |
| `number_arg` | 4 | `crates/asset-production-vibe/src/continuum_multiphysics.rs:42` | - |  |
| `input_plane` | 5 | `crates/asset-production-vibe/src/continuum_multiphysics.rs:58` | - |  |
| `output_plane` | 3 | `crates/asset-production-vibe/src/continuum_multiphysics.rs:93` | - |  |
| `read_dimensions` | 3 | `crates/asset-production-vibe/src/continuum_multiphysics.rs:120` | - |  |
| `dot` | 2 | `crates/asset-production-vibe/src/continuum_multiphysics.rs:136` | - |  |
| `add3` | 2 | `crates/asset-production-vibe/src/continuum_multiphysics.rs:140` | - |  |
| `sub3` | 2 | `crates/asset-production-vibe/src/continuum_multiphysics.rs:144` | - |  |
| `mesh_artifact` | 3 | `crates/asset-production-vibe/src/continuum_multiphysics.rs:148` | computational geometry |  |
| `seal_diagnostics` | 4 | `crates/asset-production-vibe/src/continuum_multiphysics.rs:208` | - |  |
| `impl AssetHost<'_>::fold_macromolecule_and_cell_sheet` | 2 | `crates/asset-production-vibe/src/continuum_multiphysics/bead_probe.rs:10` | - |  |
| `impl AssetHost<'_>::solve_dft_scf` | 2 | `crates/asset-production-vibe/src/continuum_multiphysics/electronic.rs:13` | numerics |  |
| `impl AssetHost<'_>::derive_hellmann_feynman_force_field` | 2 | `crates/asset-production-vibe/src/continuum_multiphysics/electronic.rs:17` | physics |  |
| `hermitian_embedding` | 3 | `crates/asset-production-vibe/src/continuum_multiphysics/electronic.rs:159` | - |  |
| `isolated_hermitian_state` | 3 | `crates/asset-production-vibe/src/continuum_multiphysics/electronic.rs:203` | numerics |  |
| `impl RealEigensystem::solve` | 2 | `crates/asset-production-vibe/src/continuum_multiphysics/electronic.rs:250` | numerics |  |
| `impl RealEigensystem::energy` | 2 | `crates/asset-production-vibe/src/continuum_multiphysics/electronic.rs:264` | - |  |
| `impl RealEigensystem::vector` | 2 | `crates/asset-production-vibe/src/continuum_multiphysics/electronic.rs:269` | - |  |
| `matvec` | 2 | `crates/asset-production-vibe/src/continuum_multiphysics/electronic.rs:278` | numerics |  |
| `dot_slice` | 2 | `crates/asset-production-vibe/src/continuum_multiphysics/electronic.rs:285` | - |  |
| `eigen_residual` | 3 | `crates/asset-production-vibe/src/continuum_multiphysics/electronic.rs:289` | numerics |  |
| `hash_floats` | 2 | `crates/asset-production-vibe/src/continuum_multiphysics/electronic.rs:298` | - |  |
| `impl AssetHost<'_>::solve_dft_scf` | 2 | `crates/asset-production-vibe/src/continuum_multiphysics/electronic/scf.rs:12` | numerics |  |
| `impl Trap::new` | 6 | `crates/asset-production-vibe/src/continuum_multiphysics/electronic/scf.rs:165` | - |  |
| `impl Trap::functional` | 2 | `crates/asset-production-vibe/src/continuum_multiphysics/electronic/scf.rs:201` | - |  |
| `ground_orbital` | 2 | `crates/asset-production-vibe/src/continuum_multiphysics/electronic/scf.rs:222` | - |  |
| `charge_density` | 1 | `crates/asset-production-vibe/src/continuum_multiphysics/electronic/scf.rs:244` | - |  |
| `impl AssetHost<'_>::solve_compliant_soft_robotics_origami` | 2 | `crates/asset-production-vibe/src/continuum_multiphysics/fold.rs:21` | numerics |  |
| `impl Pattern::read` | 1 | `crates/asset-production-vibe/src/continuum_multiphysics/fold.rs:158` | - |  |
| `impl Pattern::posed` | 2 | `crates/asset-production-vibe/src/continuum_multiphysics/fold.rs:295` | - |  |
| `impl AssetHost<'_>::solve_cfd_flip_smoke` | 2 | `crates/asset-production-vibe/src/continuum_multiphysics/lbm.rs:18` | numerics |  |
| `parse_sources` | 2 | `crates/asset-production-vibe/src/continuum_multiphysics/lbm.rs:150` | - |  |
| `equilibrium` | 2 | `crates/asset-production-vibe/src/continuum_multiphysics/lbm.rs:188` | physics, economics |  |
| `moments` | 1 | `crates/asset-production-vibe/src/continuum_multiphysics/lbm.rs:194` | - |  |
| `check_speed` | 2 | `crates/asset-production-vibe/src/continuum_multiphysics/lbm.rs:211` | physics |  |
| `collide` | 2 | `crates/asset-production-vibe/src/continuum_multiphysics/lbm.rs:221` | - |  |
| `impl AssetHost<'_>::solve_granular_mpm` | 2 | `crates/asset-production-vibe/src/continuum_multiphysics/mpm.rs:54` | numerics |  |
| `impl Grid::relative` | 2 | `crates/asset-production-vibe/src/continuum_multiphysics/mpm.rs:321` | - |  |
| `impl Grid::interior` | 2 | `crates/asset-production-vibe/src/continuum_multiphysics/mpm.rs:325` | - |  |
| `impl Grid::stencil` | 2 | `crates/asset-production-vibe/src/continuum_multiphysics/mpm.rs:332` | - |  |
| `impl Grid::wall_node` | 4 | `crates/asset-production-vibe/src/continuum_multiphysics/mpm.rs:357` | graph |  |
| `impl Grid::wall_velocity` | 4 | `crates/asset-production-vibe/src/continuum_multiphysics/mpm.rs:367` | physics |  |
| `impl Grid::confine` | 4 | `crates/asset-production-vibe/src/continuum_multiphysics/mpm.rs:376` | physics |  |
| `impl Material::update` | 4 | `crates/asset-production-vibe/src/continuum_multiphysics/mpm.rs:406` | - |  |
| `impl AssetHost<'_>::step_molecular_dynamics` | 2 | `crates/asset-production-vibe/src/continuum_multiphysics/particles.rs:32` | - |  |
| `impl ParticleSystem::read` | 3 | `crates/asset-production-vibe/src/continuum_multiphysics/particles.rs:158` | - |  |
| `impl ParticleSystem::pair_forces` | 2 | `crates/asset-production-vibe/src/continuum_multiphysics/particles.rs:193` | physics |  |
| `impl ParticleSystem::half_kick` | 3 | `crates/asset-production-vibe/src/continuum_multiphysics/particles.rs:217` | physics |  |
| `impl ParticleSystem::drift` | 2 | `crates/asset-production-vibe/src/continuum_multiphysics/particles.rs:224` | - |  |
| `impl ParticleSystem::momentum` | 1 | `crates/asset-production-vibe/src/continuum_multiphysics/particles.rs:248` | physics |  |
| `impl ParticleSystem::thermodynamics` | 3 | `crates/asset-production-vibe/src/continuum_multiphysics/particles.rs:254` | - |  |
| `impl ParticleSystem::sample` | 3 | `crates/asset-production-vibe/src/continuum_multiphysics/particles.rs:275` | - |  |
| `impl ParticleSystem::digest` | 5 | `crates/asset-production-vibe/src/continuum_multiphysics/particles.rs:289` | - |  |
| `impl AssetHost<'_>::solve_pyro_buoyancy_3d` | 2 | `crates/asset-production-vibe/src/continuum_multiphysics/smoke.rs:31` | numerics |  |
| `optional` | 6 | `crates/asset-production-vibe/src/continuum_multiphysics/smoke.rs:248` | - |  |
| `impl Grid::index` | 2 | `crates/asset-production-vibe/src/continuum_multiphysics/smoke.rs:265` | - |  |
| `impl Grid::coord` | 2 | `crates/asset-production-vibe/src/continuum_multiphysics/smoke.rs:271` | - |  |
| `impl Grid::neighbor` | 4 | `crates/asset-production-vibe/src/continuum_multiphysics/smoke.rs:276` | - |  |
| `impl Grid::sample` | 3 | `crates/asset-production-vibe/src/continuum_multiphysics/smoke.rs:282` | - |  |
| `impl Grid::divergence` | 3 | `crates/asset-production-vibe/src/continuum_multiphysics/smoke.rs:311` | - |  |
| `impl Grid::project` | 6 | `crates/asset-production-vibe/src/continuum_multiphysics/smoke.rs:320` | - |  |
| `impl Smoke::advect` | 3 | `crates/asset-production-vibe/src/continuum_multiphysics/smoke.rs:390` | - |  |
| `impl Smoke::cell_velocities` | 2 | `crates/asset-production-vibe/src/continuum_multiphysics/smoke.rs:431` | - |  |
| `impl Smoke::apply_buoyancy` | 4 | `crates/asset-production-vibe/src/continuum_multiphysics/smoke.rs:441` | - |  |
| `impl AssetHost<'_>::solve_free_surface_3d` | 2 | `crates/asset-production-vibe/src/continuum_multiphysics/sph.rs:39` | numerics |  |
| `check_flow_speed` | 2 | `crates/asset-production-vibe/src/continuum_multiphysics/sph.rs:248` | physics |  |
| `impl Tank::confine` | 2 | `crates/asset-production-vibe/src/continuum_multiphysics/sph.rs:260` | - |  |
| `impl Fluid::bound` | 3 | `crates/asset-production-vibe/src/continuum_multiphysics/sph.rs:281` | physics |  |
| `impl Fluid::forces` | 5 | `crates/asset-production-vibe/src/continuum_multiphysics/sph.rs:291` | physics |  |
| `reconstruct` | 6 | `crates/asset-production-vibe/src/continuum_multiphysics/sph.rs:360` | - |  |
| `impl AssetHost<'_>::simulate_pathology_regime` | 2 | `crates/asset-production-vibe/src/continuum_multiphysics/synthetic_membrane.rs:18` | physics |  |
| `impl Membrane::read` | 1 | `crates/asset-production-vibe/src/continuum_multiphysics/synthetic_membrane.rs:159` | - |  |
| `impl Membrane::digest` | 5 | `crates/asset-production-vibe/src/continuum_multiphysics/synthetic_membrane.rs:225` | - |  |
| `is_single_fan` | 1 | `crates/asset-production-vibe/src/continuum_multiphysics/synthetic_membrane.rs:244` | - |  |
| `weighted_phase` | 2 | `crates/asset-production-vibe/src/continuum_multiphysics/synthetic_membrane.rs:262` | physics |  |
| `advance_phase` | 2 | `crates/asset-production-vibe/src/continuum_multiphysics/synthetic_membrane.rs:270` | - |  |
| `impl AssetHost<'_>::solve_tribology_ehl_and_wear` | 2 | `crates/asset-production-vibe/src/continuum_multiphysics/tribology.rs:20` | numerics |  |
| `impl Contact::film` | 5 | `crates/asset-production-vibe/src/continuum_multiphysics/tribology.rs:157` | - |  |
| `impl Contact::projected_pressure` | 4 | `crates/asset-production-vibe/src/continuum_multiphysics/tribology.rs:176` | - |  |
| `impl Contact::equilibrate` | 8 | `crates/asset-production-vibe/src/continuum_multiphysics/tribology.rs:188` | - |  |
| `impl AssetHost<'_>::solve_4dvar_fluid_and_contact_adjoint` | 2 | `crates/asset-production-vibe/src/continuum_multiphysics/variational.rs:23` | numerics |  |
| `optional_plane` | 5 | `crates/asset-production-vibe/src/continuum_multiphysics/variational.rs:168` | - |  |
| `impl Wave::evaluate` | 3 | `crates/asset-production-vibe/src/continuum_multiphysics/variational.rs:182` | - |  |
| `impl Wave::curvature` | 2 | `crates/asset-production-vibe/src/continuum_multiphysics/variational.rs:231` | - |  |
| `impl Wave::run_hash` | 4 | `crates/asset-production-vibe/src/continuum_multiphysics/variational.rs:249` | - |  |
| `wave_step` | 4 | `crates/asset-production-vibe/src/continuum_multiphysics/variational.rs:275` | - |  |
| `norm_square` | 1 | `crates/asset-production-vibe/src/continuum_multiphysics/variational.rs:289` | - |  |
| `planes` | 2 | `crates/asset-production-vibe/src/continuum_multiphysics/variational.rs:293` | physics |  |
| `impl AssetHost<'_>::render_planetary_limb_sky` | 2 | `crates/asset-production-vibe/src/cosmos_planetary_physics.rs:24` | - |  |
| `impl AssetHost<'_>::step_space_weather_aurora` | 2 | `crates/asset-production-vibe/src/cosmos_planetary_physics.rs:140` | - |  |
| `scalar` | 5 | `crates/asset-production-vibe/src/cosmos_planetary_physics.rs:271` | - |  |
| `count` | 5 | `crates/asset-production-vibe/src/cosmos_planetary_physics.rs:288` | - |  |
| `dimensions` | 4 | `crates/asset-production-vibe/src/cosmos_planetary_physics.rs:300` | - |  |
| `nonnegative_rgb` | 2 | `crates/asset-production-vibe/src/cosmos_planetary_physics.rs:323` | - |  |
| `unit` | 2 | `crates/asset-production-vibe/src/cosmos_planetary_physics.rs:331` | - |  |
| `cross` | 2 | `crates/asset-production-vibe/src/cosmos_planetary_physics.rs:339` | - |  |
| `gaussian` | 2 | `crates/asset-production-vibe/src/cosmos_planetary_physics.rs:347` | - |  |
| `rgba_sample` | 2 | `crates/asset-production-vibe/src/cosmos_planetary_physics.rs:351` | - |  |
| `rgba_artifact` | 4 | `crates/asset-production-vibe/src/cosmos_planetary_physics.rs:355` | - |  |
| `numeric_list` | 1 | `crates/asset-production-vibe/src/cosmos_planetary_physics.rs:371` | - |  |
| `names` | 1 | `crates/asset-production-vibe/src/cosmos_planetary_physics.rs:381` | - |  |
| `impl AssetHost<'_>::solve_adjoint_fdtd_inverse_design` | 2 | `crates/asset-production-vibe/src/cosmos_planetary_physics/dielectric.rs:35` | numerics |  |
| `impl Trial::decode` | 1 | `crates/asset-production-vibe/src/cosmos_planetary_physics/dielectric.rs:207` | - |  |
| `trial_count` | 4 | `crates/asset-production-vibe/src/cosmos_planetary_physics/dielectric.rs:269` | - |  |
| `impl Slab::new` | 2 | `crates/asset-production-vibe/src/cosmos_planetary_physics/dielectric.rs:284` | - |  |
| `impl Slab::advance` | 4 | `crates/asset-production-vibe/src/cosmos_planetary_physics/dielectric.rs:299` | - |  |
| `laplacian` | 2 | `crates/asset-production-vibe/src/cosmos_planetary_physics/dielectric.rs:307` | - |  |
| `initial_fields` | 1 | `crates/asset-production-vibe/src/cosmos_planetary_physics/dielectric.rs:311` | - |  |
| `impl AssetHost<'_>::eval_nbody_transfer` | 2 | `crates/asset-production-vibe/src/cosmos_planetary_physics/orbit.rs:24` | - |  |
| `impl AssetHost<'_>::deep_space_rf_link` | 2 | `crates/asset-production-vibe/src/cosmos_planetary_physics/orbit.rs:168` | - |  |
| `check_newtonian_step` | 3 | `crates/asset-production-vibe/src/cosmos_planetary_physics/orbit.rs:280` | - |  |
| `pulsar_fix` | 1 | `crates/asset-production-vibe/src/cosmos_planetary_physics/orbit.rs:310` | - |  |
| `magnitude` | 1 | `crates/asset-production-vibe/src/cosmos_planetary_physics/orbit.rs:356` | - |  |
| `subtract` | 2 | `crates/asset-production-vibe/src/cosmos_planetary_physics/orbit.rs:360` | - |  |
| `dot` | 2 | `crates/asset-production-vibe/src/cosmos_planetary_physics/orbit.rs:364` | - |  |
| `frequency_factor` | 2 | `crates/asset-production-vibe/src/cosmos_planetary_physics/orbit.rs:368` | physics, 3d |  |
| `impl AssetHost<'_>::solve_vlasov_maxwell_pic_plasma` | 2 | `crates/asset-production-vibe/src/cosmos_planetary_physics/pic.rs:42` | numerics |  |
| `impl Plasma::initialize_electric_charge` | 1 | `crates/asset-production-vibe/src/cosmos_planetary_physics/pic.rs:255` | - |  |
| `impl Plasma::step` | 2 | `crates/asset-production-vibe/src/cosmos_planetary_physics/pic.rs:270` | - |  |
| `impl Plasma::gauss_defect` | 1 | `crates/asset-production-vibe/src/cosmos_planetary_physics/pic.rs:360` | - |  |
| `impl Plasma::energy_per_area` | 1 | `crates/asset-production-vibe/src/cosmos_planetary_physics/pic.rs:372` | - |  |
| `impl Plasma::encode_emf` | 3 | `crates/asset-production-vibe/src/cosmos_planetary_physics/pic.rs:392` | - |  |
| `norm_squared` | 1 | `crates/asset-production-vibe/src/cosmos_planetary_physics/pic.rs:489` | - |  |
| `boris` | 4 | `crates/asset-production-vibe/src/cosmos_planetary_physics/pic.rs:493` | - |  |
| `linear_shape` | 2 | `crates/asset-production-vibe/src/cosmos_planetary_physics/pic.rs:506` | numerics |  |
| `interpolate` | 2 | `crates/asset-production-vibe/src/cosmos_planetary_physics/pic.rs:512` | - |  |
| `deposit_nodes` | 3 | `crates/asset-production-vibe/src/cosmos_planetary_physics/pic.rs:517` | - |  |
| `deposit_current` | 5 | `crates/asset-production-vibe/src/cosmos_planetary_physics/pic.rs:523` | - |  |
| `impl AssetHost<'_>::synth_planetary_body` | 2 | `crates/asset-production-vibe/src/cosmos_planetary_physics/planet.rs:50` | - |  |
| `impl AssetHost<'_>::synth_planetary_ring` | 2 | `crates/asset-production-vibe/src/cosmos_planetary_physics/planet.rs:148` | - |  |
| `impl AssetHost<'_>::seal_cosmic_surface` | 4 | `crates/asset-production-vibe/src/cosmos_planetary_physics/planet.rs:252` | computational geometry |  |
| `impl PlanetSurface::from_args` | 1 | `crates/asset-production-vibe/src/cosmos_planetary_physics/planet.rs:300` | - |  |
| `impl PlanetSurface::radial_height` | 3 | `crates/asset-production-vibe/src/cosmos_planetary_physics/planet.rs:356` | - |  |
| `radial_crater_profile` | 0 | `crates/asset-production-vibe/src/cosmos_planetary_physics/planet.rs:399` | - |  |
| `resonance_gaps` | 3 | `crates/asset-production-vibe/src/cosmos_planetary_physics/planet.rs:411` | - |  |
| `face_coords` | 4 | `crates/asset-production-vibe/src/cosmos_planetary_physics/planet.rs:453` | - |  |
| `annulus_mesh` | 4 | `crates/asset-production-vibe/src/cosmos_planetary_physics/planet.rs:464` | computational geometry |  |
| `make_mesh` | 2 | `crates/asset-production-vibe/src/cosmos_planetary_physics/planet.rs:487` | computational geometry |  |
| `quad` | 2 | `crates/asset-production-vibe/src/cosmos_planetary_physics/planet.rs:504` | - |  |
| `entity_iri` | 1 | `crates/asset-production-vibe/src/cosmos_planetary_physics/planet.rs:508` | semantics |  |
| `color` | 3 | `crates/asset-production-vibe/src/cosmos_planetary_physics/planet.rs:527` | - |  |
| `impl AssetHost<'_>::raymarch_relativistic_disk` | 2 | `crates/asset-production-vibe/src/cosmos_planetary_physics/schwarzschild.rs:39` | - |  |
| `impl Observer::trace` | 4 | `crates/asset-production-vibe/src/cosmos_planetary_physics/schwarzschild.rs:190` | - |  |
| `impl Observer::frequency_ratio` | 5 | `crates/asset-production-vibe/src/cosmos_planetary_physics/schwarzschild.rs:250` | - |  |
| `null_geodesic_step` | 3 | `crates/asset-production-vibe/src/cosmos_planetary_physics/schwarzschild.rs:269` | - |  |
| `planck_per_nm` | 2 | `crates/asset-production-vibe/src/cosmos_planetary_physics/schwarzschild.rs:281` | - |  |
| `impl AssetHost<'_>::solve_tdgl_cryogenic_superconductivity` | 2 | `crates/asset-production-vibe/src/cosmos_planetary_physics/tdgl.rs:31` | numerics |  |
| `impl FilmState::blank` | 2 | `crates/asset-production-vibe/src/cosmos_planetary_physics/tdgl.rs:285` | - |  |
| `impl FilmState::set_sum` | 4 | `crates/asset-production-vibe/src/cosmos_planetary_physics/tdgl.rs:293` | - |  |
| `impl Film::rates` | 3 | `crates/asset-production-vibe/src/cosmos_planetary_physics/tdgl.rs:315` | - |  |
| `impl Film::circulation` | 4 | `crates/asset-production-vibe/src/cosmos_planetary_physics/tdgl.rs:361` | - |  |
| `impl Film::max_plaquette_circulation` | 2 | `crates/asset-production-vibe/src/cosmos_planetary_physics/tdgl.rs:369` | - |  |
| `impl Film::free_energy` | 2 | `crates/asset-production-vibe/src/cosmos_planetary_physics/tdgl.rs:375` | - |  |
| `impl Film::winding` | 5 | `crates/asset-production-vibe/src/cosmos_planetary_physics/tdgl.rs:400` | - |  |
| `link_flow` | 6 | `crates/asset-production-vibe/src/cosmos_planetary_physics/tdgl.rs:434` | - |  |
| `squared_norm` | 1 | `crates/asset-production-vibe/src/cosmos_planetary_physics/tdgl.rs:454` | - |  |
| `link_energy` | 3 | `crates/asset-production-vibe/src/cosmos_planetary_physics/tdgl.rs:458` | - |  |
| `current` | 3 | `crates/asset-production-vibe/src/cosmos_planetary_physics/tdgl.rs:466` | - |  |
| `lane` | 5 | `crates/asset-production-vibe/src/cosmos_planetary_physics/tdgl.rs:471` | - |  |
| `admit_film_lattice` | 3 | `crates/asset-production-vibe/src/cosmos_planetary_physics/tdgl.rs:498` | - |  |
| `impl Default for CotterRiverRibbonConfig::default` | 0 | `crates/asset-production-vibe/src/cotter_watercourse.rs:79` | - |  |
| `impl CotterRiverRibbonConfig::mobile_lod1` | 0 | `crates/asset-production-vibe/src/cotter_watercourse.rs:93` | - | Compact `1,200`-triangle `LOD1` ribbon configuration for `TierC`/`TierD` mobile devices. |
| `find_wet_bank_x` | 4 | `crates/asset-production-vibe/src/cotter_watercourse.rs:114` | - | Locate the exact left (`side = -1.0`) or right (`side = +1.0`) wet/dry shoreline X coordinate |
| `generate_cotter_river_spline_ribbon` | 2 | `crates/asset-production-vibe/src/cotter_watercourse.rs:152` | computational geometry, semantics | Deterministically generate the `610 m` (`z = -305..+305 m`) channel-conforming Cotter River |
| `build_cotter_river_water_hmc` | 2 | `crates/asset-production-vibe/src/cotter_watercourse.rs:365` | semantics | Package a canonical 4 KB-aligned `QBDL` `.hmc` water bundle (`lush-woodland-water.hmc`) |
| `cotter_river_610m_spline_ribbon_has_tucked_skirts_tangent_flow_and_inline_toc_optics` | 0 | `crates/asset-production-vibe/src/cotter_watercourse.rs:488` | - |  |
| `opt_str` | 3 | `crates/asset-production-vibe/src/discourse_chronicle_fiduciary.rs:5` | - |  |
| `impl AssetHost<'_>::audit_tex_pdf_ua_matlang` | 2 | `crates/asset-production-vibe/src/discourse_chronicle_fiduciary.rs:15` | - | 142: `hypermedia.discourse.audit_tex_pdf_ua_matlang` |
| `impl AssetHost<'_>::recalculate_tabular_fiduciary_archive` | 2 | `crates/asset-production-vibe/src/discourse_chronicle_fiduciary.rs:190` | - | 143: `hypermedia.chronicle.recalculate_tabular_fiduciary_archive` |
| `impl AssetHost<'_>::compile_prose_docx` | 2 | `crates/asset-production-vibe/src/discourse_docs/docx_pptx.rs:20` | - |  |
| `impl AssetHost<'_>::compile_deck_pptx` | 2 | `crates/asset-production-vibe/src/discourse_docs/docx_pptx.rs:158` | - |  |
| `crc32_ieee` | 1 | `crates/asset-production-vibe/src/discourse_docs/mod.rs:23` | - | Branchless IEEE 802.3 CRC-32 checksum (polynomial 0xEDB88320). |
| `impl ZipArchiveWriter::new` | 0 | `crates/asset-production-vibe/src/discourse_docs/mod.rs:49` | - |  |
| `impl ZipArchiveWriter::add_file` | 3 | `crates/asset-production-vibe/src/discourse_docs/mod.rs:55` | - |  |
| `impl ZipArchiveWriter::finish` | 1 | `crates/asset-production-vibe/src/discourse_docs/mod.rs:62` | - |  |
| `escape_xml` | 1 | `crates/asset-production-vibe/src/discourse_docs/mod.rs:137` | - | Escape XML entities for OpenXML and SVG documents. |
| `escape_pdf_str` | 1 | `crates/asset-production-vibe/src/discourse_docs/mod.rs:153` | - | Escape ASCII characters in PDF string literals `(...)`. |
| `container_family` | 2 | `crates/asset-production-vibe/src/discourse_docs/mod.rs:176` | - | Produce-safe family for gallery presentation of sealed Q42 containers. |
| `produce_safe_container_svg` | 4 | `crates/asset-production-vibe/src/discourse_docs/mod.rs:191` | - | Display-referred sRGB SVG card. Binary containers are never inlined as executable payloads. |
| `html_escape` | 1 | `crates/asset-production-vibe/src/discourse_docs/mod.rs:226` | - |  |
| `impl AssetHost<'_>::discourse_op` | 3 | `crates/asset-production-vibe/src/discourse_docs/mod.rs:261` | - | Categorical operations dispatch for the `discourse` category morphisms. |
| `impl AssetHost<'_>::compile_pdf` | 2 | `crates/asset-production-vibe/src/discourse_docs/mod.rs:294` | - |  |
| `impl AssetHost<'_>::review_gallery` | 2 | `crates/asset-production-vibe/src/discourse_docs/mod.rs:752` | - | CSP-locked gallery. Origin image/audio path is preserved; 10d/m64/emf/q42 |
| `host` | 2 | `crates/asset-production-vibe/src/discourse_docs/mod.rs:888` | - |  |
| `encoded_bytes` | 2 | `crates/asset-production-vibe/src/discourse_docs/mod.rs:901` | - |  |
| `compile_pdf_emits_tagged_pdf_ua_object` | 0 | `crates/asset-production-vibe/src/discourse_docs/mod.rs:910` | - |  |
| `audit_tex_pdf_ua_matlang_emits_tagged_pdf_ua_object` | 0 | `crates/asset-production-vibe/src/discourse_docs/mod.rs:944` | - |  |
| `compile_prose_docx_emits_openxml_object` | 0 | `crates/asset-production-vibe/src/discourse_docs/mod.rs:984` | - |  |
| `compile_deck_pptx_emits_openxml_object` | 0 | `crates/asset-production-vibe/src/discourse_docs/mod.rs:1032` | - |  |
| `compile_deck_pptx_emits_one_paragraph_per_bullet` | 0 | `crates/asset-production-vibe/src/discourse_docs/mod.rs:1069` | - |  |
| `review_gallery_presents_10d_m64_emf_q42_maps` | 0 | `crates/asset-production-vibe/src/discourse_docs/mod.rs:1126` | - |  |
| `review_gallery_e64_magic_fallback_presents_m64_without_kind_sibling` | 0 | `crates/asset-production-vibe/src/discourse_docs/mod.rs:1193` | - |  |
| `store_zip_writer_deterministic_crc` | 0 | `crates/asset-production-vibe/src/discourse_docs/mod.rs:1241` | - |  |
| `impl AssetHost<'_>::render_chart_svg` | 2 | `crates/asset-production-vibe/src/discourse_docs/pdf_chart.rs:26` | - |  |
| `impl AssetHost<'_>::process_pdf_acroform_xfdf_and_pades_sign` | 2 | `crates/asset-production-vibe/src/domain_codecs_and_studio/discourse_deck_daw_rf.rs:20` | - | #484 `hypermedia.discourse.process_pdf_acroform_xfdf_and_pades_sign` |
| `impl AssetHost<'_>::audit_bibliography_and_tex_review_proposals` | 2 | `crates/asset-production-vibe/src/domain_codecs_and_studio/discourse_deck_daw_rf.rs:183` | - | #485 `hypermedia.discourse.audit_bibliography_and_tex_review_proposals` |
| `impl AssetHost<'_>::animate_deck_morph_and_show_timeline` | 2 | `crates/asset-production-vibe/src/domain_codecs_and_studio/discourse_deck_daw_rf.rs:277` | - | #486 `hypermedia.layout.animate_deck_morph_and_show_timeline` |
| `impl AssetHost<'_>::render_pdc_daw_session_vbap_and_aiff` | 2 | `crates/asset-production-vibe/src/domain_codecs_and_studio/discourse_deck_daw_rf.rs:396` | - | #487 `hypermedia.acoustics.render_pdc_daw_session_vbap_and_aiff` |
| `impl AssetHost<'_>::reconstruct_rf_csi_densepose_and_fall` | 2 | `crates/asset-production-vibe/src/domain_codecs_and_studio/discourse_deck_daw_rf.rs:576` | - | #488 `hypermedia.electromagnetics.reconstruct_rf_csi_densepose_and_fall` |
| `impl AssetHost<'_>::consolidate_fiduciary_revrec_and_depreciation` | 2 | `crates/asset-production-vibe/src/domain_codecs_and_studio/fiduciary_office_surface_locus.rs:18` | - | #480 `qualia.cooperative.consolidate_fiduciary_revrec_and_depreciation` |
| `impl AssetHost<'_>::transcode_office_html_markdown_rtf_xlsx` | 2 | `crates/asset-production-vibe/src/domain_codecs_and_studio/fiduciary_office_surface_locus.rs:230` | - | #481 `hypermedia.discourse.transcode_office_html_markdown_rtf_xlsx` |
| `impl AssetHost<'_>::import_xcf_openraster_and_affinity` | 2 | `crates/asset-production-vibe/src/domain_codecs_and_studio/fiduciary_office_surface_locus.rs:368` | - | #482 `hypermedia.surface.import_xcf_openraster_and_affinity` |
| `impl AssetHost<'_>::ingest_adsb_ais_filegdb_mif_and_mvt` | 2 | `crates/asset-production-vibe/src/domain_codecs_and_studio/fiduciary_office_surface_locus.rs:493` | - | #483 `hypermedia.locus.ingest_adsb_ais_filegdb_mif_and_mvt` |
| `synthesize_minimal_xcf` | 2 | `crates/asset-production-vibe/src/domain_codecs_and_studio/fiduciary_office_surface_locus.rs:660` | - |  |
| `synthesize_minimal_ora` | 2 | `crates/asset-production-vibe/src/domain_codecs_and_studio/fiduciary_office_surface_locus.rs:674` | - |  |
| `impl AssetHost<'_>::decode_ogg_opus_and_aac` | 2 | `crates/asset-production-vibe/src/domain_codecs_and_studio/media_broadcast_and_timeline.rs:20` | - | #476 `hypermedia.acoustics.decode_ogg_opus_and_aac` |
| `impl AssetHost<'_>::decode_h264_avc_and_dnxhr` | 2 | `crates/asset-production-vibe/src/domain_codecs_and_studio/media_broadcast_and_timeline.rs:251` | - | #477 `hypermedia.chronicle.decode_h264_avc_and_dnxhr` |
| `impl AssetHost<'_>::mux_demux_mpegts_and_matroska_webm` | 2 | `crates/asset-production-vibe/src/domain_codecs_and_studio/media_broadcast_and_timeline.rs:453` | - | #478 `hypermedia.chronicle.mux_demux_mpegts_and_matroska_webm` |
| `impl AssetHost<'_>::transcode_edl_fcpxml_otio_and_cea_captions` | 2 | `crates/asset-production-vibe/src/domain_codecs_and_studio/media_broadcast_and_timeline.rs:670` | - | #479 `hypermedia.chronicle.transcode_edl_fcpxml_otio_and_cea_captions` |
| `opt_str` | 3 | `crates/asset-production-vibe/src/domain_codecs_and_studio/mod.rs:25` | - |  |
| `opt_bool` | 3 | `crates/asset-production-vibe/src/domain_codecs_and_studio/mod.rs:32` | - |  |
| `opt_f32` | 5 | `crates/asset-production-vibe/src/domain_codecs_and_studio/mod.rs:40` | - |  |
| `opt_f64` | 5 | `crates/asset-production-vibe/src/domain_codecs_and_studio/mod.rs:57` | - |  |
| `opt_usize` | 5 | `crates/asset-production-vibe/src/domain_codecs_and_studio/mod.rs:74` | - |  |
| `opt_i64` | 5 | `crates/asset-production-vibe/src/domain_codecs_and_studio/mod.rs:93` | - |  |
| `decode_hex` | 1 | `crates/asset-production-vibe/src/domain_codecs_and_studio/mod.rs:112` | - |  |
| `hex_nibble` | 1 | `crates/asset-production-vibe/src/domain_codecs_and_studio/mod.rs:127` | - |  |
| `resolve_optional_bytes` | 2 | `crates/asset-production-vibe/src/domain_codecs_and_studio/mod.rs:136` | - |  |
| `sha256_hex` | 1 | `crates/asset-production-vibe/src/domain_codecs_and_studio/mod.rs:160` | - |  |
| `rec` | 1 | `crates/asset-production-vibe/src/domain_codecs_and_studio/mod.rs:170` | - |  |
| `store_encoded` | 4 | `crates/asset-production-vibe/src/domain_codecs_and_studio/mod.rs:174` | - |  |
| `store_audio` | 3 | `crates/asset-production-vibe/src/domain_codecs_and_studio/mod.rs:190` | - |  |
| `store_rgba` | 4 | `crates/asset-production-vibe/src/domain_codecs_and_studio/mod.rs:199` | - |  |
| `store_rgba16` | 4 | `crates/asset-production-vibe/src/domain_codecs_and_studio/mod.rs:219` | - |  |
| `impl AssetHost<'_>::distort_resample_and_quantize_32f` | 2 | `crates/asset-production-vibe/src/domain_codecs_and_studio/raster_vector_and_preview.rs:21` | - | #489 `hypermedia.radiance.distort_resample_and_quantize_32f` |
| `impl AssetHost<'_>::recognize_gestures_and_shape_builder_planar` | 2 | `crates/asset-production-vibe/src/domain_codecs_and_studio/raster_vector_and_preview.rs:236` | - | #490 `hypermedia.locus.recognize_gestures_and_shape_builder_planar` |
| `impl AssetHost<'_>::render_vector_gpu_hybrid_and_profile` | 2 | `crates/asset-production-vibe/src/domain_codecs_and_studio/raster_vector_and_preview.rs:381` | - | #491 `hypermedia.radiance.render_vector_gpu_hybrid_and_profile` |
| `impl AssetHost<'_>::preview_bounded_pcm_and_pixel_surface` | 2 | `crates/asset-production-vibe/src/domain_codecs_and_studio/raster_vector_and_preview.rs:468` | 2d | #492 `hypermedia.acoustics.preview_bounded_pcm_and_pixel_surface` |
| `make_args` | 1 | `crates/asset-production-vibe/src/domain_codecs_and_studio/tests.rs:10` | - |  |
| `invoke` | 2 | `crates/asset-production-vibe/src/domain_codecs_and_studio/tests.rs:18` | - |  |
| `wave_4b_media_broadcast_and_timeline_morphisms_succeed` | 0 | `crates/asset-production-vibe/src/domain_codecs_and_studio/tests.rs:32` | - |  |
| `wave_4b_fiduciary_office_surface_and_locus_morphisms_succeed` | 0 | `crates/asset-production-vibe/src/domain_codecs_and_studio/tests.rs:103` | - |  |
| `wave_4b_discourse_deck_daw_and_rf_morphisms_succeed` | 0 | `crates/asset-production-vibe/src/domain_codecs_and_studio/tests.rs:168` | - |  |
| `wave_4b_raster_vector_gpu_profile_and_preview_morphisms_succeed` | 0 | `crates/asset-production-vibe/src/domain_codecs_and_studio/tests.rs:245` | - |  |
| `wave_4b_fail_closed_and_determinism` | 0 | `crates/asset-production-vibe/src/domain_codecs_and_studio/tests.rs:307` | - |  |
| `impl AssetHost<'_>::domain_extension_op` | 3 | `crates/asset-production-vibe/src/domain_extensions.rs:35` | - | Dispatches Wave 13 domain extension morphisms (`120..=143`). |
| `wave13_domain_extension_morphisms_roundtrip` | 0 | `crates/asset-production-vibe/src/domain_extensions.rs:94` | - |  |
| `impl AssetHost<'_>::compile_emf` | 2 | `crates/asset-production-vibe/src/electromagnetics_compile.rs:4` | - |  |
| `from_f64_epoch` | 1 | `crates/asset-production-vibe/src/electromagnetics_current/clock.rs:9` | - |  |
| `snapshot` | 4 | `crates/asset-production-vibe/src/electromagnetics_current/clock.rs:76` | - |  |
| `seconds` | 1 | `crates/asset-production-vibe/src/electromagnetics_current/clock_tests.rs:2` | - |  |
| `positive_negative_fractional_epochs_are_exact_euclidean_rationals` | 0 | `crates/asset-production-vibe/src/electromagnetics_current/clock_tests.rs:12` | - |  |
| `large_exact_epochs_and_shared_bounds_do_not_round_or_shift_wrap` | 0 | `crates/asset-production-vibe/src/electromagnetics_current/clock_tests.rs:34` | - |  |
| `fractional_clock_survives_current_writer_and_typed_cache` | 0 | `crates/asset-production-vibe/src/electromagnetics_current/clock_tests.rs:68` | - |  |
| `validate_dipoles` | 1 | `crates/asset-production-vibe/src/electromagnetics_current/compile_host.rs:3` | - |  |
| `validate_constitutive` | 1 | `crates/asset-production-vibe/src/electromagnetics_current/compile_host.rs:69` | - |  |
| `impl AssetHost<'_>::compile_emf_current` | 2 | `crates/asset-production-vibe/src/electromagnetics_current/compile_host.rs:130` | - |  |
| `impl AssetHost<'_>::emf_peak_admit` | 2 | `crates/asset-production-vibe/src/electromagnetics_current/compile_host.rs:309` | - | Conservative logical live-payload admission, including immutable sources. |
| `read_memory_bound` | 3 | `crates/asset-production-vibe/src/electromagnetics_current/document.rs:18` | - |  |
| `read_work_bound` | 3 | `crates/asset-production-vibe/src/electromagnetics_current/document.rs:33` | graph | Conservative logical cold budget, not a measured cycle or monetary estimate. |
| `host_work_bound` | 2 | `crates/asset-production-vibe/src/electromagnetics_current/document.rs:60` | - | Upper bound for the host charge before admission: selected payload work is |
| `is_validity_mask_entry` | 2 | `crates/asset-production-vibe/src/electromagnetics_current/document.rs:93` | - |  |
| `update_electric_summary` | 2 | `crates/asset-production-vibe/src/electromagnetics_current/document.rs:120` | - |  |
| `extract_spectral_representative` | 1 | `crates/asset-production-vibe/src/electromagnetics_current/document.rs:133` | - |  |
| `impl CurrentDocument<'a>::host_work_used` | 1 | `crates/asset-production-vibe/src/electromagnetics_current/document.rs:162` | - |  |
| `impl CurrentDocument<'a>::open` | 2 | `crates/asset-production-vibe/src/electromagnetics_current/document.rs:184` | - |  |
| `host` | 3 | `crates/asset-production-vibe/src/electromagnetics_current/host_tests.rs:3` | - |  |
| `args` | 1 | `crates/asset-production-vibe/src/electromagnetics_current/host_tests.rs:16` | - |  |
| `current_morphism_production_verify_slice_ray_and_sound_agree` | 0 | `crates/asset-production-vibe/src/electromagnetics_current/host_tests.rs:35` | 3d |  |
| `all_current_consumers_reject_corrupted_payload` | 0 | `crates/asset-production-vibe/src/electromagnetics_current/host_tests.rs:94` | - |  |
| `empty_current_verification_reports_missing_field_maxima` | 0 | `crates/asset-production-vibe/src/electromagnetics_current/host_tests.rs:124` | - |  |
| `verify_and_consume_v4_resource` | 4 | `crates/asset-production-vibe/src/electromagnetics_current/host_tests.rs:156` | - |  |
| `anatomy_bridge_v4_canonical_and_profile_resources_roundtrip_all_consumers` | 0 | `crates/asset-production-vibe/src/electromagnetics_current/host_tests.rs:290` | - |  |
| `dipole_only_wire_freeze_v4_container_slices_raymarches_and_sonifies` | 0 | `crates/asset-production-vibe/src/electromagnetics_current/host_tests.rs:329` | - |  |
| `bioelectric_dipole_bad_record_crc32c_fails_closed` | 0 | `crates/asset-production-vibe/src/electromagnetics_current/host_tests.rs:381` | - |  |
| `compile_emf_accepts_dipoles_and_constitutive_and_fails_closed_on_invalid` | 0 | `crates/asset-production-vibe/src/electromagnetics_current/host_tests.rs:457` | - |  |
| `checked` | 1 | `crates/asset-production-vibe/src/electromagnetics_current/model.rs:28` | - |  |
| `generate_peak` | 1 | `crates/asset-production-vibe/src/electromagnetics_current/model.rs:31` | - |  |
| `generate_work` | 2 | `crates/asset-production-vibe/src/electromagnetics_current/model.rs:41` | - |  |
| `compile_generated` | 2 | `crates/asset-production-vibe/src/electromagnetics_current/model.rs:53` | - |  |
| `common_carrier` | 1 | `crates/asset-production-vibe/src/electromagnetics_current/model.rs:217` | - |  |
| `evaluate_snapshot` | 2 | `crates/asset-production-vibe/src/electromagnetics_current/model.rs:228` | - |  |
| `generation_keeps_f64_fields_optional_carrier_and_model_context` | 0 | `crates/asset-production-vibe/src/electromagnetics_current/model_tests.rs:3` | - |  |
| `stored_physics_has_no_visible_rf_or_gamma_band_gate` | 0 | `crates/asset-production-vibe/src/electromagnetics_current/model_tests.rs:30` | physics |  |
| `malformed_payload_and_admission_budgets_fail_before_cached_use` | 0 | `crates/asset-production-vibe/src/electromagnetics_current/model_tests.rs:45` | - |  |
| `empty_document_has_no_field_maximum_and_host_charge_is_prebounded` | 0 | `crates/asset-production-vibe/src/electromagnetics_current/model_tests.rs:91` | - |  |
| `impl SampledField<'_>::electric_v_per_m` | 1 | `crates/asset-production-vibe/src/electromagnetics_current/projection.rs:14` | - |  |
| `impl SampledField<'_>::tick` | 1 | `crates/asset-production-vibe/src/electromagnetics_current/projection.rs:20` | - |  |
| `frame_spacing_m` | 2 | `crates/asset-production-vibe/src/electromagnetics_current/projection.rs:41` | - |  |
| `impl GridAtTime<'a>::new` | 2 | `crates/asset-production-vibe/src/electromagnetics_current/projection.rs:65` | - |  |
| `impl GridAtTime<'a>::dimensions` | 1 | `crates/asset-production-vibe/src/electromagnetics_current/projection.rs:247` | - |  |
| `impl GridAtTime<'a>::spacing_m` | 1 | `crates/asset-production-vibe/src/electromagnetics_current/projection.rs:250` | - |  |
| `impl GridAtTime<'a>::lookup_work` | 1 | `crates/asset-production-vibe/src/electromagnetics_current/projection.rs:253` | - |  |
| `impl GridAtTime<'a>::sample` | 2 | `crates/asset-production-vibe/src/electromagnetics_current/projection.rs:256` | - |  |
| `admit_pixels` | 5 | `crates/asset-production-vibe/src/electromagnetics_current/projection.rs:305` | - |  |
| `magnitude_brightness` | 2 | `crates/asset-production-vibe/src/electromagnetics_current/projection.rs:326` | - | exponential colormap of \|E\| V/m; exposure has units m/V. Overflow in |
| `render_slice` | 7 | `crates/asset-production-vibe/src/electromagnetics_current/projection.rs:343` | - |  |
| `render_raymarch` | 7 | `crates/asset-production-vibe/src/electromagnetics_current/projection.rs:393` | 3d | DDA alpha-composites a magnitude PALETTE. It is not absorption, radiative |
| `intersect` | 3 | `crates/asset-production-vibe/src/electromagnetics_current/projection.rs:496` | - |  |
| `magnitude_slice_and_dda_are_explicit_nonblack_derivatives` | 0 | `crates/asset-production-vibe/src/electromagnetics_current/projection_tests.rs:3` | - |  |
| `zero_and_extreme_fields_are_not_invented_irradiance_or_missing_values` | 0 | `crates/asset-production-vibe/src/electromagnetics_current/projection_tests.rs:54` | - |  |
| `acoustic_frequency_is_chosen_independently_of_the_em_field` | 0 | `crates/asset-production-vibe/src/electromagnetics_current/projection_tests.rs:88` | - |  |
| `sparse_missing_and_valid_zero_cells_remain_distinct` | 0 | `crates/asset-production-vibe/src/electromagnetics_current/projection_tests.rs:110` | numerics |  |
| `invalid_masked_cells_stay_absent_through_cached_lookup` | 0 | `crates/asset-production-vibe/src/electromagnetics_current/projection_tests.rs:220` | - |  |
| `impl AssetHost<'_>::raymarch_current_emf` | 2 | `crates/asset-production-vibe/src/electromagnetics_current/raymarch_host.rs:4` | - |  |
| `time_slice` | 1 | `crates/asset-production-vibe/src/electromagnetics_current/read_host.rs:10` | - |  |
| `impl AssetHost<'_>::current_read_plan` | 2 | `crates/asset-production-vibe/src/electromagnetics_current/read_host.rs:20` | - |  |
| `impl AssetHost<'_>::emf_read_required` | 2 | `crates/asset-production-vibe/src/electromagnetics_current/read_host.rs:46` | - |  |
| `impl AssetHost<'_>::charge_current_read` | 2 | `crates/asset-production-vibe/src/electromagnetics_current/read_host.rs:49` | - |  |
| `impl AssetHost<'_>::verify_emf_current` | 2 | `crates/asset-production-vibe/src/electromagnetics_current/read_host.rs:59` | - |  |
| `impl AssetHost<'_>::render_current_emf_slice` | 2 | `crates/asset-production-vibe/src/electromagnetics_current/read_host.rs:223` | - |  |
| `projection_metadata` | 7 | `crates/asset-production-vibe/src/electromagnetics_current/read_host.rs:330` | 3d |  |
| `index_digest` | 1 | `crates/asset-production-vibe/src/electromagnetics_current/read_host.rs:367` | - |  |
| `clock_value` | 1 | `crates/asset-production-vibe/src/electromagnetics_current/read_host.rs:375` | - |  |
| `frame_value` | 1 | `crates/asset-production-vibe/src/electromagnetics_current/read_host.rs:410` | - |  |
| `push_envelope` | 3 | `crates/asset-production-vibe/src/electromagnetics_current/sonification.rs:15` | - |  |
| `sonify` | 6 | `crates/asset-production-vibe/src/electromagnetics_current/sonification.rs:35` | - |  |
| `impl AssetHost<'_>::sonify_current_emf` | 6 | `crates/asset-production-vibe/src/electromagnetics_current/sound_host.rs:4` | - |  |
| `emitter` | 1 | `crates/asset-production-vibe/src/electromagnetics_current/tests.rs:4` | - |  |
| `generated` | 2 | `crates/asset-production-vibe/src/electromagnetics_current/tests.rs:13` | - |  |
| `open` | 1 | `crates/asset-production-vibe/src/electromagnetics_current/tests.rs:32` | - |  |
| `encode_advected_strata_m64` | 5 | `crates/asset-production-vibe/src/electromagnetics_geodesy_ext/m64_continuum.rs:11` | - |  |
| `impl AssetHost<'_>::advect_m64_grid` | 2 | `crates/asset-production-vibe/src/electromagnetics_geodesy_ext/m64_continuum.rs:71` | 3d | Solves divergence-free pressure projection via Jacobi Poisson iterations, |
| `impl AssetHost<'_>::couple_continuum_xpbd` | 2 | `crates/asset-production-vibe/src/electromagnetics_geodesy_ext/m64_continuum.rs:395` | - | Evaluates Bekker / Mohr-Coulomb terramechanics pressure-sinkage, tractive shear stress, |
| `make_host` | 2 | `crates/asset-production-vibe/src/electromagnetics_geodesy_ext/m64_continuum.rs:521` | - |  |
| `advect_m64_grid_strata_kriging_erosion_two_produces_match` | 0 | `crates/asset-production-vibe/src/electromagnetics_geodesy_ext/m64_continuum.rs:532` | - |  |
| `impl AssetHost<'_>::electromagnetics_geodesy_ext_op` | 3 | `crates/asset-production-vibe/src/electromagnetics_geodesy_ext/mod.rs:18` | - | Categorical operations dispatch for electromagnetics and geodesy extensions. |
| `intersect_aabb` | 3 | `crates/asset-production-vibe/src/electromagnetics_geodesy_ext/mod.rs:52` | computational geometry, 3d | Ray-AABB intersection test returning entry and exit parameters `(t_min, t_max)`. |
| `spectral_wavelength_to_rgb` | 1 | `crates/asset-production-vibe/src/electromagnetics_geodesy_ext/mod.rs:87` | - | CIE 1931 / Bruton piecewise spectral-to-sRGB mapping for wavelength in nanometers. |
| `sample_bilinear_2d` | 4 | `crates/asset-production-vibe/src/electromagnetics_geodesy_ext/mod.rs:129` | - | Bilinear interpolation sampler over a 2D periodic field. |
| `neighborhood_min_max` | 4 | `crates/asset-production-vibe/src/electromagnetics_geodesy_ext/mod.rs:151` | - | Determines the local min and max over a 2x2 neighborhood for BPS advection limiting. |
| `create_test_host` | 3 | `crates/asset-production-vibe/src/electromagnetics_geodesy_ext/mod.rs:176` | - |  |
| `test_raymarch_vox0_dda_procedural` | 0 | `crates/asset-production-vibe/src/electromagnetics_geodesy_ext/mod.rs:191` | - |  |
| `test_raymarch_vox0_dda_sealed_emf_non_black` | 0 | `crates/asset-production-vibe/src/electromagnetics_geodesy_ext/mod.rs:233` | - |  |
| `test_project_metamer_nullspace_invariance` | 0 | `crates/asset-production-vibe/src/electromagnetics_geodesy_ext/mod.rs:297` | - |  |
| `test_advect_m64_grid_divergence_reduction` | 0 | `crates/asset-production-vibe/src/electromagnetics_geodesy_ext/mod.rs:333` | - |  |
| `test_couple_continuum_xpbd_physics` | 0 | `crates/asset-production-vibe/src/electromagnetics_geodesy_ext/mod.rs:367` | physics |  |
| `test_dispatch_aliases_and_errors` | 0 | `crates/asset-production-vibe/src/electromagnetics_geodesy_ext/mod.rs:419` | - |  |
| `impl AssetHost<'_>::raymarch_vox0_dda` | 2 | `crates/asset-production-vibe/src/electromagnetics_geodesy_ext/vox0_metamer.rs:22` | - | Raymarches a 3D `.10d` `Vox0DagNode` / `.emf` volumetric brick lattice using exact |
| `impl AssetHost<'_>::project_metamer_nullspace` | 2 | `crates/asset-production-vibe/src/electromagnetics_geodesy_ext/vox0_metamer.rs:347` | - | Exposes Etalon's 41-band spectral metamer fiber decomposition: |
| `create_test_host` | 3 | `crates/asset-production-vibe/src/electromagnetics_geodesy_ext/vox0_metamer.rs:495` | - |  |
| `f64_field` | 2 | `crates/asset-production-vibe/src/electromagnetics_geodesy_ext/vox0_metamer.rs:509` | - |  |
| `test_electromagnetics_metamer_nullspace_produce_safe_map` | 0 | `crates/asset-production-vibe/src/electromagnetics_geodesy_ext/vox0_metamer.rs:517` | - |  |
| `impl AssetHost<'_>::electromagnetics_op` | 3 | `crates/asset-production-vibe/src/electromagnetics_ops.rs:6` | - | Categorical operations dispatch for the `electromagnetics` category. |
| `impl AssetHost<'_>::produce_wifi_csi_vitals_aoa` | 2 | `crates/asset-production-vibe/src/electromagnetics_ops.rs:30` | 3d | 802.11 CSI → sanitized phase, contactless vitals, MUSIC AoA, camera-free receipt. |
| `impl AssetHost<'_>::emf_source_bytes` | 2 | `crates/asset-production-vibe/src/electromagnetics_ops.rs:177` | - | Resolves container bytes from retained inputs or workspace encoded resources. |
| `impl AssetHost<'_>::resolve_emf_bytes` | 2 | `crates/asset-production-vibe/src/electromagnetics_ops.rs:197` | - |  |
| `impl AssetHost<'_>::resolve_emf_bytes_for` | 3 | `crates/asset-production-vibe/src/electromagnetics_ops.rs:203` | - | Fixed backing is already included by peak admission; add exactly one |
| `create_test_host` | 3 | `crates/asset-production-vibe/src/electromagnetics_ops.rs:221` | - |  |
| `f64_field` | 2 | `crates/asset-production-vibe/src/electromagnetics_ops.rs:235` | - |  |
| `encoded_bytes` | 3 | `crates/asset-production-vibe/src/electromagnetics_ops.rs:242` | - |  |
| `test_electromagnetics_csi_vitals_aoa_object_two_produces` | 0 | `crates/asset-production-vibe/src/electromagnetics_ops.rs:252` | - |  |
| `metadata_cost` | 4 | `crates/asset-production-vibe/src/electromagnetics_v3.rs:12` | graph | Walk borrowed input first. Account strings/keys at worst-case JSON escaping, |
| `metadata_json` | 1 | `crates/asset-production-vibe/src/electromagnetics_v3.rs:31` | - |  |
| `typed_metadata_json` | 1 | `crates/asset-production-vibe/src/electromagnetics_v3.rs:41` | - |  |
| `align64` | 1 | `crates/asset-production-vibe/src/electromagnetics_v3.rs:47` | - |  |
| `metadata_output_bound` | 2 | `crates/asset-production-vibe/src/electromagnetics_v3.rs:51` | - | Serializing to a counter allocates no JSON buffer. Maximal three-digit digest |
| `impl std::io::Write for Counter::write` | 2 | `crates/asset-production-vibe/src/electromagnetics_v3.rs:54` | - |  |
| `impl std::io::Write for Counter::flush` | 1 | `crates/asset-production-vibe/src/electromagnetics_v3.rs:59` | - |  |
| `emf_metadata_value` | 1 | `crates/asset-production-vibe/src/electromagnetics_v3.rs:73` | - |  |
| `convert` | 1 | `crates/asset-production-vibe/src/electromagnetics_v3.rs:74` | - |  |
| `impl AssetHost<'_>::emf_peak_admit` | 2 | `crates/asset-production-vibe/src/electromagnetics_v3.rs:89` | - | This local admission includes fixed retained inputs and workspace payloads, |
| `impl AssetHost<'_>::emf_v3_request` | 3 | `crates/asset-production-vibe/src/electromagnetics_v3.rs:100` | - |  |
| `impl AssetHost<'_>::emf_read_required` | 2 | `crates/asset-production-vibe/src/electromagnetics_v3.rs:184` | - | Borrowed envelope sizing only; the core reader remains the integrity owner. |
| `impl AssetHost<'_>::parse_emf_current` | 2 | `crates/asset-production-vibe/src/electromagnetics_v3.rs:209` | - |  |
| `require_legacy_visible_projection` | 1 | `crates/asset-production-vibe/src/electromagnetics_v3.rs:218` | 3d | Explicit slice/raymarch operations are a derived human-visible preview only. |
| `selected_time_slice` | 1 | `crates/asset-production-vibe/src/electromagnetics_v3.rs:226` | - | Time slice zero is valid; the generic positive count parser cannot be used. |
| `value` | 1 | `crates/asset-production-vibe/src/electromagnetics_v3/tests.rs:4` | - |  |
| `interpretation` | 0 | `crates/asset-production-vibe/src/electromagnetics_v3/tests.rs:13` | - |  |
| `compile_args` | 0 | `crates/asset-production-vibe/src/electromagnetics_v3/tests.rs:19` | - |  |
| `host` | 3 | `crates/asset-production-vibe/src/electromagnetics_v3/tests.rs:24` | - |  |
| `call` | 3 | `crates/asset-production-vibe/src/electromagnetics_v3/tests.rs:27` | - |  |
| `compile_v3_preserves_original_pcm_bits_and_reports_typed_metadata_while_default_stays_v2` | 0 | `crates/asset-production-vibe/src/electromagnetics_v3/tests.rs:30` | - |  |
| `compile_v3_refuses_ambiguous_metadata_and_both_previews_refuse_unsupported_rgb_conversion` | 0 | `crates/asset-production-vibe/src/electromagnetics_v3/tests.rs:61` | - |  |
| `both_emf_previews_select_same_key_time_slices_and_default_to_zero` | 0 | `crates/asset-production-vibe/src/electromagnetics_v3/tests.rs:84` | - |  |
| `v3_admits_combined_owned_tracks_workspace_inputs_and_output_before_pcm_copy` | 0 | `crates/asset-production-vibe/src/electromagnetics_v3/tests.rs:114` | - |  |
| `v3_metadata_aggregate_is_admitted_before_json_clone_or_typed_deserialization` | 0 | `crates/asset-production-vibe/src/electromagnetics_v3/tests.rs:139` | - |  |
| `sealed_v2` | 0 | `crates/asset-production-vibe/src/electromagnetics_v3/tests.rs:152` | - |  |
| `emf_source_resolution_admits_encoded_or_retained_backing_and_clone_before_copy` | 0 | `crates/asset-production-vibe/src/electromagnetics_v3/tests.rs:160` | - |  |
| `emf_preview_admits_clone_plus_outputs_and_raymarch_checks_actual_phases` | 0 | `crates/asset-production-vibe/src/electromagnetics_v3/tests.rs:180` | - |  |
| `default_v2_compile_admits_combined_cells_and_output_before_field_work` | 0 | `crates/asset-production-vibe/src/electromagnetics_v3/tests.rs:213` | - |  |
| `impl AssetHost<'_>::solve_maxwell_yee_3d` | 2 | `crates/asset-production-vibe/src/electromagnetics_yee.rs:30` | numerics |  |
| `encode_emf` | 5 | `crates/asset-production-vibe/src/electromagnetics_yee.rs:215` | - |  |
| `solver_clock` | 1 | `crates/asset-production-vibe/src/electromagnetics_yee.rs:279` | - |  |
| `clock_rate` | 1 | `crates/asset-production-vibe/src/electromagnetics_yee.rs:318` | - |  |
| `magnetic_divergence` | 4 | `crates/asset-production-vibe/src/electromagnetics_yee.rs:326` | - |  |
| `zero_vector` | 1 | `crates/asset-production-vibe/src/electromagnetics_yee.rs:344` | - |  |
| `read_vector` | 4 | `crates/asset-production-vibe/src/electromagnetics_yee.rs:348` | - |  |
| `read_component` | 4 | `crates/asset-production-vibe/src/electromagnetics_yee.rs:365` | - |  |
| `bounded_number` | 5 | `crates/asset-production-vibe/src/electromagnetics_yee.rs:396` | - |  |
| `bounded_integer` | 4 | `crates/asset-production-vibe/src/electromagnetics_yee.rs:404` | - |  |
| `hex_lower` | 1 | `crates/asset-production-vibe/src/emf_multibackend_ops.rs:83` | - |  |
| `parse_hex_32` | 2 | `crates/asset-production-vibe/src/emf_multibackend_ops.rs:92` | - |  |
| `parse_epistemic_input` | 1 | `crates/asset-production-vibe/src/emf_multibackend_ops.rs:105` | - |  |
| `parse_standpoint_name` | 3 | `crates/asset-production-vibe/src/emf_multibackend_ops.rs:146` | - |  |
| `leaf_params_from_args` | 1 | `crates/asset-production-vibe/src/emf_multibackend_ops.rs:206` | - |  |
| `parse_emf_plane_vec4` | 4 | `crates/asset-production-vibe/src/emf_multibackend_ops.rs:243` | - |  |
| `f32_4_list` | 1 | `crates/asset-production-vibe/src/emf_multibackend_ops.rs:276` | - |  |
| `f64_3_list` | 1 | `crates/asset-production-vibe/src/emf_multibackend_ops.rs:280` | - |  |
| `encode_rgba8_png` | 3 | `crates/asset-production-vibe/src/emf_multibackend_ops.rs:284` | - |  |
| `unit_box_mesh` | 2 | `crates/asset-production-vibe/src/emf_multibackend_ops.rs:296` | computational geometry |  |
| `impl AssetHost<'_>::synthesize_prospect_leaf_emf` | 2 | `crates/asset-production-vibe/src/emf_multibackend_ops.rs:331` | - | 1. `hypermedia.electromagnetics.synthesize_prospect_leaf_emf` |
| `impl AssetHost<'_>::fit_spectral_basis_jakob` | 2 | `crates/asset-production-vibe/src/emf_multibackend_ops.rs:396` | - | 2. `hypermedia.electromagnetics.fit_spectral_basis_jakob` |
| `impl AssetHost<'_>::verify_mueller_surface_sheaf` | 2 | `crates/asset-production-vibe/src/emf_multibackend_ops.rs:451` | - | 3. `hypermedia.electromagnetics.verify_mueller_surface_sheaf` |
| `impl AssetHost<'_>::project_observer_standpoint` | 2 | `crates/asset-production-vibe/src/emf_multibackend_ops.rs:555` | - | 4. `hypermedia.electromagnetics.project_observer_standpoint` |
| `impl AssetHost<'_>::solve_canopy_geometric_optical_emf` | 2 | `crates/asset-production-vibe/src/emf_multibackend_ops.rs:632` | numerics | 5. `hypermedia.electromagnetics.solve_canopy_geometric_optical_emf` |
| `impl AssetHost<'_>::evaluate_rf_vegetation_attenuation` | 2 | `crates/asset-production-vibe/src/emf_multibackend_ops.rs:698` | - | 6. `hypermedia.electromagnetics.evaluate_rf_vegetation_attenuation` |
| `impl AssetHost<'_>::bind_emf_material_10d` | 2 | `crates/asset-production-vibe/src/emf_multibackend_ops.rs:755` | - | 7. `hypermedia.surface.bind_emf_material_10d` |
| `impl AssetHost<'_>::synthesize_sggx_microflake_field` | 2 | `crates/asset-production-vibe/src/emf_multibackend_ops.rs:875` | - | 8. `hypermedia.surface.synthesize_sggx_microflake_field` |
| `impl AssetHost<'_>::transcode_standpoint_compressed_atlas` | 2 | `crates/asset-production-vibe/src/emf_multibackend_ops.rs:960` | - | 9. `hypermedia.surface.transcode_standpoint_compressed_atlas` |
| `impl AssetHost<'_>::pack_plane_split_blocks` | 2 | `crates/asset-production-vibe/src/emf_multibackend_ops.rs:1105` | - | 10. `hypermedia.surface.pack_plane_split_blocks` |
| `impl AssetHost<'_>::compile_two_tier_forest_assembly` | 2 | `crates/asset-production-vibe/src/emf_multibackend_ops.rs:1167` | - | 11. `hypermedia.manifold.compile_two_tier_forest_assembly` |
| `impl AssetHost<'_>::upgrade_legacy_rgba_10d_to_emf` | 2 | `crates/asset-production-vibe/src/emf_multibackend_ops.rs:1318` | - | 12. `hypermedia.manifold.upgrade_legacy_rgba_10d_to_emf` |
| `impl AssetHost<'_>::pack_bayer_horizon_tiles` | 2 | `crates/asset-production-vibe/src/emf_multibackend_ops.rs:1383` | - | 13. `hypermedia.geodesy.pack_bayer_horizon_tiles` |
| `impl AssetHost<'_>::build_canopy_shadow_pyramid` | 2 | `crates/asset-production-vibe/src/emf_multibackend_ops.rs:1502` | - | 14. `hypermedia.geodesy.build_canopy_shadow_pyramid` |
| `impl AssetHost<'_>::couple_ecophysiology_to_emf_override` | 2 | `crates/asset-production-vibe/src/emf_multibackend_ops.rs:1627` | - | 15. `qualia.biosphere.couple_ecophysiology_to_emf_override` |
| `impl AssetHost<'_>::simulate_lidar_waveform_from_emf` | 2 | `crates/asset-production-vibe/src/emf_multibackend_ops.rs:1724` | physics | 16. `qualia.biosphere.simulate_lidar_waveform_from_emf` |
| `impl AssetHost<'_>::audit_stand_biodiversity_allometry` | 2 | `crates/asset-production-vibe/src/emf_multibackend_ops.rs:1819` | - | 17. `qualia.biosphere.audit_stand_biodiversity_allometry` |
| `impl AssetHost<'_>::verify_multi_backend_shader_bundle` | 2 | `crates/asset-production-vibe/src/emf_multibackend_ops.rs:1944` | 3d | 18. `hypermedia.radiance.verify_multi_backend_shader_bundle` |
| `impl AssetHost<'_>::seal_multi_tier_hmc_embodiment` | 2 | `crates/asset-production-vibe/src/emf_multibackend_ops.rs:2106` | - | 19. `qualia.container.seal_multi_tier_hmc_embodiment` |
| `impl AssetHost<'_>::render_multimodal_standpoint_sheet` | 2 | `crates/asset-production-vibe/src/emf_multibackend_ops.rs:2215` | - | 20. `hypermedia.radiance.render_multimodal_standpoint_sheet` |
| `impl AssetHost<'_>::audit_zero_heap_sentinel_budget` | 2 | `crates/asset-production-vibe/src/emf_multibackend_ops.rs:2329` | - | 21. `qualia.container.audit_zero_heap_sentinel_budget` |
| `test_host` | 2 | `crates/asset-production-vibe/src/emf_multibackend_ops.rs:2410` | - |  |
| `vis_only_rejects_non_visible_standpoints_fail_closed` | 0 | `crates/asset-production-vibe/src/emf_multibackend_ops.rs:2421` | - |  |
| `transcode_standpoint_compressed_atlas_achieves_high_psnr` | 0 | `crates/asset-production-vibe/src/emf_multibackend_ops.rs:2459` | - |  |
| `end_to_end_wave3b_morphisms_invoke_cleanly` | 0 | `crates/asset-production-vibe/src/emf_multibackend_ops.rs:2486` | - |  |
| `produce_vertebrate_emf_qac_vibe_bundle` | 4 | `crates/asset-production-vibe/src/emf_qac_anatomy_bridge.rs:70` | - | Produce, round-trip verify, and admit a vertebrate EMF v4 + QAC v1 bundle into `AssetHost`, |
| `produce_botanical_emf_qac_vibe_bundle` | 4 | `crates/asset-production-vibe/src/emf_qac_anatomy_bridge.rs:125` | - | Produce, round-trip verify, and admit a botanical FSPM metamer EMF v4 + QAC v1 bundle into |
| `f` | 2 | `crates/asset-production-vibe/src/emf_qac_anatomy_bridge/emf_v4_envelope.rs:19` | - |  |
| `blk` | 3 | `crates/asset-production-vibe/src/emf_qac_anatomy_bridge/emf_v4_envelope.rs:27` | - |  |
| `assemble_emf_v4_container` | 16 | `crates/asset-production-vibe/src/emf_qac_anatomy_bridge/emf_v4_envelope.rs:38` | 3d, semantics |  |
| `sha256_hex` | 1 | `crates/asset-production-vibe/src/emf_qac_anatomy_bridge/emf_v4_envelope.rs:380` | - |  |
| `impl DomainRegistry for EmfV4AnatomyRegistry::rules` | 3 | `crates/asset-production-vibe/src/emf_qac_anatomy_bridge/emf_v4_producer.rs:48` | - |  |
| `impl DomainRegistry for EmfV4AnatomyRegistry::descriptor_target_schema` | 2 | `crates/asset-production-vibe/src/emf_qac_anatomy_bridge/emf_v4_producer.rs:52` | - |  |
| `impl DomainRegistry for EmfV4AnatomyRegistry::validate_block` | 3 | `crates/asset-production-vibe/src/emf_qac_anatomy_bridge/emf_v4_producer.rs:56` | - |  |
| `impl DomainRegistry for EmfV4AnatomyRegistry::validate_grid_frame` | 3 | `crates/asset-production-vibe/src/emf_qac_anatomy_bridge/emf_v4_producer.rs:64` | - |  |
| `impl DomainRegistry for EmfV4AnatomyRegistry::validate_spatial_entry` | 4 | `crates/asset-production-vibe/src/emf_qac_anatomy_bridge/emf_v4_producer.rs:72` | - |  |
| `impl DomainRegistry for EmfV4AnatomyRegistry::validate_units` | 3 | `crates/asset-production-vibe/src/emf_qac_anatomy_bridge/emf_v4_producer.rs:81` | - |  |
| `encode_instantaneous_e_b_record` | 7 | `crates/asset-production-vibe/src/emf_qac_anatomy_bridge/emf_v4_producer.rs:108` | - | Encode one 128-byte Mode `0x0100` (`instantaneous_E_B_v1`) record. |
| `encode_polarimetric_ray_record` | 7 | `crates/asset-production-vibe/src/emf_qac_anatomy_bridge/emf_v4_producer.rs:143` | 3d | Encode one 128-byte Mode `0x0101` (`polarimetric_ray_v1`) record. |
| `sampled_spectrum_stride` | 1 | `crates/asset-production-vibe/src/emf_qac_anatomy_bridge/emf_v4_producer.rs:174` | - | Compute the 64-byte aligned stride for Mode `0x0103` (`sampled_spectrum_v1`) with `bin_count` f64 bins. |
| `encode_sampled_spectrum_record` | 5 | `crates/asset-production-vibe/src/emf_qac_anatomy_bridge/emf_v4_producer.rs:179` | - | Encode one Mode `0x0103` (`sampled_spectrum_v1`) record with explicit trailing zero padding. |
| `encode_bioelectric_dipole_record` | 10 | `crates/asset-production-vibe/src/emf_qac_anatomy_bridge/emf_v4_producer.rs:206` | - | Encode one 128-byte Mode `0x0107` (`bioelectric_dipole_v1`) record with sealed CRC-32C at `124..128`. |
| `produce_vertebrate_emf_v4` | 3 | `crates/asset-production-vibe/src/emf_qac_anatomy_bridge/emf_v4_producer.rs:244` | - | Produce deterministic canonical EMF v4 (`0x0100, 0x0101, 0x0103, 0x0107`) and companion |
| `produce_botanical_emf_v4` | 3 | `crates/asset-production-vibe/src/emf_qac_anatomy_bridge/emf_v4_producer.rs:412` | - | Produce deterministic canonical EMF v4 (`0x0100, 0x0101, 0x0103, 0x0107`) and companion |
| `inspect_and_verify_emf_v4_bundle` | 1 | `crates/asset-production-vibe/src/emf_qac_anatomy_bridge/inspection.rs:73` | - | Inspect and verify both the canonical 4-mode EMF v4 container (`0x0100, 0x0101, 0x0103, 0x0107`) |
| `inspect_and_verify_qac_v1_bundle` | 1 | `crates/asset-production-vibe/src/emf_qac_anatomy_bridge/inspection.rs:264` | - | Inspect and verify both the canonical 4-mode QAC v1 container (`0x0100, 0x0101, 0x0102, 0x0104`) |
| `emf_inspection_to_vibe_value` | 1 | `crates/asset-production-vibe/src/emf_qac_anatomy_bridge/inspection.rs:457` | - | Convert an `EmfV4InspectionReport` into a deterministic `vibe::Value::Record`. |
| `qac_inspection_to_vibe_value` | 1 | `crates/asset-production-vibe/src/emf_qac_anatomy_bridge/inspection.rs:519` | - | Convert a `QacV1InspectionReport` into a deterministic `vibe::Value::Record`. |
| `u64_field` | 2 | `crates/asset-production-vibe/src/emf_qac_anatomy_bridge/inspection.rs:586` | - |  |
| `utf8_field` | 2 | `crates/asset-production-vibe/src/emf_qac_anatomy_bridge/inspection.rs:594` | - |  |
| `f` | 2 | `crates/asset-production-vibe/src/emf_qac_anatomy_bridge/qac_v1_envelope.rs:14` | - |  |
| `blk` | 3 | `crates/asset-production-vibe/src/emf_qac_anatomy_bridge/qac_v1_envelope.rs:22` | - |  |
| `assemble_canonical_4mode_qac` | 15 | `crates/asset-production-vibe/src/emf_qac_anatomy_bridge/qac_v1_envelope.rs:33` | numerics |  |
| `gcd` | 2 | `crates/asset-production-vibe/src/emf_qac_anatomy_bridge/qac_v1_envelope.rs:328` | - |  |
| `r` | 4 | `crates/asset-production-vibe/src/emf_qac_anatomy_bridge/qac_v1_producer.rs:47` | - |  |
| `impl DomainRegistry for QacV1CueRegistry::rules` | 3 | `crates/asset-production-vibe/src/emf_qac_anatomy_bridge/qac_v1_producer.rs:112` | - |  |
| `impl DomainRegistry for QacV1CueRegistry::descriptor_target_schema` | 2 | `crates/asset-production-vibe/src/emf_qac_anatomy_bridge/qac_v1_producer.rs:126` | - |  |
| `impl DomainRegistry for QacV1CueRegistry::validate_block` | 3 | `crates/asset-production-vibe/src/emf_qac_anatomy_bridge/qac_v1_producer.rs:133` | - |  |
| `u32_field` | 2 | `crates/asset-production-vibe/src/emf_qac_anatomy_bridge/qac_v1_producer.rs:241` | - |  |
| `f64_field` | 2 | `crates/asset-production-vibe/src/emf_qac_anatomy_bridge/qac_v1_producer.rs:246` | - |  |
| `utf8_field` | 2 | `crates/asset-production-vibe/src/emf_qac_anatomy_bridge/qac_v1_producer.rs:253` | - |  |
| `encode_hoa_order1_sn3d_frame` | 3 | `crates/asset-production-vibe/src/emf_qac_anatomy_bridge/qac_v1_producer.rs:282` | - | Encode one 16-byte Mode `0x0102` (`hoa_spatial_audio`, 1st-order ACN/SN3D `[W, Y, Z, X]`) frame. |
| `encode_modal_resonance_record` | 7 | `crates/asset-production-vibe/src/emf_qac_anatomy_bridge/qac_v1_producer.rs:298` | - | Encode one 32-byte Mode `0x0104` (`modal_resonance`) record per wire-freeze §5.5: |
| `produce_vertebrate_qac_v1` | 3 | `crates/asset-production-vibe/src/emf_qac_anatomy_bridge/qac_v1_producer.rs:321` | - | Produce deterministic QAC v1 containers (`0x0100, 0x0101, 0x0102, 0x0104`) from an |
| `produce_botanical_qac_v1` | 3 | `crates/asset-production-vibe/src/emf_qac_anatomy_bridge/qac_v1_producer.rs:393` | - | Produce deterministic QAC v1 containers (`0x0100, 0x0101, 0x0102, 0x0104`) from a |
| `assemble_qac_v1_bundles` | 9 | `crates/asset-production-vibe/src/emf_qac_anatomy_bridge/qac_v1_producer.rs:458` | - |  |
| `corpus_assertion_json` | 8 | `crates/asset-production-vibe/src/emf_qac_anatomy_bridge/rig_fixtures.rs:11` | semantics |  |
| `canonical_wallaby_rig_and_corpus` | 0 | `crates/asset-production-vibe/src/emf_qac_anatomy_bridge/rig_fixtures.rs:55` | - | Builds a canonical evidenced `SpeciesCorpus` and articulated `VertebrateAnatomicalRig` |
| `canonical_ghost_gum_metamer_rig_and_corpus` | 0 | `crates/asset-production-vibe/src/emf_qac_anatomy_bridge/rig_fixtures.rs:256` | - | Builds a canonical evidenced `SpeciesCorpus` and Murray-law `BotanicalMetamerRig` |
| `impl VertebrateSegmentKind::as_str` | 1 | `crates/asset-production-vibe/src/emf_qac_anatomy_bridge/rig_metamer.rs:33` | - |  |
| `impl ArticulatedVertebrateSegment::midpoint_m` | 1 | `crates/asset-production-vibe/src/emf_qac_anatomy_bridge/rig_metamer.rs:72` | - | Segment midpoint in local frame metres. |
| `impl ArticulatedVertebrateSegment::length_m` | 1 | `crates/asset-production-vibe/src/emf_qac_anatomy_bridge/rig_metamer.rs:81` | - | Segment length in metres. |
| `impl ArticulatedVertebrateSegment::unit_axis` | 1 | `crates/asset-production-vibe/src/emf_qac_anatomy_bridge/rig_metamer.rs:89` | - | Unit axis from proximal to distal joint. |
| `impl BioelectricSourceKind::as_str` | 1 | `crates/asset-production-vibe/src/emf_qac_anatomy_bridge/rig_metamer.rs:114` | - |  |
| `impl BotanicalMetamerKind::as_str` | 1 | `crates/asset-production-vibe/src/emf_qac_anatomy_bridge/rig_metamer.rs:193` | - |  |
| `impl BotanicalMetamerSegment::midpoint_m` | 1 | `crates/asset-production-vibe/src/emf_qac_anatomy_bridge/rig_metamer.rs:232` | - |  |
| `impl BotanicalMetamerSegment::length_m` | 1 | `crates/asset-production-vibe/src/emf_qac_anatomy_bridge/rig_metamer.rs:240` | - |  |
| `impl BotanicalMetamerSegment::unit_axis` | 1 | `crates/asset-production-vibe/src/emf_qac_anatomy_bridge/rig_metamer.rs:247` | - |  |
| `validate_spectral_wavelengths` | 1 | `crates/asset-production-vibe/src/emf_qac_anatomy_bridge/rig_metamer.rs:291` | - |  |
| `planck_spectral_radiance_w_sr_m3` | 2 | `crates/asset-production-vibe/src/emf_qac_anatomy_bridge/rig_metamer.rs:311` | - | Evaluates Planck spectral radiance $B_\lambda(\lambda, T)$ in $\text{W}\cdot\text{sr}^{-1}\cdot\text{m}^{-2}\cdot\text{m}^{-1}$. |
| `impl VertebrateAnatomicalRig::validate` | 2 | `crates/asset-production-vibe/src/emf_qac_anatomy_bridge/rig_metamer.rs:337` | - | Validates the articulated vertebrate rig against its backing `SpeciesCorpus`. |
| `impl BotanicalMetamerRig::validate` | 2 | `crates/asset-production-vibe/src/emf_qac_anatomy_bridge/rig_metamer.rs:576` | graph | Validates the botanical FSPM metamer rig against its `SpeciesCorpus`, |
| `vertebrate_emf_v4_and_qac_v1_double_produce_byte_and_digest_equality` | 0 | `crates/asset-production-vibe/src/emf_qac_anatomy_bridge/tests.rs:18` | - |  |
| `botanical_emf_v4_and_qac_v1_double_produce_byte_and_digest_equality` | 0 | `crates/asset-production-vibe/src/emf_qac_anatomy_bridge/tests.rs:64` | - |  |
| `round_trip_structural_and_semantic_inspection_and_vibe_adapter` | 0 | `crates/asset-production-vibe/src/emf_qac_anatomy_bridge/tests.rs:107` | semantics |  |
| `signed_zero_pcm_preservation_round_trip` | 0 | `crates/asset-production-vibe/src/emf_qac_anatomy_bridge/tests.rs:219` | - |  |
| `rejects_ellipsoid_placeholders_and_invalid_anatomical_or_botanical_inputs` | 0 | `crates/asset-production-vibe/src/emf_qac_anatomy_bridge/tests.rs:236` | - |  |
| `impl AssetHost<'_>::dispatch_qdnf_ilp_ebpf_and_os_services` | 2 | `crates/asset-production-vibe/src/fiduciary_instruments_and_sealing.rs:17` | - |  |
| `impl AssetHost<'_>::evaluate_personal_health_and_guardianship` | 2 | `crates/asset-production-vibe/src/fiduciary_instruments_and_sealing.rs:25` | - |  |
| `impl AssetHost<'_>::evaluate_semantic_instruments_and_tk_bc` | 2 | `crates/asset-production-vibe/src/fiduciary_instruments_and_sealing.rs:33` | semantics |  |
| `impl AssetHost<'_>::evaluate_nine_stage_lifecycle_and_abac` | 2 | `crates/asset-production-vibe/src/fiduciary_instruments_and_sealing.rs:40` | - |  |
| `impl AssetHost<'_>::seal_cardiac_m64_emf_and_work_graph` | 2 | `crates/asset-production-vibe/src/fiduciary_instruments_and_sealing.rs:47` | graph |  |
| `operation` | 1 | `crates/asset-production-vibe/src/fiduciary_instruments_and_sealing.rs:55` | - |  |
| `resource` | 3 | `crates/asset-production-vibe/src/fiduciary_instruments_and_sealing.rs:60` | - |  |
| `unsigned` | 1 | `crates/asset-production-vibe/src/fiduciary_instruments_and_sealing.rs:72` | - |  |
| `timestamp` | 1 | `crates/asset-production-vibe/src/fiduciary_instruments_and_sealing.rs:80` | - |  |
| `json` | 3 | `crates/asset-production-vibe/src/fiduciary_instruments_and_sealing.rs:85` | - |  |
| `charge` | 2 | `crates/asset-production-vibe/src/fiduciary_instruments_and_sealing.rs:87` | - |  |
| `from_json` | 1 | `crates/asset-production-vibe/src/fiduciary_instruments_and_sealing.rs:116` | - |  |
| `quin_value` | 1 | `crates/asset-production-vibe/src/fiduciary_instruments_and_sealing.rs:131` | - |  |
| `evaluate` | 3 | `crates/asset-production-vibe/src/fiduciary_instruments_and_sealing/cooperative.rs:33` | - |  |
| `core_row` | 2 | `crates/asset-production-vibe/src/fiduciary_instruments_and_sealing/cooperative.rs:46` | - |  |
| `seal` | 2 | `crates/asset-production-vibe/src/fiduciary_instruments_and_sealing/cooperative.rs:59` | - |  |
| `signed` | 1 | `crates/asset-production-vibe/src/fiduciary_instruments_and_sealing/cooperative.rs:67` | - |  |
| `bankers_round` | 2 | `crates/asset-production-vibe/src/fiduciary_instruments_and_sealing/cooperative.rs:75` | - |  |
| `validates_entry` | 1 | `crates/asset-production-vibe/src/fiduciary_instruments_and_sealing/cooperative.rs:86` | - |  |
| `ledger` | 2 | `crates/asset-production-vibe/src/fiduciary_instruments_and_sealing/cooperative.rs:102` | - |  |
| `stage_name` | 1 | `crates/asset-production-vibe/src/fiduciary_instruments_and_sealing/cooperative.rs:134` | - |  |
| `agency` | 2 | `crates/asset-production-vibe/src/fiduciary_instruments_and_sealing/cooperative.rs:142` | - |  |
| `harm` | 2 | `crates/asset-production-vibe/src/fiduciary_instruments_and_sealing/cooperative.rs:195` | - |  |
| `compile_stages` | 2 | `crates/asset-production-vibe/src/fiduciary_instruments_and_sealing/cooperative/lifecycle.rs:12` | - |  |
| `derive` | 2 | `crates/asset-production-vibe/src/fiduciary_instruments_and_sealing/cooperative/lifecycle.rs:36` | - |  |
| `transition` | 2 | `crates/asset-production-vibe/src/fiduciary_instruments_and_sealing/cooperative/lifecycle.rs:84` | - |  |
| `evaluate` | 3 | `crates/asset-production-vibe/src/fiduciary_instruments_and_sealing/instruments.rs:19` | - |  |
| `instrument` | 2 | `crates/asset-production-vibe/src/fiduciary_instruments_and_sealing/instruments.rs:33` | - |  |
| `row_receipt` | 2 | `crates/asset-production-vibe/src/fiduciary_instruments_and_sealing/instruments.rs:62` | - |  |
| `tk_bc` | 2 | `crates/asset-production-vibe/src/fiduciary_instruments_and_sealing/instruments.rs:71` | - |  |
| `bounded_list` | 2 | `crates/asset-production-vibe/src/fiduciary_instruments_and_sealing/instruments.rs:104` | - |  |
| `rpl` | 2 | `crates/asset-production-vibe/src/fiduciary_instruments_and_sealing/instruments.rs:112` | - |  |
| `limits` | 1 | `crates/asset-production-vibe/src/fiduciary_instruments_and_sealing/instruments/collectable.rs:15` | - |  |
| `build` | 2 | `crates/asset-production-vibe/src/fiduciary_instruments_and_sealing/instruments/collectable.rs:23` | - |  |
| `open` | 2 | `crates/asset-production-vibe/src/fiduciary_instruments_and_sealing/instruments/collectable.rs:70` | - |  |
| `inspect` | 2 | `crates/asset-production-vibe/src/fiduciary_instruments_and_sealing/instruments/collectable.rs:83` | - |  |
| `consent` | 2 | `crates/asset-production-vibe/src/fiduciary_instruments_and_sealing/instruments/policy.rs:21` | - |  |
| `graph` | 2 | `crates/asset-production-vibe/src/fiduciary_instruments_and_sealing/instruments/policy.rs:69` | graph |  |
| `steward` | 2 | `crates/asset-production-vibe/src/fiduciary_instruments_and_sealing/instruments/policy.rs:79` | - |  |
| `location_triggers` | 2 | `crates/asset-production-vibe/src/fiduciary_instruments_and_sealing/instruments/policy.rs:115` | - |  |
| `evaluate` | 3 | `crates/asset-production-vibe/src/fiduciary_instruments_and_sealing/personal_health.rs:23` | - |  |
| `bounded_number` | 3 | `crates/asset-production-vibe/src/fiduciary_instruments_and_sealing/personal_health.rs:35` | - |  |
| `explicit_time` | 1 | `crates/asset-production-vibe/src/fiduciary_instruments_and_sealing/personal_health.rs:43` | - |  |
| `fixture_id` | 1 | `crates/asset-production-vibe/src/fiduciary_instruments_and_sealing/personal_health.rs:47` | - |  |
| `identity_set` | 1 | `crates/asset-production-vibe/src/fiduciary_instruments_and_sealing/personal_health.rs:58` | - |  |
| `sleep_debt` | 2 | `crates/asset-production-vibe/src/fiduciary_instruments_and_sealing/personal_health.rs:70` | - |  |
| `clinical_claim` | 2 | `crates/asset-production-vibe/src/fiduciary_instruments_and_sealing/personal_health.rs:99` | - |  |
| `therapy_note` | 2 | `crates/asset-production-vibe/src/fiduciary_instruments_and_sealing/personal_health.rs:167` | - |  |
| `guardianship` | 2 | `crates/asset-production-vibe/src/fiduciary_instruments_and_sealing/personal_health.rs:195` | - |  |
| `supported_molecule` | 1 | `crates/asset-production-vibe/src/fiduciary_instruments_and_sealing/personal_health.rs:266` | - |  |
| `organic_descriptors` | 2 | `crates/asset-production-vibe/src/fiduciary_instruments_and_sealing/personal_health.rs:323` | - |  |
| `green_mass_metrics` | 1 | `crates/asset-production-vibe/src/fiduciary_instruments_and_sealing/personal_health.rs:353` | physics |  |
| `evaluate` | 3 | `crates/asset-production-vibe/src/fiduciary_instruments_and_sealing/sealer.rs:22` | - |  |
| `entity` | 1 | `crates/asset-production-vibe/src/fiduciary_instruments_and_sealing/sealer.rs:31` | - |  |
| `occupancy` | 2 | `crates/asset-production-vibe/src/fiduciary_instruments_and_sealing/sealer.rs:39` | - |  |
| `anchor_m64` | 2 | `crates/asset-production-vibe/src/fiduciary_instruments_and_sealing/sealer.rs:58` | semantics |  |
| `cardiac` | 2 | `crates/asset-production-vibe/src/fiduciary_instruments_and_sealing/sealer.rs:71` | - |  |
| `matter` | 3 | `crates/asset-production-vibe/src/fiduciary_instruments_and_sealing/sealer.rs:165` | - |  |
| `cardiac_dictionary` | 2 | `crates/asset-production-vibe/src/fiduciary_instruments_and_sealing/sealer/semantic.rs:28` | semantics |  |
| `attach_cardiac_dictionary` | 4 | `crates/asset-production-vibe/src/fiduciary_instruments_and_sealing/sealer/semantic.rs:53` | semantics |  |
| `aspects` | 6 | `crates/asset-production-vibe/src/fiduciary_instruments_and_sealing/sealer/semantic.rs:112` | semantics |  |
| `present` | 2 | `crates/asset-production-vibe/src/fiduciary_instruments_and_sealing/sealer/work.rs:9` | - |  |
| `evaluate` | 3 | `crates/asset-production-vibe/src/fiduciary_instruments_and_sealing/shared_services.rs:30` | - |  |
| `boolean` | 1 | `crates/asset-production-vibe/src/fiduciary_instruments_and_sealing/shared_services.rs:42` | - |  |
| `qdp_dns` | 2 | `crates/asset-production-vibe/src/fiduciary_instruments_and_sealing/shared_services.rs:49` | - |  |
| `digest` | 1 | `crates/asset-production-vibe/src/fiduciary_instruments_and_sealing/shared_services.rs:104` | - |  |
| `nibble` | 1 | `crates/asset-production-vibe/src/fiduciary_instruments_and_sealing/shared_services.rs:105` | - |  |
| `outcome` | 1 | `crates/asset-production-vibe/src/fiduciary_instruments_and_sealing/shared_services.rs:130` | - |  |
| `grant` | 1 | `crates/asset-production-vibe/src/fiduciary_instruments_and_sealing/shared_services.rs:139` | - |  |
| `contact_action` | 4 | `crates/asset-production-vibe/src/fiduciary_instruments_and_sealing/shared_services.rs:156` | - |  |
| `qdnf_contact` | 2 | `crates/asset-production-vibe/src/fiduciary_instruments_and_sealing/shared_services.rs:202` | - |  |
| `plane` | 1 | `crates/asset-production-vibe/src/fiduciary_instruments_and_sealing/shared_services.rs:234` | - |  |
| `identifier_fabric` | 1 | `crates/asset-production-vibe/src/fiduciary_instruments_and_sealing/shared_services.rs:244` | - |  |
| `identifier_referent` | 1 | `crates/asset-production-vibe/src/fiduciary_instruments_and_sealing/shared_services.rs:280` | - |  |
| `identifier_locator` | 1 | `crates/asset-production-vibe/src/fiduciary_instruments_and_sealing/shared_services.rs:295` | - |  |
| `impl IfdEntry::scalar` | 1 | `crates/asset-production-vibe/src/fiduciary_instruments_and_sealing/shared_services.rs:338` | - |  |
| `impl IfdEntry::extent` | 2 | `crates/asset-production-vibe/src/fiduciary_instruments_and_sealing/shared_services.rs:346` | - |  |
| `u16_at` | 2 | `crates/asset-production-vibe/src/fiduciary_instruments_and_sealing/shared_services.rs:363` | - |  |
| `u32_at` | 2 | `crates/asset-production-vibe/src/fiduciary_instruments_and_sealing/shared_services.rs:367` | - |  |
| `overlaps` | 2 | `crates/asset-production-vibe/src/fiduciary_instruments_and_sealing/shared_services.rs:371` | - |  |
| `geo_keys` | 2 | `crates/asset-production-vibe/src/fiduciary_instruments_and_sealing/shared_services.rs:375` | - |  |
| `raster_layout` | 1 | `crates/asset-production-vibe/src/fiduciary_instruments_and_sealing/shared_services.rs:406` | - |  |
| `geotiff_to_field` | 2 | `crates/asset-production-vibe/src/fiduciary_instruments_and_sealing/shared_services.rs:490` | - |  |
| `impl FloraPbrTextureDigests::has_any` | 1 | `crates/asset-production-vibe/src/flora_lod_textures.rs:38` | - |  |
| `impl FloraPbrTextureDigests::merge_missing_from` | 2 | `crates/asset-production-vibe/src/flora_lod_textures.rs:48` | - | Merge non-zero slots from `fallback` into `self` wherever `self` has `[0; 32]`. |
| `extract_flora_textures_from_10d` | 1 | `crates/asset-production-vibe/src/flora_lod_textures.rs:64` | - | Extract bark and foliage texture SHA-256 digests from a reference `<species>.10d` or `<species>-pbr.10d`. |
| `read_vertex_colors` | 2 | `crates/asset-production-vibe/src/flora_lod_textures.rs:127` | 3d |  |
| `classify_foliar_triangle` | 5 | `crates/asset-production-vibe/src/flora_lod_textures.rs:143` | - |  |
| `preserve_flora_lod_textures_10d` | 3 | `crates/asset-production-vibe/src/flora_lod_textures.rs:180` | 3d, semantics | Re-bind `bark-{albedo,normal,orm}` (`Submesh 0`) and `foliage-{albedo,normal,orm}` (`Submesh 1`) |
| `container_10d_missing_material_textures` | 1 | `crates/asset-production-vibe/src/flora_lod_textures.rs:483` | - | Return `true` if `bytes_10d` lacks a `Materials` section or every `MaterialRecord` has |
| `untextured_flora_lod_rebinds_dual_submesh_bark_and_foliage_digests` | 0 | `crates/asset-production-vibe/src/flora_lod_textures.rs:525` | - |  |
| `budget` | 2 | `crates/asset-production-vibe/src/formal_kernels_and_biophysics.rs:20` | - |  |
| `count_value` | 1 | `crates/asset-production-vibe/src/formal_kernels_and_biophysics.rs:32` | - |  |
| `impl Rule::parse` | 2 | `crates/asset-production-vibe/src/formal_kernels_and_biophysics/boolean_attractors.rs:46` | - |  |
| `impl Rule::changes` | 3 | `crates/asset-production-vibe/src/formal_kernels_and_biophysics/boolean_attractors.rs:81` | graph |  |
| `impl Workspace::new` | 0 | `crates/asset-production-vibe/src/formal_kernels_and_biophysics/boolean_attractors.rs:107` | - |  |
| `impl Workspace::solve` | 3 | `crates/asset-production-vibe/src/formal_kernels_and_biophysics/boolean_attractors.rs:117` | numerics |  |
| `impl Workspace::finish_forward` | 4 | `crates/asset-production-vibe/src/formal_kernels_and_biophysics/boolean_attractors.rs:168` | - |  |
| `impl Workspace::assign_reverse` | 4 | `crates/asset-production-vibe/src/formal_kernels_and_biophysics/boolean_attractors.rs:209` | - |  |
| `check_cancel` | 1 | `crates/asset-production-vibe/src/formal_kernels_and_biophysics/boolean_attractors.rs:246` | - |  |
| `impl AssetHost<'_>::solve_grn_epigenetic_morphogenesis` | 2 | `crates/asset-production-vibe/src/formal_kernels_and_biophysics/boolean_attractors.rs:255` | numerics |  |
| `impl AssetHost<'_>::solve_adaptive_optics_and_nonlinear_nlse` | 2 | `crates/asset-production-vibe/src/formal_kernels_and_biophysics/fourier_optics.rs:23` | numerics |  |
| `bounded` | 4 | `crates/asset-production-vibe/src/formal_kernels_and_biophysics/fourier_optics.rs:176` | - |  |
| `rotate` | 3 | `crates/asset-production-vibe/src/formal_kernels_and_biophysics/fourier_optics.rs:185` | - |  |
| `nonlinear_half_step` | 2 | `crates/asset-production-vibe/src/formal_kernels_and_biophysics/fourier_optics.rs:192` | - |  |
| `power` | 1 | `crates/asset-production-vibe/src/formal_kernels_and_biophysics/fourier_optics.rs:201` | - |  |
| `coherent_ratio` | 1 | `crates/asset-production-vibe/src/formal_kernels_and_biophysics/fourier_optics.rs:205` | - |  |
| `impl AssetHost<'_>::solve_linear_logic_world_grammar` | 2 | `crates/asset-production-vibe/src/formal_kernels_and_biophysics/grammar.rs:51` | numerics |  |
| `bounded_iri` | 1 | `crates/asset-production-vibe/src/formal_kernels_and_biophysics/grammar.rs:185` | semantics |  |
| `tokens` | 2 | `crates/asset-production-vibe/src/formal_kernels_and_biophysics/grammar.rs:194` | - |  |
| `includes` | 2 | `crates/asset-production-vibe/src/formal_kernels_and_biophysics/grammar.rs:207` | - |  |
| `search` | 8 | `crates/asset-production-vibe/src/formal_kernels_and_biophysics/grammar.rs:211` | graph |  |
| `slot` | 5 | `crates/asset-production-vibe/src/formal_kernels_and_biophysics/grammar.rs:268` | graph |  |
| `debit` | 2 | `crates/asset-production-vibe/src/formal_kernels_and_biophysics/grammar.rs:297` | - |  |
| `problem_identity` | 5 | `crates/asset-production-vibe/src/formal_kernels_and_biophysics/grammar.rs:304` | - |  |
| `impl AssetHost<'_>::solve_hodgkin_huxley_connectome_gtop` | 2 | `crates/asset-production-vibe/src/formal_kernels_and_biophysics/hodgkin_huxley.rs:29` | numerics |  |
| `impl ClassicalMembrane::initial_state` | 1 | `crates/asset-production-vibe/src/formal_kernels_and_biophysics/hodgkin_huxley.rs:124` | - |  |
| `impl ODEFunction for ClassicalMembrane::derivatives` | 3 | `crates/asset-production-vibe/src/formal_kernels_and_biophysics/hodgkin_huxley.rs:136` | - |  |
| `gate_rates` | 1 | `crates/asset-production-vibe/src/formal_kernels_and_biophysics/hodgkin_huxley.rs:155` | - |  |
| `exponential_ratio` | 1 | `crates/asset-production-vibe/src/formal_kernels_and_biophysics/hodgkin_huxley.rs:169` | - |  |
| `impl Activation::name` | 1 | `crates/asset-production-vibe/src/formal_kernels_and_biophysics/optics.rs:31` | - |  |
| `impl Activation::apply` | 2 | `crates/asset-production-vibe/src/formal_kernels_and_biophysics/optics.rs:39` | - |  |
| `impl Activation::derivative` | 2 | `crates/asset-production-vibe/src/formal_kernels_and_biophysics/optics.rs:51` | - |  |
| `impl AssetHost<'_>::compose_parametric_optics_crdc` | 2 | `crates/asset-production-vibe/src/formal_kernels_and_biophysics/optics.rs:70` | - |  |
| `finite` | 1 | `crates/asset-production-vibe/src/formal_kernels_and_biophysics/optics.rs:229` | - |  |
| `coefficient` | 1 | `crates/asset-production-vibe/src/formal_kernels_and_biophysics/optics.rs:237` | - |  |
| `numbers` | 1 | `crates/asset-production-vibe/src/formal_kernels_and_biophysics/optics.rs:246` | - |  |
| `floats` | 1 | `crates/asset-production-vibe/src/formal_kernels_and_biophysics/optics.rs:250` | - |  |
| `differentiate` | 5 | `crates/asset-production-vibe/src/formal_kernels_and_biophysics/optics.rs:254` | - |  |
| `problem_identity` | 5 | `crates/asset-production-vibe/src/formal_kernels_and_biophysics/optics.rs:316` | - |  |
| `impl AssetHost<'_>::couple_exergetic_port_hamiltonian_operad` | 2 | `crates/asset-production-vibe/src/formal_kernels_and_biophysics/port_hamiltonian.rs:39` | - |  |
| `simulate` | 7 | `crates/asset-production-vibe/src/formal_kernels_and_biophysics/port_hamiltonian.rs:215` | physics |  |
| `solve_into` | 3 | `crates/asset-production-vibe/src/formal_kernels_and_biophysics/port_hamiltonian.rs:277` | numerics |  |
| `exergy` | 2 | `crates/asset-production-vibe/src/formal_kernels_and_biophysics/port_hamiltonian.rs:299` | - |  |
| `problem_identity` | 5 | `crates/asset-production-vibe/src/formal_kernels_and_biophysics/port_hamiltonian.rs:312` | - |  |
| `impl Context::push` | 2 | `crates/asset-production-vibe/src/formal_kernels_and_biophysics/proof.rs:37` | - |  |
| `impl AssetHost<'_>::check_cic_dependent_proof_kernel` | 2 | `crates/asset-production-vibe/src/formal_kernels_and_biophysics/proof.rs:55` | - |  |
| `decode_term` | 2 | `crates/asset-production-vibe/src/formal_kernels_and_biophysics/proof.rs:136` | - |  |
| `impl Kernel::intern` | 2 | `crates/asset-production-vibe/src/formal_kernels_and_biophysics/proof.rs:181` | - |  |
| `impl Kernel::tick` | 2 | `crates/asset-production-vibe/src/formal_kernels_and_biophysics/proof.rs:190` | - |  |
| `impl Kernel::ensure_sort` | 4 | `crates/asset-production-vibe/src/formal_kernels_and_biophysics/proof.rs:198` | - |  |
| `impl Kernel::infer` | 4 | `crates/asset-production-vibe/src/formal_kernels_and_biophysics/proof.rs:207` | - |  |
| `impl Kernel::whnf` | 3 | `crates/asset-production-vibe/src/formal_kernels_and_biophysics/proof.rs:254` | - |  |
| `impl Kernel::convertible` | 4 | `crates/asset-production-vibe/src/formal_kernels_and_biophysics/proof.rs:271` | - |  |
| `impl Kernel::shift` | 5 | `crates/asset-production-vibe/src/formal_kernels_and_biophysics/proof.rs:288` | - |  |
| `impl Kernel::instantiate` | 5 | `crates/asset-production-vibe/src/formal_kernels_and_biophysics/proof.rs:317` | - |  |
| `problem_identity` | 3 | `crates/asset-production-vibe/src/formal_kernels_and_biophysics/proof.rs:352` | - |  |
| `impl Assignment::set` | 3 | `crates/asset-production-vibe/src/formal_kernels_and_biophysics/proposition.rs:38` | - |  |
| `impl AssetHost<'_>::solve_cdcl_smt_and_egraph_arena` | 2 | `crates/asset-production-vibe/src/formal_kernels_and_biophysics/proposition.rs:57` | numerics |  |
| `satisfied` | 2 | `crates/asset-production-vibe/src/formal_kernels_and_biophysics/proposition.rs:190` | - |  |
| `solve` | 2 | `crates/asset-production-vibe/src/formal_kernels_and_biophysics/proposition.rs:196` | numerics |  |
| `impl AssetHost<'_>::interpret_p64_sae_and_renyi_dp_federation` | 2 | `crates/asset-production-vibe/src/formal_kernels_and_biophysics/sae.rs:58` | - |  |
| `entry` | 2 | `crates/asset-production-vibe/src/formal_kernels_and_biophysics/sae.rs:242` | - |  |
| `matrix` | 3 | `crates/asset-production-vibe/src/formal_kernels_and_biophysics/sae.rs:249` | numerics |  |
| `audit` | 4 | `crates/asset-production-vibe/src/formal_kernels_and_biophysics/sae.rs:290` | numerics |  |
| `synthetic_sign` | 2 | `crates/asset-production-vibe/src/formal_kernels_and_biophysics/sae.rs:386` | - |  |
| `audit_identity` | 6 | `crates/asset-production-vibe/src/formal_kernels_and_biophysics/sae.rs:400` | - |  |
| `impl AssetHost<'_>::solve_cellular_sheaf_cohomology` | 2 | `crates/asset-production-vibe/src/formal_kernels_and_biophysics/sheaf.rs:43` | numerics |  |
| `check_model` | 4 | `crates/asset-production-vibe/src/formal_kernels_and_biophysics/sheaf.rs:267` | - |  |
| `matrix` | 3 | `crates/asset-production-vibe/src/formal_kernels_and_biophysics/sheaf.rs:297` | numerics |  |
| `scale` | 1 | `crates/asset-production-vibe/src/formal_kernels_and_biophysics/sheaf.rs:347` | numerics |  |
| `chain_residual` | 4 | `crates/asset-production-vibe/src/formal_kernels_and_biophysics/sheaf.rs:354` | - |  |
| `rank` | 4 | `crates/asset-production-vibe/src/formal_kernels_and_biophysics/sheaf.rs:375` | numerics |  |
| `apply` | 4 | `crates/asset-production-vibe/src/formal_kernels_and_biophysics/sheaf.rs:426` | numerics |  |
| `square_sum` | 1 | `crates/asset-production-vibe/src/formal_kernels_and_biophysics/sheaf.rs:444` | - |  |
| `digest_iri` | 1 | `crates/asset-production-vibe/src/formal_kernels_and_biophysics/sheaf.rs:453` | semantics |  |
| `impl AssetHost<'_>::solve_reaction_network` | 2 | `crates/asset-production-vibe/src/formal_kernels_and_biophysics/toy_models.rs:27` | numerics |  |
| `impl AssetHost<'_>::evaluate_bio_coherence` | 2 | `crates/asset-production-vibe/src/formal_kernels_and_biophysics/toy_models.rs:78` | - |  |
| `bounded` | 4 | `crates/asset-production-vibe/src/formal_kernels_and_biophysics/toy_models.rs:170` | - |  |
| `sampling` | 1 | `crates/asset-production-vibe/src/formal_kernels_and_biophysics/toy_models.rs:181` | - |  |
| `sample_grid` | 2 | `crates/asset-production-vibe/src/formal_kernels_and_biophysics/toy_models.rs:190` | - |  |
| `table_budget` | 3 | `crates/asset-production-vibe/src/formal_kernels_and_biophysics/toy_models.rs:195` | - |  |
| `trace` | 3 | `crates/asset-production-vibe/src/formal_kernels_and_biophysics/toy_models.rs:203` | - |  |
| `norm_squared` | 1 | `crates/asset-production-vibe/src/formal_kernels_and_biophysics/toy_models.rs:233` | - |  |
| `spin_channels` | 4 | `crates/asset-production-vibe/src/formal_kernels_and_biophysics/toy_models.rs:237` | - |  |
| `density_observables` | 1 | `crates/asset-production-vibe/src/formal_kernels_and_biophysics/toy_models.rs:252` | - |  |
| `receipt` | 3 | `crates/asset-production-vibe/src/formal_kernels_and_biophysics/toy_models.rs:267` | - |  |
| `impl Sea::bin` | 3 | `crates/asset-production-vibe/src/geodesy_ocean_spectrum.rs:40` | - |  |
| `impl AssetHost<'_>::synthesize_ocean_spectrum` | 2 | `crates/asset-production-vibe/src/geodesy_ocean_spectrum.rs:71` | - |  |
| `rotate` | 3 | `crates/asset-production-vibe/src/geodesy_ocean_spectrum.rs:260` | - |  |
| `bound` | 5 | `crates/asset-production-vibe/src/geodesy_ocean_spectrum.rs:264` | - |  |
| `grid_mesh` | 3 | `crates/asset-production-vibe/src/geodesy_ocean_spectrum.rs:277` | computational geometry |  |
| `impl Grid::point` | 2 | `crates/asset-production-vibe/src/geodesy_ocean_water.rs:32` | - |  |
| `impl Grid::sample` | 3 | `crates/asset-production-vibe/src/geodesy_ocean_water.rs:39` | - |  |
| `impl AssetHost<'_>::simulate_ocean_water` | 2 | `crates/asset-production-vibe/src/geodesy_ocean_water.rs:66` | physics |  |
| `spectrum` | 2 | `crates/asset-production-vibe/src/geodesy_ocean_water.rs:199` | - |  |
| `optics` | 1 | `crates/asset-production-vibe/src/geodesy_ocean_water.rs:233` | - |  |
| `optical_record` | 1 | `crates/asset-production-vibe/src/geodesy_ocean_water.rs:255` | - |  |
| `bathymetry` | 3 | `crates/asset-production-vibe/src/geodesy_ocean_water.rs:277` | - |  |
| `impulses` | 6 | `crates/asset-production-vibe/src/geodesy_ocean_water.rs:309` | - |  |
| `advance_ripples` | 5 | `crates/asset-production-vibe/src/geodesy_ocean_water.rs:360` | - |  |
| `shore_distances` | 2 | `crates/asset-production-vibe/src/geodesy_ocean_water.rs:404` | - |  |
| `clipped_surface` | 3 | `crates/asset-production-vibe/src/geodesy_ocean_water.rs:461` | - |  |
| `face_normal` | 2 | `crates/asset-production-vibe/src/geodesy_ocean_water.rs:589` | 3d |  |
| `pair` | 3 | `crates/asset-production-vibe/src/geodesy_ocean_water.rs:600` | - |  |
| `numbers` | 1 | `crates/asset-production-vibe/src/geodesy_ocean_water.rs:608` | - |  |
| `bound` | 5 | `crates/asset-production-vibe/src/geodesy_ocean_water.rs:612` | - |  |
| `heightfield_record` | 4 | `crates/asset-production-vibe/src/geodesy_ops.rs:18` | - | A square, metre-based heightfield record shared by sculpt, erosion and M64. |
| `parse_heightfield` | 1 | `crates/asset-production-vibe/src/geodesy_ops.rs:30` | - |  |
| `parse_brush_strokes` | 1 | `crates/asset-production-vibe/src/geodesy_ops.rs:63` | - |  |
| `sculpt_tile` | 5 | `crates/asset-production-vibe/src/geodesy_ops.rs:140` | - |  |
| `self_verify_m64` | 3 | `crates/asset-production-vibe/src/geodesy_ops.rs:182` | - |  |
| `fill_occupancy_brick` | 6 | `crates/asset-production-vibe/src/geodesy_ops.rs:224` | - |  |
| `first_class_strata_column` | 3 | `crates/asset-production-vibe/src/geodesy_ops.rs:284` | physics | First-class 6-layer STRATA column: sculpted elevation plus slope hydrology |
| `f32_to_f16` | 1 | `crates/asset-production-vibe/src/geodesy_ops.rs:312` | - |  |
| `impl AssetHost<'_>::geodesy_op` | 3 | `crates/asset-production-vibe/src/geodesy_ops.rs:335` | - |  |
| `impl AssetHost<'_>::sculpt_terrain` | 2 | `crates/asset-production-vibe/src/geodesy_ops.rs:358` | - |  |
| `impl AssetHost<'_>::compile_m64` | 2 | `crates/asset-production-vibe/src/geodesy_ops.rs:476` | - |  |
| `impl AssetHost<'_>::compile_domain_authentic_m64` | 7 | `crates/asset-production-vibe/src/geodesy_ops.rs:630` | - |  |
| `impl AssetHost<'_>::compile_heightfield_m64` | 6 | `crates/asset-production-vibe/src/geodesy_ops.rs:755` | - | Seal the retained field via QualiaDB's checked georaster profile. Samples |
| `impl AssetHost<'_>::compile_m64_strata` | 6 | `crates/asset-production-vibe/src/geodesy_ops.rs:782` | - |  |
| `impl AssetHost<'_>::compile_m64_occupancy` | 6 | `crates/asset-production-vibe/src/geodesy_ops.rs:841` | - |  |
| `impl AssetHost<'_>::verify_m64` | 2 | `crates/asset-production-vibe/src/geodesy_ops.rs:931` | - |  |
| `make_test_host` | 3 | `crates/asset-production-vibe/src/geodesy_ops.rs:1027` | - |  |
| `encoded_bytes` | 2 | `crates/asset-production-vibe/src/geodesy_ops.rs:1041` | - |  |
| `parse_m64` | 1 | `crates/asset-production-vibe/src/geodesy_ops.rs:1051` | - |  |
| `sculpt_erosion_and_m64_share_physical_samples` | 0 | `crates/asset-production-vibe/src/geodesy_ops.rs:1062` | - |  |
| `compile_m64_strata_default_and_e64_magic_alias_round_trip` | 0 | `crates/asset-production-vibe/src/geodesy_ops.rs:1101` | - |  |
| `compile_m64_holo_occupancy_omits_record_crc` | 0 | `crates/asset-production-vibe/src/geodesy_ops.rs:1154` | - |  |
| `geodesy_strata_holo_kriging_e64_objects` | 0 | `crates/asset-production-vibe/src/geodesy_ops.rs:1233` | - |  |
| `compile_m64_point_occupancy_omits_record_crc` | 0 | `crates/asset-production-vibe/src/geodesy_ops.rs:1402` | - |  |
| `strip_occupancy_bao_keep_dir_crc` | 1 | `crates/asset-production-vibe/src/geodesy_ops.rs:1453` | - |  |
| `impl Grid::cell_index` | 4 | `crates/asset-production-vibe/src/geodesy_volumetric_cloud.rs:27` | - |  |
| `impl Grid::sample` | 3 | `crates/asset-production-vibe/src/geodesy_volumetric_cloud.rs:31` | - |  |
| `impl AssetHost<'_>::synthesize_volumetric_cloud` | 2 | `crates/asset-production-vibe/src/geodesy_volumetric_cloud.rs:85` | - |  |
| `impl Cloud::from_args` | 1 | `crates/asset-production-vibe/src/geodesy_volumetric_cloud.rs:194` | - |  |
| `impl Lighting::from_args` | 1 | `crates/asset-production-vibe/src/geodesy_volumetric_cloud.rs:249` | - |  |
| `grid` | 1 | `crates/asset-production-vibe/src/geodesy_volumetric_cloud.rs:289` | - |  |
| `generate_density` | 1 | `crates/asset-production-vibe/src/geodesy_volumetric_cloud.rs:325` | - |  |
| `worley` | 2 | `crates/asset-production-vibe/src/geodesy_volumetric_cloud.rs:382` | - |  |
| `mix` | 1 | `crates/asset-production-vibe/src/geodesy_volumetric_cloud.rs:408` | - |  |
| `render_preview` | 3 | `crates/asset-production-vibe/src/geodesy_volumetric_cloud.rs:414` | 3d |  |
| `shadow_transmittance` | 4 | `crates/asset-production-vibe/src/geodesy_volumetric_cloud.rs:456` | 3d |  |
| `hg_phase` | 2 | `crates/asset-production-vibe/src/geodesy_volumetric_cloud.rs:478` | - |  |
| `phase_lut` | 1 | `crates/asset-production-vibe/src/geodesy_volumetric_cloud.rs:483` | - |  |
| `smooth_step` | 3 | `crates/asset-production-vibe/src/geodesy_volumetric_cloud.rs:503` | - |  |
| `lerp` | 3 | `crates/asset-production-vibe/src/geodesy_volumetric_cloud.rs:508` | - |  |
| `checked_vector` | 4 | `crates/asset-production-vibe/src/geodesy_volumetric_cloud.rs:512` | - |  |
| `number` | 5 | `crates/asset-production-vibe/src/geodesy_volumetric_cloud.rs:525` | - |  |
| `numbers` | 1 | `crates/asset-production-vibe/src/geodesy_volumetric_cloud.rs:536` | - |  |
| `impl AssetHost<'_>::geometry` | 3 | `crates/asset-production-vibe/src/geometry.rs:7` | - |  |
| `impl AssetHost<'_>::profile` | 2 | `crates/asset-production-vibe/src/geometry.rs:333` | - |  |
| `impl AssetHost<'_>::store_profile` | 2 | `crates/asset-production-vibe/src/geometry.rs:339` | - |  |
| `impl AssetHost<'_>::mesh_budget` | 3 | `crates/asset-production-vibe/src/geometry.rs:358` | computational geometry |  |
| `impl AssetHost<'_>::store_mesh` | 3 | `crates/asset-production-vibe/src/geometry.rs:364` | computational geometry |  |
| `reverse_inverted_solid` | 2 | `crates/asset-production-vibe/src/geometry.rs:401` | - |  |
| `append_extrusion_caps` | 3 | `crates/asset-production-vibe/src/geometry.rs:418` | - |  |
| `points2` | 2 | `crates/asset-production-vibe/src/geometry.rs:440` | - |  |
| `points3` | 2 | `crates/asset-production-vibe/src/geometry.rs:451` | - |  |
| `bounds2` | 1 | `crates/asset-production-vibe/src/geometry.rs:467` | - |  |
| `convex` | 1 | `crates/asset-production-vibe/src/geometry.rs:479` | - |  |
| `color` | 1 | `crates/asset-production-vibe/src/geometry.rs:497` | - |  |
| `convex_caps_use_only_boundary_vertices_and_close_both_windings` | 0 | `crates/asset-production-vibe/src/geometry.rs:515` | - |  |
| `bounded` | 4 | `crates/asset-production-vibe/src/geoscience_and_biosphere.rs:25` | - |  |
| `lattice` | 3 | `crates/asset-production-vibe/src/geoscience_and_biosphere.rs:34` | - |  |
| `receipt` | 3 | `crates/asset-production-vibe/src/geoscience_and_biosphere.rs:40` | - |  |
| `profile_result` | 5 | `crates/asset-production-vibe/src/geoscience_and_biosphere.rs:58` | - |  |
| `impl AssetHost<'_>::step_fire_and_soil_coupled` | 2 | `crates/asset-production-vibe/src/geoscience_and_biosphere/ecology.rs:22` | - |  |
| `impl AssetHost<'_>::solve_elastic_fwi_adjoint_tomography` | 2 | `crates/asset-production-vibe/src/geoscience_and_biosphere/fwi.rs:31` | numerics |  |
| `numbers` | 5 | `crates/asset-production-vibe/src/geoscience_and_biosphere/fwi.rs:235` | - |  |
| `pressure_coeff` | 2 | `crates/asset-production-vibe/src/geoscience_and_biosphere/fwi.rs:257` | - |  |
| `shot_scratch` | 1 | `crates/asset-production-vibe/src/geoscience_and_biosphere/fwi.rs:266` | - |  |
| `forward` | 4 | `crates/asset-production-vibe/src/geoscience_and_biosphere/fwi.rs:270` | - |  |
| `adjoint` | 4 | `crates/asset-production-vibe/src/geoscience_and_biosphere/fwi.rs:317` | - |  |
| `impl AssetHost<'_>::ingest_gis_corpus` | 2 | `crates/asset-production-vibe/src/geoscience_and_biosphere/gis.rs:21` | - |  |
| `resource` | 2 | `crates/asset-production-vibe/src/geoscience_and_biosphere/gis.rs:103` | - |  |
| `zarr` | 4 | `crates/asset-production-vibe/src/geoscience_and_biosphere/gis.rs:117` | - |  |
| `epsg` | 1 | `crates/asset-production-vibe/src/geoscience_and_biosphere/gis.rs:156` | - |  |
| `epsg_iri` | 1 | `crates/asset-production-vibe/src/geoscience_and_biosphere/gis.rs:164` | semantics |  |
| `same_raster_crs` | 3 | `crates/asset-production-vibe/src/geoscience_and_biosphere/gis.rs:168` | - |  |
| `impl TiffEntry::scalar` | 1 | `crates/asset-production-vibe/src/geoscience_and_biosphere/gis.rs:185` | - |  |
| `impl TiffEntry::span` | 3 | `crates/asset-production-vibe/src/geoscience_and_biosphere/gis.rs:199` | - |  |
| `tiff_entries` | 1 | `crates/asset-production-vibe/src/geoscience_and_biosphere/gis.rs:209` | - |  |
| `tiff_epsg` | 2 | `crates/asset-production-vibe/src/geoscience_and_biosphere/gis.rs:263` | - |  |
| `geotiff` | 4 | `crates/asset-production-vibe/src/geoscience_and_biosphere/gis.rs:311` | - |  |
| `netcdf` | 4 | `crates/asset-production-vibe/src/geoscience_and_biosphere/gis.rs:415` | - |  |
| `las` | 4 | `crates/asset-production-vibe/src/geoscience_and_biosphere/gis.rs:441` | - |  |
| `project` | 3 | `crates/asset-production-vibe/src/geoscience_and_biosphere/gis.rs:540` | - |  |
| `values` | 1 | `crates/asset-production-vibe/src/geoscience_and_biosphere/gis.rs:565` | - |  |
| `impl Covariance::diagonal` | 1 | `crates/asset-production-vibe/src/geoscience_and_biosphere/kriging.rs:34` | - |  |
| `impl Covariance::evaluate` | 3 | `crates/asset-production-vibe/src/geoscience_and_biosphere/kriging.rs:38` | - |  |
| `impl AssetHost<'_>::krige_subsurface_strata_m64` | 2 | `crates/asset-production-vibe/src/geoscience_and_biosphere/kriging.rs:75` | - |  |
| `parse_grid` | 1 | `crates/asset-production-vibe/src/geoscience_and_biosphere/kriging.rs:258` | - |  |
| `factor` | 2 | `crates/asset-production-vibe/src/geoscience_and_biosphere/kriging.rs:294` | - |  |
| `solve_cholesky` | 2 | `crates/asset-production-vibe/src/geoscience_and_biosphere/kriging.rs:318` | numerics |  |
| `seal_horizon` | 4 | `crates/asset-production-vibe/src/geoscience_and_biosphere/kriging.rs:333` | - |  |
| `bounded` | 4 | `crates/asset-production-vibe/src/geoscience_and_biosphere/kriging.rs:428` | - |  |
| `values` | 1 | `crates/asset-production-vibe/src/geoscience_and_biosphere/kriging.rs:436` | - |  |
| `impl AssetHost<'_>::simulate_immunology_wound_and_seir_network` | 2 | `crates/asset-production-vibe/src/geoscience_and_biosphere/native_tissue_compartment_receipt.rs:23` | physics |  |
| `impl ArchiveRow::values` | 1 | `crates/asset-production-vibe/src/geoscience_and_biosphere/native_tissue_compartment_receipt.rs:62` | - |  |
| `impl Archive::fixture` | 0 | `crates/asset-production-vibe/src/geoscience_and_biosphere/native_tissue_compartment_receipt.rs:77` | - |  |
| `impl Archive::read` | 1 | `crates/asset-production-vibe/src/geoscience_and_biosphere/native_tissue_compartment_receipt.rs:102` | - |  |
| `impl Archive::verify` | 2 | `crates/asset-production-vibe/src/geoscience_and_biosphere/native_tissue_compartment_receipt.rs:140` | - |  |
| `impl Archive::matrix_check` | 1 | `crates/asset-production-vibe/src/geoscience_and_biosphere/native_tissue_compartment_receipt.rs:231` | numerics |  |
| `step_fixture` | 2 | `crates/asset-production-vibe/src/geoscience_and_biosphere/native_tissue_compartment_receipt.rs:249` | - |  |
| `impl CheckedReceipt::new` | 2 | `crates/asset-production-vibe/src/geoscience_and_biosphere/native_tissue_compartment_receipt.rs:333` | - |  |
| `impl CheckedReceipt::metric` | 3 | `crates/asset-production-vibe/src/geoscience_and_biosphere/native_tissue_compartment_receipt.rs:350` | - |  |
| `impl CheckedReceipt::number` | 4 | `crates/asset-production-vibe/src/geoscience_and_biosphere/native_tissue_compartment_receipt.rs:355` | - |  |
| `impl CheckedReceipt::seal` | 2 | `crates/asset-production-vibe/src/geoscience_and_biosphere/native_tissue_compartment_receipt.rs:371` | - |  |
| `finish` | 5 | `crates/asset-production-vibe/src/geoscience_and_biosphere/native_tissue_compartment_receipt.rs:402` | - |  |
| `impl AssetHost<'_>::step_funga_microbial_trophic_coupling` | 2 | `crates/asset-production-vibe/src/geoscience_and_biosphere/native_trophic_receipt.rs:39` | - |  |
| `columns` | 1 | `crates/asset-production-vibe/src/geoscience_and_biosphere/native_trophic_receipt.rs:158` | - |  |
| `flux_graph` | 2 | `crates/asset-production-vibe/src/geoscience_and_biosphere/native_trophic_receipt.rs:169` | graph |  |
| `impl AssetHost<'_>::solve_glaciology_and_permafrost` | 2 | `crates/asset-production-vibe/src/geoscience_and_biosphere/profiles.rs:16` | numerics |  |
| `impl AssetHost<'_>::solve_limnology_estuarine_biogeochemistry` | 2 | `crates/asset-production-vibe/src/geoscience_and_biosphere/profiles.rs:24` | numerics |  |
| `impl AssetHost<'_>::solve_geotechnical_slope_and_tunnel` | 2 | `crates/asset-production-vibe/src/geoscience_and_biosphere/profiles.rs:124` | numerics |  |
| `axis` | 4 | `crates/asset-production-vibe/src/geoscience_and_biosphere/profiles.rs:136` | - |  |
| `stefan` | 2 | `crates/asset-production-vibe/src/geoscience_and_biosphere/profiles.rs:151` | - |  |
| `shallow_ice` | 2 | `crates/asset-production-vibe/src/geoscience_and_biosphere/profiles.rs:225` | - |  |
| `peck` | 2 | `crates/asset-production-vibe/src/geoscience_and_biosphere/profiles.rs:286` | - |  |
| `bishop` | 2 | `crates/asset-production-vibe/src/geoscience_and_biosphere/profiles.rs:335` | - |  |
| `impl AssetHost<'_>::trace_rf_multipath_and_radar` | 2 | `crates/asset-production-vibe/src/geoscience_and_biosphere/rf_classroom.rs:28` | - |  |
| `impl AssetHost<'_>::reconstruct_sar_isar_tomography` | 2 | `crates/asset-production-vibe/src/geoscience_and_biosphere/rf_classroom.rs:189` | - |  |
| `image_sources` | 0 | `crates/asset-production-vibe/src/geoscience_and_biosphere/rf_classroom.rs:406` | - |  |
| `impl AssetHost<'_>::step_funga_and_trophic_web` | 2 | `crates/asset-production-vibe/src/geoscience_and_biosphere/trophic.rs:36` | - |  |
| `pools` | 1 | `crates/asset-production-vibe/src/geoscience_and_biosphere/trophic.rs:182` | graph |  |
| `totals` | 1 | `crates/asset-production-vibe/src/geoscience_and_biosphere/trophic.rs:190` | - |  |
| `flux_graph` | 3 | `crates/asset-production-vibe/src/geoscience_and_biosphere/trophic.rs:197` | graph |  |
| `impl AssetHost<'_>::simulate_seismology_and_tsunami_coupling` | 2 | `crates/asset-production-vibe/src/geoscience_and_biosphere/tsunami.rs:16` | physics |  |
| `raster` | 5 | `crates/asset-production-vibe/src/geoscience_and_biosphere/tsunami.rs:153` | - |  |
| `impl AssetHost<'_>::decode_zarr_v3_zip` | 2 | `crates/asset-production-vibe/src/geoscience_and_biosphere/zarr.rs:37` | - |  |
| `decode` | 3 | `crates/asset-production-vibe/src/geoscience_and_biosphere/zarr.rs:49` | - |  |
| `word` | 2 | `crates/asset-production-vibe/src/geoscience_and_biosphere/zarr.rs:147` | - |  |
| `u16_at` | 2 | `crates/asset-production-vibe/src/geoscience_and_biosphere/zarr.rs:155` | - |  |
| `u32_at` | 2 | `crates/asset-production-vibe/src/geoscience_and_biosphere/zarr.rs:159` | - |  |
| `members` | 3 | `crates/asset-production-vibe/src/geoscience_and_biosphere/zarr.rs:163` | - |  |
| `metadata` | 1 | `crates/asset-production-vibe/src/geoscience_and_biosphere/zarr.rs:253` | - |  |
| `sizes` | 1 | `crates/asset-production-vibe/src/geoscience_and_biosphere/zarr.rs:263` | - |  |
| `product` | 1 | `crates/asset-production-vibe/src/geoscience_and_biosphere/zarr.rs:279` | - |  |
| `little` | 1 | `crates/asset-production-vibe/src/geoscience_and_biosphere/zarr.rs:287` | - |  |
| `parse_array` | 1 | `crates/asset-production-vibe/src/geoscience_and_biosphere/zarr.rs:298` | - |  |
| `impl Array::samples` | 4 | `crates/asset-production-vibe/src/geoscience_and_biosphere/zarr.rs:393` | - |  |
| `impl Array::copy_chunk` | 5 | `crates/asset-production-vibe/src/geoscience_and_biosphere/zarr.rs:451` | - |  |
| `shard_lanes` | 3 | `crates/asset-production-vibe/src/geoscience_and_biosphere/zarr.rs:488` | - |  |
| `unravel` | 2 | `crates/asset-production-vibe/src/geoscience_and_biosphere/zarr.rs:531` | - |  |
| `dense_digest` | 3 | `crates/asset-production-vibe/src/geoscience_and_biosphere/zarr.rs:540` | - |  |
| `cancelled` | 1 | `crates/asset-production-vibe/src/geoscience_and_biosphere/zarr.rs:560` | - |  |
| `impl Default for FontMetrics::default` | 0 | `crates/asset-production-vibe/src/glyph/mod.rs:25` | - |  |
| `glyph_advance` | 1 | `crates/asset-production-vibe/src/glyph/mod.rs:54` | - | Proportional advance width in normalized em units (1.0 = em height). |
| `pair_kerning` | 2 | `crates/asset-production-vibe/src/glyph/mod.rs:117` | - | Pair kerning adjustment in normalized em units. |
| `impl SubpathBuilder<'a>::new` | 4 | `crates/asset-production-vibe/src/glyph/mod.rs:147` | - |  |
| `impl SubpathBuilder<'a>::pt` | 3 | `crates/asset-production-vibe/src/glyph/mod.rs:152` | - |  |
| `impl SubpathBuilder<'a>::stroke` | 2 | `crates/asset-production-vibe/src/glyph/mod.rs:156` | - |  |
| `impl SubpathBuilder<'a>::closed` | 2 | `crates/asset-production-vibe/src/glyph/mod.rs:169` | - |  |
| `char_to_svg_subpath` | 5 | `crates/asset-production-vibe/src/glyph/mod.rs:192` | - | Emits the clean vector strokes for `ch` into `out` as SVG path instructions `M ... L ...`. |
| `append_breaking_word` | 8 | `crates/asset-production-vibe/src/glyph/shaping_svg.rs:12` | - | Append `word` with per-character breaks so wrap width includes pair kerning. |
| `wrap_paragraph` | 4 | `crates/asset-production-vibe/src/glyph/shaping_svg.rs:38` | - | Greedy word-wrapping supporting manual newlines and bounded per-character breaking. |
| `shape_glyph_run` | 7 | `crates/asset-production-vibe/src/glyph/shaping_svg.rs:137` | - | Shapes, measures, and positions vector glyph runs into SVG path instructions. |
| `impl AssetHost<'_>::glyph_op` | 3 | `crates/asset-production-vibe/src/glyph/shaping_svg.rs:213` | semantics | Dispatches glyph operations admitted by the category-theoretic ontology. |
| `test_host` | 2 | `crates/asset-production-vibe/src/glyph/shaping_svg.rs:573` | - |  |
| `glyph_measure_bounds_kerning_and_wrap` | 0 | `crates/asset-production-vibe/src/glyph/shaping_svg.rs:584` | - |  |
| `glyph_project_svg_two_produces_match` | 0 | `crates/asset-production-vibe/src/glyph/shaping_svg.rs:627` | - |  |
| `glyph_rasterize_rgba_non_empty_and_two_produces_match` | 0 | `crates/asset-production-vibe/src/glyph/shaping_svg.rs:666` | 2d |  |
| `char_to_svg_subpath_ext` | 6 | `crates/asset-production-vibe/src/glyph/stroke_table.rs:5` | - |  |
| `opt_str` | 3 | `crates/asset-production-vibe/src/glyph_knuth_plass.rs:6` | - |  |
| `escape_xml` | 1 | `crates/asset-production-vibe/src/glyph_knuth_plass.rs:13` | - |  |
| `line_bidi_class` | 1 | `crates/asset-production-vibe/src/glyph_knuth_plass.rs:29` | - |  |
| `visual_reorder_line` | 2 | `crates/asset-production-vibe/src/glyph_knuth_plass.rs:47` | - | UAX #9 L2 visual order for a laid-out line. |
| `split_paragraphs` | 1 | `crates/asset-production-vibe/src/glyph_knuth_plass.rs:94` | - | `\r\n` is one paragraph break; `\n` and `\r` each start a new paragraph. |
| `paragraph_glyphs` | 2 | `crates/asset-production-vibe/src/glyph_knuth_plass.rs:122` | - | Shape `text` into composer glyphs, word/hyphen breakpoints, and hyphen-point count. |
| `lines_from_breaks` | 3 | `crates/asset-production-vibe/src/glyph_knuth_plass.rs:171` | - |  |
| `impl AssetHost<'_>::compose_knuth_plass_paragraph` | 2 | `crates/asset-production-vibe/src/glyph_knuth_plass.rs:197` | - | 131: `hypermedia.glyph.compose_knuth_plass_paragraph` |
| `test_host` | 2 | `crates/asset-production-vibe/src/glyph_knuth_plass.rs:317` | - |  |
| `compose_knuth_plass_paragraph_converges_and_two_produces_match` | 0 | `crates/asset-production-vibe/src/glyph_knuth_plass.rs:328` | - |  |
| `compose_knuth_plass_mixed_bidi_is_produce_safe` | 0 | `crates/asset-production-vibe/src/glyph_knuth_plass.rs:374` | - |  |
| `svg_text_lines` | 1 | `crates/asset-production-vibe/src/glyph_knuth_plass.rs:402` | - |  |
| `produce_svg` | 4 | `crates/asset-production-vibe/src/glyph_knuth_plass.rs:416` | - |  |
| `visual_reorder_line_i1_n1_an_matches_bidi_msdf` | 0 | `crates/asset-production-vibe/src/glyph_knuth_plass.rs:429` | - |  |
| `compose_knuth_plass_rtl_latin_n1_and_arabic_indic_produce` | 0 | `crates/asset-production-vibe/src/glyph_knuth_plass.rs:436` | - |  |
| `compose_knuth_plass_newline_splits_paragraphs` | 0 | `crates/asset-production-vibe/src/glyph_knuth_plass.rs:469` | - |  |
| `classify_bidi` | 1 | `crates/asset-production-vibe/src/glyph_layout_diegetic/bidi_msdf.rs:18` | - |  |
| `impl LineSeg::dist_sq` | 2 | `crates/asset-production-vibe/src/glyph_layout_diegetic/bidi_msdf.rs:57` | - |  |
| `impl LineSeg::dist` | 2 | `crates/asset-production-vibe/src/glyph_layout_diegetic/bidi_msdf.rs:75` | - |  |
| `impl LineSeg::channel_bin` | 1 | `crates/asset-production-vibe/src/glyph_layout_diegetic/bidi_msdf.rs:80` | - |  |
| `extract_segments` | 1 | `crates/asset-production-vibe/src/glyph_layout_diegetic/bidi_msdf.rs:99` | - |  |
| `impl AssetHost<'_>::shape_harfbuzz_bidi` | 2 | `crates/asset-production-vibe/src/glyph_layout_diegetic/bidi_msdf.rs:161` | - |  |
| `impl AssetHost<'_>::pack_msdf_font_atlas` | 2 | `crates/asset-production-vibe/src/glyph_layout_diegetic/bidi_msdf.rs:335` | - |  |
| `test_host` | 2 | `crates/asset-production-vibe/src/glyph_layout_diegetic/bidi_msdf.rs:539` | - |  |
| `shape_harfbuzz_bidi_mixed_and_rtl_numbers_l2` | 0 | `crates/asset-production-vibe/src/glyph_layout_diegetic/bidi_msdf.rs:550` | - |  |
| `pack_msdf_font_atlas_metrics_map_em_box_and_two_produces_match` | 0 | `crates/asset-production-vibe/src/glyph_layout_diegetic/bidi_msdf.rs:580` | - |  |
| `impl AssetHost<'_>::project_diegetic_surface` | 2 | `crates/asset-production-vibe/src/glyph_layout_diegetic/diegetic_input.rs:8` | - |  |
| `impl AssetHost<'_>::route_input_action` | 2 | `crates/asset-production-vibe/src/glyph_layout_diegetic/diegetic_input.rs:217` | - |  |
| `host` | 4 | `crates/asset-production-vibe/src/glyph_layout_diegetic/diegetic_input.rs:423` | - |  |
| `test_layout_diegetic_projection_invertible` | 0 | `crates/asset-production-vibe/src/glyph_layout_diegetic/diegetic_input.rs:439` | 3d |  |
| `impl AssetHost<'_>::glyph_layout_diegetic_op` | 3 | `crates/asset-production-vibe/src/glyph_layout_diegetic/mod.rs:13` | - |  |
| `create_test_host` | 4 | `crates/asset-production-vibe/src/glyph_layout_diegetic/mod.rs:45` | - |  |
| `test_shape_harfbuzz_bidi_ltr` | 0 | `crates/asset-production-vibe/src/glyph_layout_diegetic/mod.rs:61` | - |  |
| `test_shape_harfbuzz_bidi_rtl_hebrew` | 0 | `crates/asset-production-vibe/src/glyph_layout_diegetic/mod.rs:95` | - |  |
| `test_pack_msdf_font_atlas` | 0 | `crates/asset-production-vibe/src/glyph_layout_diegetic/mod.rs:117` | - |  |
| `test_project_diegetic_surface` | 0 | `crates/asset-production-vibe/src/glyph_layout_diegetic/mod.rs:147` | - |  |
| `test_route_input_action_stages` | 0 | `crates/asset-production-vibe/src/glyph_layout_diegetic/mod.rs:181` | - |  |
| `impl LatticeProfile::admits_16bit` | 1 | `crates/asset-production-vibe/src/graphics.rs:36` | - | Named origin profiles stay 8-bit; default/2k/16-bit admit 16-bit codecs. |
| `lattice_profile` | 1 | `crates/asset-production-vibe/src/graphics.rs:42` | - | Parse an optional named lattice profile. Default admits 2k / 8-bit. |
| `u8_to_u16_lattice` | 1 | `crates/asset-production-vibe/src/graphics.rs:55` | - |  |
| `u16_to_u8_lattice` | 1 | `crates/asset-production-vibe/src/graphics.rs:60` | - |  |
| `dimensions` | 1 | `crates/asset-production-vibe/src/graphics.rs:70` | - |  |
| `signed` | 2 | `crates/asset-production-vibe/src/graphics.rs:76` | - |  |
| `impl AssetHost<'_>::rgba` | 2 | `crates/asset-production-vibe/src/graphics.rs:84` | - |  |
| `impl AssetHost<'_>::store_rgba` | 4 | `crates/asset-production-vibe/src/graphics.rs:91` | - |  |
| `impl AssetHost<'_>::image_limits` | 1 | `crates/asset-production-vibe/src/graphics.rs:106` | - |  |
| `impl AssetHost<'_>::graphics` | 3 | `crates/asset-production-vibe/src/graphics.rs:113` | - |  |
| `impl AssetHost<'_>::import_rgba` | 2 | `crates/asset-production-vibe/src/graphics.rs:177` | - |  |
| `impl AssetHost<'_>::compose` | 2 | `crates/asset-production-vibe/src/graphics.rs:266` | - |  |
| `impl AssetHost<'_>::filter` | 2 | `crates/asset-production-vibe/src/graphics.rs:342` | - |  |
| `impl AssetHost<'_>::surface` | 2 | `crates/asset-production-vibe/src/graphics.rs:391` | - |  |
| `point` | 1 | `crates/asset-production-vibe/src/graphics.rs:490` | - |  |
| `paint` | 1 | `crates/asset-production-vibe/src/graphics.rs:497` | - |  |
| `impl AssetHost<'_>::vector_render` | 2 | `crates/asset-production-vibe/src/graphics.rs:522` | - |  |
| `host` | 2 | `crates/asset-production-vibe/src/graphics.rs:692` | - |  |
| `test_radiance_png_psd_lattice_roundtrip_nontrivial` | 0 | `crates/asset-production-vibe/src/graphics.rs:703` | - |  |
| `test_radiance_2k_lattice_and_named_1024_profile` | 0 | `crates/asset-production-vibe/src/graphics.rs:792` | - |  |
| `test_radiance_png_16bit_be_high_byte` | 0 | `crates/asset-production-vibe/src/graphics.rs:831` | - |  |
| `nonnegative` | 4 | `crates/asset-production-vibe/src/graphics_pack.rs:7` | - |  |
| `blit_opaque` | 8 | `crates/asset-production-vibe/src/graphics_pack.rs:16` | - |  |
| `blit_rect_nn` | 14 | `crates/asset-production-vibe/src/graphics_pack.rs:41` | 2d |  |
| `rects_overlap` | 8 | `crates/asset-production-vibe/src/graphics_pack.rs:83` | - |  |
| `copy_autotile_gutter` | 7 | `crates/asset-production-vibe/src/graphics_pack.rs:93` | 2d | Copy 1px wrap gutter after an opaque tile blit: right from the tile's left |
| `impl AssetHost<'_>::encode_rgba_png_handle` | 3 | `crates/asset-production-vibe/src/graphics_pack.rs:128` | - |  |
| `impl AssetHost<'_>::png_or_encode` | 3 | `crates/asset-production-vibe/src/graphics_pack.rs:141` | - |  |
| `impl AssetHost<'_>::pack_sprite_sheet` | 2 | `crates/asset-production-vibe/src/graphics_pack.rs:149` | 2d |  |
| `impl AssetHost<'_>::pack_nine_slice` | 2 | `crates/asset-production-vibe/src/graphics_pack.rs:377` | - |  |
| `impl AssetHost<'_>::pack_pbr_set` | 2 | `crates/asset-production-vibe/src/graphics_pack.rs:483` | - |  |
| `impl HeroMaterialCatalog::get` | 2 | `crates/asset-production-vibe/src/hero_materials/catalog.rs:228` | - |  |
| `scan_prohibited_vocabulary` | 2 | `crates/asset-production-vibe/src/hero_materials/catalog.rs:234` | - | Scan UTF-8 text against v1.9 anti-dissociative, human-rights & non-weaponized vocabulary rules. |
| `req_obj` | 2 | `crates/asset-production-vibe/src/hero_materials/catalog.rs:261` | - |  |
| `req_str` | 3 | `crates/asset-production-vibe/src/hero_materials/catalog.rs:265` | - |  |
| `req_bool` | 3 | `crates/asset-production-vibe/src/hero_materials/catalog.rs:272` | - |  |
| `req_f64` | 3 | `crates/asset-production-vibe/src/hero_materials/catalog.rs:278` | - |  |
| `req_f32` | 3 | `crates/asset-production-vibe/src/hero_materials/catalog.rs:289` | - |  |
| `req_u32` | 3 | `crates/asset-production-vibe/src/hero_materials/catalog.rs:298` | - |  |
| `req_f32_arr` | 3 | `crates/asset-production-vibe/src/hero_materials/catalog.rs:306` | - |  |
| `parse_maturity_tier` | 2 | `crates/asset-production-vibe/src/hero_materials/catalog.rs:335` | - |  |
| `parse_odrl` | 2 | `crates/asset-production-vibe/src/hero_materials/catalog.rs:345` | - |  |
| `validate_odrl` | 2 | `crates/asset-production-vibe/src/hero_materials/catalog.rs:366` | - |  |
| `parse_maturity_block` | 2 | `crates/asset-production-vibe/src/hero_materials/catalog.rs:388` | - |  |
| `validate_maturity` | 2 | `crates/asset-production-vibe/src/hero_materials/catalog.rs:426` | - |  |
| `parse_adapted_dag_recipe` | 3 | `crates/asset-production-vibe/src/hero_materials/catalog.rs:456` | numerics | Convert an Ecopunk `procedural_dag_recipe` JSON object into a validated canonical |
| `parse_dag_qac_catalog` | 1 | `crates/asset-production-vibe/src/hero_materials/catalog.rs:586` | - |  |
| `parse_vertical_slice` | 1 | `crates/asset-production-vibe/src/hero_materials/catalog.rs:689` | - |  |
| `validate_mat5` | 2 | `crates/asset-production-vibe/src/hero_materials/catalog.rs:897` | - | Fail-closed physical validation of [`Mat5LayerParams`] surface optical layer fields. |
| `validate_hero_material` | 1 | `crates/asset-production-vibe/src/hero_materials/catalog.rs:979` | - | Fail-closed validation of a single [`HeroMaterialEntry`]. |
| `validate_vertical_slice` | 2 | `crates/asset-production-vibe/src/hero_materials/catalog.rs:1124` | - | Fail-closed validation of the Phase 3 Reference Vertical Slice against the hero catalog. |
| `validate_catalog` | 1 | `crates/asset-production-vibe/src/hero_materials/catalog.rs:1202` | - | Fail-closed validation of the entire [`HeroMaterialCatalog`]. |
| `load_ecopunk_hero_catalog` | 1 | `crates/asset-production-vibe/src/hero_materials/catalog.rs:1225` | - | Load and fail-closed validate the full 32-material Ecopunk Hero Library & Phase 3 Vertical Slice. |
| `impl From<&VerticalSliceCohort> for FrozenCohortDescriptor::from` | 1 | `crates/asset-production-vibe/src/hero_materials/compiler.rs:60` | - |  |
| `impl HeroCompileOptions::fast_for_tier` | 1 | `crates/asset-production-vibe/src/hero_materials/compiler.rs:89` | - | Fast bounded-tile preset for unit/CI tests while preserving target virtual dimensions. |
| `impl HeroCompileOptions::production_for_tier` | 1 | `crates/asset-production-vibe/src/hero_materials/compiler.rs:102` | - | Production tile-pyramid preset (`256`-px tiles) capped cleanly to resident KTX2 bounds. |
| `sha256_bytes` | 1 | `crates/asset-production-vibe/src/hero_materials/compiler.rs:155` | - |  |
| `sha256_hex` | 1 | `crates/asset-production-vibe/src/hero_materials/compiler.rs:162` | - |  |
| `build_lookdev_swatch_mesh` | 0 | `crates/asset-production-vibe/src/hero_materials/compiler.rs:166` | computational geometry |  |
| `build_mat5_and_mm64_binding` | 4 | `crates/asset-production-vibe/src/hero_materials/compiler.rs:188` | 3d, numerics | Convert a [`HeroMaterialEntry`] into a canonical `MAT5` [`MaterialRecord`] + validated |
| `encode_mm64_checked` | 1 | `crates/asset-production-vibe/src/hero_materials/compiler.rs:245` | - |  |
| `compile_hero_material_to_hmc` | 2 | `crates/asset-production-vibe/src/hero_materials/compiler.rs:266` | - | Compile a single validated [`HeroMaterialEntry`] into tiled KTX2 SVT pyramids, optional |
| `compile_hero_material_batch` | 3 | `crates/asset-production-vibe/src/hero_materials/compiler.rs:526` | - | Batch-compile selected material IDs (or all 32 when `material_ids` is `None`) and emit |
| `compile_phase3_vertical_slice_hmc` | 2 | `crates/asset-production-vibe/src/hero_materials/compiler.rs:604` | - | Compile the Phase 3 Reference Vertical Slice into a 4 KB-aligned `QBDL` v1 `.hmc` Chronicle |
| `impl TempDirGuard::new` | 1 | `crates/asset-production-vibe/src/hero_materials/tests.rs:39` | - |  |
| `impl TempDirGuard::path` | 1 | `crates/asset-production-vibe/src/hero_materials/tests.rs:54` | - |  |
| `impl Drop for TempDirGuard::drop` | 1 | `crates/asset-production-vibe/src/hero_materials/tests.rs:60` | - |  |
| `ecopunk_root` | 0 | `crates/asset-production-vibe/src/hero_materials/tests.rs:65` | - |  |
| `loads_and_validates_all_32_ecopunk_hero_materials_and_exact_family_counts` | 0 | `crates/asset-production-vibe/src/hero_materials/tests.rs:81` | - |  |
| `batch_compiles_all_7_families_and_full_32_manifest_with_immutable_master_and_range_read` | 0 | `crates/asset-production-vibe/src/hero_materials/tests.rs:118` | - |  |
| `compiles_and_validates_phase3_reference_vertical_slice_cohorts_qac_and_thermal_mm64` | 0 | `crates/asset-production-vibe/src/hero_materials/tests.rs:242` | - |  |
| `adversarial_negative_gates_fail_closed_on_physics_maturity_odrl_mat5_qac_and_vocab` | 0 | `crates/asset-production-vibe/src/hero_materials/tests.rs:309` | physics |  |
| `fail_closed_yaml_lite_f32_overflow_and_maturity_citation_parsing` | 0 | `crates/asset-production-vibe/src/hero_materials/tests.rs:414` | - |  |
| `strip_comment` | 1 | `crates/asset-production-vibe/src/hero_materials/yaml_lite.rs:20` | - | Strip unquoted `# ...` trailing comments cleanly. |
| `find_colon` | 1 | `crates/asset-production-vibe/src/hero_materials/yaml_lite.rs:55` | - | Find the key/value separator `:` outside quotes and brackets. |
| `unquote_key` | 1 | `crates/asset-production-vibe/src/hero_materials/yaml_lite.rs:94` | - |  |
| `split_inline_items` | 1 | `crates/asset-production-vibe/src/hero_materials/yaml_lite.rs:105` | - |  |
| `parse_scalar` | 2 | `crates/asset-production-vibe/src/hero_materials/yaml_lite.rs:149` | - |  |
| `parse_block` | 3 | `crates/asset-production-vibe/src/hero_materials/yaml_lite.rs:234` | - |  |
| `parse_sequence` | 3 | `crates/asset-production-vibe/src/hero_materials/yaml_lite.rs:246` | - |  |
| `parse_mapping` | 3 | `crates/asset-production-vibe/src/hero_materials/yaml_lite.rs:310` | - |  |
| `parse_q42_yaml` | 1 | `crates/asset-production-vibe/src/hero_materials/yaml_lite.rs:366` | - | Parse a single-document `.q42.yaml` UTF-8 text into a canonical `serde_json::Value`. |
| `impl AssetHost<'_>::pack_and_diff_hmc` | 2 | `crates/asset-production-vibe/src/hmc_pack_and_diff.rs:12` | - |  |
| `resource_asset` | 1 | `crates/asset-production-vibe/src/hmc_pack_and_diff.rs:141` | - |  |
| `verified_bundle` | 2 | `crates/asset-production-vibe/src/hmc_pack_and_diff.rs:148` | - |  |
| `sealed_assets` | 1 | `crates/asset-production-vibe/src/hmc_pack_and_diff.rs:158` | - |  |
| `encoded_resource` | 2 | `crates/asset-production-vibe/src/hmc_pack_and_diff.rs:168` | - |  |
| `hmc_bytes` | 2 | `crates/asset-production-vibe/src/hmc_pack_and_diff.rs:176` | - |  |
| `vk_format_to_codec_family` | 2 | `crates/asset-production-vibe/src/hmc_toc_metadata.rs:91` | - |  |
| `compute_ktx2_mip_prefixes` | 1 | `crates/asset-production-vibe/src/hmc_toc_metadata.rs:120` | - | Inspect a KTX2 container (`80 B` header + `24 B * L` level index) and compute exact contiguous |
| `estimate_10d_uv_texels_per_meter` | 2 | `crates/asset-production-vibe/src/hmc_toc_metadata.rs:202` | - | Compute 90th-percentile world-space UV texel density (`px / metre` at `base_tex_dim`) |
| `build_txvr_records_for_materials` | 4 | `crates/asset-production-vibe/src/hmc_toc_metadata.rs:263` | - | Build `TXVR` (`0x0412`) 32-byte slot hint records for all bound textures across `materials`. |
| `encode_texture_variant_hints` | 1 | `crates/asset-production-vibe/src/hmc_toc_metadata.rs:316` | - | Serialize `TextureVariantHintRecord` slice into compact `32 * N` little-endian `TXVR` bytes. |
| `decode_texture_variant_hints` | 1 | `crates/asset-production-vibe/src/hmc_toc_metadata.rs:321` | - | Decode `TXVR` bytes into `TextureVariantHintRecord` entries. |
| `inspect_field_sidecar_txve` | 1 | `crates/asset-production-vibe/src/hmc_toc_metadata.rs:339` | - |  |
| `read_10d_txvr_records` | 1 | `crates/asset-production-vibe/src/hmc_toc_metadata.rs:381` | - | Read sealed `TXVR` (`0x0412`) `TextureVariantHintRecord` entries from a `.10d` container. |
| `has_10d_txvr_hints` | 1 | `crates/asset-production-vibe/src/hmc_toc_metadata.rs:396` | - | Return `true` when `bytes_10d` carries at least one verified `TXVR` (`0x0412`) record. |
| `seal_10d_txvr_hints` | 2 | `crates/asset-production-vibe/src/hmc_toc_metadata.rs:403` | - | Deterministically compute and seal `TXVR` (`0x0412`, `32 B/slot`) UV texel density and |
| `extract_or_default_emf_inline_envelope` | 2 | `crates/asset-production-vibe/src/hmc_toc_metadata.rs:545` | - | Build the inline `.emf` scalar optical envelope for an `.hmc` TOC entry (`WP-06`, `WP-13`). |
| `f64_map_to_cbor` | 1 | `crates/asset-production-vibe/src/hmc_toc_metadata.rs:582` | - |  |
| `encode_enriched_hmc_entry_meta` | 5 | `crates/asset-production-vibe/src/hmc_toc_metadata.rs:593` | semantics | Enrich an existing (or empty) `BundleEntry.meta` CBOR map with adaptive KTX2 mip-prefix metadata, |
| `cbor_to_f64_map` | 1 | `crates/asset-production-vibe/src/hmc_toc_metadata.rs:752` | - |  |
| `cbor_to_u32` | 1 | `crates/asset-production-vibe/src/hmc_toc_metadata.rs:773` | - |  |
| `decode_hmc_entry_meta` | 1 | `crates/asset-production-vibe/src/hmc_toc_metadata.rs:781` | - | Decode typed [`HmcTocEntryMeta`] from a `BundleEntry.meta` CBOR (or JSON) slice. |
| `decode_json_hmc_entry_meta` | 1 | `crates/asset-production-vibe/src/hmc_toc_metadata.rs:862` | - |  |
| `make_synthetic_ktx2_pyramid` | 2 | `crates/asset-production-vibe/src/hmc_toc_metadata.rs:932` | - |  |
| `ktx2_mip_prefixes_and_emf_inline_envelope_roundtrip_in_qbdl_hmc_toc` | 0 | `crates/asset-production-vibe/src/hmc_toc_metadata.rs:977` | - |  |
| `impl AssetHost<'_>::compile_bim_ifc_mep` | 2 | `crates/asset-production-vibe/src/industrial_and_scene_interchange/bim.rs:15` | - |  |
| `canonical_record_ids` | 1 | `crates/asset-production-vibe/src/industrial_and_scene_interchange/bim.rs:172` | - |  |
| `canonical_statement` | 1 | `crates/asset-production-vibe/src/industrial_and_scene_interchange/bim.rs:215` | - |  |
| `reference` | 2 | `crates/asset-production-vibe/src/industrial_and_scene_interchange/bim.rs:232` | - |  |
| `list_references` | 2 | `crates/asset-production-vibe/src/industrial_and_scene_interchange/bim.rs:243` | - |  |
| `spatial_row` | 2 | `crates/asset-production-vibe/src/industrial_and_scene_interchange/bim.rs:261` | - |  |
| `edge` | 3 | `crates/asset-production-vibe/src/industrial_and_scene_interchange/bim.rs:285` | graph |  |
| `validate_acyclic` | 1 | `crates/asset-production-vibe/src/industrial_and_scene_interchange/bim.rs:293` | - |  |
| `impl AssetHost<'_>::prove_zk_deontic_pq_and_sanctuary` | 2 | `crates/asset-production-vibe/src/industrial_and_scene_interchange/dual_proof.rs:22` | - |  |
| `retained` | 5 | `crates/asset-production-vibe/src/industrial_and_scene_interchange/dual_proof.rs:167` | - |  |
| `lowercase_hex` | 1 | `crates/asset-production-vibe/src/industrial_and_scene_interchange/dual_proof.rs:188` | - |  |
| `impl AssetHost<'_>::bridge_etalon_nfc_radio_and_fusion` | 2 | `crates/asset-production-vibe/src/industrial_and_scene_interchange/fusion.rs:47` | - |  |
| `impl AssetHost<'_>::synthetic_thermal_fusion` | 2 | `crates/asset-production-vibe/src/industrial_and_scene_interchange/fusion.rs:56` | - |  |
| `impl Reading::parse` | 1 | `crates/asset-production-vibe/src/industrial_and_scene_interchange/fusion.rs:194` | - |  |
| `impl Reading::json` | 1 | `crates/asset-production-vibe/src/industrial_and_scene_interchange/fusion.rs:245` | - |  |
| `exact_unsigned` | 2 | `crates/asset-production-vibe/src/industrial_and_scene_interchange/fusion.rs:254` | - |  |
| `semantic_id` | 1 | `crates/asset-production-vibe/src/industrial_and_scene_interchange/fusion.rs:262` | semantics |  |
| `thermal_semantics` | 0 | `crates/asset-production-vibe/src/industrial_and_scene_interchange/fusion.rs:266` | - |  |
| `checked` | 1 | `crates/asset-production-vibe/src/industrial_and_scene_interchange/fusion.rs:290` | - |  |
| `impl AssetHost<'_>::encode_nfc1_fixture` | 2 | `crates/asset-production-vibe/src/industrial_and_scene_interchange/nfc_fixture.rs:26` | - |  |
| `impl AssetHost<'_>::verify_pinned_nfc1_fixture_receipt` | 2 | `crates/asset-production-vibe/src/industrial_and_scene_interchange/nfc_fixture.rs:40` | - |  |
| `make_fixture` | 1 | `crates/asset-production-vibe/src/industrial_and_scene_interchange/nfc_fixture.rs:110` | - |  |
| `impl State::tag` | 1 | `crates/asset-production-vibe/src/industrial_and_scene_interchange/placement.rs:18` | - |  |
| `impl Zone::json` | 1 | `crates/asset-production-vibe/src/industrial_and_scene_interchange/placement.rs:36` | - |  |
| `impl AssetHost<'_>::offload_zns_csd_and_qubo_commons` | 2 | `crates/asset-production-vibe/src/industrial_and_scene_interchange/placement.rs:42` | - |  |
| `impl AssetHost<'_>::sequential_zone_plan` | 2 | `crates/asset-production-vibe/src/industrial_and_scene_interchange/placement.rs:51` | - |  |
| `parse_zone` | 1 | `crates/asset-production-vibe/src/industrial_and_scene_interchange/placement.rs:172` | - |  |
| `exact_u64` | 2 | `crates/asset-production-vibe/src/industrial_and_scene_interchange/placement.rs:199` | - |  |
| `impl AssetHost<'_>::compile_qubo_constraint_fixture` | 2 | `crates/asset-production-vibe/src/industrial_and_scene_interchange/qubo.rs:23` | - |  |
| `impl AssetHost<'_>::offline_qubo_anneal` | 2 | `crates/asset-production-vibe/src/industrial_and_scene_interchange/qubo.rs:81` | - |  |
| `constraint_quin` | 1 | `crates/asset-production-vibe/src/industrial_and_scene_interchange/qubo.rs:149` | - |  |
| `weight` | 1 | `crates/asset-production-vibe/src/industrial_and_scene_interchange/qubo.rs:173` | - |  |
| `variable` | 3 | `crates/asset-production-vibe/src/industrial_and_scene_interchange/qubo.rs:181` | - |  |
| `impl AssetHost<'_>::attest_and_route_np64` | 2 | `crates/asset-production-vibe/src/industrial_and_scene_interchange/route.rs:10` | - |  |
| `bounded` | 4 | `crates/asset-production-vibe/src/industrial_and_scene_interchange/route.rs:157` | - |  |
| `impl AssetHost<'_>::simulate_hardware_sensor_twin` | 2 | `crates/asset-production-vibe/src/industrial_and_scene_interchange/sensor.rs:31` | physics |  |
| `range` | 4 | `crates/asset-production-vibe/src/industrial_and_scene_interchange/sensor.rs:256` | - |  |
| `dot` | 2 | `crates/asset-production-vibe/src/industrial_and_scene_interchange/sensor.rs:264` | - |  |
| `segment_distance_sq` | 3 | `crates/asset-production-vibe/src/industrial_and_scene_interchange/sensor.rs:268` | - |  |
| `nearest` | 5 | `crates/asset-production-vibe/src/industrial_and_scene_interchange/sensor.rs:280` | - |  |
| `digest_stream` | 2 | `crates/asset-production-vibe/src/industrial_and_scene_interchange/sensor.rs:324` | - |  |
| `impl AssetHost<'_>::unfold_sheet_and_cam_25d` | 2 | `crates/asset-production-vibe/src/industrial_and_scene_interchange/sheet.rs:8` | - |  |
| `impl AssetHost<'_>::reconstruct_toolpath_to_solid` | 2 | `crates/asset-production-vibe/src/industrial_and_scene_interchange/toolpath.rs:30` | - |  |
| `segment_distance_sq` | 2 | `crates/asset-production-vibe/src/industrial_and_scene_interchange/toolpath.rs:225` | graph |  |
| `parse_fragment` | 1 | `crates/asset-production-vibe/src/industrial_and_scene_interchange/toolpath.rs:236` | graph |  |
| `extract` | 3 | `crates/asset-production-vibe/src/industrial_and_scene_interchange/toolpath.rs:327` | computational geometry |  |
| `impl AssetHost<'_>::transcode_openusd_openvdb_alembic` | 2 | `crates/asset-production-vibe/src/industrial_and_scene_interchange/volume.rs:23` | - |  |
| `impl AssetHost<'_>::transcode_openvdb_leaves` | 2 | `crates/asset-production-vibe/src/industrial_and_scene_interchange/volume.rs:35` | - |  |
| `grid_coordinate` | 1 | `crates/asset-production-vibe/src/industrial_and_scene_interchange/volume.rs:197` | - |  |
| `decode_mask` | 1 | `crates/asset-production-vibe/src/industrial_and_scene_interchange/volume.rs:219` | - |  |
| `impl Mat4x4::identity` | 0 | `crates/asset-production-vibe/src/industrial_and_scene_interchange/volume.rs:260` | - |  |
| `impl Mat4x4::mul` | 2 | `crates/asset-production-vibe/src/industrial_and_scene_interchange/volume.rs:269` | - |  |
| `impl Mat4x4::from_translation` | 1 | `crates/asset-production-vibe/src/industrial_and_scene_interchange/volume.rs:279` | - |  |
| `impl Mat4x4::from_scale` | 1 | `crates/asset-production-vibe/src/industrial_and_scene_interchange/volume.rs:288` | - |  |
| `impl Mat4x4::from_euler_xyz_deg` | 1 | `crates/asset-production-vibe/src/industrial_and_scene_interchange/volume.rs:297` | physics |  |
| `impl Mat4x4::from_quat_wxyz` | 4 | `crates/asset-production-vibe/src/industrial_and_scene_interchange/volume.rs:326` | - |  |
| `impl Mat4x4::transform_point` | 2 | `crates/asset-production-vibe/src/industrial_and_scene_interchange/volume.rs:352` | - |  |
| `impl Mat4x4::transform_normal` | 2 | `crates/asset-production-vibe/src/industrial_and_scene_interchange/volume.rs:360` | 3d |  |
| `impl Mat4x4::det3` | 1 | `crates/asset-production-vibe/src/industrial_and_scene_interchange/volume.rs:374` | - |  |
| `impl AssetHost<'_>::export_usda_scene` | 2 | `crates/asset-production-vibe/src/industrial_and_scene_interchange/volume.rs:385` | - |  |
| `impl AssetHost<'_>::import_usda_scene` | 2 | `crates/asset-production-vibe/src/industrial_and_scene_interchange/volume.rs:655` | - |  |
| `sanitize_usd_ident` | 1 | `crates/asset-production-vibe/src/industrial_and_scene_interchange/volume.rs:892` | - |  |
| `escape_usda_string` | 1 | `crates/asset-production-vibe/src/industrial_and_scene_interchange/volume.rs:903` | - |  |
| `extract_usda_part_item` | 3 | `crates/asset-production-vibe/src/industrial_and_scene_interchange/volume.rs:917` | - |  |
| `compute_vertex_normals_f32` | 2 | `crates/asset-production-vibe/src/industrial_and_scene_interchange/volume.rs:1072` | 3d |  |
| `group_coplanar_usda_faces` | 2 | `crates/asset-production-vibe/src/industrial_and_scene_interchange/volume.rs:1108` | - | Groups adjacent coplanar triangles without internal holes into clean N-gons for `.usda`. |
| `parse_usda_document` | 1 | `crates/asset-production-vibe/src/industrial_and_scene_interchange/volume.rs:1263` | - |  |
| `strip_usda_comments` | 1 | `crates/asset-production-vibe/src/industrial_and_scene_interchange/volume.rs:1311` | - |  |
| `skip_ws` | 2 | `crates/asset-production-vibe/src/industrial_and_scene_interchange/volume.rs:1352` | - |  |
| `find_matching_delim` | 4 | `crates/asset-production-vibe/src/industrial_and_scene_interchange/volume.rs:1360` | - |  |
| `parse_usda_prim_children` | 6 | `crates/asset-production-vibe/src/industrial_and_scene_interchange/volume.rs:1394` | - |  |
| `advance_past_statement` | 2 | `crates/asset-production-vibe/src/industrial_and_scene_interchange/volume.rs:1469` | - |  |
| `parse_quoted_literal` | 2 | `crates/asset-production-vibe/src/industrial_and_scene_interchange/volume.rs:1512` | - |  |
| `extract_usda_quoted_prop` | 2 | `crates/asset-production-vibe/src/industrial_and_scene_interchange/volume.rs:1537` | - |  |
| `extract_usda_scalar_prop` | 2 | `crates/asset-production-vibe/src/industrial_and_scene_interchange/volume.rs:1550` | - |  |
| `extract_usda_rel_prop` | 2 | `crates/asset-production-vibe/src/industrial_and_scene_interchange/volume.rs:1561` | - |  |
| `find_attr_value` | 2 | `crates/asset-production-vibe/src/industrial_and_scene_interchange/volume.rs:1571` | - |  |
| `parse_usda_tuple_nums` | 1 | `crates/asset-production-vibe/src/industrial_and_scene_interchange/volume.rs:1588` | - |  |
| `parse_usda_array_slice` | 2 | `crates/asset-production-vibe/src/industrial_and_scene_interchange/volume.rs:1610` | - |  |
| `parse_usda_u32_array` | 1 | `crates/asset-production-vibe/src/industrial_and_scene_interchange/volume.rs:1626` | - |  |
| `parse_usda_tuple3_array` | 1 | `crates/asset-production-vibe/src/industrial_and_scene_interchange/volume.rs:1639` | - |  |
| `parse_usda_tuple2_array` | 1 | `crates/asset-production-vibe/src/industrial_and_scene_interchange/volume.rs:1647` | - |  |
| `parse_flat_float_tuples` | 1 | `crates/asset-production-vibe/src/industrial_and_scene_interchange/volume.rs:1655` | - |  |
| `parse_usda_xform_ops` | 1 | `crates/asset-production-vibe/src/industrial_and_scene_interchange/volume.rs:1671` | - |  |
| `top_level_attr_text` | 1 | `crates/asset-production-vibe/src/industrial_and_scene_interchange/volume.rs:1755` | - |  |
| `parse_usda_material` | 2 | `crates/asset-production-vibe/src/industrial_and_scene_interchange/volume.rs:1792` | - |  |
| `parse_usda_mesh_body` | 3 | `crates/asset-production-vibe/src/industrial_and_scene_interchange/volume.rs:1826` | computational geometry |  |
| `triangulate_usda_ngon_ear_clip` | 1 | `crates/asset-production-vibe/src/industrial_and_scene_interchange/volume.rs:1866` | computational geometry | Newell-plane ear-clipping triangulation handling arbitrary simple concave N-gons. |
| `transcode_openusd_usda_exports_ngons_materials_and_imports_concave_ngons` | 0 | `crates/asset-production-vibe/src/industrial_and_scene_interchange/volume.rs:1980` | - |  |
| `impl AssetHost<'_>::simulate_weathering_and_wear` | 2 | `crates/asset-production-vibe/src/industrial_and_scene_interchange/weathering.rs:9` | physics |  |
| `scalar` | 4 | `crates/asset-production-vibe/src/industrial_and_scene_interchange/weathering.rs:140` | - |  |
| `bounded` | 4 | `crates/asset-production-vibe/src/industrial_and_scene_interchange/weathering.rs:144` | - |  |
| `scalar_raster` | 3 | `crates/asset-production-vibe/src/industrial_and_scene_interchange/weathering.rs:152` | - |  |
| `quantize` | 1 | `crates/asset-production-vibe/src/industrial_and_scene_interchange/weathering.rs:163` | - |  |
| `impl Solid::world` | 2 | `crates/asset-production-vibe/src/kinetics_articulation_sweep.rs:59` | - |  |
| `impl BvhBox::from_tri` | 3 | `crates/asset-production-vibe/src/kinetics_articulation_sweep.rs:112` | - |  |
| `impl BvhBox::empty` | 0 | `crates/asset-production-vibe/src/kinetics_articulation_sweep.rs:128` | - |  |
| `impl BvhBox::union` | 2 | `crates/asset-production-vibe/src/kinetics_articulation_sweep.rs:136` | - |  |
| `impl BvhBox::overlaps` | 2 | `crates/asset-production-vibe/src/kinetics_articulation_sweep.rs:152` | - |  |
| `impl BvhBox::overlaps_tol` | 3 | `crates/asset-production-vibe/src/kinetics_articulation_sweep.rs:162` | - |  |
| `impl BvhBox::dist_sq_box` | 2 | `crates/asset-production-vibe/src/kinetics_articulation_sweep.rs:172` | - |  |
| `impl BvhBox::dist_sq_point` | 2 | `crates/asset-production-vibe/src/kinetics_articulation_sweep.rs:188` | - |  |
| `impl BvhBox::overlap_volume` | 3 | `crates/asset-production-vibe/src/kinetics_articulation_sweep.rs:204` | - |  |
| `impl BvhBox::extent` | 1 | `crates/asset-production-vibe/src/kinetics_articulation_sweep.rs:213` | - |  |
| `impl LocalTriBvh::build` | 2 | `crates/asset-production-vibe/src/kinetics_articulation_sweep.rs:239` | - |  |
| `impl LocalTriBvh::build_rec` | 7 | `crates/asset-production-vibe/src/kinetics_articulation_sweep.rs:269` | - |  |
| `impl LocalTriBvh::root_box` | 1 | `crates/asset-production-vibe/src/kinetics_articulation_sweep.rs:363` | - |  |
| `impl LocalTriBvh::closest_dist_sq` | 2 | `crates/asset-production-vibe/src/kinetics_articulation_sweep.rs:367` | - |  |
| `impl LocalTriBvh::winding_number` | 2 | `crates/asset-production-vibe/src/kinetics_articulation_sweep.rs:413` | - |  |
| `impl LocalTriBvh::pair_distance_and_hits` | 5 | `crates/asset-production-vibe/src/kinetics_articulation_sweep.rs:454` | - |  |
| `impl LocalTriBvh::contains_any_vertex_strictly` | 2 | `crates/asset-production-vibe/src/kinetics_articulation_sweep.rs:548` | 3d |  |
| `impl AssetHost<'_>::fit_and_verify_articulation_sweep` | 2 | `crates/asset-production-vibe/src/kinetics_articulation_sweep.rs:567` | - |  |
| `impl AssetHost<'_>::audit_assembly_clearance` | 2 | `crates/asset-production-vibe/src/kinetics_articulation_sweep.rs:758` | - |  |
| `transform_mesh_vertices` | 4 | `crates/asset-production-vibe/src/kinetics_articulation_sweep.rs:917` | computational geometry |  |
| `impl AssetHost<'_>::extract_mesh_from_value` | 2 | `crates/asset-production-vibe/src/kinetics_articulation_sweep.rs:942` | computational geometry |  |
| `impl AssetHost<'_>::collect_assembly_parts` | 2 | `crates/asset-production-vibe/src/kinetics_articulation_sweep.rs:957` | - |  |
| `decode_hex32` | 1 | `crates/asset-production-vibe/src/kinetics_articulation_sweep.rs:1213` | - |  |
| `extract_10d_mesh_bytes` | 1 | `crates/asset-production-vibe/src/kinetics_articulation_sweep.rs:1225` | computational geometry |  |
| `sealed_hmc` | 2 | `crates/asset-production-vibe/src/kinetics_articulation_sweep.rs:1266` | - |  |
| `iri` | 1 | `crates/asset-production-vibe/src/kinetics_articulation_sweep.rs:1280` | semantics |  |
| `nonnegative` | 1 | `crates/asset-production-vibe/src/kinetics_articulation_sweep.rs:1301` | - |  |
| `nonnegative_default` | 2 | `crates/asset-production-vibe/src/kinetics_articulation_sweep.rs:1308` | - |  |
| `parse_anchor` | 1 | `crates/asset-production-vibe/src/kinetics_articulation_sweep.rs:1315` | - |  |
| `parse_hinge` | 1 | `crates/asset-production-vibe/src/kinetics_articulation_sweep.rs:1331` | - |  |
| `parse_poses` | 2 | `crates/asset-production-vibe/src/kinetics_articulation_sweep.rs:1346` | - |  |
| `parse_zones` | 1 | `crates/asset-production-vibe/src/kinetics_articulation_sweep.rs:1412` | - |  |
| `parse_voids` | 3 | `crates/asset-production-vibe/src/kinetics_articulation_sweep.rs:1428` | - |  |
| `load_geometry` | 8 | `crates/asset-production-vibe/src/kinetics_articulation_sweep.rs:1455` | - |  |
| `load_solid` | 1 | `crates/asset-production-vibe/src/kinetics_articulation_sweep.rs:1523` | - |  |
| `decode_iovr_motor` | 1 | `crates/asset-production-vibe/src/kinetics_articulation_sweep.rs:1605` | - |  |
| `validate_manifold_shell` | 2 | `crates/asset-production-vibe/src/kinetics_articulation_sweep.rs:1620` | - | Validates a closed consistently oriented 2-manifold triangle shell (supports concave/genus >= 0 parts). |
| `fit_hinge` | 3 | `crates/asset-production-vibe/src/kinetics_articulation_sweep.rs:1661` | - |  |
| `point` | 1 | `crates/asset-production-vibe/src/kinetics_articulation_sweep.rs:1712` | - |  |
| `add` | 2 | `crates/asset-production-vibe/src/kinetics_articulation_sweep.rs:1716` | - |  |
| `sub` | 2 | `crates/asset-production-vibe/src/kinetics_articulation_sweep.rs:1720` | - |  |
| `mul` | 2 | `crates/asset-production-vibe/src/kinetics_articulation_sweep.rs:1724` | - |  |
| `dot` | 2 | `crates/asset-production-vibe/src/kinetics_articulation_sweep.rs:1728` | - |  |
| `cross` | 2 | `crates/asset-production-vibe/src/kinetics_articulation_sweep.rs:1732` | - |  |
| `len` | 1 | `crates/asset-production-vibe/src/kinetics_articulation_sweep.rs:1740` | - |  |
| `normalize` | 1 | `crates/asset-production-vibe/src/kinetics_articulation_sweep.rs:1744` | - |  |
| `measure_pair_bvh` | 7 | `crates/asset-production-vibe/src/kinetics_articulation_sweep.rs:1749` | - |  |
| `triangle_distance_sq` | 2 | `crates/asset-production-vibe/src/kinetics_articulation_sweep.rs:1794` | - |  |
| `segment_distance_sq` | 4 | `crates/asset-production-vibe/src/kinetics_articulation_sweep.rs:1819` | - |  |
| `measure_sweep` | 8 | `crates/asset-production-vibe/src/kinetics_articulation_sweep.rs:1851` | - |  |
| `seal_receipt` | 9 | `crates/asset-production-vibe/src/kinetics_articulation_sweep.rs:2052` | - |  |
| `seal_clearance_receipt` | 8 | `crates/asset-production-vibe/src/kinetics_articulation_sweep.rs:2128` | - |  |
| `make_box_solid` | 2 | `crates/asset-production-vibe/src/kinetics_articulation_sweep.rs:2202` | - |  |
| `make_concave_l_solid` | 0 | `crates/asset-production-vibe/src/kinetics_articulation_sweep.rs:2232` | - |  |
| `build_10d_box` | 2 | `crates/asset-production-vibe/src/kinetics_articulation_sweep.rs:2276` | - |  |
| `concave_l_pocket_and_prismatic_slide_clear_verified` | 0 | `crates/asset-production-vibe/src/kinetics_articulation_sweep.rs:2305` | - |  |
| `audit_assembly_clearance_classifies_all_four_regimes_for_10d_aref_inst` | 0 | `crates/asset-production-vibe/src/kinetics_articulation_sweep.rs:2353` | - |  |
| `impl AssetHost<'_>::solve_continuum_fem_lbm` | 2 | `crates/asset-production-vibe/src/kinetics_fem_garment_blocks.rs:9` | numerics | 135: `hypermedia.kinetics.solve_continuum_fem_lbm` (`kinetics-continuum-multiphysics`) |
| `impl AssetHost<'_>::drape_orthotropic_garment` | 2 | `crates/asset-production-vibe/src/kinetics_fem_garment_blocks.rs:112` | - | 136: `hypermedia.kinetics.drape_orthotropic_garment` (`kinetics-garment-draping`) |
| `impl AssetHost<'_>::simulate_causal_block_diagram` | 2 | `crates/asset-production-vibe/src/kinetics_fem_garment_blocks.rs:216` | physics | 137: `hypermedia.kinetics.simulate_causal_block_diagram` (`kinetics-block-simulation` + `kinetics-motion-compositor`) |
| `layout_kinetics_domain_composable_artifacts_and_handles` | 0 | `crates/asset-production-vibe/src/kinetics_fem_garment_blocks.rs:332` | - |  |
| `kinetics_fem_cloth_ticks_two_produces_match` | 0 | `crates/asset-production-vibe/src/kinetics_fem_garment_blocks.rs:410` | - |  |
| `impl AssetHost<'_>::simulate_vehicle_aero_hydro_6dof` | 2 | `crates/asset-production-vibe/src/kinetics_marine_vehicle.rs:37` | physics |  |
| `with_semantic_motion` | 4 | `crates/asset-production-vibe/src/kinetics_marine_vehicle.rs:181` | semantics |  |
| `bundle_bytes` | 2 | `crates/asset-production-vibe/src/kinetics_marine_vehicle.rs:282` | - |  |
| `telemetry` | 1 | `crates/asset-production-vibe/src/kinetics_marine_vehicle.rs:296` | - |  |
| `impl Diagonal::triangles` | 1 | `crates/asset-production-vibe/src/kinetics_navmesh.rs:36` | - |  |
| `impl Terrain::cell_width` | 1 | `crates/asset-production-vibe/src/kinetics_navmesh.rs:52` | - |  |
| `impl Terrain::cell_height` | 1 | `crates/asset-production-vibe/src/kinetics_navmesh.rs:55` | - |  |
| `impl Terrain::cell_index` | 3 | `crates/asset-production-vibe/src/kinetics_navmesh.rs:58` | - |  |
| `impl Terrain::corner` | 3 | `crates/asset-production-vibe/src/kinetics_navmesh.rs:61` | - |  |
| `impl Terrain::quad` | 5 | `crates/asset-production-vibe/src/kinetics_navmesh.rs:64` | - |  |
| `impl Terrain::point` | 2 | `crates/asset-production-vibe/src/kinetics_navmesh.rs:72` | - |  |
| `impl Terrain::bounds` | 3 | `crates/asset-production-vibe/src/kinetics_navmesh.rs:79` | - |  |
| `impl AssetHost<'_>::build_navmesh` | 2 | `crates/asset-production-vibe/src/kinetics_navmesh.rs:94` | - |  |
| `impl AssetHost<'_>::build_navmesh_terrain_25d` | 2 | `crates/asset-production-vibe/src/kinetics_navmesh.rs:103` | - |  |
| `impl AssetHost<'_>::build_navmesh_voxel_3d` | 2 | `crates/asset-production-vibe/src/kinetics_navmesh.rs:199` | - | Multi-story 3D compact-heightfield voxel navmesh builder supporting overlapping floors, |
| `metric` | 4 | `crates/asset-production-vibe/src/kinetics_navmesh.rs:562` | - |  |
| `metric_opt` | 5 | `crates/asset-production-vibe/src/kinetics_navmesh.rs:570` | - |  |
| `extract_mesh_3d` | 2 | `crates/asset-production-vibe/src/kinetics_navmesh.rs:578` | computational geometry |  |
| `impl NavNode3D::elevation_at` | 3 | `crates/asset-production-vibe/src/kinetics_navmesh.rs:631` | - |  |
| `clip_tri_xz_bounds` | 5 | `crates/asset-production-vibe/src/kinetics_navmesh.rs:645` | - |  |
| `merge_column_spans` | 2 | `crates/asset-production-vibe/src/kinetics_navmesh.rs:709` | - |  |
| `compute_boundary_distance_field` | 1 | `crates/asset-production-vibe/src/kinetics_navmesh.rs:746` | - |  |
| `build_multi_story_nodes` | 4 | `crates/asset-production-vibe/src/kinetics_navmesh.rs:783` | - |  |
| `parse_route_point_3d` | 1 | `crates/asset-production-vibe/src/kinetics_navmesh.rs:1022` | - |  |
| `locate_node_3d` | 5 | `crates/asset-production-vibe/src/kinetics_navmesh.rs:1030` | graph |  |
| `impl Ord for OrdF64::cmp` | 2 | `crates/asset-production-vibe/src/kinetics_navmesh.rs:1087` | - |  |
| `impl PartialOrd for OrdF64::partial_cmp` | 2 | `crates/asset-production-vibe/src/kinetics_navmesh.rs:1092` | - |  |
| `astar_nodes_3d` | 4 | `crates/asset-production-vibe/src/kinetics_navmesh.rs:1097` | - |  |
| `route_astar_3d` | 3 | `crates/asset-production-vibe/src/kinetics_navmesh.rs:1157` | graph |  |
| `compute_graph_throat_and_flank` | 3 | `crates/asset-production-vibe/src/kinetics_navmesh.rs:1203` | graph |  |
| `furthest_connected_pair` | 1 | `crates/asset-production-vibe/src/kinetics_navmesh.rs:1256` | - |  |
| `compute_sightline_and_cover_metrics` | 8 | `crates/asset-production-vibe/src/kinetics_navmesh.rs:1307` | - |  |
| `horizontal_ray_dist` | 5 | `crates/asset-production-vibe/src/kinetics_navmesh.rs:1376` | 3d |  |
| `sub3` | 2 | `crates/asset-production-vibe/src/kinetics_navmesh.rs:1411` | - |  |
| `dot3` | 2 | `crates/asset-production-vibe/src/kinetics_navmesh.rs:1416` | - |  |
| `cross3` | 2 | `crates/asset-production-vibe/src/kinetics_navmesh.rs:1421` | - |  |
| `dist3` | 2 | `crates/asset-production-vibe/src/kinetics_navmesh.rs:1430` | - |  |
| `terrain` | 3 | `crates/asset-production-vibe/src/kinetics_navmesh.rs:1435` | - |  |
| `forbid_overrides` | 1 | `crates/asset-production-vibe/src/kinetics_navmesh.rs:1466` | - |  |
| `grid_size` | 2 | `crates/asset-production-vibe/src/kinetics_navmesh.rs:1473` | - |  |
| `regular_grid` | 5 | `crates/asset-production-vibe/src/kinetics_navmesh.rs:1482` | - |  |
| `valid_coordinate` | 1 | `crates/asset-production-vibe/src/kinetics_navmesh.rs:1515` | - |  |
| `valid_axis` | 1 | `crates/asset-production-vibe/src/kinetics_navmesh.rs:1518` | - |  |
| `canonical_zero` | 1 | `crates/asset-production-vibe/src/kinetics_navmesh.rs:1522` | - |  |
| `mesh_grid` | 1 | `crates/asset-production-vibe/src/kinetics_navmesh.rs:1530` | computational geometry |  |
| `walkable_cells` | 3 | `crates/asset-production-vibe/src/kinetics_navmesh.rs:1628` | - |  |
| `erode_cells` | 3 | `crates/asset-production-vibe/src/kinetics_navmesh.rs:1659` | - |  |
| `point3` | 1 | `crates/asset-production-vibe/src/kinetics_navmesh.rs:1697` | - |  |
| `inset_planar` | 2 | `crates/asset-production-vibe/src/kinetics_navmesh.rs:1705` | - |  |
| `compact` | 2 | `crates/asset-production-vibe/src/kinetics_navmesh.rs:1764` | - |  |
| `assemble` | 2 | `crates/asset-production-vibe/src/kinetics_navmesh.rs:1827` | - |  |
| `area` | 3 | `crates/asset-production-vibe/src/kinetics_navmesh.rs:1869` | - |  |
| `locate` | 2 | `crates/asset-production-vibe/src/kinetics_navmesh.rs:1874` | - |  |
| `coordinates` | 1 | `crates/asset-production-vibe/src/kinetics_navmesh.rs:1902` | - |  |
| `route` | 3 | `crates/asset-production-vibe/src/kinetics_navmesh.rs:1906` | - |  |
| `test_host` | 2 | `crates/asset-production-vibe/src/kinetics_navmesh.rs:1977` | - |  |
| `box_brush_val` | 3 | `crates/asset-production-vibe/src/kinetics_navmesh.rs:1987` | - |  |
| `halfspace_room_ramp_and_arch_compile_watertight_and_seal_two_tier_10d` | 0 | `crates/asset-production-vibe/src/kinetics_navmesh.rs:2015` | - |  |
| `intentional_quarter_meter_gap_emits_3d_polyline_leak_witness` | 0 | `crates/asset-production-vibe/src/kinetics_navmesh.rs:2109` | - |  |
| `multi_story_two_floor_staircase_rejected_in_2d_succeeds_and_routes_in_voxel_3d` | 0 | `crates/asset-production-vibe/src/kinetics_navmesh.rs:2187` | - |  |
| `legacy_25d_heightfield_mode_remains_compatible` | 0 | `crates/asset-production-vibe/src/kinetics_navmesh.rs:2309` | - |  |
| `voxel_3d_detects_flank_route_independence_on_ring_courtyard` | 0 | `crates/asset-production-vibe/src/kinetics_navmesh.rs:2337` | - |  |
| `impl AssetHost<'_>::compile_halfspace_convex_10d` | 2 | `crates/asset-production-vibe/src/kinetics_navmesh/halfspace_enclosure.rs:37` | - | Compiles half-space convex planes, brush lists, `.map` text, or architectural presets |
| `impl AssetHost<'_>::verify_cavity_enclosure_witness` | 2 | `crates/asset-production-vibe/src/kinetics_navmesh/halfspace_enclosure.rs:434` | graph | Runs bounded 3D flood-fill topological enclosure verification from interior seeds |
| `extract_mesh_from_handle` | 2 | `crates/asset-production-vibe/src/kinetics_navmesh/halfspace_enclosure.rs:609` | computational geometry |  |
| `parse_brushes_input` | 1 | `crates/asset-production-vibe/src/kinetics_navmesh/halfspace_enclosure.rs:619` | - |  |
| `parse_arch_brush` | 1 | `crates/asset-production-vibe/src/kinetics_navmesh/halfspace_enclosure.rs:783` | - |  |
| `parse_halfspace_value` | 1 | `crates/asset-production-vibe/src/kinetics_navmesh/halfspace_enclosure.rs:820` | - |  |
| `sanitize_key` | 1 | `crates/asset-production-vibe/src/kinetics_navmesh/halfspace_enclosure.rs:836` | - |  |
| `box_mesh_from_bounds` | 2 | `crates/asset-production-vibe/src/kinetics_navmesh/halfspace_enclosure.rs:848` | computational geometry |  |
| `impl AssetHost<'_>::solve_two_bone_ik` | 2 | `crates/asset-production-vibe/src/kinetics_ops/ik_keyframes.rs:22` | numerics |  |
| `impl AssetHost<'_>::interpolate_keyframes` | 2 | `crates/asset-production-vibe/src/kinetics_ops/ik_keyframes.rs:252` | - |  |
| `point3` | 2 | `crates/asset-production-vibe/src/kinetics_ops/ik_keyframes.rs:358` | - |  |
| `optional_point3` | 3 | `crates/asset-production-vibe/src/kinetics_ops/ik_keyframes.rs:363` | - |  |
| `cross` | 2 | `crates/asset-production-vibe/src/kinetics_ops/ik_keyframes.rs:370` | - |  |
| `dot_prod` | 2 | `crates/asset-production-vibe/src/kinetics_ops/ik_keyframes.rs:378` | - |  |
| `len_sq` | 1 | `crates/asset-production-vibe/src/kinetics_ops/ik_keyframes.rs:382` | - |  |
| `normalize` | 1 | `crates/asset-production-vibe/src/kinetics_ops/ik_keyframes.rs:386` | - |  |
| `quat_from_to` | 2 | `crates/asset-production-vibe/src/kinetics_ops/ik_keyframes.rs:395` | - |  |
| `interpolate_at` | 3 | `crates/asset-production-vibe/src/kinetics_ops/ik_keyframes.rs:416` | - |  |
| `apply_easing` | 2 | `crates/asset-production-vibe/src/kinetics_ops/ik_keyframes.rs:449` | - |  |
| `seal_ik_pose_skl1_10d` | 4 | `crates/asset-production-vibe/src/kinetics_ops/ik_keyframes.rs:474` | - | Bind-pose triangle + 3-joint SKL1 attached into a sealed `.10d`. |
| `attach_skl1_into_10d` | 2 | `crates/asset-production-vibe/src/kinetics_ops/ik_keyframes.rs:631` | - |  |
| `impl AssetHost<'_>::export_lottie` | 2 | `crates/asset-production-vibe/src/kinetics_ops/lottie_export.rs:16` | - |  |
| `impl AssetHost<'_>::kinetics_op` | 3 | `crates/asset-production-vibe/src/kinetics_ops/mod.rs:10` | - |  |
| `string` | 3 | `crates/asset-production-vibe/src/kinetics_ops/mod.rs:29` | - |  |
| `create_test_host` | 4 | `crates/asset-production-vibe/src/kinetics_ops/mod.rs:42` | - |  |
| `test_solve_two_bone_ik_reachable` | 0 | `crates/asset-production-vibe/src/kinetics_ops/mod.rs:58` | numerics |  |
| `test_solve_two_bone_ik_unreachable` | 0 | `crates/asset-production-vibe/src/kinetics_ops/mod.rs:115` | numerics |  |
| `test_interpolate_keyframes` | 0 | `crates/asset-production-vibe/src/kinetics_ops/mod.rs:145` | - |  |
| `test_export_lottie` | 0 | `crates/asset-production-vibe/src/kinetics_ops/mod.rs:194` | - |  |
| `test_solve_two_bone_ik_skl1_10d_two_produces_match` | 0 | `crates/asset-production-vibe/src/kinetics_ops/mod.rs:262` | numerics |  |
| `impl AssetHost<'_>::bake_aeroelastic_wind` | 2 | `crates/asset-production-vibe/src/kinetics_semantic_solvers.rs:23` | - |  |
| `impl AssetHost<'_>::solve_multibody_dca_ik` | 2 | `crates/asset-production-vibe/src/kinetics_semantic_solvers.rs:92` | numerics |  |
| `impl AssetHost<'_>::solve_homeostatic_graph_flux` | 2 | `crates/asset-production-vibe/src/kinetics_semantic_solvers.rs:261` | graph, numerics |  |
| `iri_list` | 3 | `crates/asset-production-vibe/src/kinetics_semantic_solvers.rs:351` | semantics |  |
| `timestep` | 2 | `crates/asset-production-vibe/src/kinetics_semantic_solvers.rs:367` | - |  |
| `real_values` | 2 | `crates/asset-production-vibe/src/kinetics_semantic_solvers.rs:375` | - |  |
| `real_list` | 1 | `crates/asset-production-vibe/src/kinetics_semantic_solvers.rs:383` | - |  |
| `motor_value` | 1 | `crates/asset-production-vibe/src/kinetics_semantic_solvers.rs:387` | - |  |
| `impl Grid::len` | 1 | `crates/asset-production-vibe/src/kinetics_shallow_water.rs:22` | - |  |
| `impl State::velocity` | 2 | `crates/asset-production-vibe/src/kinetics_shallow_water.rs:35` | physics |  |
| `impl State::concentration` | 1 | `crates/asset-production-vibe/src/kinetics_shallow_water.rs:42` | - |  |
| `impl State::add_scaled` | 3 | `crates/asset-production-vibe/src/kinetics_shallow_water.rs:49` | - |  |
| `impl AssetHost<'_>::solve_shallow_water_25d` | 2 | `crates/asset-production-vibe/src/kinetics_shallow_water.rs:81` | numerics |  |
| `bounded_integer` | 5 | `crates/asset-production-vibe/src/kinetics_shallow_water.rs:245` | - |  |
| `bounded_number` | 5 | `crates/asset-production-vibe/src/kinetics_shallow_water.rs:262` | - |  |
| `raster` | 4 | `crates/asset-production-vibe/src/kinetics_shallow_water.rs:279` | - |  |
| `initial_state` | 5 | `crates/asset-production-vibe/src/kinetics_shallow_water.rs:317` | - |  |
| `source_rates` | 2 | `crates/asset-production-vibe/src/kinetics_shallow_water.rs:367` | - |  |
| `cfl_step` | 3 | `crates/asset-production-vibe/src/kinetics_shallow_water.rs:410` | - |  |
| `pressure` | 2 | `crates/asset-production-vibe/src/kinetics_shallow_water.rs:423` | - |  |
| `physical_flux` | 4 | `crates/asset-production-vibe/src/kinetics_shallow_water.rs:427` | physics |  |
| `interface` | 5 | `crates/asset-production-vibe/src/kinetics_shallow_water.rs:438` | - |  |
| `wall` | 5 | `crates/asset-production-vibe/src/kinetics_shallow_water.rs:483` | - |  |
| `advance` | 6 | `crates/asset-production-vibe/src/kinetics_shallow_water.rs:496` | - |  |
| `apply_sources` | 7 | `crates/asset-production-vibe/src/kinetics_shallow_water.rs:525` | - |  |
| `impl AssetHost<'_>::kinetics_sim_op` | 3 | `crates/asset-production-vibe/src/kinetics_sim/mod.rs:12` | - |  |
| `point3` | 2 | `crates/asset-production-vibe/src/kinetics_sim/mod.rs:43` | - |  |
| `optional_point3` | 3 | `crates/asset-production-vibe/src/kinetics_sim/mod.rs:48` | - |  |
| `optional_quat4` | 3 | `crates/asset-production-vibe/src/kinetics_sim/mod.rs:55` | - |  |
| `string` | 3 | `crates/asset-production-vibe/src/kinetics_sim/mod.rs:62` | - |  |
| `dot` | 2 | `crates/asset-production-vibe/src/kinetics_sim/mod.rs:69` | - |  |
| `len_sq` | 1 | `crates/asset-production-vibe/src/kinetics_sim/mod.rs:73` | - |  |
| `len` | 1 | `crates/asset-production-vibe/src/kinetics_sim/mod.rs:77` | - |  |
| `normalize_quat` | 1 | `crates/asset-production-vibe/src/kinetics_sim/mod.rs:81` | - |  |
| `impl Dsu::new` | 1 | `crates/asset-production-vibe/src/kinetics_sim/mod.rs:97` | - |  |
| `impl Dsu::find` | 2 | `crates/asset-production-vibe/src/kinetics_sim/mod.rs:101` | - |  |
| `impl Dsu::union` | 3 | `crates/asset-production-vibe/src/kinetics_sim/mod.rs:114` | - |  |
| `impl Dsu::count_islands` | 1 | `crates/asset-production-vibe/src/kinetics_sim/mod.rs:129` | - |  |
| `create_test_host` | 4 | `crates/asset-production-vibe/src/kinetics_sim/mod.rs:148` | - |  |
| `test_interpolate_motor_fti_sclerp` | 0 | `crates/asset-production-vibe/src/kinetics_sim/mod.rs:164` | - |  |
| `test_interpolate_motor_fti_teleport` | 0 | `crates/asset-production-vibe/src/kinetics_sim/mod.rs:193` | - |  |
| `test_step_island_xpbd_ground_and_islands` | 0 | `crates/asset-production-vibe/src/kinetics_sim/mod.rs:216` | - |  |
| `test_step_island_xpbd_area_override` | 0 | `crates/asset-production-vibe/src/kinetics_sim/mod.rs:257` | - |  |
| `test_query_direct_space_intersect_ray` | 0 | `crates/asset-production-vibe/src/kinetics_sim/mod.rs:293` | 3d |  |
| `test_query_direct_space_cast_motion` | 0 | `crates/asset-production-vibe/src/kinetics_sim/mod.rs:328` | - |  |
| `test_navigate_funnel_orca` | 0 | `crates/asset-production-vibe/src/kinetics_sim/mod.rs:361` | - |  |
| `test_evaluate_nla_channelbag` | 0 | `crates/asset-production-vibe/src/kinetics_sim/mod.rs:388` | - |  |
| `test_step_simulation_zone` | 0 | `crates/asset-production-vibe/src/kinetics_sim/mod.rs:431` | - |  |
| `xpbd_body` | 3 | `crates/asset-production-vibe/src/kinetics_sim/mod.rs:458` | - |  |
| `test_step_island_xpbd_two_produces_match_permuted_ids` | 0 | `crates/asset-production-vibe/src/kinetics_sim/mod.rs:475` | - |  |
| `test_evaluate_nla_channelbag_two_produces_match` | 0 | `crates/asset-production-vibe/src/kinetics_sim/mod.rs:510` | - |  |
| `test_step_simulation_zone_two_produces_match` | 0 | `crates/asset-production-vibe/src/kinetics_sim/mod.rs:569` | - |  |
| `impl AssetHost<'_>::interpolate_motor_fti` | 2 | `crates/asset-production-vibe/src/kinetics_sim/motor_xpbd_space.rs:24` | physics, numerics | PGA MotorFTI Screw-Linear Interpolation (ScLERP) between physics ticks and render frames. |
| `impl AssetHost<'_>::step_island_xpbd` | 2 | `crates/asset-production-vibe/src/kinetics_sim/motor_xpbd_space.rs:91` | graph | ID-sorted deterministic Island-Parallel XPBD rigid-body simulation. |
| `impl AssetHost<'_>::step_island_xpbd_6dof` | 9 | `crates/asset-production-vibe/src/kinetics_sim/motor_xpbd_space.rs:379` | - |  |
| `impl AssetHost<'_>::query_direct_space` | 2 | `crates/asset-production-vibe/src/kinetics_sim/motor_xpbd_space.rs:842` | graph | Synchronous DirectSpaceState spatial queries backed by `QuadBvh64` (SAH) and |
| `encode_motor_8f` | 1 | `crates/asset-production-vibe/src/kinetics_sim/motor_xpbd_space.rs:1421` | - |  |
| `test_host` | 2 | `crates/asset-production-vibe/src/kinetics_sim/motor_xpbd_space.rs:1455` | - |  |
| `step_island_xpbd_6dof_world_motor64_and_inst_trajectories` | 0 | `crates/asset-production-vibe/src/kinetics_sim/motor_xpbd_space.rs:1466` | - |  |
| `query_direct_space_supports_capsule_and_active_edge_triangle_mesh` | 0 | `crates/asset-production-vibe/src/kinetics_sim/motor_xpbd_space.rs:1533` | computational geometry, graph |  |
| `impl AssetHost<'_>::navigate_funnel_orca` | 2 | `crates/asset-production-vibe/src/kinetics_sim/nav_nla_zones.rs:11` | - | 3D NavMesh Portal Pathfinding + Simple Stupid Funnel + 3D ORCA Avoidance. |
| `impl AssetHost<'_>::evaluate_nla_channelbag` | 2 | `crates/asset-production-vibe/src/kinetics_sim/nav_nla_zones.rs:229` | - | ActionChannelbag NLA strip blending + Qualia LensTweenTable evaluation. |
| `impl AssetHost<'_>::step_simulation_zone` | 2 | `crates/asset-production-vibe/src/kinetics_sim/nav_nla_zones.rs:307` | - | Double-buffered Simulation / Repeat Zone iterative divergence-free curl flow. |
| `tri_area_2d` | 3 | `crates/asset-production-vibe/src/kinetics_sim/nav_nla_zones.rs:398` | - |  |
| `evaluate_tween` | 2 | `crates/asset-production-vibe/src/kinetics_sim/nav_nla_zones.rs:402` | - |  |
| `impl AssetHost<'_>::compile_skl2_rig` | 2 | `crates/asset-production-vibe/src/kinetics_skeletal_skl2.rs:31` | - |  |
| `joint_iri` | 1 | `crates/asset-production-vibe/src/kinetics_skeletal_skl2.rs:117` | semantics |  |
| `seal_skl2_semantics` | 6 | `crates/asset-production-vibe/src/kinetics_skeletal_skl2.rs:121` | - |  |
| `unsigned` | 3 | `crates/asset-production-vibe/src/kinetics_skeletal_skl2.rs:238` | - |  |
| `scalar` | 3 | `crates/asset-production-vibe/src/kinetics_skeletal_skl2.rs:247` | - |  |
| `identity` | 2 | `crates/asset-production-vibe/src/kinetics_skeletal_skl2.rs:252` | - |  |
| `joint` | 1 | `crates/asset-production-vibe/src/kinetics_skeletal_skl2.rs:262` | - |  |
| `closure` | 1 | `crates/asset-production-vibe/src/kinetics_skeletal_skl2.rs:287` | - |  |
| `ssm_basis` | 2 | `crates/asset-production-vibe/src/kinetics_skeletal_skl2.rs:311` | - |  |
| `joint_hierarchy_depth` | 2 | `crates/asset-production-vibe/src/kinetics_skeletal_skl2.rs:346` | - |  |
| `normalize_quat_wxyz` | 1 | `crates/asset-production-vibe/src/kinetics_skeletal_skl2.rs:360` | - |  |
| `evaluate_skl2_ragdoll_and_pulleys` | 7 | `crates/asset-production-vibe/src/kinetics_skeletal_skl2.rs:372` | physics | Evaluates an articulated `SKL2` rig under mass-normalized `SwingTwistConeLimits` PD ragdoll |
| `evaluate_skl2_ragdoll_pd_from_args` | 2 | `crates/asset-production-vibe/src/kinetics_skeletal_skl2.rs:472` | - |  |
| `evaluate_skl2_pulleys_from_args` | 1 | `crates/asset-production-vibe/src/kinetics_skeletal_skl2.rs:515` | - |  |
| `skl2_pd_ragdoll_and_retinacular_pulley_integration` | 0 | `crates/asset-production-vibe/src/kinetics_skeletal_skl2.rs:608` | - |  |
| `opt_str` | 3 | `crates/asset-production-vibe/src/layout_autolayout_foliation_nodegraph.rs:6` | - |  |
| `xml_escape` | 1 | `crates/asset-production-vibe/src/layout_autolayout_foliation_nodegraph.rs:13` | - |  |
| `impl AssetHost<'_>::solve_flexbox_grid_constraints` | 2 | `crates/asset-production-vibe/src/layout_autolayout_foliation_nodegraph.rs:30` | numerics | 132: `hypermedia.layout.solve_flexbox_grid_constraints` (`layout-box-autolayout`) |
| `impl AssetHost<'_>::typeset_paged_foliation` | 2 | `crates/asset-production-vibe/src/layout_autolayout_foliation_nodegraph.rs:195` | - | 133: `hypermedia.layout.typeset_paged_foliation` (`layout-paged-typesetter`) |
| `impl AssetHost<'_>::compile_dataflow_nodegraph` | 2 | `crates/asset-production-vibe/src/layout_autolayout_foliation_nodegraph.rs:362` | - | 134: `hypermedia.layout.compile_dataflow_nodegraph` (`layout-nodegraph-compiler` + `layout-presentation-deck`) |
| `host` | 4 | `crates/asset-production-vibe/src/layout_autolayout_foliation_nodegraph.rs:476` | - |  |
| `test_layout_flex_grid_exact_fill_and_fr` | 0 | `crates/asset-production-vibe/src/layout_autolayout_foliation_nodegraph.rs:492` | - |  |
| `test_layout_paged_foliation_monotonic_pages` | 0 | `crates/asset-production-vibe/src/layout_autolayout_foliation_nodegraph.rs:521` | - |  |
| `distribute_flex_sizes` | 4 | `crates/asset-production-vibe/src/layout_ops/box_theme.rs:9` | - | Freeze-and-redistribute free main-axis space so min/max clamps stay exact. |
| `boxes_non_overlapping` | 1 | `crates/asset-production-vibe/src/layout_ops/box_theme.rs:68` | - |  |
| `impl AssetHost<'_>::solve_box_tree` | 2 | `crates/asset-production-vibe/src/layout_ops/box_theme.rs:87` | numerics | Solves deterministic 2D spatial flex or CSS-grid-like layouts across viewports. |
| `impl AssetHost<'_>::bind_theme_scope` | 2 | `crates/asset-production-vibe/src/layout_ops/box_theme.rs:564` | - | Binds structured Webizen scoped design tokens and CSS variables. |
| `shape_labels` | 3 | `crates/asset-production-vibe/src/layout_ops/label_outline.rs:15` | - |  |
| `sfnt_outline` | 5 | `crates/asset-production-vibe/src/layout_ops/label_outline.rs:102` | - |  |
| `impl Outline<'_>::point` | 3 | `crates/asset-production-vibe/src/layout_ops/label_outline.rs:111` | - |  |
| `impl ttf_parser::OutlineBuilder for Outline<'_>::move_to` | 3 | `crates/asset-production-vibe/src/layout_ops/label_outline.rs:116` | - |  |
| `impl ttf_parser::OutlineBuilder for Outline<'_>::line_to` | 3 | `crates/asset-production-vibe/src/layout_ops/label_outline.rs:117` | - |  |
| `impl ttf_parser::OutlineBuilder for Outline<'_>::quad_to` | 5 | `crates/asset-production-vibe/src/layout_ops/label_outline.rs:118` | - |  |
| `impl ttf_parser::OutlineBuilder for Outline<'_>::curve_to` | 7 | `crates/asset-production-vibe/src/layout_ops/label_outline.rs:121` | - |  |
| `impl ttf_parser::OutlineBuilder for Outline<'_>::close` | 1 | `crates/asset-production-vibe/src/layout_ops/label_outline.rs:124` | - |  |
| `label_is_glyph_geometry_and_respects_its_box` | 0 | `crates/asset-production-vibe/src/layout_ops/label_outline.rs:132` | - |  |
| `impl AssetHost<'_>::layout_op` | 3 | `crates/asset-production-vibe/src/layout_ops/mod.rs:43` | - |  |
| `color_to_value` | 1 | `crates/asset-production-vibe/src/layout_ops/mod.rs:62` | - |  |
| `rgba_css` | 1 | `crates/asset-production-vibe/src/layout_ops/mod.rs:66` | - |  |
| `blend_color` | 3 | `crates/asset-production-vibe/src/layout_ops/mod.rs:75` | - |  |
| `build_theme_tokens` | 4 | `crates/asset-production-vibe/src/layout_ops/mod.rs:86` | - |  |
| `parse_theme_record` | 1 | `crates/asset-production-vibe/src/layout_ops/mod.rs:188` | - |  |
| `compute_box_corner_radius` | 3 | `crates/asset-production-vibe/src/layout_ops/mod.rs:259` | - |  |
| `compute_box_colors` | 2 | `crates/asset-production-vibe/src/layout_ops/mod.rs:270` | - |  |
| `xml_escape` | 1 | `crates/asset-production-vibe/src/layout_ops/mod.rs:342` | - |  |
| `host` | 4 | `crates/asset-production-vibe/src/layout_ops/mod.rs:366` | - |  |
| `box_spec` | 3 | `crates/asset-production-vibe/src/layout_ops/mod.rs:381` | - |  |
| `box_xywh` | 2 | `crates/asset-production-vibe/src/layout_ops/mod.rs:392` | - |  |
| `test_layout_box_tree_flex_grid_nonoverlapping` | 0 | `crates/asset-production-vibe/src/layout_ops/mod.rs:408` | - |  |
| `test_layout_framlock_crc32c` | 0 | `crates/asset-production-vibe/src/layout_ops/mod.rs:506` | - |  |
| `impl AssetHost<'_>::render_ui_sheet` | 2 | `crates/asset-production-vibe/src/layout_ops/sheet_render.rs:13` | - | Renders the resolved layout into a straight-alpha RGBA8 raster artifact. |
| `impl AssetHost<'_>::project_ui_svg` | 2 | `crates/asset-production-vibe/src/layout_ops/sheet_render.rs:223` | - | Projects the resolved layout into a standalone SVG vector resource with scoped CSS tokens. |
| `impl AssetHost<'_>::ui_label_outlines` | 4 | `crates/asset-production-vibe/src/layout_ops/sheet_render.rs:340` | - |  |
| `impl AssetHost<'_>::parse_render_inputs` | 3 | `crates/asset-production-vibe/src/layout_ops/sheet_render.rs:360` | - |  |
| `impl AssetHost<'_>::store_layout_rgba` | 4 | `crates/asset-production-vibe/src/layout_ops/sheet_render.rs:436` | - |  |
| `exported_state_artwork_does_not_apply_a_second_visual_effect` | 0 | `crates/asset-production-vibe/src/layout_ops/sheet_render.rs:458` | - |  |
| `impl Default for ToolLimits::default` | 0 | `crates/asset-production-vibe/src/lib.rs:185` | - |  |
| `catalogue` | 0 | `crates/asset-production-vibe/src/lib.rs:204` | - |  |
| `arguments` | 1 | `crates/asset-production-vibe/src/lib.rs:216` | - |  |
| `asset_entity_iri` | 2 | `crates/asset-production-vibe/src/lib.rs:220` | semantics |  |
| `impl Artifact::kind` | 1 | `crates/asset-production-vibe/src/lib.rs:246` | - |  |
| `impl Artifact::bytes` | 1 | `crates/asset-production-vibe/src/lib.rs:257` | - |  |
| `impl AttributedMesh::bytes` | 1 | `crates/asset-production-vibe/src/lib.rs:332` | - |  |
| `impl TenDFields::as_10d_bytes` | 1 | `crates/asset-production-vibe/src/lib.rs:370` | - |  |
| `impl TenDFields::parse` | 1 | `crates/asset-production-vibe/src/lib.rs:374` | - |  |
| `impl TenDFields::fields` | 2 | `crates/asset-production-vibe/src/lib.rs:409` | - |  |
| `impl TenDFields::bytes` | 1 | `crates/asset-production-vibe/src/lib.rs:416` | - |  |
| `impl SceneGraph10d::from_fields` | 1 | `crates/asset-production-vibe/src/lib.rs:427` | - |  |
| `impl SceneGraph10d::fields` | 1 | `crates/asset-production-vibe/src/lib.rs:436` | - |  |
| `impl RadianceLattice::bytes` | 1 | `crates/asset-production-vibe/src/lib.rs:504` | - |  |
| `impl HmcWorkspaceView::reader` | 1 | `crates/asset-production-vibe/src/lib.rs:559` | - |  |
| `impl io::Write for CountBytes::write` | 2 | `crates/asset-production-vibe/src/lib.rs:585` | - |  |
| `impl io::Write for CountBytes::flush` | 1 | `crates/asset-production-vibe/src/lib.rs:594` | - |  |
| `impl Artifact::kind` | 1 | `crates/asset-production-vibe/src/lib.rs:600` | - |  |
| `impl Artifact::bytes` | 2 | `crates/asset-production-vibe/src/lib.rs:621` | - |  |
| `impl WorkspaceEntry::kind` | 1 | `crates/asset-production-vibe/src/lib.rs:701` | - |  |
| `impl AssetWorkspace::encoded` | 2 | `crates/asset-production-vibe/src/lib.rs:718` | - |  |
| `impl AssetWorkspace::get` | 2 | `crates/asset-production-vibe/src/lib.rs:724` | - |  |
| `impl AssetWorkspace::typed` | 2 | `crates/asset-production-vibe/src/lib.rs:730` | - |  |
| `impl AssetWorkspace::get_entry` | 2 | `crates/asset-production-vibe/src/lib.rs:736` | - |  |
| `impl AssetWorkspace::insert` | 3 | `crates/asset-production-vibe/src/lib.rs:745` | - |  |
| `impl AssetWorkspace::insert_entry` | 4 | `crates/asset-production-vibe/src/lib.rs:749` | - |  |
| `typed_revisions_share_payloads_and_enforce_byte_budgets` | 0 | `crates/asset-production-vibe/src/lib.rs:782` | - |  |
| `impl AssetHost<'_>::admit_artifact` | 2 | `crates/asset-production-vibe/src/lib.rs:841` | - | Admit a typed payload using the same handle and workspace limits as encoded resources. |
| `impl AssetHost<'_>::charge` | 3 | `crates/asset-production-vibe/src/lib.rs:848` | - |  |
| `impl AssetHost<'_>::encode` | 3 | `crates/asset-production-vibe/src/lib.rs:862` | - |  |
| `impl AssetHost<'_>::admit_encoded` | 3 | `crates/asset-production-vibe/src/lib.rs:867` | - | Admit bytes the production host already holds. The files producer accepts the handle. |
| `impl AssetHost<'_>::invoke` | 3 | `crates/asset-production-vibe/src/lib.rs:877` | - |  |
| `impl AssetHost<'_>::invoke_inner` | 3 | `crates/asset-production-vibe/src/lib.rs:887` | - |  |
| `impl AssetHost<'_>::consume_unwrap_uv01` | 3 | `crates/asset-production-vibe/src/lib.rs:2202` | - | When unwrap sealed UV01 into `.10d`, public compile_10d_pbr consumes it. |
| `extract_textures` | 1 | `crates/asset-production-vibe/src/lib.rs:2251` | - |  |
| `extract_dependencies` | 1 | `crates/asset-production-vibe/src/lib.rs:2268` | - |  |
| `propagate_textures` | 2 | `crates/asset-production-vibe/src/lib.rs:2285` | - |  |
| `record` | 1 | `crates/asset-production-vibe/src/lib.rs:2321` | - |  |
| `required` | 2 | `crates/asset-production-vibe/src/lib.rs:2328` | - |  |
| `text` | 1 | `crates/asset-production-vibe/src/lib.rs:2331` | - |  |
| `num` | 1 | `crates/asset-production-vibe/src/lib.rs:2338` | - |  |
| `integer` | 2 | `crates/asset-production-vibe/src/lib.rs:2351` | - |  |
| `number` | 3 | `crates/asset-production-vibe/src/lib.rs:2358` | - |  |
| `count` | 4 | `crates/asset-production-vibe/src/lib.rs:2361` | - |  |
| `list` | 1 | `crates/asset-production-vibe/src/lib.rs:2369` | - |  |
| `boolean` | 3 | `crates/asset-production-vibe/src/lib.rs:2376` | - |  |
| `fields` | 2 | `crates/asset-production-vibe/src/lib.rs:2383` | - |  |
| `vector` | 1 | `crates/asset-production-vibe/src/lib.rs:2390` | - |  |
| `motor_axis_angle` | 2 | `crates/asset-production-vibe/src/living_world_anatomy/behavioral_hooks.rs:36` | - |  |
| `impl BehaviorMacro::from_str_name` | 1 | `crates/asset-production-vibe/src/living_world_anatomy/behavioral_hooks.rs:74` | - |  |
| `impl BehaviorMacro::as_str` | 1 | `crates/asset-production-vibe/src/living_world_anatomy/behavioral_hooks.rs:89` | - |  |
| `impl BehaviorMacro::default_hooks` | 1 | `crates/asset-production-vibe/src/living_world_anatomy/behavioral_hooks.rs:103` | - | Returns the baseline `SubElementHooks` preset for this whole-model macro before any |
| `impl SubElementHooks::with_overrides` | 2 | `crates/asset-production-vibe/src/living_world_anatomy/behavioral_hooks.rs:248` | - | Parses optional sub-element hook overrides from Vibe `Args` on top of `self`. |
| `impl SubElementHooks::apply_to_rig_pose` | 4 | `crates/asset-production-vibe/src/living_world_anatomy/behavioral_hooks.rs:306` | - | Applies the macro + sub-element hooks onto a `FaunaSkeletalRig10d` PGA motor pose. |
| `impl SubElementHooks::to_small_llm_json` | 2 | `crates/asset-production-vibe/src/living_world_anatomy/behavioral_hooks.rs:389` | - | Formats the compact ~22-token JSON command packet that a small (0.5B–4B) LLM emits. |
| `build_fauna_production_plan_json` | 2 | `crates/asset-production-vibe/src/living_world_anatomy/behavioral_hooks.rs:414` | - | Builds the complete **Model Production Plan** (`qualia.model-production-plan/v1`) for a Fauna |
| `build_flora_mycelium_production_plan_json` | 4 | `crates/asset-production-vibe/src/living_world_anatomy/behavioral_hooks.rs:485` | - | Builds the complete **Flora & Mycelial Neural Network Production Plan** |
| `fnv1a_60` | 1 | `crates/asset-production-vibe/src/living_world_anatomy/behavioral_hooks.rs:562` | - | Deterministic FNV-1a 60-bit hash (`lexicon.rs` mask `0x0FFF_FFFF_FFFF_FFFF`). |
| `push_nquin_48` | 10 | `crates/asset-production-vibe/src/living_world_anatomy/behavioral_hooks.rs:573` | semantics | Packs a single 48-byte Super-Quin (`NQuin`: `subject`, `predicate`, `object`, `context`, |
| `compile_model_logic_q42_bytes` | 2 | `crates/asset-production-vibe/src/living_world_anatomy/behavioral_hooks.rs:613` | - | Compiles a deterministic `.q42` (`Q42LOGIC` 64-byte header + 16 parity-verified 48-byte `NQuin` |
| `render_macro_behavior_cinema_frames` | 7 | `crates/asset-production-vibe/src/living_world_anatomy/behavioral_hooks.rs:764` | computational geometry | Renders an N-frame animated 3D cinema sequence driven by a `BehaviorMacro` and `SubElementHooks`. |
| `impl AssetHost<'_>::compile_botanical_organ_10d` | 2 | `crates/asset-production-vibe/src/living_world_anatomy/botanical_vertebrate_10d.rs:20` | computational geometry | Compiles a 4-scale botanical `.10d` organ container (`Scale 1` whole organism, `Scale 2` |
| `impl AssetHost<'_>::compile_vertebrate_anatomy_10d` | 2 | `crates/asset-production-vibe/src/living_world_anatomy/botanical_vertebrate_10d.rs:183` | computational geometry | Compiles a Scale-5 comparative vertebrate 3-layer `.10d` anatomy container (`Osteology`, |
| `attach_emf_qac_bundle` | 2 | `crates/asset-production-vibe/src/living_world_anatomy/botanical_vertebrate_10d.rs:521` | - |  |
| `store_raw_mesh` | 3 | `crates/asset-production-vibe/src/living_world_anatomy/botanical_vertebrate_10d.rs:541` | computational geometry |  |
| `test_host` | 2 | `crates/asset-production-vibe/src/living_world_anatomy/botanical_vertebrate_10d.rs:579` | - |  |
| `assert_emf_qac_bundle_handles` | 2 | `crates/asset-production-vibe/src/living_world_anatomy/botanical_vertebrate_10d.rs:589` | - |  |
| `test_compile_botanical_organ_10d_emits_emf_qac_bundle` | 0 | `crates/asset-production-vibe/src/living_world_anatomy/botanical_vertebrate_10d.rs:618` | - |  |
| `test_compile_vertebrate_anatomy_10d_emits_emf_qac_bundle` | 0 | `crates/asset-production-vibe/src/living_world_anatomy/botanical_vertebrate_10d.rs:645` | - |  |
| `sealed_leaf_keeps_opaque_lamina_and_translucent_tissue_draws_separate` | 0 | `crates/asset-production-vibe/src/living_world_anatomy/botanical_visual_tests.rs:10` | - |  |
| `flower_capsule_layout_is_separate_in_front_and_side_projections` | 0 | `crates/asset-production-vibe/src/living_world_anatomy/botanical_visual_tests.rs:72` | - |  |
| `resolve_corpus` | 3 | `crates/asset-production-vibe/src/living_world_anatomy/corpus_values.rs:24` | - |  |
| `load_corpus_bytes` | 1 | `crates/asset-production-vibe/src/living_world_anatomy/corpus_values.rs:84` | - |  |
| `vibe_record_to_json` | 1 | `crates/asset-production-vibe/src/living_world_anatomy/corpus_values.rs:92` | - |  |
| `is_radian` | 1 | `crates/asset-production-vibe/src/living_world_anatomy/corpus_values.rs:100` | - |  |
| `parse_rom_property` | 1 | `crates/asset-production-vibe/src/living_world_anatomy/corpus_values.rs:105` | semantics |  |
| `joint_rom_from_corpus` | 1 | `crates/asset-production-vibe/src/living_world_anatomy/corpus_values.rs:123` | - | Joint ranges taken from active corpus assertions. Each range cites its assertion. |
| `impl AssetHost<'_>::assemble_species_corpus` | 2 | `crates/asset-production-vibe/src/living_world_anatomy/corpus_values.rs:282` | - | `qualia.species.assemble_corpus`: validate a species document and seal it as `.q42`. |
| `conflict_summary` | 1 | `crates/asset-production-vibe/src/living_world_anatomy/corpus_values.rs:334` | - |  |
| `impl HumanAnatomyProfile::from_str_and_week` | 2 | `crates/asset-production-vibe/src/living_world_anatomy/human_welfare_anatomy.rs:49` | - |  |
| `impl HumanAnatomyProfile::slug` | 1 | `crates/asset-production-vibe/src/living_world_anatomy/human_welfare_anatomy.rs:80` | - |  |
| `impl HumanAnatomyProfile::label` | 1 | `crates/asset-production-vibe/src/living_world_anatomy/human_welfare_anatomy.rs:90` | - |  |
| `impl HumanWelfareMeasurements::compute` | 2 | `crates/asset-production-vibe/src/living_world_anatomy/human_welfare_anatomy.rs:137` | - |  |
| `impl HumanWelfareMeasurements::to_json_string` | 1 | `crates/asset-production-vibe/src/living_world_anatomy/human_welfare_anatomy.rs:259` | - |  |
| `build_human_welfare_anatomy_10d` | 6 | `crates/asset-production-vibe/src/living_world_anatomy/human_welfare_anatomy.rs:344` | - | Builds a complete 3-layer / 17-system Human Welfare & Maternal-Fetal `.10d` container |
| `compile_human_welfare_q42_bytes` | 2 | `crates/asset-production-vibe/src/living_world_anatomy/human_welfare_anatomy.rs:1273` | - | Compiles a deterministic 832-byte `.q42` (`Q42LOGIC`) welfare & maternal-fetal rule container |
| `apply_age_morphism` | 6 | `crates/asset-production-vibe/src/living_world_anatomy/human_welfare_anatomy.rs:1353` | - | Years lived and how old the person looks are separate. |
| `build_authored_part` | 9 | `crates/asset-production-vibe/src/living_world_anatomy/human_welfare_anatomy.rs:1401` | computational geometry | One Synth-authored part. The mesh is generated here. No external model is fetched. |
| `impl AssetHost<'_>::compile_human_welfare_anatomy_10d` | 2 | `crates/asset-production-vibe/src/living_world_anatomy/human_welfare_anatomy.rs:1538` | - | Morphism `hypermedia.manifold.compile_human_welfare_anatomy_10d`: |
| `canonical_joint` | 1 | `crates/asset-production-vibe/src/living_world_anatomy/joint_rom.rs:51` | - |  |
| `impl Axis::parse` | 1 | `crates/asset-production-vibe/src/living_world_anatomy/joint_rom.rs:67` | - |  |
| `impl Axis::as_str` | 1 | `crates/asset-production-vibe/src/living_world_anatomy/joint_rom.rs:76` | - |  |
| `impl AngleRange::contains` | 2 | `crates/asset-production-vibe/src/living_world_anatomy/joint_rom.rs:93` | - |  |
| `impl AngleRange::encloses` | 2 | `crates/asset-production-vibe/src/living_world_anatomy/joint_rom.rs:97` | - |  |
| `impl AngleRange::clamp` | 2 | `crates/asset-production-vibe/src/living_world_anatomy/joint_rom.rs:101` | - |  |
| `impl JointRom::axis` | 2 | `crates/asset-production-vibe/src/living_world_anatomy/joint_rom.rs:138` | - |  |
| `impl AxisRom::active_range` | 2 | `crates/asset-production-vibe/src/living_world_anatomy/joint_rom.rs:145` | - | The range a pose may use: the narrowed range when injured, otherwise the healthy range. |
| `impl AxisRom::classify` | 3 | `crates/asset-production-vibe/src/living_world_anatomy/joint_rom.rs:153` | - |  |
| `parse_range` | 2 | `crates/asset-production-vibe/src/living_world_anatomy/joint_rom.rs:164` | - |  |
| `check_keys` | 3 | `crates/asset-production-vibe/src/living_world_anatomy/joint_rom.rs:179` | - |  |
| `parse_joint` | 2 | `crates/asset-production-vibe/src/living_world_anatomy/joint_rom.rs:186` | - |  |
| `axis_citation` | 2 | `crates/asset-production-vibe/src/living_world_anatomy/joint_rom.rs:294` | - |  |
| `parse_joint_rom` | 1 | `crates/asset-production-vibe/src/living_world_anatomy/joint_rom.rs:327` | - | Parses the spec's optional `joints` list. Returns an empty list when absent. |
| `push_range` | 7 | `crates/asset-production-vibe/src/living_world_anatomy/joint_rom.rs:348` | - |  |
| `joint_rom_rules` | 1 | `crates/asset-production-vibe/src/living_world_anatomy/joint_rom.rs:367` | - | Compiles joint ranges into rules. Property IRIs are `q42:rom:<joint>:<axis>:<zone>{Neg,Pos}`, |
| `range_half_angle` | 1 | `crates/asset-production-vibe/src/living_world_anatomy/joint_rom.rs:461` | - |  |
| `normalize_quat_f64` | 1 | `crates/asset-production-vibe/src/living_world_anatomy/joint_rom.rs:466` | - |  |
| `quat_geodesic_rad` | 2 | `crates/asset-production-vibe/src/living_world_anatomy/joint_rom.rs:487` | - |  |
| `resolve_joint_identifier` | 1 | `crates/asset-production-vibe/src/living_world_anatomy/joint_rom.rs:504` | - |  |
| `impl SwingTwistConeSpec::from_joint_rom` | 1 | `crates/asset-production-vibe/src/living_world_anatomy/joint_rom.rs:517` | - | Upgrades a legacy axis-based [`JointRom`] into a coupled [`SwingTwistConeSpec`]. |
| `impl SwingTwistConeSpec::to_healthy_constraint` | 2 | `crates/asset-production-vibe/src/living_world_anatomy/joint_rom.rs:581` | - | Converts the active healthy (or narrowed injured) bounds into [`SwingTwistConeConstraint`]. |
| `impl SwingTwistConeSpec::to_injury_constraint` | 1 | `crates/asset-production-vibe/src/living_world_anatomy/joint_rom.rs:608` | - | Converts the injury limit bounds into [`SwingTwistConeConstraint`]. |
| `impl SwingTwistConeSpec::classify_quaternion` | 4 | `crates/asset-production-vibe/src/living_world_anatomy/joint_rom.rs:620` | 3d | Classifies quaternion `q` (`[w, x, y, z]`) into `Healthy`, `Strain`, or `Injury`. |
| `impl SwingTwistConeSpec::project_quaternion` | 4 | `crates/asset-production-vibe/src/living_world_anatomy/joint_rom.rs:638` | 3d | Projects quaternion `q` (`[w, x, y, z]`) into the active Swing-Twist reach cone. |
| `impl SwingTwistConeSpec::compile_rules` | 1 | `crates/asset-production-vibe/src/living_world_anatomy/joint_rom.rs:644` | - | Compiles this Swing-Twist cone into `Q42LOGIC` `Permit` / `Forbid` / `Obligate` rules. |
| `joint_rom_to_swing_twist_specs` | 1 | `crates/asset-production-vibe/src/living_world_anatomy/joint_rom.rs:778` | - | Converts a slice of legacy [`JointRom`] definitions into coupled [`SwingTwistConeSpec`]s. |
| `swing_twist_cone_rules` | 1 | `crates/asset-production-vibe/src/living_world_anatomy/joint_rom.rs:783` | - | Compiles coupled [`SwingTwistConeSpec`] definitions into `Q42LOGIC` rules. |
| `parse_nonneg_rad` | 2 | `crates/asset-production-vibe/src/living_world_anatomy/joint_rom.rs:787` | - |  |
| `parse_twist_axis` | 2 | `crates/asset-production-vibe/src/living_world_anatomy/joint_rom.rs:797` | - |  |
| `parse_swing_twist_entry` | 2 | `crates/asset-production-vibe/src/living_world_anatomy/joint_rom.rs:818` | - |  |
| `parse_swing_twist_specs` | 1 | `crates/asset-production-vibe/src/living_world_anatomy/joint_rom.rs:977` | - | Parses `joints` declarations as coupled [`SwingTwistConeSpec`] entries (supporting both |
| `find_cone_spec` | 2 | `crates/asset-production-vibe/src/living_world_anatomy/joint_rom.rs:998` | - |  |
| `is_joint_injured` | 2 | `crates/asset-production-vibe/src/living_world_anatomy/joint_rom.rs:1003` | - |  |
| `validate_pose_swing_twist` | 4 | `crates/asset-production-vibe/src/living_world_anatomy/joint_rom.rs:1012` | 3d | Validates every joint quaternion (`[w, x, y, z]`) in `pose` against `specs` with `laxity_scale`. |
| `project_pose_to_swing_twist_rom` | 4 | `crates/asset-production-vibe/src/living_world_anatomy/joint_rom.rs:1052` | 3d | Projects every joint quaternion (`[w, x, y, z]`) in `pose` into its active Swing-Twist reach cone |
| `axis_angle` | 2 | `crates/asset-production-vibe/src/living_world_anatomy/joint_rom.rs:1097` | - |  |
| `swing_twist_cone_spec_parses_did_q42_and_compiles_q42logic_rules` | 0 | `crates/asset-production-vibe/src/living_world_anatomy/joint_rom.rs:1104` | - |  |
| `validate_and_project_pose_swing_twist_supports_laxity_and_injury` | 0 | `crates/asset-production-vibe/src/living_world_anatomy/joint_rom.rs:1145` | - |  |
| `parse_optional_impostor_bake` | 1 | `crates/asset-production-vibe/src/living_world_anatomy/leaf_assembly_sealer.rs:57` | - |  |
| `impl AssetHost<'_>::assembly_frame_leaf_capacity` | 1 | `crates/asset-production-vibe/src/living_world_anatomy/leaf_assembly_sealer.rs:96` | - |  |
| `impl AssetHost<'_>::compose_assembly_10d` | 2 | `crates/asset-production-vibe/src/living_world_anatomy/leaf_assembly_sealer.rs:110` | - | Compose referenced archetypes from bytes admitted by the host. |
| `impl AssetHost<'_>::seal_leaf_assembly_10d` | 2 | `crates/asset-production-vibe/src/living_world_anatomy/leaf_assembly_sealer.rs:203` | - | Seal an assembly around an authored HOLO/MSTR/CBLD root frame. The HMC |
| `impl AssetHost<'_>::admit_leaf_assembly` | 4 | `crates/asset-production-vibe/src/living_world_anatomy/leaf_assembly_sealer.rs:261` | - |  |
| `parse_hex` | 1 | `crates/asset-production-vibe/src/living_world_anatomy/leaf_assembly_sealer.rs:322` | - |  |
| `parse_leaf` | 1 | `crates/asset-production-vibe/src/living_world_anatomy/leaf_assembly_sealer.rs:336` | - |  |
| `parse_placement` | 6 | `crates/asset-production-vibe/src/living_world_anatomy/leaf_assembly_sealer.rs:349` | semantics |  |
| `append_field` | 4 | `crates/asset-production-vibe/src/living_world_anatomy/leaf_assembly_sealer.rs:407` | - |  |
| `required_payload` | 2 | `crates/asset-production-vibe/src/living_world_anatomy/leaf_assembly_sealer.rs:422` | - |  |
| `preserve_frame_field` | 4 | `crates/asset-production-vibe/src/living_world_anatomy/leaf_assembly_sealer.rs:432` | - |  |
| `leaf_capacity` | 1 | `crates/asset-production-vibe/src/living_world_anatomy/leaf_assembly_sealer.rs:443` | - |  |
| `lexical` | 2 | `crates/asset-production-vibe/src/living_world_anatomy/leaf_assembly_sealer.rs:448` | semantics |  |
| `seal_assembly` | 3 | `crates/asset-production-vibe/src/living_world_anatomy/leaf_assembly_sealer.rs:461` | - |  |
| `blob` | 2 | `crates/asset-production-vibe/src/living_world_anatomy/leaf_assembly_sealer.rs:612` | - |  |
| `frame` | 0 | `crates/asset-production-vibe/src/living_world_anatomy/leaf_assembly_sealer.rs:621` | - |  |
| `preserves_authored_order_and_lexical_identity_without_leaf_geometry` | 0 | `crates/asset-production-vibe/src/living_world_anatomy/leaf_assembly_sealer.rs:666` | - |  |
| `compose_assembly_with_optional_emf_impostor_seals_impo_v2_and_companion_emf` | 0 | `crates/asset-production-vibe/src/living_world_anatomy/leaf_assembly_sealer.rs:700` | - |  |
| `opt_string` | 3 | `crates/asset-production-vibe/src/living_world_anatomy/mod.rs:48` | - |  |
| `opt_point3` | 3 | `crates/asset-production-vibe/src/living_world_anatomy/mod.rs:55` | - |  |
| `run_sector_physics_verification_step` | 2 | `crates/asset-production-vibe/src/living_world_anatomy/mod.rs:75` | physics | Runs a deterministic 3D XPBD + analytical SDF + 2-way continuum bridge + 4-wheel rover suspension |
| `impl AssetHost<'_>::living_world_anatomy_op` | 3 | `crates/asset-production-vibe/src/living_world_anatomy/mod.rs:296` | physics, 3d, semantics | Categorical operations dispatch for Wave 12 Living-World anatomy, fauna rigging, |
| `impl AssetHost<'_>::calibrate_biological_subject` | 2 | `crates/asset-production-vibe/src/living_world_anatomy/mod.rs:346` | - |  |
| `impl AssetHost<'_>::evaluate_mobility_fracture_risk` | 2 | `crates/asset-production-vibe/src/living_world_anatomy/mod.rs:495` | - |  |
| `parse_fauna_archetype` | 1 | `crates/asset-production-vibe/src/living_world_anatomy/mod.rs:659` | - |  |
| `authored_mesh_skin_is_sealed_and_checked` | 0 | `crates/asset-production-vibe/src/living_world_anatomy/mod.rs:694` | computational geometry |  |
| `wave12_living_world_morphisms_roundtrip` | 0 | `crates/asset-production-vibe/src/living_world_anatomy/mod.rs:790` | - |  |
| `test_calibrate_biological_subject_and_mobility_fracture_risk_dispatch` | 0 | `crates/asset-production-vibe/src/living_world_anatomy/mod.rs:866` | - |  |
| `parse` | 2 | `crates/asset-production-vibe/src/living_world_anatomy/portable_bind.rs:32` | - |  |
| `authored_wallaby_knee_has_continuous_ring_frames` | 0 | `crates/asset-production-vibe/src/living_world_anatomy/portable_bind.rs:71` | - |  |
| `incomplete_or_unknown_bind_landmarks_refuse` | 0 | `crates/asset-production-vibe/src/living_world_anatomy/portable_bind.rs:97` | - |  |
| `portable_authored_bind_seals_bilateral_weights_and_twenty_one_joints` | 0 | `crates/asset-production-vibe/src/living_world_anatomy/portable_bind.rs:105` | - |  |
| `build_anatomy_from_portable_scaffold` | 6 | `crates/asset-production-vibe/src/living_world_anatomy/portable_scaffold.rs:25` | - | Compiles a 3-layer `.10d` vertebrate anatomical twin from a species spec (VibeScript record |
| `emit_submesh_primitives` | 6 | `crates/asset-production-vibe/src/living_world_anatomy/portable_scaffold.rs:162` | - |  |
| `parse_layer` | 1 | `crates/asset-production-vibe/src/living_world_anatomy/portable_scaffold.rs:423` | - |  |
| `parse_joint` | 2 | `crates/asset-production-vibe/src/living_world_anatomy/portable_scaffold.rs:436` | - |  |
| `mirror_joint_for_binding` | 2 | `crates/asset-production-vibe/src/living_world_anatomy/portable_scaffold.rs:473` | - |  |
| `parse_vec2` | 1 | `crates/asset-production-vibe/src/living_world_anatomy/portable_scaffold.rs:491` | 2d |  |
| `parse_vec3` | 1 | `crates/asset-production-vibe/src/living_world_anatomy/portable_scaffold.rs:499` | 3d |  |
| `parse_rgba_raw` | 1 | `crates/asset-production-vibe/src/living_world_anatomy/portable_scaffold.rs:511` | - |  |
| `resolve_color` | 3 | `crates/asset-production-vibe/src/living_world_anatomy/portable_scaffold.rs:527` | - |  |
| `impl AssetHost<'_>::rig_biomechanical_archetype` | 2 | `crates/asset-production-vibe/src/living_world_anatomy/rig_ontology_continuum_frustum.rs:28` | - | Constructs and steps the 18-joint PGA `Motor` fauna skeletal rig (`FaunaSkeletalRig10d`), |
| `impl AssetHost<'_>::resolve_bound_10d` | 2 | `crates/asset-production-vibe/src/living_world_anatomy/rig_ontology_continuum_frustum.rs:279` | - |  |
| `impl AssetHost<'_>::query_anatomical_ontology_pin` | 2 | `crates/asset-production-vibe/src/living_world_anatomy/rig_ontology_continuum_frustum.rs:296` | 3d, semantics | Queries the closest canonical anatomical ontology pin (`CANONICAL_ANATOMICAL_PINS`, `32` pins) |
| `impl AssetHost<'_>::step_sector_continuum_3d` | 2 | `crates/asset-production-vibe/src/living_world_anatomy/rig_ontology_continuum_frustum.rs:366` | - | Runs the 3D XPBD + analytical SDF + 2-way continuum bridge + 4-wheel rover suspension |
| `impl AssetHost<'_>::synchronize_companion_frustum` | 2 | `crates/asset-production-vibe/src/living_world_anatomy/rig_ontology_continuum_frustum.rs:404` | 3d | Generates a multi-projector conical dome frustum cluster (`rows * cols` `ConicalDomeWedge`s) |
| `test_rig_biomechanical_archetype_emits_emf_qac_bundle` | 0 | `crates/asset-production-vibe/src/living_world_anatomy/rig_ontology_continuum_frustum.rs:489` | - |  |
| `impl RuleKind::parse` | 1 | `crates/asset-production-vibe/src/living_world_anatomy/rule_pack.rs:38` | - |  |
| `impl RuleKind::opcode` | 1 | `crates/asset-production-vibe/src/living_world_anatomy/rule_pack.rs:48` | - |  |
| `impl RuleKind::header_slot` | 1 | `crates/asset-production-vibe/src/living_world_anatomy/rule_pack.rs:57` | - |  |
| `impl RuleKind::defaults` | 1 | `crates/asset-production-vibe/src/living_world_anatomy/rule_pack.rs:66` | - |  |
| `impl RuleSpec::new` | 3 | `crates/asset-production-vibe/src/living_world_anatomy/rule_pack.rs:91` | - |  |
| `parse_claim_basis` | 1 | `crates/asset-production-vibe/src/living_world_anatomy/rule_pack.rs:106` | - |  |
| `basis_needs_assertion` | 1 | `crates/asset-production-vibe/src/living_world_anatomy/rule_pack.rs:117` | - |  |
| `validate_rule_citation` | 1 | `crates/asset-production-vibe/src/living_world_anatomy/rule_pack.rs:121` | - |  |
| `number` | 2 | `crates/asset-production-vibe/src/living_world_anatomy/rule_pack.rs:145` | - |  |
| `parse_lane` | 2 | `crates/asset-production-vibe/src/living_world_anatomy/rule_pack.rs:154` | - |  |
| `parse_rule` | 2 | `crates/asset-production-vibe/src/living_world_anatomy/rule_pack.rs:169` | - |  |
| `parse_id_list` | 2 | `crates/asset-production-vibe/src/living_world_anatomy/rule_pack.rs:225` | - |  |
| `parse_rules_value` | 1 | `crates/asset-production-vibe/src/living_world_anatomy/rule_pack.rs:243` | - | Parses a VibeScript list of rule records. |
| `archetype_default_rules` | 1 | `crates/asset-production-vibe/src/living_world_anatomy/rule_pack.rs:266` | - | The archetype-class default rules, identical to the legacy |
| `compile_rule_pack_q42` | 4 | `crates/asset-production-vibe/src/living_world_anatomy/rule_pack.rs:314` | - | Compiles rules into a `Q42LOGIC` container. Lamport clocks follow rule order, starting at 1. |
| `u32_at` | 2 | `crates/asset-production-vibe/src/living_world_anatomy/rule_pack.rs:364` | - |  |
| `u64_at` | 2 | `crates/asset-production-vibe/src/living_world_anatomy/rule_pack.rs:368` | - |  |
| `validate_q42_logic` | 1 | `crates/asset-production-vibe/src/living_world_anatomy/rule_pack.rs:374` | - | Validates a `Q42LOGIC` container: magic, version, length, per-kind counts, payload digest and |
| `impl SpecSource::as_str` | 1 | `crates/asset-production-vibe/src/living_world_anatomy/species_spec.rs:29` | - |  |
| `decode_cbor_ld` | 2 | `crates/asset-production-vibe/src/living_world_anatomy/species_spec.rs:37` | - |  |
| `resolve_species_spec` | 2 | `crates/asset-production-vibe/src/living_world_anatomy/species_spec.rs:50` | - | Returns the species spec from `spec` (or its legacy alias `scaffold`) and where it came from. |
| `species_model_id` | 2 | `crates/asset-production-vibe/src/living_world_anatomy/species_spec.rs:86` | - | The model id for rule packs: the spec's `species_id`, otherwise `fallback`. |
| `impl RulesSource::as_str` | 1 | `crates/asset-production-vibe/src/living_world_anatomy/species_spec.rs:103` | - |  |
| `resolve_rules` | 5 | `crates/asset-production-vibe/src/living_world_anatomy/species_spec.rs:120` | - | Resolves the `rules` argument into a validated `Q42LOGIC` container, appending `derived` |
| `vibe_value_to_json` | 1 | `crates/asset-production-vibe/src/living_world_anatomy/species_spec.rs:174` | - |  |
| `rec` | 1 | `crates/asset-production-vibe/src/living_world_anatomy/species_spec_tests.rs:9` | - |  |
| `s` | 1 | `crates/asset-production-vibe/src/living_world_anatomy/species_spec_tests.rs:18` | - |  |
| `v3` | 3 | `crates/asset-production-vibe/src/living_world_anatomy/species_spec_tests.rs:22` | - |  |
| `test_spec` | 0 | `crates/asset-production-vibe/src/living_world_anatomy/species_spec_tests.rs:26` | - |  |
| `rule` | 3 | `crates/asset-production-vibe/src/living_world_anatomy/species_spec_tests.rs:83` | - |  |
| `run` | 2 | `crates/asset-production-vibe/src/living_world_anatomy/species_spec_tests.rs:91` | - |  |
| `rule_pack_reproduces_legacy_hardcoded_packs` | 0 | `crates/asset-production-vibe/src/living_world_anatomy/species_spec_tests.rs:106` | - |  |
| `rule_pack_validation_rejects_corruption` | 0 | `crates/asset-production-vibe/src/living_world_anatomy/species_spec_tests.rs:124` | - |  |
| `rules_value_parsing_fails_closed` | 0 | `crates/asset-production-vibe/src/living_world_anatomy/species_spec_tests.rs:144` | - |  |
| `compile_vertebrate_anatomy_10d_is_stacked_ellipsoids_not_a_clinic_heart` | 0 | `crates/asset-production-vibe/src/living_world_anatomy/species_spec_tests.rs:170` | computational geometry | `compile_vertebrate_anatomy_10d` is a stacked-ellipsoid / primitive scaffold |
| `vertebrate_op_compiles_vibescript_spec_with_rules` | 0 | `crates/asset-production-vibe/src/living_world_anatomy/species_spec_tests.rs:208` | - |  |
| `vertebrate_op_default_rules_use_spec_species_id` | 0 | `crates/asset-production-vibe/src/living_world_anatomy/species_spec_tests.rs:227` | - |  |
| `vertebrate_op_accepts_validated_q42_input` | 0 | `crates/asset-production-vibe/src/living_world_anatomy/species_spec_tests.rs:247` | - |  |
| `vertebrate_op_rejects_non_vibescript_specs` | 0 | `crates/asset-production-vibe/src/living_world_anatomy/species_spec_tests.rs:273` | - |  |
| `with_field` | 3 | `crates/asset-production-vibe/src/living_world_anatomy/species_spec_tests.rs:292` | - |  |
| `range` | 2 | `crates/asset-production-vibe/src/living_world_anatomy/species_spec_tests.rs:300` | - |  |
| `ankle_joint` | 0 | `crates/asset-production-vibe/src/living_world_anatomy/species_spec_tests.rs:304` | - |  |
| `joints_json` | 1 | `crates/asset-production-vibe/src/living_world_anatomy/species_spec_tests.rs:328` | - |  |
| `joint_rom_parses_classifies_and_compiles` | 0 | `crates/asset-production-vibe/src/living_world_anatomy/species_spec_tests.rs:333` | - |  |
| `joint_rom_fails_closed` | 0 | `crates/asset-production-vibe/src/living_world_anatomy/species_spec_tests.rs:362` | - |  |
| `vertebrate_op_appends_joint_rules` | 0 | `crates/asset-production-vibe/src/living_world_anatomy/species_spec_tests.rs:394` | - |  |
| `vertebrate_op_accepts_cbor_ld_spec_input` | 0 | `crates/asset-production-vibe/src/living_world_anatomy/species_spec_tests.rs:414` | - |  |
| `range_assertion` | 4 | `crates/asset-production-vibe/src/living_world_anatomy/species_spec_tests.rs:443` | - |  |
| `corpus_joint_ranges_cite_assertion_ids_and_unsourced_rules_stay_assumptions` | 0 | `crates/asset-production-vibe/src/living_world_anatomy/species_spec_tests.rs:473` | - |  |
| `measured_joint_without_an_assertion_id_is_rejected` | 0 | `crates/asset-production-vibe/src/living_world_anatomy/species_spec_tests.rs:559` | - |  |
| `render_hero_rgba_frame` | 4 | `crates/asset-production-vibe/src/living_world_anatomy/turntable_render.rs:26` | - | Renders a 256x256 RGBA studio hero frame suitable for downstream Radiance / CDL / MaterialX morphisms. |
| `render_animated_cinema_frames` | 6 | `crates/asset-production-vibe/src/living_world_anatomy/turntable_render.rs:37` | 3d | Renders an N-frame animated 3D cinema sequence (`160x112` H.264 macroblock-aligned) combining |
| `render_cinema_rgba_frame_at` | 10 | `crates/asset-production-vibe/src/living_world_anatomy/turntable_render.rs:68` | - |  |
| `render_turnaround_sheet_png` | 4 | `crates/asset-production-vibe/src/living_world_anatomy/turntable_render.rs:181` | - | Renders a 3-panel (`900x420`) RGBA8 turnaround sheet PNG (`Side Profile`, `3/4 Hero`, `Front`). |
| `render_turnaround_4view_cutaway_png` | 4 | `crates/asset-production-vibe/src/living_world_anatomy/turntable_render.rs:237` | - | Renders a 5-panel (`1500x420`) 4-View + Mid-Plane Cutaway engineering studio sheet PNG |
| `init_turnaround_sheet_canvas` | 3 | `crates/asset-production-vibe/src/living_world_anatomy/turntable_render.rs:308` | 2d |  |
| `draw_panel_accent` | 4 | `crates/asset-production-vibe/src/living_world_anatomy/turntable_render.rs:341` | - |  |
| `visible_mesh_bounds` | 2 | `crates/asset-production-vibe/src/living_world_anatomy/turntable_render.rs:352` | computational geometry |  |
| `render_midplane_cutaway_panel` | 15 | `crates/asset-production-vibe/src/living_world_anatomy/turntable_render.rs:381` | - |  |
| `render_panel` | 15 | `crates/asset-production-vibe/src/living_world_anatomy/turntable_render.rs:601` | - |  |
| `render_panel_with_zbuf` | 16 | `crates/asset-production-vibe/src/living_world_anatomy/turntable_render.rs:640` | - |  |
| `encode_rgba_png` | 3 | `crates/asset-production-vibe/src/living_world_anatomy/turntable_render.rs:834` | - |  |
| `render_anatomical_blueprint_svg` | 5 | `crates/asset-production-vibe/src/living_world_anatomy/turntable_render.rs:851` | computational geometry | Renders a vector orthographic & anatomical callout blueprint SVG from a 3D mesh. |
| `v3_sub` | 2 | `crates/asset-production-vibe/src/living_world_anatomy/turntable_render.rs:961` | - |  |
| `v3_add` | 2 | `crates/asset-production-vibe/src/living_world_anatomy/turntable_render.rs:966` | - |  |
| `v3_scale` | 2 | `crates/asset-production-vibe/src/living_world_anatomy/turntable_render.rs:971` | - |  |
| `v3_dot` | 2 | `crates/asset-production-vibe/src/living_world_anatomy/turntable_render.rs:976` | - |  |
| `v3_cross` | 2 | `crates/asset-production-vibe/src/living_world_anatomy/turntable_render.rs:981` | - |  |
| `v3_norm` | 1 | `crates/asset-production-vibe/src/living_world_anatomy/turntable_render.rs:990` | - |  |
| `impl HlrBox::empty` | 0 | `crates/asset-production-vibe/src/living_world_anatomy/turntable_render.rs:1006` | - |  |
| `impl HlrBox::from_tri` | 3 | `crates/asset-production-vibe/src/living_world_anatomy/turntable_render.rs:1013` | - |  |
| `impl HlrBox::union` | 2 | `crates/asset-production-vibe/src/living_world_anatomy/turntable_render.rs:1028` | - |  |
| `impl HlrBox::hit_ray_forward` | 4 | `crates/asset-production-vibe/src/living_world_anatomy/turntable_render.rs:1044` | 3d |  |
| `impl HlrBvh::build` | 2 | `crates/asset-production-vibe/src/living_world_anatomy/turntable_render.rs:1085` | - |  |
| `impl HlrBvh::build_node` | 6 | `crates/asset-production-vibe/src/living_world_anatomy/turntable_render.rs:1124` | graph |  |
| `impl HlrBvh::ray_occluded` | 7 | `crates/asset-production-vibe/src/living_world_anatomy/turntable_render.rs:1186` | 3d |  |
| `ray_hits_triangle_forward` | 5 | `crates/asset-production-vibe/src/living_world_anatomy/turntable_render.rs:1235` | 3d |  |
| `resolve_hlr_view` | 1 | `crates/asset-production-vibe/src/living_world_anatomy/turntable_render.rs:1267` | - |  |
| `extract_hlr_topology_edges` | 4 | `crates/asset-production-vibe/src/living_world_anatomy/turntable_render.rs:1339` | - |  |
| `edge_is_feature_in_view` | 3 | `crates/asset-production-vibe/src/living_world_anatomy/turntable_render.rs:1418` | graph |  |
| `point_visible_in_hlr` | 5 | `crates/asset-production-vibe/src/living_world_anatomy/turntable_render.rs:1437` | 3d, graph |  |
| `eval_edge_hlr_spans` | 5 | `crates/asset-production-vibe/src/living_world_anatomy/turntable_render.rs:1460` | 3d, graph |  |
| `split_transition` | 10 | `crates/asset-production-vibe/src/living_world_anatomy/turntable_render.rs:1485` | 3d, graph |  |
| `format_hlr_dim` | 2 | `crates/asset-production-vibe/src/living_world_anatomy/turntable_render.rs:1549` | - |  |
| `escape_svg_text` | 1 | `crates/asset-production-vibe/src/living_world_anatomy/turntable_render.rs:1554` | - |  |
| `emit_horizontal_dim_leader` | 7 | `crates/asset-production-vibe/src/living_world_anatomy/turntable_render.rs:1569` | graph |  |
| `emit_vertical_dim_leader` | 7 | `crates/asset-production-vibe/src/living_world_anatomy/turntable_render.rs:1603` | graph |  |
| `cluster_interior_stops` | 3 | `crates/asset-production-vibe/src/living_world_anatomy/turntable_render.rs:1641` | - |  |
| `extract_hlr_input_mesh` | 2 | `crates/asset-production-vibe/src/living_world_anatomy/turntable_render.rs:1665` | computational geometry |  |
| `impl AssetHost<'_>::project_hlr_blueprint_svg` | 2 | `crates/asset-production-vibe/src/living_world_anatomy/turntable_render.rs:1713` | computational geometry, 3d | Projects a 3D mesh or `.10d` asset onto a multi-view orthographic Hidden-Line-Removed (HLR) |
| `test_host` | 0 | `crates/asset-production-vibe/src/living_world_anatomy/turntable_render.rs:2184` | - |  |
| `unit_cube_mesh` | 0 | `crates/asset-production-vibe/src/living_world_anatomy/turntable_render.rs:2196` | computational geometry |  |
| `concave_l_bracket_mesh` | 0 | `crates/asset-production-vibe/src/living_world_anatomy/turntable_render.rs:2224` | computational geometry |  |
| `turnaround_4view_cutaway_renders_1500x420_with_section_hatch` | 0 | `crates/asset-production-vibe/src/living_world_anatomy/turntable_render.rs:2267` | - |  |
| `hlr_blueprint_removes_quad_diagonals_occludes_back_edges_and_dims_concave_steps` | 0 | `crates/asset-production-vibe/src/living_world_anatomy/turntable_render.rs:2301` | - |  |
| `impl WhitegumMeshBuilder::new` | 0 | `crates/asset-production-vibe/src/living_world_anatomy/whitegum_canopy.rs:40` | - |  |
| `impl WhitegumMeshBuilder::begin_layer` | 3 | `crates/asset-production-vibe/src/living_world_anatomy/whitegum_canopy.rs:54` | - |  |
| `impl WhitegumMeshBuilder::end_layer` | 1 | `crates/asset-production-vibe/src/living_world_anatomy/whitegum_canopy.rs:64` | - |  |
| `impl WhitegumMeshBuilder::add_vertex` | 5 | `crates/asset-production-vibe/src/living_world_anatomy/whitegum_canopy.rs:80` | 3d |  |
| `impl WhitegumMeshBuilder::add_triangle` | 4 | `crates/asset-production-vibe/src/living_world_anatomy/whitegum_canopy.rs:90` | - |  |
| `impl WhitegumMeshBuilder::add_quad` | 5 | `crates/asset-production-vibe/src/living_world_anatomy/whitegum_canopy.rs:96` | - |  |
| `impl WhitegumMeshBuilder::add_curved_tube` | 6 | `crates/asset-production-vibe/src/living_world_anatomy/whitegum_canopy.rs:102` | - | Add a continuous, welded multi-station curved tube with parallel-transported ring frames. |
| `cubic_bezier` | 5 | `crates/asset-production-vibe/src/living_world_anatomy/whitegum_canopy.rs:211` | - | Evaluates a 4-point cubic Bezier curve at parameter `t` in `[0, 1]`. |
| `lerp_rgba` | 3 | `crates/asset-production-vibe/src/living_world_anatomy/whitegum_canopy.rs:224` | - |  |
| `build_whitegum_whole_organism_10d` | 2 | `crates/asset-production-vibe/src/living_world_anatomy/whitegum_canopy.rs:238` | - | Builds a high-craft Scale-1 Whole-Organism Whitegum / Ghost Gum (`Corymbia aparrerinja`) |
| `seal_whitegum_organ_10d` | 8 | `crates/asset-production-vibe/src/living_world_anatomy/whitegum_canopy.rs:836` | - |  |
| `impl WhitegumMeshBuilder::add_foliage_lobe` | 8 | `crates/asset-production-vibe/src/living_world_anatomy/whitegum_foliage.rs:6` | - |  |
| `deformed_foliage_has_outward_faces_finite_normals_and_no_pole_or_wrap_cracks` | 0 | `crates/asset-production-vibe/src/living_world_anatomy/whitegum_foliage.rs:119` | - |  |
| `dist2` | 2 | `crates/asset-production-vibe/src/locus_generative/fillet_resample_trim.rs:10` | - |  |
| `cubic_eval` | 5 | `crates/asset-production-vibe/src/locus_generative/fillet_resample_trim.rs:16` | - |  |
| `push_cubic` | 6 | `crates/asset-production-vibe/src/locus_generative/fillet_resample_trim.rs:26` | - |  |
| `print_arc_segments` | 3 | `crates/asset-production-vibe/src/locus_generative/fillet_resample_trim.rs:45` | - | Print-density sample count for a circular sweep; `min_seg` is the origin floor. |
| `impl AssetHost<'_>::locus_fillet` | 2 | `crates/asset-production-vibe/src/locus_generative/fillet_resample_trim.rs:56` | computational geometry, numerics | Corner filleting on a 2D polyline or closed polygon. |
| `impl AssetHost<'_>::locus_resample` | 2 | `crates/asset-production-vibe/src/locus_generative/fillet_resample_trim.rs:247` | - | Resample a 2D locus by uniform arc length count, fixed step length, or curvature weighting. |
| `impl AssetHost<'_>::locus_trim` | 2 | `crates/asset-production-vibe/src/locus_generative/fillet_resample_trim.rs:459` | numerics | Extract a sub-curve from normalized arc length [start, end] with exact linear interpolation. |
| `impl AssetHost<'_>::locus_generative_op` | 3 | `crates/asset-production-vibe/src/locus_generative/mod.rs:14` | - | Dispatch morphism operations for generative curve and geodesic path workflows. |
| `make_test_host` | 3 | `crates/asset-production-vibe/src/locus_generative/mod.rs:44` | - |  |
| `store_test_profile` | 2 | `crates/asset-production-vibe/src/locus_generative/mod.rs:58` | - |  |
| `store_test_mesh` | 1 | `crates/asset-production-vibe/src/locus_generative/mod.rs:64` | computational geometry |  |
| `test_locus_fillet_square` | 0 | `crates/asset-production-vibe/src/locus_generative/mod.rs:86` | - |  |
| `test_locus_fillet_chamfer` | 0 | `crates/asset-production-vibe/src/locus_generative/mod.rs:120` | - |  |
| `test_locus_resample_count` | 0 | `crates/asset-production-vibe/src/locus_generative/mod.rs:149` | - |  |
| `test_locus_resample_length_and_curvature` | 0 | `crates/asset-production-vibe/src/locus_generative/mod.rs:177` | - |  |
| `test_locus_trim` | 0 | `crates/asset-production-vibe/src/locus_generative/mod.rs:218` | - |  |
| `test_locus_bishop_rmf_cyclic` | 0 | `crates/asset-production-vibe/src/locus_generative/mod.rs:246` | - |  |
| `test_locus_shortest_edge_path` | 0 | `crates/asset-production-vibe/src/locus_generative/mod.rs:286` | graph |  |
| `test_unknown_op` | 0 | `crates/asset-production-vibe/src/locus_generative/mod.rs:316` | - |  |
| `polyline_svg_d` | 1 | `crates/asset-production-vibe/src/locus_generative/mod.rs:324` | - |  |
| `svg_num` | 1 | `crates/asset-production-vibe/src/locus_generative/mod.rs:326` | - |  |
| `test_locus_fillet_g2_print_density_svg_path_roundtrip` | 0 | `crates/asset-production-vibe/src/locus_generative/mod.rs:344` | - |  |
| `impl Ord for DijkstraItem::cmp` | 2 | `crates/asset-production-vibe/src/locus_generative/rmf_geodesic.rs:23` | - |  |
| `impl PartialOrd for DijkstraItem::partial_cmp` | 2 | `crates/asset-production-vibe/src/locus_generative/rmf_geodesic.rs:34` | - |  |
| `impl AssetHost<'_>::locus_bishop_rmf_cyclic` | 2 | `crates/asset-production-vibe/src/locus_generative/rmf_geodesic.rs:41` | - | Cyclic double-reflection Bishop rotation-minimizing frame (RMF) generator along a 3D path. |
| `impl AssetHost<'_>::locus_shortest_edge_path` | 2 | `crates/asset-production-vibe/src/locus_generative/rmf_geodesic.rs:135` | graph | Shortest edge path across a 3D triangle manifold using deterministic Dijkstra search. |
| `impl AssetHost<'_>::locus_ext` | 3 | `crates/asset-production-vibe/src/locus_ops.rs:7` | - |  |
| `impl AssetHost<'_>::locus_spline` | 2 | `crates/asset-production-vibe/src/locus_ops.rs:19` | - |  |
| `impl AssetHost<'_>::locus_offset` | 2 | `crates/asset-production-vibe/src/locus_ops.rs:71` | - |  |
| `impl AssetHost<'_>::locus_boolean` | 2 | `crates/asset-production-vibe/src/locus_ops.rs:138` | - |  |
| `impl AssetHost<'_>::locus_stroke_to_locus` | 2 | `crates/asset-production-vibe/src/locus_ops.rs:207` | - |  |
| `impl AssetHost<'_>::store_locus_profile` | 2 | `crates/asset-production-vibe/src/locus_ops.rs:228` | - |  |
| `parse_locus_points` | 3 | `crates/asset-production-vibe/src/locus_ops.rs:249` | 2d |  |
| `to_clean_points` | 1 | `crates/asset-production-vibe/src/locus_ops.rs:265` | - |  |
| `offset_polygon` | 3 | `crates/asset-production-vibe/src/locus_ops.rs:289` | computational geometry, 2d |  |
| `stroke_open` | 2 | `crates/asset-production-vibe/src/locus_ops.rs:368` | 2d |  |
| `stroke_closed` | 2 | `crates/asset-production-vibe/src/locus_ops.rs:479` | 2d |  |
| `opt_str` | 3 | `crates/asset-production-vibe/src/locus_sketch_warp_geospatial.rs:11` | - |  |
| `snap0` | 1 | `crates/asset-production-vibe/src/locus_sketch_warp_geospatial.rs:18` | - |  |
| `svg_num` | 1 | `crates/asset-production-vibe/src/locus_sketch_warp_geospatial.rs:27` | - | Fixed-point SVG number; kills signed zero so stills are bit-stable. |
| `polyline_svg_d` | 1 | `crates/asset-production-vibe/src/locus_sketch_warp_geospatial.rs:33` | - |  |
| `segment_is_ruled` | 2 | `crates/asset-production-vibe/src/locus_sketch_warp_geospatial.rs:52` | numerics | Ruled/linear cubics stay named two-point spans (no print-density tessellation). |
| `path_svg_d` | 1 | `crates/asset-production-vibe/src/locus_sketch_warp_geospatial.rs:69` | - |  |
| `print_cubic_n` | 1 | `crates/asset-production-vibe/src/locus_sketch_warp_geospatial.rs:108` | - |  |
| `densify_print` | 1 | `crates/asset-production-vibe/src/locus_sketch_warp_geospatial.rs:118` | - |  |
| `push_pt` | 2 | `crates/asset-production-vibe/src/locus_sketch_warp_geospatial.rs:140` | - |  |
| `point_on_span` | 3 | `crates/asset-production-vibe/src/locus_sketch_warp_geospatial.rs:151` | - |  |
| `collapse_collinear` | 1 | `crates/asset-production-vibe/src/locus_sketch_warp_geospatial.rs:164` | numerics | Drop interior samples on ruled/linear spans so they stay named two-point profiles. |
| `profile_from_path` | 1 | `crates/asset-production-vibe/src/locus_sketch_warp_geospatial.rs:195` | - |  |
| `impl AssetHost<'_>::solve_parametric_sketch` | 2 | `crates/asset-production-vibe/src/locus_sketch_warp_geospatial.rs:230` | numerics | 120: `hypermedia.locus.solve_parametric_sketch` (`locus-parametric-solver` + `drafting-geometry`) |
| `impl AssetHost<'_>::pathfinder_warp_envelope` | 2 | `crates/asset-production-vibe/src/locus_sketch_warp_geospatial.rs:368` | - | 121: `hypermedia.locus.pathfinder_warp_envelope` (`vector-locus-pathops` + `vector-locus-geometry`) |
| `impl AssetHost<'_>::transcode_geospatial_vector` | 2 | `crates/asset-production-vibe/src/locus_sketch_warp_geospatial.rs:514` | - | 122: `hypermedia.locus.transcode_geospatial_vector` (`locus-geospatial-codecs`) |
| `locus_manifold_domain_composable_artifacts_and_handles` | 0 | `crates/asset-production-vibe/src/locus_sketch_warp_geospatial.rs:591` | - |  |
| `svg_bytes` | 2 | `crates/asset-production-vibe/src/locus_sketch_warp_geospatial.rs:693` | - |  |
| `svg_path_d` | 1 | `crates/asset-production-vibe/src/locus_sketch_warp_geospatial.rs:701` | - |  |
| `make_host` | 2 | `crates/asset-production-vibe/src/locus_sketch_warp_geospatial.rs:708` | - |  |
| `locus_sketch_svg_path_roundtrip_bit_stable` | 0 | `crates/asset-production-vibe/src/locus_sketch_warp_geospatial.rs:719` | - |  |
| `locus_warp_print_density_svg_path_roundtrip` | 0 | `crates/asset-production-vibe/src/locus_sketch_warp_geospatial.rs:748` | - |  |
| `locus_warp_live_corners_90deg_setback_not_l_vs_c` | 0 | `crates/asset-production-vibe/src/locus_sketch_warp_geospatial.rs:813` | - |  |
| `clamp` | 3 | `crates/asset-production-vibe/src/m64_domain_emitters/catchment_strata.rs:26` | - |  |
| `smoothstep` | 3 | `crates/asset-production-vibe/src/m64_domain_emitters/catchment_strata.rs:31` | - |  |
| `cotter_river_x` | 1 | `crates/asset-production-vibe/src/m64_domain_emitters/catchment_strata.rs:38` | - | Authoritative S-meandering Cotter River thalweg X-centreline `river_x(z)` for `z in [-310, +310] m`. |
| `cotter_channel_tangent_xz` | 1 | `crates/asset-production-vibe/src/m64_domain_emitters/catchment_strata.rs:49` | - | Analytical derivative `d(river_x)/dz` and normalized downstream 2D channel-tangent vector `(tx, tz)`. |
| `cotter_channel_half_width` | 1 | `crates/asset-production-vibe/src/m64_domain_emitters/catchment_strata.rs:58` | - | Local half-width of the active Cotter River wet channel at longitudinal station `z`. |
| `core_noise` | 2 | `crates/asset-production-vibe/src/m64_domain_emitters/catchment_strata.rs:64` | - |  |
| `core_height` | 2 | `crates/asset-production-vibe/src/m64_domain_emitters/catchment_strata.rs:72` | - |  |
| `outer_height` | 2 | `crates/asset-production-vibe/src/m64_domain_emitters/catchment_strata.rs:86` | - |  |
| `natural_height` | 2 | `crates/asset-production-vibe/src/m64_domain_emitters/catchment_strata.rs:137` | - |  |
| `cotter_terrain_height` | 2 | `crates/asset-production-vibe/src/m64_domain_emitters/catchment_strata.rs:151` | - | Exact scene-local elevation `y` (metres relative to `531.40 m AHD`) matching `site/world/terrain.js`. |
| `cotter_water_surface_y` | 1 | `crates/asset-production-vibe/src/m64_domain_emitters/catchment_strata.rs:166` | - | Monotonically non-increasing downstream hydraulic grade `y_water(z)` (metres in scene-local frame) |
| `point_to_segment_dist` | 6 | `crates/asset-production-vibe/src/m64_domain_emitters/catchment_strata.rs:178` | - |  |
| `classify_road_and_community_grounds` | 2 | `crates/asset-production-vibe/src/m64_domain_emitters/catchment_strata.rs:200` | - | Classify whether `(x, z)` lies on the sealed Cotter Road corridor or Community Grounds |
| `impl Default for CotterCatchmentM64Config::default` | 0 | `crates/asset-production-vibe/src/m64_domain_emitters/catchment_strata.rs:250` | - |  |
| `impl CotterCatchmentM64Config::for_terrain_slug` | 1 | `crates/asset-production-vibe/src/m64_domain_emitters/catchment_strata.rs:263` | - | Resolve region-accurate GDA2020 `[lat_deg, lon_deg]` and positive AHD vertical datum (metres) |
| `build_cotter_strata_cell` | 3 | `crates/asset-production-vibe/src/m64_domain_emitters/catchment_strata.rs:294` | - |  |
| `build_cotter_bend_catchment_m64` | 1 | `crates/asset-production-vibe/src/m64_domain_emitters/catchment_strata.rs:401` | - | Compile the authoritative Cotter Bend `catchment-600m.m64` (`Mode 0x02`) container. |
| `f16_bits` | 1 | `crates/asset-production-vibe/src/m64_domain_emitters/domain_modes.rs:27` | - |  |
| `is_fungal_slug` | 1 | `crates/asset-production-vibe/src/m64_domain_emitters/domain_modes.rs:79` | - |  |
| `impl FloraHoloSpec::for_species` | 3 | `crates/asset-production-vibe/src/m64_domain_emitters/domain_modes.rs:88` | computational geometry | Derive realistic Australian and global biosphere parameters from species slug & bounding dimensions. |
| `build_flora_holo_m64` | 1 | `crates/asset-production-vibe/src/m64_domain_emitters/domain_modes.rs:180` | graph | Build a compact hierarchical `Mode 0x01` (`M64HoloRecord`) botanical container (`<= 4 KB`, 32 segments) |
| `impl BioTissueSpec::for_entity` | 4 | `crates/asset-production-vibe/src/m64_domain_emitters/domain_modes.rs:423` | computational geometry |  |
| `build_fauna_or_anatomy_bio_tissue_m64` | 1 | `crates/asset-production-vibe/src/m64_domain_emitters/domain_modes.rs:465` | - | Build a `16×16×16` `LRM3` Hilbert brick of `Mode 0x05` (`M64BioTissueRecord`) parameterized by |
| `impl MadeShellSpec::for_artefact` | 3 | `crates/asset-production-vibe/src/m64_domain_emitters/domain_modes.rs:807` | computational geometry |  |
| `closed_structural_hull_mesh` | 2 | `crates/asset-production-vibe/src/m64_domain_emitters/domain_modes.rs:846` | computational geometry |  |
| `pack_shell_structural_flags` | 1 | `crates/asset-production-vibe/src/m64_domain_emitters/domain_modes.rs:917` | - | Pack structural physical traits into `M64ShellRecord.flags`: |
| `build_made_world_shell_m64` | 1 | `crates/asset-production-vibe/src/m64_domain_emitters/domain_modes.rs:932` | - | Build a `Mode 0x04` (`M64ShellRecord`) B-Rep structural shell container verified with per-record `CRC-32C`. |
| `impl CelestialGeodeticSpec::for_body` | 1 | `crates/asset-production-vibe/src/m64_domain_emitters/domain_modes.rs:1096` | - |  |
| `build_celestial_point_m64` | 1 | `crates/asset-production-vibe/src/m64_domain_emitters/domain_modes.rs:1116` | - | Build a spherical Fibonacci-lattice geodetic `Mode 0x00` (`M64PointRecord`) container (`64` anchor points). |
| `impl M64EntityDomain::expected_record_mode` | 1 | `crates/asset-production-vibe/src/m64_domain_emitters/mod.rs:53` | - | Canonical `.m64` `chunk_record_mode` byte for this entity domain. |
| `impl M64EntityDomain::mode_tag` | 1 | `crates/asset-production-vibe/src/m64_domain_emitters/mod.rs:64` | - | Canonical VibeScript `record_mode` token. |
| `impl M64EntityDomain::canonical_filename` | 2 | `crates/asset-production-vibe/src/m64_domain_emitters/mod.rs:75` | - | Canonical output filename `<slug>-<suffix>.m64` per `04-M64-CORPUS-AND-WORLD-CONTINUITY-PLAN.md` §3.1. |
| `classify_m64_entity_domain` | 4 | `crates/asset-production-vibe/src/m64_domain_emitters/mod.rs:287` | - | Deterministically classify any Webizen asset repository or authoring request into its |
| `validate_domain_m64_bytes` | 2 | `crates/asset-production-vibe/src/m64_domain_emitters/mod.rs:453` | - | Fail-closed structural, cryptographic, and domain-authenticity validator for `.m64` files. |
| `regenerate_domain_m64_bytes` | 5 | `crates/asset-production-vibe/src/m64_domain_emitters/mod.rs:617` | computational geometry | Deterministically regenerate a domain-authentic `.m64` container for `(domain, slug, org_hint)` |
| `domain_classifier_routes_all_136_corpus_cohorts_accurately` | 0 | `crates/asset-production-vibe/src/m64_domain_emitters/tests.rs:15` | - |  |
| `cotter_bend_catchment_600m_m64_has_positive_ahd_roadbase_and_river_tangent_flow` | 0 | `crates/asset-production-vibe/src/m64_domain_emitters/tests.rs:69` | - |  |
| `flora_fauna_anatomy_made_world_and_celestial_emitters_pass_and_reject_wrong_mode` | 0 | `crates/asset-production-vibe/src/m64_domain_emitters/tests.rs:148` | - |  |
| `regional_terrain_slugs_and_bush_soundscapes_regenerate_positive_ahd_strata_and_holo` | 0 | `crates/asset-production-vibe/src/m64_domain_emitters/tests.rs:284` | - |  |
| `multi_kingdom_fungi_lichen_bryophyte_kelp_and_groundcover_emit_holo_m64` | 0 | `crates/asset-production-vibe/src/m64_domain_emitters/tests.rs:349` | - |  |
| `opt_str` | 3 | `crates/asset-production-vibe/src/manifold_assembly_bim_erosion.rs:6` | - |  |
| `impl AssetHost<'_>::sweep_assembly_profile` | 2 | `crates/asset-production-vibe/src/manifold_assembly_bim_erosion.rs:16` | - | 123: `hypermedia.manifold.sweep_assembly_profile` |
| `impl AssetHost<'_>::compile_bim_ifc4` | 2 | `crates/asset-production-vibe/src/manifold_assembly_bim_erosion.rs:403` | - | 124: `hypermedia.manifold.compile_bim_ifc4` |
| `impl AssetHost<'_>::erode_geomorphic_heightfield` | 2 | `crates/asset-production-vibe/src/manifold_assembly_bim_erosion.rs:540` | - | 125: `hypermedia.manifold.erode_geomorphic_heightfield` |
| `catmull_rom_axis` | 5 | `crates/asset-production-vibe/src/manifold_assembly_bim_erosion.rs:684` | - |  |
| `densify_axis_cubic` | 2 | `crates/asset-production-vibe/src/manifold_assembly_bim_erosion.rs:698` | - |  |
| `step_real` | 1 | `crates/asset-production-vibe/src/manifold_assembly_bim_erosion.rs:736` | - |  |
| `ifc4_roundtrip_wall` | 1 | `crates/asset-production-vibe/src/manifold_assembly_bim_erosion.rs:744` | - |  |
| `make_test_host` | 2 | `crates/asset-production-vibe/src/manifold_assembly_bim_erosion.rs:780` | - |  |
| `vec3` | 3 | `crates/asset-production-vibe/src/manifold_assembly_bim_erosion.rs:793` | 3d |  |
| `assembly_smooth_shading_retains_shared_vertex_normals` | 0 | `crates/asset-production-vibe/src/manifold_assembly_bim_erosion.rs:798` | 3d |  |
| `test_manifold_sweep_assembly_linear_and_cubic` | 0 | `crates/asset-production-vibe/src/manifold_assembly_bim_erosion.rs:819` | numerics |  |
| `test_manifold_sweep_cubic_densify_caps_at_4096` | 0 | `crates/asset-production-vibe/src/manifold_assembly_bim_erosion.rs:873` | - |  |
| `test_manifold_compile_bim_ifc4_roundtrip` | 0 | `crates/asset-production-vibe/src/manifold_assembly_bim_erosion.rs:919` | - |  |
| `impl AssetHost<'_>::manifold_evaluate_field` | 2 | `crates/asset-production-vibe/src/manifold_fields_sdf/fields_instances.rs:12` | - |  |
| `impl AssetHost<'_>::manifold_instance_on_points` | 2 | `crates/asset-production-vibe/src/manifold_fields_sdf/fields_instances.rs:422` | - |  |
| `impl AssetHost<'_>::manifold_realize_instances` | 2 | `crates/asset-production-vibe/src/manifold_fields_sdf/fields_instances.rs:553` | - |  |
| `p_sub` | 2 | `crates/asset-production-vibe/src/manifold_fields_sdf/mod.rs:30` | - |  |
| `p_add` | 2 | `crates/asset-production-vibe/src/manifold_fields_sdf/mod.rs:35` | - |  |
| `p_scale` | 2 | `crates/asset-production-vibe/src/manifold_fields_sdf/mod.rs:40` | - |  |
| `p_dot` | 2 | `crates/asset-production-vibe/src/manifold_fields_sdf/mod.rs:45` | - |  |
| `p_cross` | 2 | `crates/asset-production-vibe/src/manifold_fields_sdf/mod.rs:50` | - |  |
| `p_len_sq` | 1 | `crates/asset-production-vibe/src/manifold_fields_sdf/mod.rs:59` | - |  |
| `p_normalize` | 1 | `crates/asset-production-vibe/src/manifold_fields_sdf/mod.rs:64` | - |  |
| `impl AssetHost<'_>::manifold_fields_sdf_op` | 3 | `crates/asset-production-vibe/src/manifold_fields_sdf/mod.rs:78` | - | Dispatch entrypoint for Wave 7 Manifold Lazy Fields, SDF Bricks, Instancing & Botany. |
| `impl AssetHost<'_>::store_mesh_positions` | 3 | `crates/asset-production-vibe/src/manifold_fields_sdf/mod.rs:113` | computational geometry | Stores a 3D Mesh artifact validating budgets and finite bounds. |
| `impl AssetHost<'_>::manifold_mesh_to_sdf_brick` | 2 | `crates/asset-production-vibe/src/manifold_fields_sdf/mod.rs:153` | computational geometry |  |
| `make_test_host` | 3 | `crates/asset-production-vibe/src/manifold_fields_sdf/mod.rs:251` | - |  |
| `store_test_cube` | 1 | `crates/asset-production-vibe/src/manifold_fields_sdf/mod.rs:265` | - |  |
| `mesh_seals_local_refinement_and_resolves_both_iris` | 0 | `crates/asset-production-vibe/src/manifold_fields_sdf/mod.rs:295` | computational geometry |  |
| `test_evaluate_field_lazy_chunking` | 0 | `crates/asset-production-vibe/src/manifold_fields_sdf/mod.rs:326` | - |  |
| `test_evaluate_field_clay_add_displaces_near_brush` | 0 | `crates/asset-production-vibe/src/manifold_fields_sdf/mod.rs:360` | - |  |
| `test_mesh_to_sdf_brick_and_dual_contouring_roundtrip` | 0 | `crates/asset-production-vibe/src/manifold_fields_sdf/mod.rs:429` | computational geometry |  |
| `test_instance_on_points_and_realize` | 0 | `crates/asset-production-vibe/src/manifold_fields_sdf/mod.rs:496` | - |  |
| `test_fspm_vascular_grow_botany` | 0 | `crates/asset-production-vibe/src/manifold_fields_sdf/mod.rs:537` | - |  |
| `impl AssetHost<'_>::manifold_sdf_brick_to_mesh` | 2 | `crates/asset-production-vibe/src/manifold_fields_sdf/sdf_botany.rs:16` | computational geometry |  |
| `impl AssetHost<'_>::manifold_fspm_vascular_grow` | 2 | `crates/asset-production-vibe/src/manifold_fields_sdf/sdf_botany.rs:278` | - |  |
| `workspace_mesh` | 2 | `crates/asset-production-vibe/src/manifold_fields_sdf/sdf_brick_v2.rs:16` | computational geometry |  |
| `fit_mesh` | 2 | `crates/asset-production-vibe/src/manifold_fields_sdf/sdf_brick_v2.rs:26` | computational geometry, semantics |  |
| `base_10d` | 2 | `crates/asset-production-vibe/src/manifold_fields_sdf/sdf_brick_v2.rs:40` | - |  |
| `refinement_bounds` | 1 | `crates/asset-production-vibe/src/manifold_fields_sdf/sdf_brick_v2.rs:50` | - |  |
| `point` | 1 | `crates/asset-production-vibe/src/manifold_fields_sdf/sdf_brick_v2.rs:61` | - |  |
| `triplets` | 1 | `crates/asset-production-vibe/src/manifold_fields_sdf/sdf_brick_v2.rs:69` | - |  |
| `impl BrickBake::new` | 6 | `crates/asset-production-vibe/src/manifold_fields_sdf/sdf_brick_v2.rs:82` | - |  |
| `impl BrickBake::position` | 3 | `crates/asset-production-vibe/src/manifold_fields_sdf/sdf_brick_v2.rs:113` | - |  |
| `impl BrickBake::empty_record` | 2 | `crates/asset-production-vibe/src/manifold_fields_sdf/sdf_brick_v2.rs:121` | - |  |
| `impl BrickBake::sample_record` | 3 | `crates/asset-production-vibe/src/manifold_fields_sdf/sdf_brick_v2.rs:131` | - |  |
| `impl BrickBake::sample_mesh` | 4 | `crates/asset-production-vibe/src/manifold_fields_sdf/sdf_brick_v2.rs:161` | computational geometry |  |
| `impl BrickBake::touches` | 3 | `crates/asset-production-vibe/src/manifold_fields_sdf/sdf_brick_v2.rs:193` | - |  |
| `impl DenseSdf<'a>::parse` | 1 | `crates/asset-production-vibe/src/manifold_fields_sdf/sdf_brick_v2.rs:208` | - |  |
| `impl DenseSdf<'a>::distance` | 3 | `crates/asset-production-vibe/src/manifold_fields_sdf/sdf_brick_v2.rs:229` | - |  |
| `impl AssetHost<'_>::fit_holographic_v2` | 2 | `crates/asset-production-vibe/src/manifold_fields_sdf/sdf_brick_v2.rs:240` | - |  |
| `impl AssetHost<'_>::seal_sdf_brick_10d` | 2 | `crates/asset-production-vibe/src/manifold_fields_sdf/sdf_brick_v2.rs:253` | - |  |
| `impl AssetHost<'_>::sample_mesh_bricks` | 6 | `crates/asset-production-vibe/src/manifold_fields_sdf/sdf_brick_v2.rs:320` | computational geometry |  |
| `impl AssetHost<'_>::sample_dense_bricks` | 5 | `crates/asset-production-vibe/src/manifold_fields_sdf/sdf_brick_v2.rs:420` | - |  |
| `impl SamplingBudget<'_>::step` | 1 | `crates/asset-production-vibe/src/manifold_fields_sdf/triangle_field.rs:20` | - |  |
| `point` | 1 | `crates/asset-production-vibe/src/manifold_fields_sdf/triangle_field.rs:35` | - |  |
| `bounds` | 1 | `crates/asset-production-vibe/src/manifold_fields_sdf/triangle_field.rs:43` | computational geometry, graph |  |
| `impl TriangleField<'a>::build` | 1 | `crates/asset-production-vibe/src/manifold_fields_sdf/triangle_field.rs:48` | computational geometry |  |
| `impl TriangleField<'a>::triangle` | 2 | `crates/asset-production-vibe/src/manifold_fields_sdf/triangle_field.rs:97` | - |  |
| `impl TriangleField<'a>::distance` | 3 | `crates/asset-production-vibe/src/manifold_fields_sdf/triangle_field.rs:102` | graph | Query work is charged on every visited node and evaluated primitive. |
| `impl TriangleField<'a>::parity` | 4 | `crates/asset-production-vibe/src/manifold_fields_sdf/triangle_field.rs:158` | 3d |  |
| `ray_intersects_bounds` | 3 | `crates/asset-production-vibe/src/manifold_fields_sdf/triangle_field.rs:206` | 3d, graph |  |
| `impl BvhStack::new` | 0 | `crates/asset-production-vibe/src/manifold_fields_sdf/triangle_field.rs:225` | - |  |
| `impl BvhStack::push` | 2 | `crates/asset-production-vibe/src/manifold_fields_sdf/triangle_field.rs:232` | graph |  |
| `impl BvhStack::pop` | 1 | `crates/asset-production-vibe/src/manifold_fields_sdf/triangle_field.rs:241` | - |  |
| `impl AssetHost<'_>::configure_interactive_cutaway` | 2 | `crates/asset-production-vibe/src/manifold_interactive_cutaway.rs:19` | - |  |
| `cutaway_source` | 2 | `crates/asset-production-vibe/src/manifold_interactive_cutaway.rs:93` | - |  |
| `impl PickGroup::json` | 1 | `crates/asset-production-vibe/src/manifold_interactive_cutaway.rs:123` | - |  |
| `standalone` | 2 | `crates/asset-production-vibe/src/manifold_interactive_cutaway.rs:135` | - |  |
| `assembly` | 5 | `crates/asset-production-vibe/src/manifold_interactive_cutaway.rs:160` | - |  |
| `impl AssetHost<'_>::bake_gaussian_surfels_10d` | 2 | `crates/asset-production-vibe/src/manifold_lod_sections.rs:65` | - |  |
| `impl AssetHost<'_>::consolidate_anisotropic_surfels_10d` | 2 | `crates/asset-production-vibe/src/manifold_lod_sections.rs:144` | - | Consolidate anisotropic 2DGS surfels (`SURF1`) via 2x2 tangent-plane covariance, |
| `impl AssetHost<'_>::audit_deadload_structural_equilibrium` | 2 | `crates/asset-production-vibe/src/manifold_lod_sections.rs:349` | computational geometry, economics | Deterministic 3D dead-load structural equilibrium audit evaluating multi-part rigid / |
| `extract_mesh_from_arg` | 2 | `crates/asset-production-vibe/src/manifold_lod_sections.rs:519` | computational geometry |  |
| `parse_explicit_surfel_records` | 1 | `crates/asset-production-vibe/src/manifold_lod_sections.rs:529` | - |  |
| `auto_generate_surfels_from_mesh` | 1 | `crates/asset-production-vibe/src/manifold_lod_sections.rs:587` | computational geometry |  |
| `gravity_axes` | 1 | `crates/asset-production-vibe/src/manifold_lod_sections.rs:626` | - |  |
| `decompose_mesh_into_parts` | 3 | `crates/asset-production-vibe/src/manifold_lod_sections.rs:653` | computational geometry |  |
| `decode_pga_motor_to_f64` | 1 | `crates/asset-production-vibe/src/manifold_lod_sections.rs:825` | - |  |
| `extract_parts_from_10d` | 3 | `crates/asset-production-vibe/src/manifold_lod_sections.rs:839` | - |  |
| `source_10d` | 2 | `crates/asset-production-vibe/src/manifold_lod_sections.rs:1004` | - |  |
| `require_holographic_leaf` | 1 | `crates/asset-production-vibe/src/manifold_lod_sections.rs:1016` | - |  |
| `bake_clusters` | 2 | `crates/asset-production-vibe/src/manifold_lod_sections.rs:1043` | computational geometry |  |
| `surfel_header` | 2 | `crates/asset-production-vibe/src/manifold_lod_sections.rs:1103` | - |  |
| `section` | 2 | `crates/asset-production-vibe/src/manifold_lod_sections.rs:1133` | - |  |
| `check_impostor_alignment` | 2 | `crates/asset-production-vibe/src/manifold_lod_sections.rs:1139` | - |  |
| `attach_surf` | 6 | `crates/asset-production-vibe/src/manifold_lod_sections.rs:1149` | - |  |
| `subtract` | 2 | `crates/asset-production-vibe/src/manifold_lod_sections.rs:1225` | - |  |
| `dot` | 2 | `crates/asset-production-vibe/src/manifold_lod_sections.rs:1229` | - |  |
| `cross` | 2 | `crates/asset-production-vibe/src/manifold_lod_sections.rs:1233` | - |  |
| `turntable` | 2 | `crates/asset-production-vibe/src/manifold_lod_sections.rs:1237` | - |  |
| `paint_splat` | 7 | `crates/asset-production-vibe/src/manifold_lod_sections.rs:1287` | - |  |
| `make_host` | 2 | `crates/asset-production-vibe/src/manifold_lod_sections.rs:1325` | - |  |
| `consolidate_anisotropic_surfels_prunes_floater_and_seals_surf1_holo` | 0 | `crates/asset-production-vibe/src/manifold_lod_sections.rs:1336` | - |  |
| `deadload_equilibrium_accepts_stable_table_and_flags_tipping_or_floating_parts` | 0 | `crates/asset-production-vibe/src/manifold_lod_sections.rs:1420` | economics |  |
| `impl AssetHost<'_>::manifold_boolean_3d` | 2 | `crates/asset-production-vibe/src/manifold_ops/boolean_and_simplify.rs:13` | - |  |
| `impl AssetHost<'_>::manifold_simplify` | 2 | `crates/asset-production-vibe/src/manifold_ops/boolean_and_simplify.rs:103` | - |  |
| `impl AssetHost<'_>::simplify_mesh_imported` | 2 | `crates/asset-production-vibe/src/manifold_ops/boolean_and_simplify.rs:152` | computational geometry |  |
| `impl AssetHost<'_>::store_mesh_with_submeshes` | 6 | `crates/asset-production-vibe/src/manifold_ops/boolean_and_simplify.rs:161` | computational geometry |  |
| `impl AssetHost<'_>::simplify_multipart_decimate_like` | 8 | `crates/asset-production-vibe/src/manifold_ops/boolean_and_simplify.rs:205` | - |  |
| `impl AssetHost<'_>::simplify_mesh_buffers` | 2 | `crates/asset-production-vibe/src/manifold_ops/boolean_and_simplify.rs:328` | computational geometry |  |
| `impl AssetHost<'_>::manifold_simplify_decimate` | 2 | `crates/asset-production-vibe/src/manifold_ops/boolean_and_simplify.rs:341` | - |  |
| `impl AssetHost<'_>::manifold_simplify_optimize_tessellation` | 2 | `crates/asset-production-vibe/src/manifold_ops/boolean_and_simplify.rs:399` | semantics | Runtime tessellation for `mode=optimize` after admitted search finds no |
| `impl AssetHost<'_>::manifold_simplify_remesh` | 2 | `crates/asset-production-vibe/src/manifold_ops/boolean_and_simplify.rs:584` | - |  |
| `impl AssetHost<'_>::manifold_simplify_anisotropic` | 2 | `crates/asset-production-vibe/src/manifold_ops/boolean_and_simplify.rs:701` | - |  |
| `impl AssetHost<'_>::manifold_simplify_semantic` | 2 | `crates/asset-production-vibe/src/manifold_ops/boolean_and_simplify.rs:815` | semantics |  |
| `impl AssetHost<'_>::semantic_domain_tags` | 3 | `crates/asset-production-vibe/src/manifold_ops/boolean_and_simplify.rs:865` | 3d, semantics |  |
| `impl AssetHost<'_>::semantic_locks` | 3 | `crates/asset-production-vibe/src/manifold_ops/boolean_and_simplify.rs:878` | 3d, semantics |  |
| `anisotropy_field_from_args` | 3 | `crates/asset-production-vibe/src/manifold_ops/boolean_and_simplify.rs:892` | - |  |
| `per_vertex_isotropic_metrics` | 2 | `crates/asset-production-vibe/src/manifold_ops/boolean_and_simplify.rs:932` | 3d |  |
| `mean_triangle_edge_length` | 2 | `crates/asset-production-vibe/src/manifold_ops/boolean_and_simplify.rs:972` | graph |  |
| `extract_valid_submesh_ranges` | 2 | `crates/asset-production-vibe/src/manifold_ops/boolean_and_simplify.rs:993` | - |  |
| `distribute_submesh_targets` | 2 | `crates/asset-production-vibe/src/manifold_ops/boolean_and_simplify.rs:1021` | - |  |
| `mark_shared_submesh_vertices` | 3 | `crates/asset-production-vibe/src/manifold_ops/boolean_and_simplify.rs:1069` | 3d |  |
| `extract_local_submesh` | 2 | `crates/asset-production-vibe/src/manifold_ops/boolean_and_simplify.rs:1095` | - |  |
| `transfer_submesh_nearest_uvs` | 4 | `crates/asset-production-vibe/src/manifold_ops/boolean_and_simplify.rs:1120` | - |  |
| `compute_simplified_mesh_tangents` | 2 | `crates/asset-production-vibe/src/manifold_ops/boolean_and_simplify.rs:1147` | computational geometry |  |
| `make_box_mesh` | 2 | `crates/asset-production-vibe/src/manifold_ops/boolean_and_simplify.rs:1204` | computational geometry |  |
| `boolean_3d_union_difference_intersection_with_bvh_gwn` | 0 | `crates/asset-production-vibe/src/manifold_ops/boolean_and_simplify.rs:1240` | computational geometry |  |
| `impl AssetHost<'_>::manifold_compile_10d_pbr` | 2 | `crates/asset-production-vibe/src/manifold_ops/compile_10d_pbr.rs:17` | - |  |
| `impl AssetHost<'_>::apply_bsdf_graph` | 3 | `crates/asset-production-vibe/src/manifold_ops/compile_10d_pbr.rs:552` | graph |  |
| `impl AssetHost<'_>::bind_png_texture_handle` | 3 | `crates/asset-production-vibe/src/manifold_ops/compile_10d_pbr.rs:589` | - |  |
| `impl AssetHost<'_>::apply_material_entry_fields` | 5 | `crates/asset-production-vibe/src/manifold_ops/compile_10d_pbr.rs:633` | 3d |  |
| `impl AssetHost<'_>::parse_explicit_materials` | 4 | `crates/asset-production-vibe/src/manifold_ops/compile_10d_pbr.rs:710` | - |  |
| `read_source_10d_materials` | 2 | `crates/asset-production-vibe/src/manifold_ops/compile_10d_pbr.rs:958` | computational geometry |  |
| `read_uv01_atlas` | 2 | `crates/asset-production-vibe/src/manifold_ops/compile_10d_pbr.rs:994` | - |  |
| `decode_source_10d_vertex_colors` | 1 | `crates/asset-production-vibe/src/manifold_ops/compile_10d_pbr.rs:1008` | 3d |  |
| `transfer_nearest_vertex_colors` | 3 | `crates/asset-production-vibe/src/manifold_ops/compile_10d_pbr.rs:1026` | 3d |  |
| `parse_json_scalar` | 5 | `crates/asset-production-vibe/src/manifold_ops/compile_10d_pbr_mat5.rs:41` | graph |  |
| `parse_json_vec3` | 5 | `crates/asset-production-vibe/src/manifold_ops/compile_10d_pbr_mat5.rs:65` | 3d, graph |  |
| `apply_bsdf_graph_mat5_fields` | 2 | `crates/asset-production-vibe/src/manifold_ops/compile_10d_pbr_mat5.rs:98` | graph | Apply all optional `MAT5` optical parameters from a `cycles.bsdf.closure/v2` JSON graph onto `mat`. |
| `parse_arg_scalar` | 5 | `crates/asset-production-vibe/src/manifold_ops/compile_10d_pbr_mat5.rs:256` | - |  |
| `parse_arg_vec3` | 5 | `crates/asset-production-vibe/src/manifold_ops/compile_10d_pbr_mat5.rs:275` | 3d |  |
| `apply_material_entry_mat5_fields` | 2 | `crates/asset-production-vibe/src/manifold_ops/compile_10d_pbr_mat5.rs:297` | - | Apply optional direct `MAT5` optical parameters from an explicit `materials` record onto `mat`. |
| `finalize_height_source_flag` | 1 | `crates/asset-production-vibe/src/manifold_ops/compile_10d_pbr_mat5.rs:452` | 3d | Set `normal_alpha_height` when `height_scale > 0`, a normal map is bound, and no explicit |
| `copy_mat5_fields` | 2 | `crates/asset-production-vibe/src/manifold_ops/compile_10d_pbr_mat5.rs:463` | - | Copy all `MAT5` optical parameters from `src` onto `dst`. |
| `bind_wave_matter_preset_to_mat5` | 2 | `crates/asset-production-vibe/src/manifold_ops/compile_10d_pbr_mat5.rs:492` | numerics | Bind a calibrated `.m64` + `.emf` [`qualia_core_db::container_10d::WaveMatterPreset`] onto a |
| `bind_wave_matter_preset_roundtrips_mm64_and_preserves_mat5_backward_compat` | 0 | `crates/asset-production-vibe/src/manifold_ops/compile_10d_pbr_mat5.rs:518` | - |  |
| `maybe_attach_mshl_v2_dag` | 3 | `crates/asset-production-vibe/src/manifold_ops/compile_10d_pbr_meshlet.rs:12` | computational geometry | Builds and attaches a watertight 64–128 tri `MSHL` v2 `SectionType::ClusterDag` into a sealed |
| `sample_grid_mesh` | 2 | `crates/asset-production-vibe/src/manifold_ops/compile_10d_pbr_meshlet.rs:82` | computational geometry |  |
| `compile_10d_pbr_attaches_mshl_v2_with_cohorts_mat5_and_holo_losslessly` | 0 | `crates/asset-production-vibe/src/manifold_ops/compile_10d_pbr_meshlet.rs:120` | - |  |
| `compile_10d_pbr_meshlet_rejects_out_of_range_cohort_id_fail_closed` | 0 | `crates/asset-production-vibe/src/manifold_ops/compile_10d_pbr_meshlet.rs:186` | - |  |
| `impl AssetHost<'_>::manifold_import_mesh` | 2 | `crates/asset-production-vibe/src/manifold_ops/dxf_and_mesh_import.rs:27` | computational geometry |  |
| `impl AssetHost<'_>::manifold_project_dxf` | 2 | `crates/asset-production-vibe/src/manifold_ops/dxf_and_mesh_import.rs:95` | - |  |
| `impl AssetHost<'_>::manifold_parse_dxf` | 2 | `crates/asset-production-vibe/src/manifold_ops/dxf_and_mesh_import.rs:205` | - |  |
| `validate_imported_glb_features` | 1 | `crates/asset-production-vibe/src/manifold_ops/dxf_and_mesh_import.rs:239` | - |  |
| `validate_imported_glb_extensions` | 2 | `crates/asset-production-vibe/src/manifold_ops/dxf_and_mesh_import.rs:293` | - |  |
| `parse_ascii_dxf` | 1 | `crates/asset-production-vibe/src/manifold_ops/dxf_and_mesh_import.rs:333` | - |  |
| `impl AssetHost<'_>::export_gltf_glb_10d` | 2 | `crates/asset-production-vibe/src/manifold_ops/dxf_and_mesh_import.rs:531` | computational geometry, 3d, graph | Exports a `.10d` container (Mode-A leaf or Mode-B `AREF`/`INST`/`IOVR` assembly) or |
| `impl AssetHost<'_>::extract_glb_mesh_from_handle` | 3 | `crates/asset-production-vibe/src/manifold_ops/dxf_and_mesh_import.rs:637` | computational geometry |  |
| `impl AssetHost<'_>::extract_glb_scene_from_10d` | 4 | `crates/asset-production-vibe/src/manifold_ops/dxf_and_mesh_import.rs:698` | - |  |
| `include_any_metadata` | 3 | `crates/asset-production-vibe/src/manifold_ops/dxf_and_mesh_import.rs:951` | - |  |
| `resolve_10d_bytes` | 2 | `crates/asset-production-vibe/src/manifold_ops/dxf_and_mesh_import.rs:959` | - |  |
| `decode_10d_to_glb_mesh_spec` | 2 | `crates/asset-production-vibe/src/manifold_ops/dxf_and_mesh_import.rs:989` | computational geometry |  |
| `extract_cbld_payloads` | 1 | `crates/asset-production-vibe/src/manifold_ops/dxf_and_mesh_import.rs:1094` | - |  |
| `extract_provenance_meta` | 1 | `crates/asset-production-vibe/src/manifold_ops/dxf_and_mesh_import.rs:1107` | - |  |
| `identity_to_json` | 1 | `crates/asset-production-vibe/src/manifold_ops/dxf_and_mesh_import.rs:1120` | - |  |
| `build_qualia_extras_json` | 4 | `crates/asset-production-vibe/src/manifold_ops/dxf_and_mesh_import.rs:1131` | - |  |
| `build_glb_binary` | 6 | `crates/asset-production-vibe/src/manifold_ops/dxf_and_mesh_import.rs:1188` | - |  |
| `emit_rig_nodes_and_skin` | 7 | `crates/asset-production-vibe/src/manifold_ops/dxf_and_mesh_import.rs:1664` | 3d |  |
| `generate_smooth_normals` | 2 | `crates/asset-production-vibe/src/manifold_ops/dxf_and_mesh_import.rs:1863` | - |  |
| `resolve_orthogonal_tangents` | 5 | `crates/asset-production-vibe/src/manifold_ops/dxf_and_mesh_import.rs:1899` | - |  |
| `orthogonalize_tangent_f32` | 2 | `crates/asset-production-vibe/src/manifold_ops/dxf_and_mesh_import.rs:1935` | - |  |
| `normalize_vec3_f32` | 1 | `crates/asset-production-vibe/src/manifold_ops/dxf_and_mesh_import.rs:1946` | 3d |  |
| `fallback_tangent_for_normal_f32` | 1 | `crates/asset-production-vibe/src/manifold_ops/dxf_and_mesh_import.rs:1958` | 3d |  |
| `decode_pga_motor_to_f64` | 1 | `crates/asset-production-vibe/src/manifold_ops/dxf_and_mesh_import.rs:1973` | - |  |
| `decode_hex32_str` | 1 | `crates/asset-production-vibe/src/manifold_ops/dxf_and_mesh_import.rs:1987` | - |  |
| `bytes_to_hex` | 1 | `crates/asset-production-vibe/src/manifold_ops/dxf_and_mesh_import.rs:1999` | - |  |
| `build_mode_a_10d_with_skl2_cbld` | 0 | `crates/asset-production-vibe/src/manifold_ops/dxf_and_mesh_import.rs:2036` | - |  |
| `export_gltf_glb_10d_preserves_tangents_skl2_cbld_and_aref_instancing` | 0 | `crates/asset-production-vibe/src/manifold_ops/dxf_and_mesh_import.rs:2189` | - |  |
| `impl AssetHost<'_>::manifold_loft` | 2 | `crates/asset-production-vibe/src/manifold_ops/loft_and_densify.rs:8` | - |  |
| `loft_points3` | 1 | `crates/asset-production-vibe/src/manifold_ops/loft_and_densify.rs:108` | - |  |
| `catmull_rom_scalar` | 5 | `crates/asset-production-vibe/src/manifold_ops/loft_and_densify.rs:125` | - |  |
| `catmull_rom_point3` | 5 | `crates/asset-production-vibe/src/manifold_ops/loft_and_densify.rs:134` | - |  |
| `densify_loft_rings_cubic` | 2 | `crates/asset-production-vibe/src/manifold_ops/loft_and_densify.rs:143` | numerics | Cubic Catmull-Rom densify of loft stations. Linear/ruled skinning is applied after. |
| `densify_loft_rings_nurbs` | 2 | `crates/asset-production-vibe/src/manifold_ops/loft_and_densify.rs:177` | - | NURBS densify of loft stations via `parametric_cad::nurbs_eval` (unit weights). |
| `is_production_handle` | 1 | `crates/asset-production-vibe/src/manifold_ops/mod.rs:19` | - |  |
| `impl AssetHost<'_>::manifold_ext` | 3 | `crates/asset-production-vibe/src/manifold_ops/mod.rs:24` | - |  |
| `make_test_host` | 3 | `crates/asset-production-vibe/src/manifold_ops/tests.rs:10` | - |  |
| `vec3` | 3 | `crates/asset-production-vibe/src/manifold_ops/tests.rs:24` | 3d |  |
| `loft_caps_close_with_opposite_edge_winding_for_linear_and_cubic` | 0 | `crates/asset-production-vibe/src/manifold_ops/tests.rs:29` | graph, numerics |  |
| `imported_frames_and_uv_survive_pbr_compile` | 0 | `crates/asset-production-vibe/src/manifold_ops/tests.rs:58` | - |  |
| `static_import_refuses_unpreserved_extensions_and_duplicate_documents` | 0 | `crates/asset-production-vibe/src/manifold_ops/tests.rs:84` | - |  |
| `glb` | 1 | `crates/asset-production-vibe/src/manifold_ops/tests.rs:85` | - |  |
| `authored_graph_and_maps_bind_to_material_and_dependencies` | 0 | `crates/asset-production-vibe/src/manifold_ops/tests.rs:121` | graph |  |
| `authored_mat5_bsdf_graph_admits_all_extended_optical_layers` | 0 | `crates/asset-production-vibe/src/manifold_ops/tests.rs:147` | graph |  |
| `unit_cube_mesh` | 1 | `crates/asset-production-vibe/src/manifold_ops/tests.rs:277` | computational geometry |  |
| `translated_cube` | 4 | `crates/asset-production-vibe/src/manifold_ops/tests.rs:309` | - |  |
| `square_ring` | 2 | `crates/asset-production-vibe/src/manifold_ops/tests.rs:341` | - |  |
| `test_manifold_loft_linear_remains_ruled_cubic_bends` | 0 | `crates/asset-production-vibe/src/manifold_ops/tests.rs:351` | numerics |  |
| `test_manifold_boolean_3d_production_union_difference` | 0 | `crates/asset-production-vibe/src/manifold_ops/tests.rs:426` | - |  |
| `test_manifold_project_dxf_mesh_roundtrip` | 0 | `crates/asset-production-vibe/src/manifold_ops/tests.rs:478` | computational geometry |  |
| `unit_icosphere_mesh` | 1 | `crates/asset-production-vibe/src/manifold_ops/tests.rs:526` | computational geometry |  |
| `mesh_golden_checksum` | 2 | `crates/asset-production-vibe/src/manifold_ops/tests.rs:552` | computational geometry |  |
| `test_manifold_simplify_decimate_default_qem` | 0 | `crates/asset-production-vibe/src/manifold_ops/tests.rs:576` | - |  |
| `test_manifold_simplify_remesh_and_anisotropic_small_mesh` | 0 | `crates/asset-production-vibe/src/manifold_ops/tests.rs:612` | computational geometry |  |
| `test_manifold_simplify_anisotropic_target_edge_differs` | 0 | `crates/asset-production-vibe/src/manifold_ops/tests.rs:667` | graph |  |
| `test_manifold_simplify_anisotropic_indefinite_metric_errors` | 0 | `crates/asset-production-vibe/src/manifold_ops/tests.rs:718` | - |  |
| `test_manifold_simplify_semantic_argument_validation` | 0 | `crates/asset-production-vibe/src/manifold_ops/tests.rs:748` | semantics |  |
| `test_manifold_simplify_semantic_budget_exhaustion_is_error` | 0 | `crates/asset-production-vibe/src/manifold_ops/tests.rs:813` | semantics |  |
| `test_manifold_simplify_optimize_keeps_source_closed_solid` | 0 | `crates/asset-production-vibe/src/manifold_ops/tests.rs:836` | - |  |
| `test_manifold_revolve_caps_closed_solid_unions` | 0 | `crates/asset-production-vibe/src/manifold_ops/tests.rs:885` | - |  |
| `test_manifold_optimize_lathe_falls_back_to_qem` | 0 | `crates/asset-production-vibe/src/manifold_ops/tests.rs:936` | - |  |
| `test_manifold_capped_revolve_unions_overlapping_extrude` | 0 | `crates/asset-production-vibe/src/manifold_ops/tests.rs:998` | - |  |
| `test_manifold_boolean_3d_union_volume_and_independent_replay` | 0 | `crates/asset-production-vibe/src/manifold_ops/tests.rs:1097` | - |  |
| `test_manifold_loft_nurbs_optional_keeps_linear_cubic` | 0 | `crates/asset-production-vibe/src/manifold_ops/tests.rs:1158` | numerics |  |
| `test_png_rgba` | 1 | `crates/asset-production-vibe/src/manifold_ops/tests.rs:1186` | - |  |
| `multipart_sweep_simplify_unwrap_compile_10d_pbr_preserves_distinct_materials` | 0 | `crates/asset-production-vibe/src/manifold_ops/tests.rs:1200` | - |  |
| `chained_skl2_skin_and_ssm1_eont_propagate_textures` | 0 | `crates/asset-production-vibe/src/manifold_ops/tests.rs:1395` | - |  |
| `v_add` | 2 | `crates/asset-production-vibe/src/manifold_topology/mod.rs:17` | - |  |
| `v_sub` | 2 | `crates/asset-production-vibe/src/manifold_topology/mod.rs:22` | - |  |
| `v_scale` | 2 | `crates/asset-production-vibe/src/manifold_topology/mod.rs:27` | - |  |
| `v_dot` | 2 | `crates/asset-production-vibe/src/manifold_topology/mod.rs:32` | - |  |
| `v_cross` | 2 | `crates/asset-production-vibe/src/manifold_topology/mod.rs:37` | - |  |
| `v_len_sq` | 1 | `crates/asset-production-vibe/src/manifold_topology/mod.rs:46` | - |  |
| `v_normalize` | 1 | `crates/asset-production-vibe/src/manifold_topology/mod.rs:51` | - |  |
| `compute_smooth_normals` | 2 | `crates/asset-production-vibe/src/manifold_topology/mod.rs:62` | computational geometry, 3d | Compute area-weighted smooth unit vertex normals for a triangle mesh. |
| `impl AssetHost<'_>::mesh` | 2 | `crates/asset-production-vibe/src/manifold_topology/mod.rs:94` | computational geometry | Retrieve a reference to a `Mesh` artifact from a production handle. |
| `impl AssetHost<'_>::store_mesh_artifact` | 3 | `crates/asset-production-vibe/src/manifold_topology/mod.rs:102` | computational geometry | Store a new `Mesh` artifact after bounding coordinates and computing bounding box. |
| `impl AssetHost<'_>::manifold_topology_op` | 3 | `crates/asset-production-vibe/src/manifold_topology/mod.rs:139` | - | Dispatch manifold topology morphisms. |
| `make_test_host` | 3 | `crates/asset-production-vibe/src/manifold_topology/mod.rs:183` | - |  |
| `store_tetrahedron` | 1 | `crates/asset-production-vibe/src/manifold_topology/mod.rs:197` | - |  |
| `store_quad_sheet` | 1 | `crates/asset-production-vibe/src/manifold_topology/mod.rs:209` | - |  |
| `test_radial_euler_default_refinement_and_m64_serialization` | 0 | `crates/asset-production-vibe/src/manifold_topology/mod.rs:222` | physics |  |
| `test_radial_euler_e64_magic_alias_round_trip` | 0 | `crates/asset-production-vibe/src/manifold_topology/mod.rs:275` | physics |  |
| `test_radial_euler_explicit_ops` | 0 | `crates/asset-production-vibe/src/manifold_topology/mod.rs:322` | physics |  |
| `cycle_eq_rotated` | 2 | `crates/asset-production-vibe/src/manifold_topology/mod.rs:352` | - |  |
| `run_jfke_tet_edge02` | 1 | `crates/asset-production-vibe/src/manifold_topology/mod.rs:365` | - |  |
| `test_radial_euler_jfke_tetrahedron_quad_cycle_and_m64_shell` | 0 | `crates/asset-production-vibe/src/manifold_topology/mod.rs:379` | physics |  |
| `test_radial_euler_jfke_fan_diagonals_not_edge_zero` | 0 | `crates/asset-production-vibe/src/manifold_topology/mod.rs:445` | physics, graph |  |
| `test_radial_euler_jfke_fails_closed_on_boundary_edge` | 0 | `crates/asset-production-vibe/src/manifold_topology/mod.rs:502` | physics, graph |  |
| `test_manifold_bevel` | 0 | `crates/asset-production-vibe/src/manifold_topology/mod.rs:525` | - |  |
| `test_manifold_inset` | 0 | `crates/asset-production-vibe/src/manifold_topology/mod.rs:547` | - |  |
| `test_manifold_solidify` | 0 | `crates/asset-production-vibe/src/manifold_topology/mod.rs:569` | - |  |
| `test_manifold_bisect_plane` | 0 | `crates/asset-production-vibe/src/manifold_topology/mod.rs:591` | - |  |
| `test_manifold_subdivide_catmull_clark` | 0 | `crates/asset-production-vibe/src/manifold_topology/mod.rs:622` | - |  |
| `test_manifold_subdivide_catmull_clark_produce_safe_and_rounds` | 0 | `crates/asset-production-vibe/src/manifold_topology/mod.rs:653` | - |  |
| `test_manifold_subdivide_catmull_clark_rejects_oob_triangle` | 0 | `crates/asset-production-vibe/src/manifold_topology/mod.rs:716` | - |  |
| `undirected_edge_slot` | 3 | `crates/asset-production-vibe/src/manifold_topology/radial_bevel_inset.rs:29` | graph |  |
| `directed_edge_slot` | 3 | `crates/asset-production-vibe/src/manifold_topology/radial_bevel_inset.rs:38` | graph |  |
| `cycle_interior` | 3 | `crates/asset-production-vibe/src/manifold_topology/radial_bevel_inset.rs:44` | - | Vertices strictly between `from` and `to` walking the cycle forward. |
| `splice_face_cycles` | 4 | `crates/asset-production-vibe/src/manifold_topology/radial_bevel_inset.rs:67` | graph | Join two face cycles at the shared oriented edge (v0, v1). |
| `plane_basis` | 1 | `crates/asset-production-vibe/src/manifold_topology/radial_bevel_inset.rs:107` | - |  |
| `cross_2d` | 3 | `crates/asset-production-vibe/src/manifold_topology/radial_bevel_inset.rs:119` | - |  |
| `polygon_signed_area_2d` | 1 | `crates/asset-production-vibe/src/manifold_topology/radial_bevel_inset.rs:123` | computational geometry |  |
| `point_in_triangle_2d` | 4 | `crates/asset-production-vibe/src/manifold_topology/radial_bevel_inset.rs:136` | - |  |
| `splice_hole_into_outer` | 2 | `crates/asset-production-vibe/src/manifold_topology/radial_bevel_inset.rs:145` | 3d | Bridge one CW hole loop into a CCW outer loop using the rightmost hole vertex (`Eberly` mutually-visible rule). |
| `ear_clip_polygon_with_holes` | 4 | `crates/asset-production-vibe/src/manifold_topology/radial_bevel_inset.rs:243` | computational geometry, 3d | Triangulate a 3D planar polygon (potentially concave and with interior hole loops) |
| `trace_boundary_loops` | 3 | `crates/asset-production-vibe/src/manifold_topology/radial_bevel_inset.rs:382` | - |  |
| `group_coplanar_ngons` | 3 | `crates/asset-production-vibe/src/manifold_topology/radial_bevel_inset.rs:496` | - | Group coplanar manifold-adjacent triangles into polygonal N-gon faces (`outer` + optional `holes`). |
| `loop_edge_pair_miter` | 6 | `crates/asset-production-vibe/src/manifold_topology/radial_bevel_inset.rs:671` | graph |  |
| `eval_rational_quadratic_arc` | 4 | `crates/asset-production-vibe/src/manifold_topology/radial_bevel_inset.rs:723` | - |  |
| `build_polyhedral_bevel` | 7 | `crates/asset-production-vibe/src/manifold_topology/radial_bevel_inset.rs:759` | - |  |
| `push_pos` | 2 | `crates/asset-production-vibe/src/manifold_topology/radial_bevel_inset.rs:892` | - |  |
| `inset_single_loop_miter` | 5 | `crates/asset-production-vibe/src/manifold_topology/radial_bevel_inset.rs:1317` | - |  |
| `impl AssetHost<'_>::manifold_radial_euler` | 2 | `crates/asset-production-vibe/src/manifold_topology/radial_bevel_inset.rs:1341` | physics |  |
| `impl AssetHost<'_>::manifold_bevel` | 2 | `crates/asset-production-vibe/src/manifold_topology/radial_bevel_inset.rs:1701` | - |  |
| `impl AssetHost<'_>::manifold_inset` | 2 | `crates/asset-production-vibe/src/manifold_topology/radial_bevel_inset.rs:1740` | - |  |
| `cycle_eq_rotated` | 2 | `crates/asset-production-vibe/src/manifold_topology/radial_bevel_inset.rs:1964` | - |  |
| `test_jfke_tetrahedron_splice_is_quad_not_set_union` | 0 | `crates/asset-production-vibe/src/manifold_topology/radial_bevel_inset.rs:1978` | - |  |
| `test_jfke_fails_closed_when_vertices_not_adjacent` | 0 | `crates/asset-production-vibe/src/manifold_topology/radial_bevel_inset.rs:1992` | - |  |
| `test_jfke_fails_closed_when_cycles_share_same_orientation` | 0 | `crates/asset-production-vibe/src/manifold_topology/radial_bevel_inset.rs:2001` | - |  |
| `make_cube` | 0 | `crates/asset-production-vibe/src/manifold_topology/radial_bevel_inset.rs:2016` | - |  |
| `bevel_groups_cube_quads_never_bevels_diagonals_and_closes_arc_fillets` | 0 | `crates/asset-production-vibe/src/manifold_topology/radial_bevel_inset.rs:2045` | - |  |
| `bevel_clamps_excessive_width_and_supports_top_rim_selector` | 0 | `crates/asset-production-vibe/src/manifold_topology/radial_bevel_inset.rs:2080` | - |  |
| `ngon_inset_groups_quad_into_10_triangles_and_clips_concave_l_shape` | 0 | `crates/asset-production-vibe/src/manifold_topology/radial_bevel_inset.rs:2116` | - |  |
| `compute_angle_weighted_normals` | 2 | `crates/asset-production-vibe/src/manifold_topology/solidify_bisect_subdivide.rs:12` | 3d | Angle-weighted smooth vertex normals + per-vertex incident face unit normals for miter scaling. |
| `point_in_poly_2d` | 2 | `crates/asset-production-vibe/src/manifold_topology/solidify_bisect_subdivide.rs:54` | - |  |
| `chain_cut_boundary_loops` | 3 | `crates/asset-production-vibe/src/manifold_topology/solidify_bisect_subdivide.rs:74` | - |  |
| `impl AssetHost<'_>::manifold_solidify` | 2 | `crates/asset-production-vibe/src/manifold_topology/solidify_bisect_subdivide.rs:152` | - |  |
| `impl AssetHost<'_>::manifold_bisect_plane` | 2 | `crates/asset-production-vibe/src/manifold_topology/solidify_bisect_subdivide.rs:245` | - |  |
| `impl AssetHost<'_>::manifold_subdivide_catmull_clark` | 2 | `crates/asset-production-vibe/src/manifold_topology/solidify_bisect_subdivide.rs:486` | - |  |
| `make_host` | 2 | `crates/asset-production-vibe/src/manifold_topology/solidify_bisect_subdivide.rs:660` | - |  |
| `solidify_even_thickness_maintains_exact_wall_offset_on_orthogonal_l_corner` | 0 | `crates/asset-production-vibe/src/manifold_topology/solidify_bisect_subdivide.rs:671` | - |  |
| `bisect_plane_ear_clips_concave_l_prism_and_hollow_tube_with_hole` | 0 | `crates/asset-production-vibe/src/manifold_topology/solidify_bisect_subdivide.rs:708` | - |  |
| `impl AssetHost<'_>::ingest_and_reconstruct_dicom` | 2 | `crates/asset-production-vibe/src/media_and_clinical_codecs.rs:23` | - |  |
| `impl AssetHost<'_>::export_dicom_seg_rtstruct` | 2 | `crates/asset-production-vibe/src/media_and_clinical_codecs.rs:27` | - |  |
| `sha256` | 1 | `crates/asset-production-vibe/src/media_and_clinical_codecs.rs:32` | - |  |
| `encode_json` | 2 | `crates/asset-production-vibe/src/media_and_clinical_codecs.rs:36` | - |  |
| `receipt` | 4 | `crates/asset-production-vibe/src/media_and_clinical_codecs.rs:43` | - |  |
| `receipt_iris` | 4 | `crates/asset-production-vibe/src/media_and_clinical_codecs.rs:54` | - |  |
| `result` | 1 | `crates/asset-production-vibe/src/media_and_clinical_codecs.rs:73` | - |  |
| `impl SegKind::dicom_name` | 1 | `crates/asset-production-vibe/src/media_and_clinical_codecs/dicom_seg.rs:41` | - |  |
| `impl SegKind::bit_depth` | 1 | `crates/asset-production-vibe/src/media_and_clinical_codecs/dicom_seg.rs:48` | - |  |
| `impl SegKind::receipt_iri` | 1 | `crates/asset-production-vibe/src/media_and_clinical_codecs/dicom_seg.rs:55` | semantics |  |
| `impl SegKind::lineage` | 1 | `crates/asset-production-vibe/src/media_and_clinical_codecs/dicom_seg.rs:62` | - |  |
| `impl SegKind::pixel_bytes` | 2 | `crates/asset-production-vibe/src/media_and_clinical_codecs/dicom_seg.rs:69` | 2d |  |
| `impl AssetHost<'_>::export_dicom_seg_rtstruct` | 2 | `crates/asset-production-vibe/src/media_and_clinical_codecs/dicom_seg.rs:88` | - |  |
| `impl AssetHost<'_>::synthetic_dense_seg` | 4 | `crates/asset-production-vibe/src/media_and_clinical_codecs/dicom_seg.rs:153` | - |  |
| `impl AssetHost<'_>::synthetic_sdfb_seg` | 2 | `crates/asset-production-vibe/src/media_and_clinical_codecs/dicom_seg.rs:204` | - |  |
| `impl AssetHost<'_>::import_synthetic_dicom_seg` | 2 | `crates/asset-production-vibe/src/media_and_clinical_codecs/dicom_seg.rs:270` | - |  |
| `dense_mask` | 2 | `crates/asset-production-vibe/src/media_and_clinical_codecs/dicom_seg.rs:312` | - |  |
| `micrometers` | 1 | `crates/asset-production-vibe/src/media_and_clinical_codecs/dicom_seg.rs:329` | - |  |
| `count_voxels` | 1 | `crates/asset-production-vibe/src/media_and_clinical_codecs/dicom_seg.rs:345` | - |  |
| `check_geometry` | 3 | `crates/asset-production-vibe/src/media_and_clinical_codecs/dicom_seg.rs:360` | - |  |
| `impl SyntheticSeg::new` | 4 | `crates/asset-production-vibe/src/media_and_clinical_codecs/dicom_seg.rs:378` | - |  |
| `impl SyntheticSeg::set_code` | 3 | `crates/asset-production-vibe/src/media_and_clinical_codecs/dicom_seg.rs:396` | - |  |
| `impl SyntheticSeg::sample` | 2 | `crates/asset-production-vibe/src/media_and_clinical_codecs/dicom_seg.rs:407` | - |  |
| `impl SyntheticSeg::geometry_digest` | 1 | `crates/asset-production-vibe/src/media_and_clinical_codecs/dicom_seg.rs:414` | - |  |
| `impl SyntheticSeg::digest` | 1 | `crates/asset-production-vibe/src/media_and_clinical_codecs/dicom_seg.rs:426` | - |  |
| `impl SyntheticSeg::report` | 2 | `crates/asset-production-vibe/src/media_and_clinical_codecs/dicom_seg.rs:432` | - |  |
| `impl SyntheticSeg::encode` | 1 | `crates/asset-production-vibe/src/media_and_clinical_codecs/dicom_seg.rs:448` | - |  |
| `uid` | 2 | `crates/asset-production-vibe/src/media_and_clinical_codecs/dicom_seg.rs:615` | - |  |
| `mm` | 1 | `crates/asset-production-vibe/src/media_and_clinical_codecs/dicom_seg.rs:626` | - |  |
| `tag_bytes` | 1 | `crates/asset-production-vibe/src/media_and_clinical_codecs/dicom_seg.rs:632` | - |  |
| `impl Dataset::element` | 4 | `crates/asset-production-vibe/src/media_and_clinical_codecs/dicom_seg.rs:640` | - |  |
| `impl Dataset::text` | 4 | `crates/asset-production-vibe/src/media_and_clinical_codecs/dicom_seg.rs:657` | - |  |
| `impl Dataset::us` | 3 | `crates/asset-production-vibe/src/media_and_clinical_codecs/dicom_seg.rs:661` | - |  |
| `impl Dataset::ul` | 3 | `crates/asset-production-vibe/src/media_and_clinical_codecs/dicom_seg.rs:665` | - |  |
| `impl Dataset::sequence` | 3 | `crates/asset-production-vibe/src/media_and_clinical_codecs/dicom_seg.rs:669` | - |  |
| `item` | 1 | `crates/asset-production-vibe/src/media_and_clinical_codecs/dicom_seg.rs:680` | - |  |
| `code` | 2 | `crates/asset-production-vibe/src/media_and_clinical_codecs/dicom_seg.rs:686` | - |  |
| `dimension_index` | 4 | `crates/asset-production-vibe/src/media_and_clinical_codecs/dicom_seg.rs:694` | - |  |
| `decode` | 2 | `crates/asset-production-vibe/src/media_and_clinical_codecs/dicom_seg.rs:703` | - |  |
| `first_item` | 4 | `crates/asset-production-vibe/src/media_and_clinical_codecs/dicom_seg.rs:785` | - |  |
| `parse_ds` | 1 | `crates/asset-production-vibe/src/media_and_clinical_codecs/dicom_seg.rs:801` | - |  |
| `impl AssetHost<'_>::paginate_foliation_and_pdf_ua` | 2 | `crates/asset-production-vibe/src/media_and_clinical_codecs/document.rs:43` | - |  |
| `impl AssetHost<'_>::decompile_tagged_pdf_ua` | 2 | `crates/asset-production-vibe/src/media_and_clinical_codecs/document.rs:109` | - |  |
| `valid_role` | 1 | `crates/asset-production-vibe/src/media_and_clinical_codecs/document.rs:172` | - |  |
| `valid_language` | 1 | `crates/asset-production-vibe/src/media_and_clinical_codecs/document.rs:176` | - |  |
| `read_grid` | 1 | `crates/asset-production-vibe/src/media_and_clinical_codecs/document.rs:186` | - |  |
| `impl Grid::validate` | 1 | `crates/asset-production-vibe/src/media_and_clinical_codecs/document.rs:211` | - |  |
| `impl Grid::to_value` | 1 | `crates/asset-production-vibe/src/media_and_clinical_codecs/document.rs:225` | - |  |
| `write_document` | 5 | `crates/asset-production-vibe/src/media_and_clinical_codecs/document.rs:236` | - |  |
| `read_document` | 1 | `crates/asset-production-vibe/src/media_and_clinical_codecs/document.rs:416` | - |  |
| `read_page_recipe` | 1 | `crates/asset-production-vibe/src/media_and_clinical_codecs/document.rs:627` | - |  |
| `read_marks` | 2 | `crates/asset-production-vibe/src/media_and_clinical_codecs/document.rs:647` | - |  |
| `impl ClassicPdf<'a>::open` | 1 | `crates/asset-production-vibe/src/media_and_clinical_codecs/document.rs:729` | - |  |
| `impl ClassicPdf<'a>::object` | 2 | `crates/asset-production-vibe/src/media_and_clinical_codecs/document.rs:794` | - |  |
| `impl ClassicPdf<'a>::dictionary` | 2 | `crates/asset-production-vibe/src/media_and_clinical_codecs/document.rs:805` | - |  |
| `impl ClassicPdf<'a>::dictionary_bounded` | 3 | `crates/asset-production-vibe/src/media_and_clinical_codecs/document.rs:809` | - |  |
| `impl ClassicPdf<'a>::embedded_font` | 2 | `crates/asset-production-vibe/src/media_and_clinical_codecs/document.rs:821` | - |  |
| `impl ClassicPdf<'a>::stream` | 2 | `crates/asset-production-vibe/src/media_and_clinical_codecs/document.rs:864` | - |  |
| `impl Dictionary<'a>::optional_rest` | 2 | `crates/asset-production-vibe/src/media_and_clinical_codecs/document.rs:889` | - |  |
| `impl Dictionary<'a>::rest` | 2 | `crates/asset-production-vibe/src/media_and_clinical_codecs/document.rs:896` | - |  |
| `impl Dictionary<'a>::after` | 2 | `crates/asset-production-vibe/src/media_and_clinical_codecs/document.rs:901` | - |  |
| `impl Dictionary<'a>::expect` | 3 | `crates/asset-production-vibe/src/media_and_clinical_codecs/document.rs:908` | - |  |
| `impl Dictionary<'a>::reference` | 2 | `crates/asset-production-vibe/src/media_and_clinical_codecs/document.rs:916` | - |  |
| `impl Dictionary<'a>::references` | 2 | `crates/asset-production-vibe/src/media_and_clinical_codecs/document.rs:920` | - |  |
| `tokenize` | 1 | `crates/asset-production-vibe/src/media_and_clinical_codecs/document.rs:931` | - |  |
| `impl TokenReader<'a, 'b>::new` | 1 | `crates/asset-production-vibe/src/media_and_clinical_codecs/document.rs:958` | - |  |
| `impl TokenReader<'a, 'b>::eat` | 2 | `crates/asset-production-vibe/src/media_and_clinical_codecs/document.rs:962` | - |  |
| `impl TokenReader<'a, 'b>::token` | 2 | `crates/asset-production-vibe/src/media_and_clinical_codecs/document.rs:971` | - |  |
| `impl TokenReader<'a, 'b>::integer` | 1 | `crates/asset-production-vibe/src/media_and_clinical_codecs/document.rs:979` | - |  |
| `impl TokenReader<'a, 'b>::real` | 1 | `crates/asset-production-vibe/src/media_and_clinical_codecs/document.rs:985` | - |  |
| `impl TokenReader<'a, 'b>::reference` | 1 | `crates/asset-production-vibe/src/media_and_clinical_codecs/document.rs:995` | - |  |
| `decode_text` | 1 | `crates/asset-production-vibe/src/media_and_clinical_codecs/document.rs:1003` | - |  |
| `impl AssetHost<'_>::encode_exr_jxl_ktx2` | 2 | `crates/asset-production-vibe/src/media_and_clinical_codecs/image.rs:30` | - |  |
| `impl AssetHost<'_>::import_exr_jxl_ktx2` | 2 | `crates/asset-production-vibe/src/media_and_clinical_codecs/image.rs:109` | - |  |
| `lattice_digest` | 2 | `crates/asset-production-vibe/src/media_and_clinical_codecs/image.rs:221` | - |  |
| `trait FloatSamples::data` | 1 | `crates/asset-production-vibe/src/media_and_clinical_codecs/image.rs:236` | - |  |
| `impl FloatSamples for RadianceLattice::data` | 1 | `crates/asset-production-vibe/src/media_and_clinical_codecs/image.rs:240` | - |  |
| `radiance` | 2 | `crates/asset-production-vibe/src/media_and_clinical_codecs/image.rs:248` | - |  |
| `extent` | 4 | `crates/asset-production-vibe/src/media_and_clinical_codecs/image.rs:255` | - |  |
| `image` | 5 | `crates/asset-production-vibe/src/media_and_clinical_codecs/image.rs:269` | - |  |
| `attribute` | 4 | `crates/asset-production-vibe/src/media_and_clinical_codecs/image.rs:286` | - |  |
| `encode_scanlines` | 6 | `crates/asset-production-vibe/src/media_and_clinical_codecs/image.rs:295` | - |  |
| `impl Cursor<'a>::take` | 2 | `crates/asset-production-vibe/src/media_and_clinical_codecs/image.rs:371` | - |  |
| `impl Cursor<'a>::name` | 1 | `crates/asset-production-vibe/src/media_and_clinical_codecs/image.rs:378` | - |  |
| `impl Cursor<'a>::word` | 1 | `crates/asset-production-vibe/src/media_and_clinical_codecs/image.rs:389` | - |  |
| `impl ExrHeader::width` | 1 | `crates/asset-production-vibe/src/media_and_clinical_codecs/image.rs:408` | - |  |
| `impl ExrHeader::height` | 1 | `crates/asset-production-vibe/src/media_and_clinical_codecs/image.rs:412` | - |  |
| `read_exr_header` | 1 | `crates/asset-production-vibe/src/media_and_clinical_codecs/image.rs:417` | - |  |
| `decode_half` | 1 | `crates/asset-production-vibe/src/media_and_clinical_codecs/image.rs:527` | - |  |
| `read_exr_pixels` | 3 | `crates/asset-production-vibe/src/media_and_clinical_codecs/image.rs:538` | - |  |
| `inspect_ktx2` | 3 | `crates/asset-production-vibe/src/media_and_clinical_codecs/image.rs:609` | - |  |
| `read_ktx2` | 3 | `crates/asset-production-vibe/src/media_and_clinical_codecs/image.rs:643` | - |  |
| `jxl_spec` | 2 | `crates/asset-production-vibe/src/media_and_clinical_codecs/image.rs:684` | - |  |
| `read_jxl` | 2 | `crates/asset-production-vibe/src/media_and_clinical_codecs/image.rs:716` | - |  |
| `impl Input<'a>::take` | 2 | `crates/asset-production-vibe/src/media_and_clinical_codecs/layered.rs:22` | - |  |
| `impl Input<'a>::array` | 1 | `crates/asset-production-vibe/src/media_and_clinical_codecs/layered.rs:28` | - |  |
| `impl Input<'a>::sized32` | 1 | `crates/asset-production-vibe/src/media_and_clinical_codecs/layered.rs:34` | - |  |
| `impl Input<'a>::sized` | 2 | `crates/asset-production-vibe/src/media_and_clinical_codecs/layered.rs:39` | - |  |
| `impl Input<'a>::size` | 2 | `crates/asset-production-vibe/src/media_and_clinical_codecs/layered.rs:44` | - |  |
| `impl Input<'a>::empty` | 2 | `crates/asset-production-vibe/src/media_and_clinical_codecs/layered.rs:53` | - |  |
| `impl Bounds::dimensions` | 3 | `crates/asset-production-vibe/src/media_and_clinical_codecs/layered.rs:71` | - |  |
| `impl AssetHost<'_>::transcode_layered_raster` | 2 | `crates/asset-production-vibe/src/media_and_clinical_codecs/layered.rs:111` | - |  |
| `impl AssetHost<'_>::import_psd_stack` | 2 | `crates/asset-production-vibe/src/media_and_clinical_codecs/layered.rs:130` | - |  |
| `impl AssetHost<'_>::export_psd` | 3 | `crates/asset-production-vibe/src/media_and_clinical_codecs/layered.rs:181` | - |  |
| `name` | 1 | `crates/asset-production-vibe/src/media_and_clinical_codecs/layered.rs:248` | - |  |
| `pixel_count` | 4 | `crates/asset-production-vibe/src/media_and_clinical_codecs/layered.rs:252` | 2d |  |
| `check_image` | 3 | `crates/asset-production-vibe/src/media_and_clinical_codecs/layered.rs:268` | - |  |
| `supported_blend` | 1 | `crates/asset-production-vibe/src/media_and_clinical_codecs/layered.rs:276` | - |  |
| `read_layer` | 3 | `crates/asset-production-vibe/src/media_and_clinical_codecs/layered.rs:283` | - |  |
| `read_stack` | 2 | `crates/asset-production-vibe/src/media_and_clinical_codecs/layered.rs:375` | - |  |
| `read_channels` | 5 | `crates/asset-production-vibe/src/media_and_clinical_codecs/layered.rs:451` | - |  |
| `read_packbits` | 3 | `crates/asset-production-vibe/src/media_and_clinical_codecs/layered.rs:485` | - |  |
| `signed` | 1 | `crates/asset-production-vibe/src/media_and_clinical_codecs/layered.rs:521` | - |  |
| `export_layer` | 4 | `crates/asset-production-vibe/src/media_and_clinical_codecs/layered.rs:529` | - |  |
| `push_size` | 3 | `crates/asset-production-vibe/src/media_and_clinical_codecs/layered.rs:590` | - |  |
| `write_layer` | 5 | `crates/asset-production-vibe/src/media_and_clinical_codecs/layered.rs:598` | - |  |
| `impl AssetHost<'_>::analyze_histopathology_and_radiomics` | 2 | `crates/asset-production-vibe/src/media_and_clinical_codecs/morphology.rs:25` | - |  |
| `impl BinaryMask<'a>::read` | 1 | `crates/asset-production-vibe/src/media_and_clinical_codecs/morphology.rs:114` | - |  |
| `impl BinaryMask<'a>::to_bytes` | 1 | `crates/asset-production-vibe/src/media_and_clinical_codecs/morphology.rs:153` | - |  |
| `impl AssetHost<'_>::ingest_and_reconstruct_dicom` | 2 | `crates/asset-production-vibe/src/media_and_clinical_codecs/phantom.rs:21` | - |  |
| `validate_angles` | 1 | `crates/asset-production-vibe/src/media_and_clinical_codecs/phantom.rs:172` | - |  |
| `impl AssetHost<'_>::segment_volume_to_10d` | 2 | `crates/asset-production-vibe/src/media_and_clinical_codecs/segmentation.rs:19` | - |  |
| `semantic_key` | 1 | `crates/asset-production-vibe/src/media_and_clinical_codecs/segmentation.rs:115` | semantics |  |
| `lattice` | 2 | `crates/asset-production-vibe/src/media_and_clinical_codecs/segmentation.rs:132` | - |  |
| `seed` | 2 | `crates/asset-production-vibe/src/media_and_clinical_codecs/segmentation.rs:153` | - |  |
| `index` | 2 | `crates/asset-production-vibe/src/media_and_clinical_codecs/segmentation.rs:168` | - |  |
| `point` | 2 | `crates/asset-production-vibe/src/media_and_clinical_codecs/segmentation.rs:172` | - |  |
| `adjacent` | 4 | `crates/asset-production-vibe/src/media_and_clinical_codecs/segmentation.rs:176` | - |  |
| `select` | 4 | `crates/asset-production-vibe/src/media_and_clinical_codecs/segmentation.rs:186` | - |  |
| `impl Surface::from_voxels` | 5 | `crates/asset-production-vibe/src/media_and_clinical_codecs/segmentation.rs:227` | - |  |
| `impl Surface::closed_edges` | 1 | `crates/asset-production-vibe/src/media_and_clinical_codecs/segmentation.rs:283` | - |  |
| `one_ring` | 1 | `crates/asset-production-vibe/src/media_and_clinical_codecs/segmentation.rs:305` | - |  |
| `impl AssetHost<'_>::transcode_av1_cmaf_mxf` | 2 | `crates/asset-production-vibe/src/media_and_clinical_codecs/video.rs:25` | - |  |
| `impl AssetHost<'_>::demux_and_parse_mxf_cmaf` | 2 | `crates/asset-production-vibe/src/media_and_clinical_codecs/video.rs:147` | - |  |
| `check_extent` | 2 | `crates/asset-production-vibe/src/media_and_clinical_codecs/video.rs:178` | - |  |
| `open_bmff` | 1 | `crates/asset-production-vibe/src/media_and_clinical_codecs/video.rs:185` | - |  |
| `media_ranges` | 1 | `crates/asset-production-vibe/src/media_and_clinical_codecs/video.rs:202` | - |  |
| `sample_data` | 3 | `crates/asset-production-vibe/src/media_and_clinical_codecs/video.rs:237` | - |  |
| `packet_timeline_digest` | 1 | `crates/asset-production-vibe/src/media_and_clinical_codecs/video.rs:255` | - |  |
| `hash_packet` | 3 | `crates/asset-production-vibe/src/media_and_clinical_codecs/video.rs:262` | - |  |
| `verify_fragmented_remux` | 6 | `crates/asset-production-vibe/src/media_and_clinical_codecs/video.rs:272` | - |  |
| `bmff_timeline` | 1 | `crates/asset-production-vibe/src/media_and_clinical_codecs/video.rs:315` | - |  |
| `mxf_timeline` | 1 | `crates/asset-production-vibe/src/media_and_clinical_codecs/video.rs:384` | - |  |
| `edits_geometry` | 1 | `crates/asset-production-vibe/src/mesh_edit_policy.rs:7` | - |  |
| `impl AssetHost<'_>::prepare_geometry_edit` | 3 | `crates/asset-production-vibe/src/mesh_edit_policy.rs:27` | - |  |
| `impl AssetHost<'_>::geometry_only_copy` | 3 | `crates/asset-production-vibe/src/mesh_edit_policy.rs:101` | - |  |
| `s_sub` | 2 | `crates/asset-production-vibe/src/mesh_edit_policy.rs:191` | - |  |
| `s_dot` | 2 | `crates/asset-production-vibe/src/mesh_edit_policy.rs:196` | - |  |
| `s_cross` | 2 | `crates/asset-production-vibe/src/mesh_edit_policy.rs:201` | - |  |
| `s_normalize` | 1 | `crates/asset-production-vibe/src/mesh_edit_policy.rs:210` | - |  |
| `edge_signed_dihedral_rad` | 3 | `crates/asset-production-vibe/src/mesh_edit_policy.rs:222` | graph | Signed dihedral angle in `[-PI, PI]`: positive = convex outward fold, negative = concave groove. |
| `edge_is_non_coplanar_feature` | 3 | `crates/asset-production-vibe/src/mesh_edit_policy.rs:248` | graph |  |
| `impl GeomSelector::eval_edges` | 2 | `crates/asset-production-vibe/src/mesh_edit_policy.rs:265` | - |  |
| `impl GeomSelector::eval_faces` | 2 | `crates/asset-production-vibe/src/mesh_edit_policy.rs:374` | - |  |
| `parse_geom_selector` | 1 | `crates/asset-production-vibe/src/mesh_edit_policy.rs:497` | - |  |
| `parse_geom_selector_depth` | 2 | `crates/asset-production-vibe/src/mesh_edit_policy.rs:501` | - |  |
| `tokenize_selector` | 1 | `crates/asset-production-vibe/src/mesh_edit_policy.rs:642` | - |  |
| `impl SelParser<'_>::peek` | 1 | `crates/asset-production-vibe/src/mesh_edit_policy.rs:733` | - |  |
| `impl SelParser<'_>::next` | 1 | `crates/asset-production-vibe/src/mesh_edit_policy.rs:736` | - |  |
| `impl SelParser<'_>::parse_or` | 2 | `crates/asset-production-vibe/src/mesh_edit_policy.rs:743` | - |  |
| `impl SelParser<'_>::parse_and` | 2 | `crates/asset-production-vibe/src/mesh_edit_policy.rs:755` | - |  |
| `impl SelParser<'_>::parse_unary` | 2 | `crates/asset-production-vibe/src/mesh_edit_policy.rs:764` | - |  |
| `impl SelParser<'_>::parse_call_args` | 1 | `crates/asset-production-vibe/src/mesh_edit_policy.rs:783` | - |  |
| `impl SelParser<'_>::parse_atom` | 1 | `crates/asset-production-vibe/src/mesh_edit_policy.rs:824` | - |  |
| `parse_selector_expr` | 1 | `crates/asset-production-vibe/src/mesh_edit_policy.rs:954` | - |  |
| `attributed_edit_requires_explicit_new_geometry_revision` | 0 | `crates/asset-production-vibe/src/mesh_edit_policy.rs:974` | - |  |
| `geometric_selector_algebra_evaluates_rims_verticals_and_dihedral_signs` | 0 | `crates/asset-production-vibe/src/mesh_edit_policy.rs:1030` | - |  |
| `impl CooperativeWorkScope10d::rdf_class_iri` | 1 | `crates/asset-production-vibe/src/my_agents_10d_provenance.rs:68` | semantics |  |
| `impl DualLicensingRegime10d::profile_iri` | 1 | `crates/asset-production-vibe/src/my_agents_10d_provenance.rs:85` | semantics |  |
| `impl DualLicensingRegime10d::validate` | 1 | `crates/asset-production-vibe/src/my_agents_10d_provenance.rs:92` | - |  |
| `is_valid_did` | 1 | `crates/asset-production-vibe/src/my_agents_10d_provenance.rs:141` | - |  |
| `normalize_iri` | 2 | `crates/asset-production-vibe/src/my_agents_10d_provenance.rs:146` | semantics |  |
| `impl MyAgents10dProvenanceSpec::validate` | 1 | `crates/asset-production-vibe/src/my_agents_10d_provenance.rs:159` | - |  |
| `impl MyAgents10dProvenanceSpec::total_underlying_creation_cost_cents` | 1 | `crates/asset-production-vibe/src/my_agents_10d_provenance.rs:196` | - |  |
| `impl MyAgents10dProvenanceSpec::employed_qar_cost_cents` | 1 | `crates/asset-production-vibe/src/my_agents_10d_provenance.rs:202` | - |  |
| `impl MyAgents10dProvenanceSpec::unemployed_qar_cost_cents` | 1 | `crates/asset-production-vibe/src/my_agents_10d_provenance.rs:206` | - |  |
| `impl MyAgents10dProvenanceSpec::obligation_pool_cap_cents` | 1 | `crates/asset-production-vibe/src/my_agents_10d_provenance.rs:210` | - |  |
| `impl MyAgents10dProvenanceSpec::compile_to_cbld` | 1 | `crates/asset-production-vibe/src/my_agents_10d_provenance.rs:222` | - |  |
| `impl ProvenanceGraph::new` | 1 | `crates/asset-production-vibe/src/my_agents_10d_provenance.rs:233` | semantics |  |
| `impl ProvenanceGraph::iri` | 3 | `crates/asset-production-vibe/src/my_agents_10d_provenance.rs:244` | semantics |  |
| `impl ProvenanceGraph::fact_obj` | 4 | `crates/asset-production-vibe/src/my_agents_10d_provenance.rs:259` | - |  |
| `impl ProvenanceGraph::fact_iri` | 5 | `crates/asset-production-vibe/src/my_agents_10d_provenance.rs:266` | semantics |  |
| `impl ProvenanceGraph::pack_i64` | 2 | `crates/asset-production-vibe/src/my_agents_10d_provenance.rs:271` | - |  |
| `compile_my_agents_10d_provenance` | 1 | `crates/asset-production-vibe/src/my_agents_10d_provenance.rs:279` | - |  |
| `sample_spec` | 0 | `crates/asset-production-vibe/src/my_agents_10d_provenance.rs:361` | - |  |
| `compiles_6col_nquins_and_roundtrips_cbld_with_unemployed_qar_rollup` | 0 | `crates/asset-production-vibe/src/my_agents_10d_provenance.rs:382` | - |  |
| `enforces_directory_readiness_gate_and_non_vendor_firewall` | 0 | `crates/asset-production-vibe/src/my_agents_10d_provenance.rs:399` | - |  |
| `impl AssetHost<'_>::evaluate_absm_blendspace` | 2 | `crates/asset-production-vibe/src/native_absm.rs:29` | - |  |
| `sealed_skeletal_resource` | 2 | `crates/asset-production-vibe/src/native_absm.rs:312` | - |  |
| `blend_coordinate` | 1 | `crates/asset-production-vibe/src/native_absm.rs:325` | - |  |
| `exact_id` | 1 | `crates/asset-production-vibe/src/native_absm.rs:333` | - |  |
| `authored_signals` | 1 | `crates/asset-production-vibe/src/native_absm.rs:341` | - |  |
| `values` | 1 | `crates/asset-production-vibe/src/native_absm.rs:382` | - |  |
| `impl AssetHost<'_>::composite_aov_graph` | 2 | `crates/asset-production-vibe/src/native_aov_graph.rs:19` | graph |  |
| `plane_source` | 2 | `crates/asset-production-vibe/src/native_aov_graph.rs:185` | - |  |
| `impl PlaneSource<'_>::planar` | 3 | `crates/asset-production-vibe/src/native_aov_graph.rs:202` | - |  |
| `impl PlaneSource<'_>::planar_color` | 5 | `crates/asset-production-vibe/src/native_aov_graph.rs:227` | 2d |  |
| `impl PlaneSource<'_>::data_plane` | 5 | `crates/asset-production-vibe/src/native_aov_graph.rs:264` | - |  |
| `impl PlaneSource<'_>::deep` | 2 | `crates/asset-production-vibe/src/native_aov_graph.rs:302` | - |  |
| `impl PlaneSource<'_>::deep_extent` | 2 | `crates/asset-production-vibe/src/native_aov_graph.rs:316` | graph |  |
| `impl PlaneSource<'_>::deep_flatten` | 3 | `crates/asset-production-vibe/src/native_aov_graph.rs:324` | 2d |  |
| `data` | 3 | `crates/asset-production-vibe/src/native_aov_graph.rs:364` | - |  |
| `require_color_frame` | 1 | `crates/asset-production-vibe/src/native_aov_graph.rs:379` | - |  |
| `validate_pixels` | 1 | `crates/asset-production-vibe/src/native_aov_graph.rs:388` | 2d |  |
| `cryptomatte_id` | 1 | `crates/asset-production-vibe/src/native_aov_graph.rs:397` | - |  |
| `vector_blur` | 6 | `crates/asset-production-vibe/src/native_aov_graph.rs:407` | 2d |  |
| `impl AssetHost<'_>::transfer_attributes` | 2 | `crates/asset-production-vibe/src/native_attribute_transfer.rs:25` | - |  |
| `attributed` | 2 | `crates/asset-production-vibe/src/native_attribute_transfer.rs:190` | - |  |
| `domains` | 1 | `crates/asset-production-vibe/src/native_attribute_transfer.rs:197` | computational geometry |  |
| `mesh_identity` | 1 | `crates/asset-production-vibe/src/native_attribute_transfer.rs:240` | computational geometry |  |
| `interpolate` | 3 | `crates/asset-production-vibe/src/native_attribute_transfer.rs:258` | - |  |
| `transfer_skin` | 2 | `crates/asset-production-vibe/src/native_attribute_transfer.rs:278` | - |  |
| `transfer_morphs` | 3 | `crates/asset-production-vibe/src/native_attribute_transfer.rs:316` | - |  |
| `impl AssetHost<'_>::evaluate_zk_mpc_and_vole_psi` | 2 | `crates/asset-production-vibe/src/native_authenticated_mpc_psi_gate.rs:30` | - |  |
| `verify` | 2 | `crates/asset-production-vibe/src/native_authenticated_mpc_psi_gate.rs:121` | - |  |
| `impl Packet<'a>::parse` | 1 | `crates/asset-production-vibe/src/native_authenticated_mpc_psi_gate.rs:190` | - |  |
| `impl Packet<'a>::authenticate` | 3 | `crates/asset-production-vibe/src/native_authenticated_mpc_psi_gate.rs:238` | - |  |
| `impl Packet<'a>::checked_aggregate` | 1 | `crates/asset-production-vibe/src/native_authenticated_mpc_psi_gate.rs:334` | - |  |
| `impl Party<'a>::parse` | 2 | `crates/asset-production-vibe/src/native_authenticated_mpc_psi_gate.rs:372` | - |  |
| `impl Party<'a>::rows_canonical` | 1 | `crates/asset-production-vibe/src/native_authenticated_mpc_psi_gate.rs:390` | - |  |
| `impl Row<'a>::parse` | 1 | `crates/asset-production-vibe/src/native_authenticated_mpc_psi_gate.rs:406` | - |  |
| `read_packet` | 2 | `crates/asset-production-vibe/src/native_authenticated_mpc_psi_gate.rs:421` | - |  |
| `host_private_path` | 1 | `crates/asset-production-vibe/src/native_authenticated_mpc_psi_gate.rs:440` | - |  |
| `check_local_path` | 1 | `crates/asset-production-vibe/src/native_authenticated_mpc_psi_gate.rs:464` | - |  |
| `path_is_within` | 2 | `crates/asset-production-vibe/src/native_authenticated_mpc_psi_gate.rs:478` | - |  |
| `path_is_within` | 2 | `crates/asset-production-vibe/src/native_authenticated_mpc_psi_gate.rs:485` | - |  |
| `take` | 2 | `crates/asset-production-vibe/src/native_authenticated_mpc_psi_gate.rs:489` | - |  |
| `take_array` | 1 | `crates/asset-production-vibe/src/native_authenticated_mpc_psi_gate.rs:495` | - |  |
| `take_u64` | 1 | `crates/asset-production-vibe/src/native_authenticated_mpc_psi_gate.rs:499` | - |  |
| `env_digest` | 1 | `crates/asset-production-vibe/src/native_authenticated_mpc_psi_gate.rs:503` | - |  |
| `decode_digest` | 1 | `crates/asset-production-vibe/src/native_authenticated_mpc_psi_gate.rs:512` | - |  |
| `digit` | 1 | `crates/asset-production-vibe/src/native_authenticated_mpc_psi_gate.rs:516` | - |  |
| `hash` | 1 | `crates/asset-production-vibe/src/native_authenticated_mpc_psi_gate.rs:530` | - |  |
| `add` | 2 | `crates/asset-production-vibe/src/native_authenticated_mpc_psi_gate.rs:536` | - |  |
| `multiply` | 2 | `crates/asset-production-vibe/src/native_authenticated_mpc_psi_gate.rs:540` | - |  |
| `impl AssetHost<'_>::scatter_biome_instances` | 2 | `crates/asset-production-vibe/src/native_biome_scatter.rs:47` | - |  |
| `impl Terrain::read` | 2 | `crates/asset-production-vibe/src/native_biome_scatter.rs:230` | - |  |
| `impl Quad::corners` | 2 | `crates/asset-production-vibe/src/native_biome_scatter.rs:289` | - |  |
| `impl Quad::blend` | 2 | `crates/asset-production-vibe/src/native_biome_scatter.rs:293` | - |  |
| `impl Habitat::read` | 3 | `crates/asset-production-vibe/src/native_biome_scatter.rs:300` | - |  |
| `impl Habitat::accepts` | 2 | `crates/asset-production-vibe/src/native_biome_scatter.rs:347` | - |  |
| `mask_samples` | 3 | `crates/asset-production-vibe/src/native_biome_scatter.rs:361` | - |  |
| `archetypes` | 1 | `crates/asset-production-vibe/src/native_biome_scatter.rs:398` | - |  |
| `mix` | 1 | `crates/asset-production-vibe/src/native_biome_scatter.rs:446` | - |  |
| `impl AssetHost<'_>::colonize_branching_graph` | 2 | `crates/asset-production-vibe/src/native_branch_colonization.rs:24` | graph |  |
| `edge_state` | 1 | `crates/asset-production-vibe/src/native_branch_colonization.rs:205` | graph |  |
| `impl GrowthFrame::new` | 2 | `crates/asset-production-vibe/src/native_branch_colonization.rs:247` | - |  |
| `impl GrowthFrame::local` | 3 | `crates/asset-production-vibe/src/native_branch_colonization.rs:268` | - |  |
| `impl GrowthFrame::world` | 2 | `crates/asset-production-vibe/src/native_branch_colonization.rs:286` | - |  |
| `unit` | 1 | `crates/asset-production-vibe/src/native_branch_colonization.rs:292` | - |  |
| `impl AssetHost<'_>::step_cartoon_kinetics` | 2 | `crates/asset-production-vibe/src/native_cartoon_kinetics.rs:24` | - |  |
| `config` | 1 | `crates/asset-production-vibe/src/native_cartoon_kinetics.rs:213` | - |  |
| `root_track` | 4 | `crates/asset-production-vibe/src/native_cartoon_kinetics.rs:280` | - |  |
| `sample_root` | 2 | `crates/asset-production-vibe/src/native_cartoon_kinetics.rs:338` | - |  |
| `styled_clip` | 4 | `crates/asset-production-vibe/src/native_cartoon_kinetics.rs:350` | - |  |
| `deform_surface` | 3 | `crates/asset-production-vibe/src/native_cartoon_kinetics.rs:379` | computational geometry |  |
| `frame_direction` | 2 | `crates/asset-production-vibe/src/native_cartoon_kinetics.rs:461` | - |  |
| `impl AssetHost<'_>::solve_cosserat_strand` | 2 | `crates/asset-production-vibe/src/native_cosserat.rs:16` | numerics |  |
| `step_cosserat_xpbd_regularized` | 7 | `crates/asset-production-vibe/src/native_cosserat.rs:172` | - |  |
| `node` | 1 | `crates/asset-production-vibe/src/native_cosserat.rs:345` | graph |  |
| `segment` | 1 | `crates/asset-production-vibe/src/native_cosserat.rs:366` | - |  |
| `environment` | 1 | `crates/asset-production-vibe/src/native_cosserat.rs:398` | - |  |
| `bounded` | 5 | `crates/asset-production-vibe/src/native_cosserat.rs:425` | - |  |
| `array` | 5 | `crates/asset-production-vibe/src/native_cosserat.rs:433` | - |  |
| `cosserat_xpbd_mode_remains_stable_at_high_stiffness_without_cfl_blowup` | 0 | `crates/asset-production-vibe/src/native_cosserat.rs:459` | - |  |
| `impl AssetHost<'_>::evaluate_agreement_and_pool` | 2 | `crates/asset-production-vibe/src/native_domain_governance.rs:56` | - |  |
| `impl AssetHost<'_>::validate_domain_shacl_and_tk_bc` | 2 | `crates/asset-production-vibe/src/native_domain_governance.rs:77` | - |  |
| `retained` | 2 | `crates/asset-production-vibe/src/native_domain_governance.rs:126` | - |  |
| `admit_source` | 3 | `crates/asset-production-vibe/src/native_domain_governance.rs:139` | - |  |
| `impl Evidence<'a>::new` | 2 | `crates/asset-production-vibe/src/native_domain_governance.rs:190` | - |  |
| `impl Evidence<'a>::select_context` | 2 | `crates/asset-production-vibe/src/native_domain_governance.rs:221` | - |  |
| `impl Evidence<'a>::lexical` | 2 | `crates/asset-production-vibe/src/native_domain_governance.rs:239` | - |  |
| `impl Evidence<'a>::resolve_iri` | 2 | `crates/asset-production-vibe/src/native_domain_governance.rs:246` | semantics |  |
| `impl Evidence<'a>::iri_at` | 2 | `crates/asset-production-vibe/src/native_domain_governance.rs:254` | semantics |  |
| `impl Evidence<'a>::values` | 3 | `crates/asset-production-vibe/src/native_domain_governance.rs:262` | - |  |
| `impl Evidence<'a>::value` | 3 | `crates/asset-production-vibe/src/native_domain_governance.rs:268` | - |  |
| `impl Evidence<'a>::require_object` | 4 | `crates/asset-production-vibe/src/native_domain_governance.rs:277` | - |  |
| `impl Evidence<'a>::integer` | 3 | `crates/asset-production-vibe/src/native_domain_governance.rs:290` | - |  |
| `impl Evidence<'a>::boolean` | 3 | `crates/asset-production-vibe/src/native_domain_governance.rs:307` | - |  |
| `valid_iri` | 1 | `crates/asset-production-vibe/src/native_domain_governance.rs:324` | semantics |  |
| `literal_text` | 2 | `crates/asset-production-vibe/src/native_domain_governance.rs:333` | - |  |
| `add_source_facts` | 4 | `crates/asset-production-vibe/src/native_domain_governance.rs:338` | - |  |
| `seal_receipt` | 3 | `crates/asset-production-vibe/src/native_domain_governance.rs:346` | - |  |
| `evaluate_pool` | 4 | `crates/asset-production-vibe/src/native_domain_governance.rs:357` | - |  |
| `bounded_u32` | 3 | `crates/asset-production-vibe/src/native_domain_governance.rs:498` | - |  |
| `evaluate_labels` | 3 | `crates/asset-production-vibe/src/native_domain_governance.rs:502` | - |  |
| `evaluate_illocution` | 3 | `crates/asset-production-vibe/src/native_domain_governance.rs:549` | - |  |
| `read_norm` | 2 | `crates/asset-production-vibe/src/native_domain_governance.rs:588` | - |  |
| `domain_source` | 1 | `crates/asset-production-vibe/src/native_domain_governance.rs:609` | - |  |
| `expand_term` | 2 | `crates/asset-production-vibe/src/native_domain_governance.rs:621` | - |  |
| `supported_shape` | 2 | `crates/asset-production-vibe/src/native_domain_governance.rs:639` | - |  |
| `selected_shape_source` | 2 | `crates/asset-production-vibe/src/native_domain_governance.rs:670` | - |  |
| `statement_end` | 1 | `crates/asset-production-vibe/src/native_domain_governance.rs:727` | - |  |
| `visible_chars` | 1 | `crates/asset-production-vibe/src/native_domain_governance.rs:739` | - |  |
| `outside_quotes` | 2 | `crates/asset-production-vibe/src/native_domain_governance.rs:759` | - |  |
| `normalize_membership` | 1 | `crates/asset-production-vibe/src/native_domain_governance.rs:763` | - |  |
| `verify_compiled_shape_surface` | 2 | `crates/asset-production-vibe/src/native_domain_governance.rs:793` | - |  |
| `domain_facts` | 1 | `crates/asset-production-vibe/src/native_domain_governance.rs:826` | - |  |
| `run_domains` | 3 | `crates/asset-production-vibe/src/native_domain_governance.rs:901` | - |  |
| `verify_lexical_constraints` | 7 | `crates/asset-production-vibe/src/native_domain_governance.rs:983` | semantics |  |
| `impl AssetHost<'_>::draft_cad_and_trace_vector` | 2 | `crates/asset-production-vibe/src/native_drafting.rs:9` | - |  |
| `checked_radius` | 1 | `crates/asset-production-vibe/src/native_drafting.rs:157` | - |  |
| `tolerance` | 1 | `crates/asset-production-vibe/src/native_drafting.rs:161` | - |  |
| `xy_vector` | 1 | `crates/asset-production-vibe/src/native_drafting.rs:166` | 2d |  |
| `admit_profile` | 2 | `crates/asset-production-vibe/src/native_drafting.rs:172` | 2d |  |
| `impl AssetHost<'_>::ephemeris_propagate` | 2 | `crates/asset-production-vibe/src/native_ephemeris.rs:17` | - |  |
| `impl AssetHost<'_>::gp_spatial_analyze` | 2 | `crates/asset-production-vibe/src/native_geospatial_analysis.rs:18` | - |  |
| `points` | 2 | `crates/asset-production-vibe/src/native_geospatial_analysis.rs:373` | - |  |
| `ring_value` | 1 | `crates/asset-production-vibe/src/native_geospatial_analysis.rs:388` | - |  |
| `canonical_ring` | 1 | `crates/asset-production-vibe/src/native_geospatial_analysis.rs:396` | - |  |
| `unsigned` | 1 | `crates/asset-production-vibe/src/native_geospatial_analysis.rs:413` | - |  |
| `raster` | 3 | `crates/asset-production-vibe/src/native_geospatial_analysis.rs:421` | - |  |
| `impl AssetHost<'_>::query_q42_sparql_and_n3` | 2 | `crates/asset-production-vibe/src/native_knowledge_query.rs:47` | semantics |  |
| `impl AssetHost<'_>::solve_causal_temporal_rcc8` | 2 | `crates/asset-production-vibe/src/native_knowledge_query.rs:86` | numerics |  |
| `retained` | 2 | `crates/asset-production-vibe/src/native_knowledge_query.rs:121` | - |  |
| `model_bytes` | 2 | `crates/asset-production-vibe/src/native_knowledge_query.rs:132` | - |  |
| `impl Model<'a>::new` | 1 | `crates/asset-production-vibe/src/native_knowledge_query.rs:177` | - |  |
| `impl Model<'a>::term` | 2 | `crates/asset-production-vibe/src/native_knowledge_query.rs:191` | - |  |
| `impl Model<'a>::iri` | 2 | `crates/asset-production-vibe/src/native_knowledge_query.rs:195` | semantics |  |
| `impl Model<'a>::named` | 3 | `crates/asset-production-vibe/src/native_knowledge_query.rs:226` | - |  |
| `impl Model<'a>::facts` | 3 | `crates/asset-production-vibe/src/native_knowledge_query.rs:230` | - |  |
| `impl Model<'a>::require_rule_source` | 3 | `crates/asset-production-vibe/src/native_knowledge_query.rs:253` | - |  |
| `result` | 2 | `crates/asset-production-vibe/src/native_knowledge_query.rs:283` | - |  |
| `sparql` | 4 | `crates/asset-production-vibe/src/native_knowledge_query.rs:312` | semantics |  |
| `check_sparql_source` | 1 | `crates/asset-production-vibe/src/native_knowledge_query.rs:405` | semantics |  |
| `cardinality` | 1 | `crates/asset-production-vibe/src/native_knowledge_query.rs:463` | - |  |
| `shacl_property` | 2 | `crates/asset-production-vibe/src/native_knowledge_query.rs:472` | - |  |
| `impl RuleSlot<'_>::constant` | 1 | `crates/asset-production-vibe/src/native_knowledge_query.rs:531` | - |  |
| `n3` | 3 | `crates/asset-production-vibe/src/native_knowledge_query.rs:539` | - |  |
| `term_list` | 3 | `crates/asset-production-vibe/src/native_knowledge_query.rs:717` | - |  |
| `causal_do` | 2 | `crates/asset-production-vibe/src/native_knowledge_query.rs:737` | - |  |
| `check_causal_dag` | 1 | `crates/asset-production-vibe/src/native_knowledge_query.rs:789` | - |  |
| `ltl` | 2 | `crates/asset-production-vibe/src/native_knowledge_query.rs:828` | - |  |
| `bounds` | 1 | `crates/asset-production-vibe/src/native_knowledge_query.rs:894` | - |  |
| `rcc8` | 2 | `crates/asset-production-vibe/src/native_knowledge_query.rs:908` | - |  |
| `asp_paraconsistent` | 2 | `crates/asset-production-vibe/src/native_knowledge_query.rs:964` | - |  |
| `impl Effort::read` | 1 | `crates/asset-production-vibe/src/native_laban_choreography.rs:46` | - |  |
| `impl Effort::phase` | 3 | `crates/asset-production-vibe/src/native_laban_choreography.rs:66` | - |  |
| `impl AssetHost<'_>::synthesize_laban_choreography` | 2 | `crates/asset-production-vibe/src/native_laban_choreography.rs:82` | - |  |
| `source_bytes` | 2 | `crates/asset-production-vibe/src/native_laban_choreography.rs:279` | - |  |
| `verify_clip_iri` | 3 | `crates/asset-production-vibe/src/native_laban_choreography.rs:298` | semantics |  |
| `beat_times` | 1 | `crates/asset-production-vibe/src/native_laban_choreography.rs:328` | - |  |
| `phrases` | 2 | `crates/asset-production-vibe/src/native_laban_choreography.rs:347` | - |  |
| `iri_hash` | 1 | `crates/asset-production-vibe/src/native_laban_choreography.rs:381` | semantics |  |
| `receipt` | 6 | `crates/asset-production-vibe/src/native_laban_choreography.rs:393` | - |  |
| `impl AssetHost<'_>::seal_10d_with_cbld_licensing` | 2 | `crates/asset-production-vibe/src/native_licensed_10d.rs:65` | - |  |
| `retained` | 2 | `crates/asset-production-vibe/src/native_licensed_10d.rs:277` | - |  |
| `exact_u64` | 1 | `crates/asset-production-vibe/src/native_licensed_10d.rs:288` | - |  |
| `exact_bool` | 2 | `crates/asset-production-vibe/src/native_licensed_10d.rs:296` | - |  |
| `valid_iri` | 1 | `crates/asset-production-vibe/src/native_licensed_10d.rs:303` | semantics |  |
| `validate_licence` | 1 | `crates/asset-production-vibe/src/native_licensed_10d.rs:323` | - |  |
| `media_type` | 1 | `crates/asset-production-vibe/src/native_licensed_10d.rs:407` | - |  |
| `check_format` | 3 | `crates/asset-production-vibe/src/native_licensed_10d.rs:416` | - |  |
| `coordinates` | 1 | `crates/asset-production-vibe/src/native_licensed_10d.rs:438` | - |  |
| `previous_provenance` | 1 | `crates/asset-production-vibe/src/native_licensed_10d.rs:453` | - |  |
| `validate_existing_provenance` | 4 | `crates/asset-production-vibe/src/native_licensed_10d.rs:471` | - |  |
| `has_holo` | 1 | `crates/asset-production-vibe/src/native_licensed_10d.rs:496` | - |  |
| `licensing_graph` | 6 | `crates/asset-production-vibe/src/native_licensed_10d.rs:510` | graph |  |
| `validate_licensing_graph` | 3 | `crates/asset-production-vibe/src/native_licensed_10d.rs:600` | graph |  |
| `preserve_holo_addressability` | 3 | `crates/asset-production-vibe/src/native_licensed_10d.rs:646` | graph |  |
| `impl SourceGraph::iri` | 3 | `crates/asset-production-vibe/src/native_licensed_10d.rs:728` | semantics |  |
| `impl SourceGraph::fact` | 4 | `crates/asset-production-vibe/src/native_licensed_10d.rs:750` | - |  |
| `section_bytes` | 3 | `crates/asset-production-vibe/src/native_licensed_10d.rs:769` | - |  |
| `reseal` | 5 | `crates/asset-production-vibe/src/native_licensed_10d.rs:779` | - |  |
| `attach_licensing` | 4 | `crates/asset-production-vibe/src/native_licensed_10d.rs:845` | - |  |
| `make_manifest` | 4 | `crates/asset-production-vibe/src/native_licensed_10d.rs:907` | - |  |
| `impl AssetHost<'_>::track_planar_and_animate_vector` | 2 | `crates/asset-production-vibe/src/native_motion_schedule.rs:13` | - |  |
| `impl AssetHost<'_>::planar_track` | 3 | `crates/asset-production-vibe/src/native_motion_schedule.rs:118` | - |  |
| `impl AssetHost<'_>::simulate_control_blocks_and_cpm` | 2 | `crates/asset-production-vibe/src/native_motion_schedule.rs:196` | physics |  |
| `native_document` | 3 | `crates/asset-production-vibe/src/native_motion_schedule.rs:220` | - |  |
| `sample_times` | 1 | `crates/asset-production-vibe/src/native_motion_schedule.rs:235` | - |  |
| `control_trajectory` | 2 | `crates/asset-production-vibe/src/native_motion_schedule.rs:247` | - |  |
| `project_schedule` | 3 | `crates/asset-production-vibe/src/native_motion_schedule.rs:302` | - |  |
| `impl AssetHost<'_>::compile_p64_surrogate_cartridge` | 2 | `crates/asset-production-vibe/src/native_p64_polynomial_model.rs:65` | - |  |
| `impl AssetHost<'_>::compile_polynomial_p64` | 2 | `crates/asset-production-vibe/src/native_p64_polynomial_model.rs:74` | - |  |
| `impl AssetHost<'_>::predict_polynomial_p64` | 2 | `crates/asset-production-vibe/src/native_p64_polynomial_model.rs:200` | - |  |
| `retained` | 2 | `crates/asset-production-vibe/src/native_p64_polynomial_model.rs:235` | - |  |
| `digest_matches` | 2 | `crates/asset-production-vibe/src/native_p64_polynomial_model.rs:246` | - |  |
| `read_teacher_trace` | 1 | `crates/asset-production-vibe/src/native_p64_polynomial_model.rs:254` | - |  |
| `valid_iri` | 1 | `crates/asset-production-vibe/src/native_p64_polynomial_model.rs:313` | semantics |  |
| `impl Domain::admit` | 2 | `crates/asset-production-vibe/src/native_p64_polynomial_model.rs:339` | - |  |
| `impl Domain::scale` | 2 | `crates/asset-production-vibe/src/native_p64_polynomial_model.rs:346` | - |  |
| `parse_domain` | 1 | `crates/asset-production-vibe/src/native_p64_polynomial_model.rs:355` | - |  |
| `admit_samples` | 3 | `crates/asset-production-vibe/src/native_p64_polynomial_model.rs:375` | - |  |
| `read_q42` | 3 | `crates/asset-production-vibe/src/native_p64_polynomial_model.rs:435` | - |  |
| `lookup` | 4 | `crates/asset-production-vibe/src/native_p64_polynomial_model.rs:550` | - |  |
| `q42_number` | 4 | `crates/asset-production-vibe/src/native_p64_polynomial_model.rs:570` | - |  |
| `encode_weights` | 2 | `crates/asset-production-vibe/src/native_p64_polynomial_model.rs:602` | - |  |
| `impl Polynomial::read` | 1 | `crates/asset-production-vibe/src/native_p64_polynomial_model.rs:654` | - |  |
| `impl Polynomial::predict` | 2 | `crates/asset-production-vibe/src/native_p64_polynomial_model.rs:707` | - |  |
| `calibration_receipt` | 11 | `crates/asset-production-vibe/src/native_p64_polynomial_model.rs:720` | semantics |  |
| `impl AssetHost<'_>::path_trace_scene` | 2 | `crates/asset-production-vibe/src/native_path_trace.rs:55` | - |  |
| `impl AssetHost<'_>::solve_adjoint_prb_inverse_rendering` | 2 | `crates/asset-production-vibe/src/native_path_trace.rs:208` | numerics | Fit one nonnegative environment-radiance scale on the fixed Lambertian sampler. |
| `impl AssetHost<'_>::path_trace_geometry` | 2 | `crates/asset-production-vibe/src/native_path_trace.rs:391` | - |  |
| `impl FitTarget::luminance` | 2 | `crates/asset-production-vibe/src/native_path_trace.rs:477` | 2d |  |
| `fit_target` | 1 | `crates/asset-production-vibe/src/native_path_trace.rs:499` | - |  |
| `path_lights` | 1 | `crates/asset-production-vibe/src/native_path_trace.rs:550` | - |  |
| `impl Camera::ray` | 6 | `crates/asset-production-vibe/src/native_path_trace.rs:573` | 3d |  |
| `camera` | 1 | `crates/asset-production-vibe/src/native_path_trace.rs:590` | 3d |  |
| `vec3` | 3 | `crates/asset-production-vibe/src/native_path_trace.rs:609` | 3d |  |
| `scene_digest` | 4 | `crates/asset-production-vibe/src/native_path_trace.rs:619` | 3d |  |
| `hash_vec` | 2 | `crates/asset-production-vibe/src/native_path_trace.rs:652` | 3d |  |
| `face_normal` | 2 | `crates/asset-production-vibe/src/native_path_trace.rs:658` | 3d |  |
| `radiance` | 9 | `crates/asset-production-vibe/src/native_path_trace.rs:666` | 3d |  |
| `impl AssetHost<'_>::node_graph_eval` | 2 | `crates/asset-production-vibe/src/native_pbr_layers.rs:14` | graph |  |
| `impl AssetHost<'_>::pbr_image` | 5 | `crates/asset-production-vibe/src/native_pbr_layers.rs:225` | - |  |
| `args_text` | 3 | `crates/asset-production-vibe/src/native_pbr_layers.rs:273` | - |  |
| `unit_interval` | 2 | `crates/asset-production-vibe/src/native_pbr_layers.rs:277` | - |  |
| `channel` | 1 | `crates/asset-production-vibe/src/native_pbr_layers.rs:284` | - |  |
| `impl AssetHost<'_>::compute_persistent_homology_ddg` | 2 | `crates/asset-production-vibe/src/native_persistent_topology.rs:36` | - |  |
| `impl AssetHost<'_>::vr_barcode` | 2 | `crates/asset-production-vibe/src/native_persistent_topology.rs:47` | - |  |
| `impl AssetHost<'_>::laplace_beltrami_modes` | 2 | `crates/asset-production-vibe/src/native_persistent_topology.rs:169` | - |  |
| `radius_iri` | 1 | `crates/asset-production-vibe/src/native_persistent_topology.rs:199` | semantics |  |
| `simplex_vertices` | 1 | `crates/asset-production-vibe/src/native_persistent_topology.rs:203` | - |  |
| `bounded_points` | 1 | `crates/asset-production-vibe/src/native_persistent_topology.rs:208` | - |  |
| `triple` | 1 | `crates/asset-production-vibe/src/native_persistent_topology.rs:215` | semantics |  |
| `sample_lattice` | 4 | `crates/asset-production-vibe/src/native_persistent_topology.rs:222` | - |  |
| `filtration` | 4 | `crates/asset-production-vibe/src/native_persistent_topology.rs:259` | - |  |
| `reduce_boundaries` | 2 | `crates/asset-production-vibe/src/native_persistent_topology.rs:304` | - |  |
| `spectral_modes` | 3 | `crates/asset-production-vibe/src/native_persistent_topology.rs:351` | - |  |
| `read_sig_bytes` | 2 | `crates/asset-production-vibe/src/native_poet_event_grant.rs:87` | - |  |
| `impl Grant::digest` | 1 | `crates/asset-production-vibe/src/native_poet_event_grant.rs:106` | - | Exact 32-byte Ed25519 message. Numeric identifiers are little-endian. |
| `impl Grant::parse` | 1 | `crates/asset-production-vibe/src/native_poet_event_grant.rs:117` | - |  |
| `impl AssetHost<'_>::bind_pulse_aura_hypermedia` | 2 | `crates/asset-production-vibe/src/native_poet_event_grant.rs:155` | - |  |
| `verify_binding` | 6 | `crates/asset-production-vibe/src/native_poet_event_grant.rs:329` | - |  |
| `check_grant_credential_gate` | 2 | `crates/asset-production-vibe/src/native_poet_event_grant.rs:480` | 3d | Give the native SHACL gate the exact claim authenticated by the grant. |
| `declared_aura_facts` | 5 | `crates/asset-production-vibe/src/native_poet_event_grant.rs:510` | - |  |
| `find_affordance` | 4 | `crates/asset-production-vibe/src/native_poet_event_grant.rs:571` | - |  |
| `impl QueryScratch::new` | 0 | `crates/asset-production-vibe/src/native_poet_event_grant.rs:645` | - |  |
| `impl QueryScratch::page` | 4 | `crates/asset-production-vibe/src/native_poet_event_grant.rs:654` | - |  |
| `impl QueryScratch::term` | 3 | `crates/asset-production-vibe/src/native_poet_event_grant.rs:678` | - |  |
| `impl QueryScratch::expect_binding` | 6 | `crates/asset-production-vibe/src/native_poet_event_grant.rs:690` | graph |  |
| `impl QueryScratch::expect_fact` | 6 | `crates/asset-production-vibe/src/native_poet_event_grant.rs:730` | graph |  |
| `aura_bytes` | 2 | `crates/asset-production-vibe/src/native_poet_event_grant.rs:761` | - |  |
| `valid_actor_did` | 1 | `crates/asset-production-vibe/src/native_poet_event_grant.rs:769` | semantics |  |
| `is_absolute_iri` | 1 | `crates/asset-production-vibe/src/native_poet_event_grant.rs:805` | semantics |  |
| `hash_field` | 2 | `crates/asset-production-vibe/src/native_poet_event_grant.rs:818` | - |  |
| `read_hex` | 2 | `crates/asset-production-vibe/src/native_poet_event_grant.rs:826` | - |  |
| `hex` | 1 | `crates/asset-production-vibe/src/native_poet_event_grant.rs:846` | - |  |
| `sha256` | 1 | `crates/asset-production-vibe/src/native_poet_event_grant.rs:856` | - |  |
| `impl AssetHost<'_>::embed_physical_print_stego` | 2 | `crates/asset-production-vibe/src/native_public_print_attribution.rs:66` | - |  |
| `impl Coupon::new` | 1 | `crates/asset-production-vibe/src/native_public_print_attribution.rs:248` | - |  |
| `impl Coupon::profile` | 3 | `crates/asset-production-vibe/src/native_public_print_attribution.rs:351` | - |  |
| `impl Coupon::recover` | 3 | `crates/asset-production-vibe/src/native_public_print_attribution.rs:380` | - |  |
| `impl Coupon::receipt` | 6 | `crates/asset-production-vibe/src/native_public_print_attribution.rs:402` | semantics |  |
| `classify` | 1 | `crates/asset-production-vibe/src/native_public_print_attribution.rs:462` | - |  |
| `coupon_mesh` | 0 | `crates/asset-production-vibe/src/native_public_print_attribution.rs:485` | computational geometry |  |
| `check_unloaded_face` | 2 | `crates/asset-production-vibe/src/native_public_print_attribution.rs:533` | computational geometry |  |
| `digest_iri` | 1 | `crates/asset-production-vibe/src/native_public_print_attribution.rs:566` | semantics |  |
| `hex` | 1 | `crates/asset-production-vibe/src/native_public_print_attribution.rs:570` | - |  |
| `decode_observations_packet` | 1 | `crates/asset-production-vibe/src/native_public_print_attribution.rs:579` | - |  |
| `impl CallerPrintSpec::from_args` | 1 | `crates/asset-production-vibe/src/native_public_print_attribution.rs:629` | - |  |
| `impl CallerPrintSpec::layout_json` | 4 | `crates/asset-production-vibe/src/native_public_print_attribution.rs:708` | semantics |  |
| `impl CallerPrintSpec::encode_profile` | 7 | `crates/asset-production-vibe/src/native_public_print_attribution.rs:746` | semantics |  |
| `impl CallerPrintSpec::verify_profile` | 6 | `crates/asset-production-vibe/src/native_public_print_attribution.rs:776` | semantics |  |
| `impl AssetHost<'_>::caller_print_attribution` | 3 | `crates/asset-production-vibe/src/native_public_print_attribution.rs:874` | - |  |
| `validate_3mf_archive` | 1 | `crates/asset-production-vibe/src/native_public_print_attribution.rs:1059` | - |  |
| `caller_print_receipt` | 9 | `crates/asset-production-vibe/src/native_public_print_attribution.rs:1190` | semantics |  |
| `test_host` | 3 | `crates/asset-production-vibe/src/native_public_print_attribution.rs:1265` | - |  |
| `build_caller_print_inputs` | 3 | `crates/asset-production-vibe/src/native_public_print_attribution.rs:1279` | computational geometry, semantics |  |
| `fixture_public_print_round_trip_remains_backward_compatible` | 0 | `crates/asset-production-vibe/src/native_public_print_attribution.rs:1339` | - |  |
| `caller_print_round_trips_non_fixture_cylinder_and_box_respecting_protected_and_stress_gates` | 0 | `crates/asset-production-vibe/src/native_public_print_attribution.rs:1433` | - |  |
| `caller_print_rejects_mutated_protected_layers_yield_gate_and_insufficient_slots` | 0 | `crates/asset-production-vibe/src/native_public_print_attribution.rs:1616` | - |  |
| `box_asset_err_check` | 1 | `crates/asset-production-vibe/src/native_public_print_attribution.rs:1813` | - |  |
| `impl AssetHost<'_>::embed_digital_mesh_stego` | 2 | `crates/asset-production-vibe/src/native_public_sdfb_attribution.rs:70` | computational geometry |  |
| `impl Fixture::new` | 0 | `crates/asset-production-vibe/src/native_public_sdfb_attribution.rs:231` | - |  |
| `impl Fixture::mark` | 2 | `crates/asset-production-vibe/src/native_public_sdfb_attribution.rs:291` | - |  |
| `impl Fixture::seal` | 4 | `crates/asset-production-vibe/src/native_public_sdfb_attribution.rs:305` | - |  |
| `impl Fixture::recover` | 4 | `crates/asset-production-vibe/src/native_public_sdfb_attribution.rs:343` | - |  |
| `verify_zero_surface_cells` | 2 | `crates/asset-production-vibe/src/native_public_sdfb_attribution.rs:426` | - |  |
| `baseline_sample` | 1 | `crates/asset-production-vibe/src/native_public_sdfb_attribution.rs:461` | - |  |
| `exterior_sample_is_clear` | 2 | `crates/asset-production-vibe/src/native_public_sdfb_attribution.rs:467` | - |  |
| `attribution_receipt` | 6 | `crates/asset-production-vibe/src/native_public_sdfb_attribution.rs:488` | - |  |
| `profile_iri` | 0 | `crates/asset-production-vibe/src/native_public_sdfb_attribution.rs:531` | semantics |  |
| `hex` | 1 | `crates/asset-production-vibe/src/native_public_sdfb_attribution.rs:535` | - |  |
| `impl AssetHost<'_>::caller_sdfb_attribution` | 3 | `crates/asset-production-vibe/src/native_public_sdfb_attribution.rs:549` | - |  |
| `decode_i16_sample` | 2 | `crates/asset-production-vibe/src/native_public_sdfb_attribution.rs:723` | - |  |
| `extract_sdfb_records` | 1 | `crates/asset-production-vibe/src/native_public_sdfb_attribution.rs:740` | - |  |
| `parse_protected_bricks` | 2 | `crates/asset-production-vibe/src/native_public_sdfb_attribution.rs:780` | - |  |
| `build_brick_map` | 1 | `crates/asset-production-vibe/src/native_public_sdfb_attribution.rs:799` | - |  |
| `sample_code_and_occ` | 2 | `crates/asset-production-vibe/src/native_public_sdfb_attribution.rs:807` | - |  |
| `neighbor_bricks_3x3x3` | 3 | `crates/asset-production-vibe/src/native_public_sdfb_attribution.rs:813` | - |  |
| `collect_eligible_exterior_slots` | 3 | `crates/asset-production-vibe/src/native_public_sdfb_attribution.rs:839` | - |  |
| `mark_caller_records` | 3 | `crates/asset-production-vibe/src/native_public_sdfb_attribution.rs:925` | - |  |
| `encode_caller_sdfb` | 3 | `crates/asset-production-vibe/src/native_public_sdfb_attribution.rs:943` | - |  |
| `replace_sdfb_section` | 3 | `crates/asset-production-vibe/src/native_public_sdfb_attribution.rs:962` | - |  |
| `recover_caller_sdfb` | 9 | `crates/asset-production-vibe/src/native_public_sdfb_attribution.rs:981` | - |  |
| `verify_caller_zero_surface_cells` | 3 | `crates/asset-production-vibe/src/native_public_sdfb_attribution.rs:1090` | - |  |
| `caller_attribution_receipt` | 8 | `crates/asset-production-vibe/src/native_public_sdfb_attribution.rs:1151` | semantics |  |
| `test_host` | 3 | `crates/asset-production-vibe/src/native_public_sdfb_attribution.rs:1211` | - |  |
| `seal_creation_binding` | 3 | `crates/asset-production-vibe/src/native_public_sdfb_attribution.rs:1225` | semantics |  |
| `build_caller_cylinder_openvdb_10d` | 6 | `crates/asset-production-vibe/src/native_public_sdfb_attribution.rs:1262` | semantics |  |
| `fixture_public_sdfb_round_trip_remains_backward_compatible` | 0 | `crates/asset-production-vibe/src/native_public_sdfb_attribution.rs:1358` | - |  |
| `caller_sdfb_round_trips_non_fixture_box_and_openvdb_cylinder` | 0 | `crates/asset-production-vibe/src/native_public_sdfb_attribution.rs:1427` | - |  |
| `caller_sdfb_rejects_mutated_protected_brick_zero_cell_and_insufficient_slots` | 0 | `crates/asset-production-vibe/src/native_public_sdfb_attribution.rs:1579` | - |  |
| `impl AssetHost<'_>::compute_scopes_and_icc` | 2 | `crates/asset-production-vibe/src/native_radiance_scopes.rs:15` | - |  |
| `camera_log` | 1 | `crates/asset-production-vibe/src/native_radiance_scopes.rs:170` | 3d |  |
| `linear_camera_profile` | 1 | `crates/asset-production-vibe/src/native_radiance_scopes.rs:181` | 3d, numerics |  |
| `impl AssetHost<'_>::develop_raw_hdr_panorama` | 2 | `crates/asset-production-vibe/src/native_raw_hdr.rs:19` | - |  |
| `camera_number` | 4 | `crates/asset-production-vibe/src/native_raw_hdr.rs:310` | 3d, graph |  |
| `camera_matrix` | 1 | `crates/asset-production-vibe/src/native_raw_hdr.rs:320` | 3d, numerics |  |
| `sensor_modes` | 1 | `crates/asset-production-vibe/src/native_raw_hdr.rs:336` | - |  |
| `gps_track` | 1 | `crates/asset-production-vibe/src/native_raw_hdr.rs:358` | - |  |
| `impl AssetHost<'_>::room_rir_and_hoa_render` | 2 | `crates/asset-production-vibe/src/native_room_hoa.rs:55` | - |  |
| `hoa_order` | 1 | `crates/asset-production-vibe/src/native_room_hoa.rs:171` | - |  |
| `room` | 1 | `crates/asset-production-vibe/src/native_room_hoa.rs:181` | - |  |
| `room_estimates` | 1 | `crates/asset-production-vibe/src/native_room_hoa.rs:205` | - |  |
| `listener_pose` | 1 | `crates/asset-production-vibe/src/native_room_hoa.rs:215` | - |  |
| `vector` | 1 | `crates/asset-production-vibe/src/native_room_hoa.rs:233` | - |  |
| `retained` | 2 | `crates/asset-production-vibe/src/native_room_hoa.rs:248` | - |  |
| `audio_input` | 2 | `crates/asset-production-vibe/src/native_room_hoa.rs:256` | - |  |
| `validate_audio` | 1 | `crates/asset-production-vibe/src/native_room_hoa.rs:290` | - |  |
| `check_wav` | 1 | `crates/asset-production-vibe/src/native_room_hoa.rs:302` | - |  |
| `measured_path` | 4 | `crates/asset-production-vibe/src/native_room_hoa.rs:365` | - |  |
| `bind_measured_hrir` | 4 | `crates/asset-production-vibe/src/native_room_hoa.rs:397` | - |  |
| `convolution_len` | 3 | `crates/asset-production-vibe/src/native_room_hoa.rs:446` | - |  |
| `render_budget` | 3 | `crates/asset-production-vibe/src/native_room_hoa.rs:453` | - |  |
| `convolution_cost` | 2 | `crates/asset-production-vibe/src/native_room_hoa.rs:481` | - |  |
| `convolve_measured` | 3 | `crates/asset-production-vibe/src/native_room_hoa.rs:492` | - |  |
| `analyze` | 3 | `crates/asset-production-vibe/src/native_room_hoa.rs:533` | - |  |
| `render_binaural` | 4 | `crates/asset-production-vibe/src/native_room_hoa.rs:557` | - |  |
| `seal_hoa` | 9 | `crates/asset-production-vibe/src/native_room_hoa.rs:583` | - |  |
| `impl AssetHost<'_>::homogenize_to_continuum` | 2 | `crates/asset-production-vibe/src/native_rve_homogenization.rs:13` | - |  |
| `weighted_sum` | 2 | `crates/asset-production-vibe/src/native_rve_homogenization.rs:133` | - |  |
| `rve` | 2 | `crates/asset-production-vibe/src/native_rve_homogenization.rs:137` | - |  |
| `impl AssetHost<'_>::sew_and_drape_garment` | 2 | `crates/asset-production-vibe/src/native_sewn_garment.rs:38` | - |  |
| `attributed` | 2 | `crates/asset-production-vibe/src/native_sewn_garment.rs:252` | - |  |
| `edge_key` | 2 | `crates/asset-production-vibe/src/native_sewn_garment.rs:259` | graph |  |
| `edge_incidence` | 2 | `crates/asset-production-vibe/src/native_sewn_garment.rs:263` | graph |  |
| `slot` | 2 | `crates/asset-production-vibe/src/native_sewn_garment.rs:287` | - |  |
| `seam_edge` | 3 | `crates/asset-production-vibe/src/native_sewn_garment.rs:294` | graph |  |
| `root` | 2 | `crates/asset-production-vibe/src/native_sewn_garment.rs:312` | - |  |
| `sew` | 4 | `crates/asset-production-vibe/src/native_sewn_garment.rs:320` | - |  |
| `validate_deformed` | 1 | `crates/asset-production-vibe/src/native_sewn_garment.rs:366` | - |  |
| `strain_table` | 1 | `crates/asset-production-vibe/src/native_sewn_garment.rs:388` | - |  |
| `render_mesh` | 4 | `crates/asset-production-vibe/src/native_sewn_garment.rs:423` | computational geometry |  |
| `impl AssetHost<'_>::shape_opentype_sfnt` | 2 | `crates/asset-production-vibe/src/native_sfnt.rs:18` | - |  |
| `impl AssetHost<'_>::bind_skin_and_morphs` | 2 | `crates/asset-production-vibe/src/native_skin_bind.rs:43` | - |  |
| `iri_hash` | 1 | `crates/asset-production-vibe/src/native_skin_bind.rs:151` | semantics |  |
| `read_bind` | 3 | `crates/asset-production-vibe/src/native_skin_bind.rs:157` | 3d |  |
| `optional_clip` | 2 | `crates/asset-production-vibe/src/native_skin_bind.rs:176` | - |  |
| `encode_skin` | 6 | `crates/asset-production-vibe/src/native_skin_bind.rs:185` | - |  |
| `project_weights` | 7 | `crates/asset-production-vibe/src/native_skin_bind.rs:202` | 3d |  |
| `components` | 2 | `crates/asset-production-vibe/src/native_skin_bind.rs:262` | - |  |
| `root` | 2 | `crates/asset-production-vibe/src/native_skin_bind.rs:263` | - |  |
| `distance_squared` | 2 | `crates/asset-production-vibe/src/native_skin_bind.rs:282` | - |  |
| `segment_distance` | 3 | `crates/asset-production-vibe/src/native_skin_bind.rs:286` | - |  |
| `morph_delta_count` | 1 | `crates/asset-production-vibe/src/native_skin_bind.rs:299` | - |  |
| `parse_morph_targets` | 2 | `crates/asset-production-vibe/src/native_skin_bind.rs:311` | - |  |
| `skin_semantics` | 5 | `crates/asset-production-vibe/src/native_skin_bind.rs:364` | - |  |
| `reseal` | 8 | `crates/asset-production-vibe/src/native_skin_bind.rs:403` | - |  |
| `impl AssetHost<'_>::analyze_spatiotemporal_semiotics` | 2 | `crates/asset-production-vibe/src/native_spatiotemporal_semiotics.rs:46` | - |  |
| `valid_year` | 1 | `crates/asset-production-vibe/src/native_spatiotemporal_semiotics.rs:156` | - |  |
| `bounded_iri` | 1 | `crates/asset-production-vibe/src/native_spatiotemporal_semiotics.rs:160` | semantics |  |
| `convert` | 3 | `crates/asset-production-vibe/src/native_spatiotemporal_semiotics.rs:168` | - |  |
| `impl HistoricalGraph<'a>::new` | 1 | `crates/asset-production-vibe/src/native_spatiotemporal_semiotics.rs:199` | - |  |
| `impl HistoricalGraph<'a>::iri` | 4 | `crates/asset-production-vibe/src/native_spatiotemporal_semiotics.rs:207` | semantics |  |
| `impl HistoricalGraph<'a>::text` | 4 | `crates/asset-production-vibe/src/native_spatiotemporal_semiotics.rs:211` | - |  |
| `impl HistoricalGraph<'a>::number` | 4 | `crates/asset-production-vibe/src/native_spatiotemporal_semiotics.rs:215` | - |  |
| `impl HistoricalGraph<'a>::add` | 5 | `crates/asset-production-vibe/src/native_spatiotemporal_semiotics.rs:221` | - |  |
| `impl HistoricalGraph<'a>::seal` | 2 | `crates/asset-production-vibe/src/native_spatiotemporal_semiotics.rs:248` | - |  |
| `impl AssetHost<'_>::compile_ssm1_and_eont_affordances` | 2 | `crates/asset-production-vibe/src/native_ssm1_affordances.rs:48` | - |  |
| `vector_value` | 1 | `crates/asset-production-vibe/src/native_ssm1_affordances.rs:276` | - |  |
| `envelope` | 1 | `crates/asset-production-vibe/src/native_ssm1_affordances.rs:285` | - |  |
| `admitted_mass` | 2 | `crates/asset-production-vibe/src/native_ssm1_affordances.rs:312` | physics |  |
| `phenotype_pca` | 2 | `crates/asset-production-vibe/src/native_ssm1_affordances.rs:323` | - |  |
| `iri` | 1 | `crates/asset-production-vibe/src/native_ssm1_affordances.rs:418` | semantics |  |
| `read_action` | 4 | `crates/asset-production-vibe/src/native_ssm1_affordances.rs:430` | graph |  |
| `keyframes` | 3 | `crates/asset-production-vibe/src/native_ssm1_affordances.rs:489` | graph |  |
| `impl Graph::new` | 0 | `crates/asset-production-vibe/src/native_ssm1_affordances.rs:565` | - |  |
| `impl Graph::term` | 2 | `crates/asset-production-vibe/src/native_ssm1_affordances.rs:571` | - |  |
| `impl Graph::add` | 4 | `crates/asset-production-vibe/src/native_ssm1_affordances.rs:583` | - |  |
| `impl Graph::fact` | 4 | `crates/asset-production-vibe/src/native_ssm1_affordances.rs:589` | - |  |
| `impl Graph::number` | 4 | `crates/asset-production-vibe/src/native_ssm1_affordances.rs:593` | - |  |
| `impl Graph::encode` | 1 | `crates/asset-production-vibe/src/native_ssm1_affordances.rs:598` | - |  |
| `reseal` | 6 | `crates/asset-production-vibe/src/native_ssm1_affordances.rs:620` | - |  |
| `impl AssetHost<'_>::solve_structural_fea_multiphysics` | 2 | `crates/asset-production-vibe/src/native_structural_fea.rs:14` | numerics |  |
| `positions` | 1 | `crates/asset-production-vibe/src/native_structural_fea.rs:190` | - |  |
| `connectivity` | 2 | `crates/asset-production-vibe/src/native_structural_fea.rs:201` | - |  |
| `dof_values` | 3 | `crates/asset-production-vibe/src/native_structural_fea.rs:222` | - |  |
| `solve_constraints` | 3 | `crates/asset-production-vibe/src/native_structural_fea.rs:241` | numerics |  |
| `jacobian` | 2 | `crates/asset-production-vibe/src/native_structural_fea.rs:311` | - |  |
| `hex_basis` | 2 | `crates/asset-production-vibe/src/native_structural_fea.rs:326` | - |  |
| `isotropic_stress` | 3 | `crates/asset-production-vibe/src/native_structural_fea.rs:346` | - |  |
| `field` | 3 | `crates/asset-production-vibe/src/native_structural_fea.rs:357` | - |  |
| `impl AssetHost<'_>::paint_3d_texture` | 2 | `crates/asset-production-vibe/src/native_surface_paint.rs:19` | - |  |
| `channel_color` | 1 | `crates/asset-production-vibe/src/native_surface_paint.rs:356` | - |  |
| `validate_transfer` | 2 | `crates/asset-production-vibe/src/native_surface_paint.rs:364` | - |  |
| `impl AssetHost<'_>::synthesize_iso17049_tactile_braille` | 2 | `crates/asset-production-vibe/src/native_tactile_braille_10d.rs:64` | - |  |
| `impl Plate::from_args` | 1 | `crates/asset-production-vibe/src/native_tactile_braille_10d.rs:222` | - |  |
| `impl Plate::signed_distance` | 3 | `crates/asset-production-vibe/src/native_tactile_braille_10d.rs:299` | - |  |
| `impl Sampling::from_args` | 2 | `crates/asset-production-vibe/src/native_tactile_braille_10d.rs:342` | - |  |
| `bake` | 6 | `crates/asset-production-vibe/src/native_tactile_braille_10d.rs:391` | - |  |
| `extract_plate_mesh` | 2 | `crates/asset-production-vibe/src/native_tactile_braille_10d.rs:473` | computational geometry |  |
| `build_labels` | 7 | `crates/asset-production-vibe/src/native_tactile_braille_10d.rs:520` | - |  |
| `attach_labels` | 2 | `crates/asset-production-vibe/src/native_tactile_braille_10d.rs:585` | - |  |
| `language_tag_syntax` | 1 | `crates/asset-production-vibe/src/native_tactile_braille_10d.rs:670` | - |  |
| `number` | 5 | `crates/asset-production-vibe/src/native_tactile_braille_10d.rs:681` | - |  |
| `impl AssetHost<'_>::solve_geomorph_stage` | 2 | `crates/asset-production-vibe/src/native_terrain_stages.rs:12` | numerics |  |
| `impl AssetHost<'_>::accumulate_snow_lakes` | 2 | `crates/asset-production-vibe/src/native_terrain_stages.rs:109` | - |  |
| `snow_stage` | 5 | `crates/asset-production-vibe/src/native_terrain_stages.rs:164` | - |  |
| `seed` | 1 | `crates/asset-production-vibe/src/native_terrain_stages.rs:229` | - |  |
| `bounded` | 5 | `crates/asset-production-vibe/src/native_terrain_stages.rs:238` | - |  |
| `raster_values` | 1 | `crates/asset-production-vibe/src/native_terrain_stages.rs:246` | - |  |
| `impl AssetHost<'_>::step_vbd_soft_tissue` | 2 | `crates/asset-production-vibe/src/native_vbd_soft_tissue.rs:32` | - |  |
| `supplied_activation` | 2 | `crates/asset-production-vibe/src/native_vbd_soft_tissue.rs:147` | - |  |
| `authored_activation` | 6 | `crates/asset-production-vibe/src/native_vbd_soft_tissue.rs:165` | graph |  |
| `attributed_surface` | 3 | `crates/asset-production-vibe/src/native_vbd_soft_tissue.rs:202` | - |  |
| `diagnostics` | 3 | `crates/asset-production-vibe/src/native_vbd_soft_tissue.rs:284` | - |  |
| `impl AssetHost<'_>::encode_video_master` | 2 | `crates/asset-production-vibe/src/native_video_master.rs:21` | - |  |
| `impl AssetHost<'_>::decode_video_master` | 2 | `crates/asset-production-vibe/src/native_video_master.rs:110` | - |  |
| `frame_pixels` | 2 | `crates/asset-production-vibe/src/native_video_master.rs:256` | - |  |
| `input_format` | 1 | `crates/asset-production-vibe/src/native_video_master.rs:263` | - |  |
| `fill_frame` | 2 | `crates/asset-production-vibe/src/native_video_master.rs:277` | - |  |
| `decode_pixels` | 3 | `crates/asset-production-vibe/src/native_video_master.rs:318` | numerics |  |
| `impl AssetHost<'_>::process_and_track` | 2 | `crates/asset-production-vibe/src/native_vision_track.rs:22` | - |  |
| `track_one` | 3 | `crates/asset-production-vibe/src/native_vision_track.rs:159` | - |  |
| `patch_matches` | 4 | `crates/asset-production-vibe/src/native_vision_track.rs:164` | - |  |
| `sample_luma` | 3 | `crates/asset-production-vibe/src/native_vision_track.rs:185` | - |  |
| `rgba_luma` | 1 | `crates/asset-production-vibe/src/native_vision_track.rs:193` | - |  |
| `frame_digest` | 1 | `crates/asset-production-vibe/src/native_vision_track.rs:206` | - |  |
| `impl Silhouette<'_>::contains` | 3 | `crates/asset-production-vibe/src/native_visual_hull.rs:42` | - |  |
| `impl Default for SparseBrick8::default` | 0 | `crates/asset-production-vibe/src/native_visual_hull.rs:71` | - |  |
| `impl DepthNormalRgbView::sample_voxel` | 3 | `crates/asset-production-vibe/src/native_visual_hull.rs:99` | - |  |
| `greedy_graph_color_instances` | 2 | `crates/asset-production-vibe/src/native_visual_hull.rs:159` | graph |  |
| `extract_mesh_components` | 1 | `crates/asset-production-vibe/src/native_visual_hull.rs:201` | computational geometry |  |
| `synthesize_views_from_mesh` | 5 | `crates/asset-production-vibe/src/native_visual_hull.rs:242` | computational geometry |  |
| `close_sparse_micro_gaps` | 2 | `crates/asset-production-vibe/src/native_visual_hull.rs:411` | numerics |  |
| `impl AssetHost<'_>::reconstruct_multiview_3d` | 2 | `crates/asset-production-vibe/src/native_visual_hull.rs:519` | - |  |
| `impl AssetHost<'_>::fuse_sparse_colored_tsdf_10d` | 2 | `crates/asset-production-vibe/src/native_visual_hull.rs:701` | graph, numerics | Sparse $8^3$ block-hashed Colored TSDF fusion with graph-colored multi-instance channels, |
| `make_host` | 2 | `crates/asset-production-vibe/src/native_visual_hull.rs:1363` | - |  |
| `sparse_colored_tsdf_fuses_dual_protrusions_preserving_sharp_corners_and_10d_sdfb_holo` | 0 | `crates/asset-production-vibe/src/native_visual_hull.rs:1374` | numerics |  |
| `impl AssetHost<'_>::evaluate_tabular_workbook_cube` | 2 | `crates/asset-production-vibe/src/native_workbook_cube.rs:21` | - |  |
| `csv_workbook` | 1 | `crates/asset-production-vibe/src/native_workbook_cube.rs:107` | - |  |
| `sheet_index` | 2 | `crates/asset-production-vibe/src/native_workbook_cube.rs:135` | - |  |
| `range_cells` | 1 | `crates/asset-production-vibe/src/native_workbook_cube.rs:150` | - |  |
| `formula_work` | 1 | `crates/asset-production-vibe/src/native_workbook_cube.rs:155` | - |  |
| `add_pivot` | 2 | `crates/asset-production-vibe/src/native_workbook_cube.rs:200` | - |  |
| `workbook_observations` | 2 | `crates/asset-production-vibe/src/native_workbook_cube.rs:278` | - |  |
| `concat_morphisms` | 1 | `crates/asset-production-vibe/src/ontology/mod.rs:942` | - |  |
| `resolve_morphism` | 1 | `crates/asset-production-vibe/src/ontology/mod.rs:996` | - | Resolves any canonical categorical ID or historical `hypermedia.*`/`synth.*` alias |
| `canonical_morphism_id` | 1 | `crates/asset-production-vibe/src/ontology/mod.rs:1003` | - | Resolves any operation identifier to its canonical categorical ID (`hypermedia.<category>.<morphism>`). |
| `morphism_param_qudt_bounds` | 1 | `crates/asset-production-vibe/src/ontology/mod.rs:1009` | - | Physical units and bounds for named morphism arguments, including fields of |
| `effect_names` | 1 | `crates/asset-production-vibe/src/ontology/mod.rs:2677` | - |  |
| `hex_bytes` | 1 | `crates/asset-production-vibe/src/ontology/mod.rs:2704` | - |  |
| `categories_json` | 0 | `crates/asset-production-vibe/src/ontology/mod.rs:2714` | semantics | Serializes the category-theoretic ontology taxonomy for agentic discovery (`synth.ontology.categories`). |
| `morphism_to_json` | 1 | `crates/asset-production-vibe/src/ontology/mod.rs:2737` | - | Serializes a single `AgenticMorphismSpec` including its `OntologicalContract` and `NQuin48` parity hashes. |
| `catalog_json_reports_custom_abi_metadata` | 0 | `crates/asset-production-vibe/src/ontology/mod.rs:2831` | - |  |
| `morphisms_json` | 1 | `crates/asset-production-vibe/src/ontology/mod.rs:2882` | semantics | Serializes morphisms filtered by optional `category` (`synth.ontology.morphisms`). |
| `lookup_vol2_vol3_vol4_bounds` | 1 | `crates/asset-production-vibe/src/ontology/qudt_bounds_vol2_vol3.rs:2985` | - |  |
| `all_ontology_nquins_verify_five_field_parity_and_spans` | 0 | `crates/asset-production-vibe/src/ontology/tests.rs:5` | semantics |  |
| `zero_craft_names_in_canonical_categories_or_morphism_ids` | 0 | `crates/asset-production-vibe/src/ontology/tests.rs:30` | - |  |
| `wp50_wp51_all_1186_morphisms_have_explicit_params_and_valid_qudt_bounds` | 0 | `crates/asset-production-vibe/src/ontology/tests.rs:48` | - |  |
| `function_count` | 1 | `crates/asset-production-vibe/src/ontology/vibe_descriptors.rs:12` | - |  |
| `functions_in` | 1 | `crates/asset-production-vibe/src/ontology/vibe_descriptors.rs:24` | - |  |
| `every_catalog_morphism_has_exactly_one_metadata_descriptor` | 0 | `crates/asset-production-vibe/src/ontology/vibe_descriptors.rs:483` | - |  |
| `descriptor_contracts_and_arguments_expose_emf_v4_qac_v1_and_anatomy_parameters` | 0 | `crates/asset-production-vibe/src/ontology/vibe_descriptors.rs:493` | - |  |
| `impl VibeNamespaceProvider for HypermediaOntologyProvider::descriptor` | 1 | `crates/asset-production-vibe/src/ontology/vibe_descriptors.rs:624` | - |  |
| `impl VibeNamespaceProvider for HypermediaOntologyProvider::static_ontology_nquins` | 1 | `crates/asset-production-vibe/src/ontology/vibe_descriptors.rs:628` | semantics |  |
| `impl VibeNamespaceProvider for HypermediaOntologyProvider::call` | 4 | `crates/asset-production-vibe/src/ontology/vibe_descriptors.rs:632` | - |  |
| `impl Complex::real` | 1 | `crates/asset-production-vibe/src/openqasm_circuit_simulator.rs:29` | - |  |
| `impl Complex::phase` | 1 | `crates/asset-production-vibe/src/openqasm_circuit_simulator.rs:33` | - |  |
| `impl Complex::mul` | 2 | `crates/asset-production-vibe/src/openqasm_circuit_simulator.rs:38` | - |  |
| `impl Complex::add` | 2 | `crates/asset-production-vibe/src/openqasm_circuit_simulator.rs:45` | - |  |
| `impl Complex::norm_squared` | 1 | `crates/asset-production-vibe/src/openqasm_circuit_simulator.rs:49` | - |  |
| `impl AssetHost<'_>::simulate_openqasm_circuit` | 2 | `crates/asset-production-vibe/src/openqasm_circuit_simulator.rs:69` | physics |  |
| `parse_authored_circuit` | 1 | `crates/asset-production-vibe/src/openqasm_circuit_simulator.rs:153` | - |  |
| `qubit_count` | 1 | `crates/asset-production-vibe/src/openqasm_circuit_simulator.rs:175` | - |  |
| `parse_qasm` | 1 | `crates/asset-production-vibe/src/openqasm_circuit_simulator.rs:180` | - |  |
| `parse_register` | 2 | `crates/asset-production-vibe/src/openqasm_circuit_simulator.rs:242` | - |  |
| `subscript` | 1 | `crates/asset-production-vibe/src/openqasm_circuit_simulator.rs:257` | - |  |
| `identifier` | 1 | `crates/asset-production-vibe/src/openqasm_circuit_simulator.rs:266` | - |  |
| `qasm_angle` | 1 | `crates/asset-production-vibe/src/openqasm_circuit_simulator.rs:272` | - |  |
| `make_gate` | 4 | `crates/asset-production-vibe/src/openqasm_circuit_simulator.rs:287` | - |  |
| `apply_gate` | 2 | `crates/asset-production-vibe/src/openqasm_circuit_simulator.rs:335` | - |  |
| `host` | 2 | `crates/asset-production-vibe/src/operations_catalog.rs:335` | - |  |
| `vec3` | 3 | `crates/asset-production-vibe/src/operations_catalog.rs:345` | 3d |  |
| `square_ring` | 2 | `crates/asset-production-vibe/src/operations_catalog.rs:349` | - |  |
| `catalog_text` | 0 | `crates/asset-production-vibe/src/operations_catalog.rs:358` | - |  |
| `catalog_rows_raise_wave_b_objects` | 0 | `crates/asset-production-vibe/src/operations_catalog.rs:367` | - |  |
| `catalog_dispatch_csi_hits_csiframe` | 0 | `crates/asset-production-vibe/src/operations_catalog.rs:392` | - |  |
| `catalog_dispatch_cubic_loft_not_interpolation_rejected` | 0 | `crates/asset-production-vibe/src/operations_catalog.rs:423` | - |  |
| `catalog_dispatch_nurbs_loft_and_revolve_optional` | 0 | `crates/asset-production-vibe/src/operations_catalog.rs:485` | - |  |
| `catalog_compile_10d_pbr_consumes_unwrap_uv01` | 0 | `crates/asset-production-vibe/src/operations_catalog.rs:592` | - |  |
| `catalog_compile_10d_pbr_albedo_samples_unwrap_uv01` | 0 | `crates/asset-production-vibe/src/operations_catalog.rs:661` | - |  |
| `catalog_compile_10d_pbr_auto_unwraps_albedo_without_source_10d` | 0 | `crates/asset-production-vibe/src/operations_catalog.rs:798` | - |  |
| `catalog_emf_spectral_png_is_non_black` | 0 | `crates/asset-production-vibe/src/operations_catalog.rs:868` | - |  |
| `catalog_compile_10d_pbr_source_10d_uv_mismatch_fails_closed` | 0 | `crates/asset-production-vibe/src/operations_catalog.rs:974` | - |  |
| `solid_rgba` | 7 | `crates/asset-production-vibe/src/operations_catalog.rs:1041` | - |  |
| `png_bytes` | 3 | `crates/asset-production-vibe/src/operations_catalog.rs:1066` | - |  |
| `u64_field` | 2 | `crates/asset-production-vibe/src/operations_catalog.rs:1075` | - |  |
| `sha256_hex` | 1 | `crates/asset-production-vibe/src/operations_catalog.rs:1083` | - |  |
| `rotr` | 2 | `crates/asset-production-vibe/src/operations_catalog.rs:1084` | - |  |
| `catalog_pack_sprite_sheet_frames_no_overlap` | 0 | `crates/asset-production-vibe/src/operations_catalog.rs:1156` | 2d |  |
| `catalog_pack_nine_slice_insets_sidecar` | 0 | `crates/asset-production-vibe/src/operations_catalog.rs:1219` | - |  |
| `catalog_pack_pbr_set_encoded_png` | 0 | `crates/asset-production-vibe/src/operations_catalog.rs:1256` | - |  |
| `catalog_synthesize_maps_side_1024_envelope` | 0 | `crates/asset-production-vibe/src/operations_catalog.rs:1288` | - |  |
| `catalog_pack_sprite_sheet_two_produce_sha256` | 0 | `crates/asset-production-vibe/src/operations_catalog.rs:1323` | 2d |  |
| `catalog_pack_sprite_sheet_autotile_wrap_repeat` | 0 | `crates/asset-production-vibe/src/operations_catalog.rs:1353` | 2d |  |
| `catalog_pack_sprite_sheet_autotile_two_produce_sha256` | 0 | `crates/asset-production-vibe/src/operations_catalog.rs:1406` | 2d |  |
| `catalog_pack_sprite_sheet_unknown_argument` | 0 | `crates/asset-production-vibe/src/operations_catalog.rs:1440` | 2d |  |
| `catalog_vertebrate_anatomy_emit_emf_qac_routes_canonical_and_profile_handles_to_all_consumers` | 0 | `crates/asset-production-vibe/src/operations_catalog.rs:1463` | - |  |
| `catalog_botanical_and_rig_emit_emf_qac_bundles_verify_cleanly` | 0 | `crates/asset-production-vibe/src/operations_catalog.rs:1636` | - |  |
| `catalog_encode_aac_qac_mode_and_compile_emf_dipoles_constitutive_roundtrip` | 0 | `crates/asset-production-vibe/src/operations_catalog.rs:1728` | - |  |
| `impl AssetHost<'_>::inspect_and_dequantize_p64` | 2 | `crates/asset-production-vibe/src/p64_and_datacube_export.rs:25` | - |  |
| `decode_tensor` | 4 | `crates/asset-production-vibe/src/p64_and_datacube_export.rs:123` | - |  |
| `impl Samples<'_>::word` | 2 | `crates/asset-production-vibe/src/p64_and_datacube_export/roundtrip_tensor_exports.rs:44` | - |  |
| `impl AssetHost<'host>::export_cog_zarr_netcdf4` | 2 | `crates/asset-production-vibe/src/p64_and_datacube_export/roundtrip_tensor_exports.rs:84` | - |  |
| `dimensions_value` | 1 | `crates/asset-production-vibe/src/p64_and_datacube_export/roundtrip_tensor_exports.rs:161` | - |  |
| `source_backing` | 2 | `crates/asset-production-vibe/src/p64_and_datacube_export/roundtrip_tensor_exports.rs:165` | - |  |
| `impl SourceBacking<'_>::byte_len` | 1 | `crates/asset-production-vibe/src/p64_and_datacube_export/roundtrip_tensor_exports.rs:181` | - |  |
| `impl SourceBacking<'_>::ten_d_bytes` | 1 | `crates/asset-production-vibe/src/p64_and_datacube_export/roundtrip_tensor_exports.rs:190` | - |  |
| `impl SourceBacking<'_>::read` | 5 | `crates/asset-production-vibe/src/p64_and_datacube_export/roundtrip_tensor_exports.rs:207` | - |  |
| `read_dense` | 4 | `crates/asset-production-vibe/src/p64_and_datacube_export/roundtrip_tensor_exports.rs:225` | - |  |
| `read_fiel` | 4 | `crates/asset-production-vibe/src/p64_and_datacube_export/roundtrip_tensor_exports.rs:256` | - |  |
| `axis_metadata` | 2 | `crates/asset-production-vibe/src/p64_and_datacube_export/roundtrip_tensor_exports.rs:317` | - |  |
| `validate_iri` | 1 | `crates/asset-production-vibe/src/p64_and_datacube_export/roundtrip_tensor_exports.rs:352` | semantics |  |
| `product` | 1 | `crates/asset-production-vibe/src/p64_and_datacube_export/roundtrip_tensor_exports.rs:359` | - |  |
| `parse_shape` | 3 | `crates/asset-production-vibe/src/p64_and_datacube_export/roundtrip_tensor_exports.rs:363` | - |  |
| `chunk_plan` | 3 | `crates/asset-production-vibe/src/p64_and_datacube_export/roundtrip_tensor_exports.rs:373` | - |  |
| `array_metadata` | 6 | `crates/asset-production-vibe/src/p64_and_datacube_export/roundtrip_tensor_exports.rs:422` | - |  |
| `unpack_index` | 2 | `crates/asset-production-vibe/src/p64_and_datacube_export/roundtrip_tensor_exports.rs:445` | numerics |  |
| `zip_store` | 4 | `crates/asset-production-vibe/src/p64_and_datacube_export/roundtrip_tensor_exports.rs:454` | - |  |
| `append_chunk` | 5 | `crates/asset-production-vibe/src/p64_and_datacube_export/roundtrip_tensor_exports.rs:505` | - |  |
| `check_cancelled` | 1 | `crates/asset-production-vibe/src/p64_and_datacube_export/roundtrip_tensor_exports.rs:527` | - |  |
| `u32_at` | 2 | `crates/asset-production-vibe/src/p64_and_datacube_export/roundtrip_tensor_exports.rs:531` | - |  |
| `u64_at` | 2 | `crates/asset-production-vibe/src/p64_and_datacube_export/roundtrip_tensor_exports.rs:535` | - |  |
| `impl AssetHost<'_>::plan_cell_grid` | 2 | `crates/asset-production-vibe/src/parametric_cad_and_multibody/cell_grid_and_splines.rs:16` | - | #293: `hypermedia.locus.plan_cell_grid` |
| `impl AssetHost<'_>::synthesize_shaft_spline` | 2 | `crates/asset-production-vibe/src/parametric_cad_and_multibody/cell_grid_and_splines.rs:179` | - | #294: `hypermedia.manifold.synthesize_shaft_spline` |
| `impl AssetHost<'_>::reconstruct_parametric_brep` | 2 | `crates/asset-production-vibe/src/parametric_cad_and_multibody/cell_grid_and_splines.rs:280` | - | #295: `hypermedia.manifold.reconstruct_parametric_brep` |
| `impl AssetHost<'_>::compile_structural_frame` | 2 | `crates/asset-production-vibe/src/parametric_cad_and_multibody/frames_and_fabrication.rs:17` | - | #296: `hypermedia.manifold.compile_structural_frame` |
| `impl AssetHost<'_>::plan_joinery_and_dogbones` | 2 | `crates/asset-production-vibe/src/parametric_cad_and_multibody/frames_and_fabrication.rs:133` | - | #297: `hypermedia.fabrication.plan_joinery_and_dogbones` |
| `impl AssetHost<'_>::drill_hole_stack_and_thread` | 2 | `crates/asset-production-vibe/src/parametric_cad_and_multibody/frames_and_fabrication.rs:212` | - | #298: `hypermedia.fabrication.drill_hole_stack_and_thread` |
| `impl AssetHost<'_>::synthesize_enclosure_features` | 2 | `crates/asset-production-vibe/src/parametric_cad_and_multibody/frames_and_fabrication.rs:289` | - | #299: `hypermedia.fabrication.synthesize_enclosure_features` |
| `opt_str` | 3 | `crates/asset-production-vibe/src/parametric_cad_and_multibody/mod.rs:20` | - |  |
| `opt_bool` | 3 | `crates/asset-production-vibe/src/parametric_cad_and_multibody/mod.rs:27` | - |  |
| `opt_usize` | 5 | `crates/asset-production-vibe/src/parametric_cad_and_multibody/mod.rs:35` | - |  |
| `store_encoded` | 4 | `crates/asset-production-vibe/src/parametric_cad_and_multibody/mod.rs:54` | - |  |
| `store_mesh` | 3 | `crates/asset-production-vibe/src/parametric_cad_and_multibody/mod.rs:70` | computational geometry |  |
| `extrude_ring_mm` | 2 | `crates/asset-production-vibe/src/parametric_cad_and_multibody/mod.rs:101` | - | Extrude a closed 2D CCW ring `(x, y)` in mm into a capped 3D prism in metres along `+Z`. |
| `polygon_area_signed` | 1 | `crates/asset-production-vibe/src/parametric_cad_and_multibody/mod.rs:138` | computational geometry |  |
| `point_in_polygon` | 2 | `crates/asset-production-vibe/src/parametric_cad_and_multibody/mod.rs:150` | computational geometry |  |
| `parse_loop_2d` | 1 | `crates/asset-production-vibe/src/parametric_cad_and_multibody/mod.rs:171` | - |  |
| `append_box_mesh` | 4 | `crates/asset-production-vibe/src/parametric_cad_and_multibody/mod.rs:187` | computational geometry |  |
| `rec` | 1 | `crates/asset-production-vibe/src/parametric_cad_and_multibody/mod.rs:219` | - |  |
| `impl AssetHost<'_>::solve_multibody_joints` | 2 | `crates/asset-production-vibe/src/parametric_cad_and_multibody/multibody_and_interchange.rs:16` | numerics | #300: `hypermedia.kinetics.solve_multibody_joints` |
| `impl AssetHost<'_>::export_urdf_and_iges` | 2 | `crates/asset-production-vibe/src/parametric_cad_and_multibody/multibody_and_interchange.rs:134` | - | #301: `hypermedia.interchange.export_urdf_and_iges` |
| `impl AssetHost<'_>::compile_weld_and_gdt_drawing` | 2 | `crates/asset-production-vibe/src/parametric_cad_and_multibody/multibody_and_interchange.rs:225` | - | #302: `hypermedia.discourse.compile_weld_and_gdt_drawing` |
| `test_host` | 2 | `crates/asset-production-vibe/src/parametric_cad_and_multibody/tests.rs:6` | - |  |
| `wave3d_cell_grid_splines_reconstruct_and_frames` | 0 | `crates/asset-production-vibe/src/parametric_cad_and_multibody/tests.rs:17` | - |  |
| `wave3d_fabrication_multibody_interchange_and_drawings` | 0 | `crates/asset-production-vibe/src/parametric_cad_and_multibody/tests.rs:116` | - |  |
| `check_fields` | 2 | `crates/asset-production-vibe/src/plenum_pillar19_relativity_astro_eclss/mod.rs:29` | - |  |
| `sha256_hex` | 1 | `crates/asset-production-vibe/src/plenum_pillar19_relativity_astro_eclss/mod.rs:34` | - |  |
| `store_encoded` | 4 | `crates/asset-production-vibe/src/plenum_pillar19_relativity_astro_eclss/mod.rs:46` | - |  |
| `opt_str` | 3 | `crates/asset-production-vibe/src/plenum_pillar19_relativity_astro_eclss/mod.rs:77` | - |  |
| `opt_i64` | 5 | `crates/asset-production-vibe/src/plenum_pillar19_relativity_astro_eclss/mod.rs:85` | - |  |
| `opt_f64` | 5 | `crates/asset-production-vibe/src/plenum_pillar19_relativity_astro_eclss/mod.rs:98` | - |  |
| `solve_collinear_lagrange_x` | 2 | `crates/asset-production-vibe/src/plenum_pillar19_relativity_astro_eclss/mod.rs:112` | numerics | Solves CR3BP collinear Lagrange point x-coordinate via Newton-Raphson. |
| `cr3bp_omega` | 4 | `crates/asset-production-vibe/src/plenum_pillar19_relativity_astro_eclss/mod.rs:135` | - |  |
| `cr3bp_deriv` | 2 | `crates/asset-production-vibe/src/plenum_pillar19_relativity_astro_eclss/mod.rs:141` | - |  |
| `rk4_cr3bp` | 3 | `crates/asset-production-vibe/src/plenum_pillar19_relativity_astro_eclss/mod.rs:153` | physics |  |
| `crc16_ccitt` | 1 | `crates/asset-production-vibe/src/plenum_pillar19_relativity_astro_eclss/mod.rs:178` | - | CRC-16-CCITT (0x1021) for CCSDS BP7 / CA-Polar integrity. |
| `polar_transform_gf2` | 1 | `crates/asset-production-vibe/src/plenum_pillar19_relativity_astro_eclss/mod.rs:194` | - | Arikan polar transform u * F^{\otimes n} over GF(2) (self-inverse involutory transform!). |
| `triangle_solid_angle` | 4 | `crates/asset-production-vibe/src/plenum_pillar19_relativity_astro_eclss/mod.rs:211` | - | Solid angle subtended by triangle (v0, v1, v2) relative to field point p (Van Oosterom & Strackee). |
| `impl AssetHost<'_>::invoke_transform_relativistic_barycentric_proper_time_frames` | 2 | `crates/asset-production-vibe/src/plenum_pillar19_relativity_astro_eclss/mod.rs:235` | - | #581 `hypermedia.cosmos.transform_relativistic_barycentric_proper_time_frames` |
| `impl AssetHost<'_>::invoke_compute_cr3bp_lagrange_halo_and_invariant_manifolds` | 2 | `crates/asset-production-vibe/src/plenum_pillar19_relativity_astro_eclss/mod.rs:343` | physics, economics | #582 `hypermedia.cosmos.compute_cr3bp_lagrange_halo_and_invariant_manifolds` |
| `impl AssetHost<'_>::invoke_reconcile_minkowski_lightcone_causal_nquin_forks` | 2 | `crates/asset-production-vibe/src/plenum_pillar19_relativity_astro_eclss/mod.rs:461` | - | #583 `qualia.relativity.reconcile_minkowski_lightcone_causal_nquin_forks` |
| `impl AssetHost<'_>::invoke_transform_observer_worldline_aberration_and_doppler_emf` | 2 | `crates/asset-production-vibe/src/plenum_pillar19_relativity_astro_eclss/mod.rs:571` | - | #584 `qualia.relativity.transform_observer_worldline_aberration_and_doppler_emf` |
| `impl AssetHost<'_>::invoke_encode_ccsds_bp7_custody_and_ca_polar_deep_space_link` | 2 | `crates/asset-production-vibe/src/plenum_pillar19_relativity_astro_eclss/mod.rs:636` | - | #585 `qualia.network.encode_ccsds_bp7_custody_and_ca_polar_deep_space_link` |
| `impl AssetHost<'_>::invoke_transform_iau_selenographic_areographic_and_polyhedral_gravity` | 2 | `crates/asset-production-vibe/src/plenum_pillar19_relativity_astro_eclss/mod.rs:759` | - | #586 `hypermedia.geodesy.transform_iau_selenographic_areographic_and_polyhedral_gravity` |
| `impl AssetHost<'_>::invoke_invert_planetary_subsurface_gpr_and_polar_volatiles` | 2 | `crates/asset-production-vibe/src/plenum_pillar19_relativity_astro_eclss/mod.rs:886` | - | #587 `hypermedia.geodesy.invert_planetary_subsurface_gpr_and_polar_volatiles` |
| `impl AssetHost<'_>::invoke_solve_closed_loop_eclss_mass_thermal_and_shielding_twin` | 2 | `crates/asset-production-vibe/src/plenum_pillar19_relativity_astro_eclss/mod.rs:952` | physics, economics, numerics | #588 `qualia.environment.solve_closed_loop_eclss_mass_thermal_and_shielding_twin` |
| `shield_gcr_atten` | 1 | `crates/asset-production-vibe/src/plenum_pillar19_relativity_astro_eclss/mod.rs:1034` | - |  |
| `empty_args` | 0 | `crates/asset-production-vibe/src/plenum_pillar19_relativity_astro_eclss/tests.rs:8` | - |  |
| `make_host` | 2 | `crates/asset-production-vibe/src/plenum_pillar19_relativity_astro_eclss/tests.rs:12` | - |  |
| `pillar19_relativity_astro_dtn_geodesy_and_eclss_invoke_and_verify` | 0 | `crates/asset-production-vibe/src/plenum_pillar19_relativity_astro_eclss/tests.rs:23` | - |  |
| `check_fields` | 2 | `crates/asset-production-vibe/src/plenum_pillar20_emf_haptics_chemosensory/mod.rs:27` | - |  |
| `sha256_hex` | 1 | `crates/asset-production-vibe/src/plenum_pillar20_emf_haptics_chemosensory/mod.rs:32` | - |  |
| `store_encoded` | 4 | `crates/asset-production-vibe/src/plenum_pillar20_emf_haptics_chemosensory/mod.rs:44` | - |  |
| `opt_str` | 3 | `crates/asset-production-vibe/src/plenum_pillar20_emf_haptics_chemosensory/mod.rs:75` | - |  |
| `opt_i64` | 5 | `crates/asset-production-vibe/src/plenum_pillar20_emf_haptics_chemosensory/mod.rs:83` | - |  |
| `opt_f64` | 5 | `crates/asset-production-vibe/src/plenum_pillar20_emf_haptics_chemosensory/mod.rs:96` | - |  |
| `dft_1d` | 2 | `crates/asset-production-vibe/src/plenum_pillar20_emf_haptics_chemosensory/mod.rs:110` | - | Pure-Rust 1D DFT / inverse DFT for Gerchberg-Saxton SLM CGH phase retrieval. |
| `impl AssetHost<'_>::invoke_pack_8component_em_tensor_and_antenna_link_pattern` | 2 | `crates/asset-production-vibe/src/plenum_pillar20_emf_haptics_chemosensory/mod.rs:133` | - | #589 `hypermedia.electromagnetics.pack_8component_em_tensor_and_antenna_link_pattern` |
| `impl AssetHost<'_>::invoke_compute_4d_5d_plenoptic_lightfield_and_slm_cgh_hologram` | 2 | `crates/asset-production-vibe/src/plenum_pillar20_emf_haptics_chemosensory/mod.rs:222` | - | #590 `hypermedia.electromagnetics.compute_4d_5d_plenoptic_lightfield_and_slm_cgh_hologram` |
| `impl AssetHost<'_>::invoke_fit_and_tabulate_measured_bsdf_bssrdf_and_spd` | 2 | `crates/asset-production-vibe/src/plenum_pillar20_emf_haptics_chemosensory/mod.rs:335` | - | #591 `hypermedia.radiance.fit_and_tabulate_measured_bsdf_bssrdf_and_spd` |
| `impl AssetHost<'_>::invoke_focus_ultrasonic_phased_array_midair_haptics_qac` | 2 | `crates/asset-production-vibe/src/plenum_pillar20_emf_haptics_chemosensory/mod.rs:428` | - | #592 `hypermedia.acoustics.focus_ultrasonic_phased_array_midair_haptics_qac` |
| `impl AssetHost<'_>::invoke_synthesize_vibrotactile_tribology_and_seismic_infrasound_qac` | 2 | `crates/asset-production-vibe/src/plenum_pillar20_emf_haptics_chemosensory/mod.rs:504` | - | #593 `hypermedia.acoustics.synthesize_vibrotactile_tribology_and_seismic_infrasound_qac` |
| `impl AssetHost<'_>::invoke_identify_gcms_lcms_fragmentation_and_retention_spectra` | 2 | `crates/asset-production-vibe/src/plenum_pillar20_emf_haptics_chemosensory/mod.rs:562` | - | #594 `qualia.chemosensory.identify_gcms_lcms_fragmentation_and_retention_spectra` |
| `impl AssetHost<'_>::invoke_advect_turbulent_voc_odor_plume_and_hazard_dispersion` | 2 | `crates/asset-production-vibe/src/plenum_pillar20_emf_haptics_chemosensory/mod.rs:644` | - | #595 `qualia.chemosensory.advect_turbulent_voc_odor_plume_and_hazard_dispersion` |
| `impl AssetHost<'_>::invoke_predict_olfactory_gustatory_gpcr_receptor_affinity_matrix` | 2 | `crates/asset-production-vibe/src/plenum_pillar20_emf_haptics_chemosensory/mod.rs:705` | numerics | #596 `qualia.chemosensory.predict_olfactory_gustatory_gpcr_receptor_affinity_matrix` |
| `empty_args` | 0 | `crates/asset-production-vibe/src/plenum_pillar20_emf_haptics_chemosensory/tests.rs:8` | - |  |
| `make_host` | 2 | `crates/asset-production-vibe/src/plenum_pillar20_emf_haptics_chemosensory/tests.rs:12` | - |  |
| `pillar20_emf_holography_bsdf_haptics_and_chemosensory_invoke_and_verify` | 0 | `crates/asset-production-vibe/src/plenum_pillar20_emf_haptics_chemosensory/tests.rs:23` | - |  |
| `check_fields` | 2 | `crates/asset-production-vibe/src/plenum_pillar21_materials_fab_energy/mod.rs:25` | - |  |
| `sha256_hex` | 1 | `crates/asset-production-vibe/src/plenum_pillar21_materials_fab_energy/mod.rs:30` | - |  |
| `store_encoded` | 4 | `crates/asset-production-vibe/src/plenum_pillar21_materials_fab_energy/mod.rs:42` | - |  |
| `opt_i64` | 5 | `crates/asset-production-vibe/src/plenum_pillar21_materials_fab_energy/mod.rs:73` | - |  |
| `opt_f64` | 5 | `crates/asset-production-vibe/src/plenum_pillar21_materials_fab_energy/mod.rs:86` | - |  |
| `push_gds_record` | 3 | `crates/asset-production-vibe/src/plenum_pillar21_materials_fab_energy/mod.rs:100` | - | Write a single GDSII big-endian record: [2-byte total length][2-byte header][payload]. |
| `impl AssetHost<'_>::invoke_compute_electronic_band_structure_and_phonon_dispersion` | 2 | `crates/asset-production-vibe/src/plenum_pillar21_materials_fab_energy/mod.rs:111` | - | #597 `qualia.quantum.compute_electronic_band_structure_and_phonon_dispersion` |
| `impl AssetHost<'_>::invoke_compile_endf6_nuclear_cross_sections_and_constitutive_m64` | 2 | `crates/asset-production-vibe/src/plenum_pillar21_materials_fab_energy/mod.rs:217` | - | #598 `qualia.matter.compile_endf6_nuclear_cross_sections_and_constitutive_m64` |
| `impl AssetHost<'_>::invoke_slice_functionally_graded_voxel_alloy_and_isru_regolith` | 2 | `crates/asset-production-vibe/src/plenum_pillar21_materials_fab_energy/mod.rs:299` | - | #599 `hypermedia.fabrication.slice_functionally_graded_voxel_alloy_and_isru_regolith` |
| `impl AssetHost<'_>::invoke_author_and_verify_gdsii_oasis_lithography_drc_lvs_opc` | 2 | `crates/asset-production-vibe/src/plenum_pillar21_materials_fab_energy/mod.rs:363` | - | #600 `hypermedia.fabrication.author_and_verify_gdsii_oasis_lithography_drc_lvs_opc` |
| `impl AssetHost<'_>::invoke_solve_dc48v_solar_mppt_microgrid_and_droop_bus` | 2 | `crates/asset-production-vibe/src/plenum_pillar21_materials_fab_energy/mod.rs:450` | graph, numerics | #601 `hypermedia.infrastructure.solve_dc48v_solar_mppt_microgrid_and_droop_bus` |
| `impl AssetHost<'_>::invoke_estimate_battery_soh_eis_and_kalman_remaining_useful_life` | 2 | `crates/asset-production-vibe/src/plenum_pillar21_materials_fab_energy/mod.rs:540` | - | #602 `qualia.matter.estimate_battery_soh_eis_and_kalman_remaining_useful_life` |
| `impl AssetHost<'_>::invoke_synthesize_pinch_heat_exchanger_network_and_thermal_bus` | 2 | `crates/asset-production-vibe/src/plenum_pillar21_materials_fab_energy/mod.rs:607` | - | #603 `qualia.matter.synthesize_pinch_heat_exchanger_network_and_thermal_bus` |
| `impl AssetHost<'_>::invoke_certify_nondestructive_weld_casting_porosity_and_residual_stress` | 2 | `crates/asset-production-vibe/src/plenum_pillar21_materials_fab_energy/mod.rs:709` | - | #604 `qualia.materials.certify_nondestructive_weld_casting_porosity_and_residual_stress` |
| `empty_args` | 0 | `crates/asset-production-vibe/src/plenum_pillar21_materials_fab_energy/tests.rs:8` | - |  |
| `make_host` | 2 | `crates/asset-production-vibe/src/plenum_pillar21_materials_fab_energy/tests.rs:12` | - |  |
| `pillar21_bands_endf6_fgm_gdsii_dc48v_battery_pinch_and_ndt_invoke_and_verify` | 0 | `crates/asset-production-vibe/src/plenum_pillar21_materials_fab_energy/tests.rs:23` | - |  |
| `check_fields` | 2 | `crates/asset-production-vibe/src/plenum_pillar22_biomed_omics_sanctuary/mod.rs:26` | - |  |
| `sha256_hex` | 1 | `crates/asset-production-vibe/src/plenum_pillar22_biomed_omics_sanctuary/mod.rs:31` | - |  |
| `store_encoded` | 4 | `crates/asset-production-vibe/src/plenum_pillar22_biomed_omics_sanctuary/mod.rs:43` | - |  |
| `opt_str` | 3 | `crates/asset-production-vibe/src/plenum_pillar22_biomed_omics_sanctuary/mod.rs:74` | - |  |
| `opt_bool` | 3 | `crates/asset-production-vibe/src/plenum_pillar22_biomed_omics_sanctuary/mod.rs:82` | - |  |
| `opt_i64` | 5 | `crates/asset-production-vibe/src/plenum_pillar22_biomed_omics_sanctuary/mod.rs:90` | - |  |
| `opt_f64` | 5 | `crates/asset-production-vibe/src/plenum_pillar22_biomed_omics_sanctuary/mod.rs:103` | - |  |
| `impl AssetHost<'_>::invoke_profile_bisulfite_methylation_atac_chromatin_and_epigenetic_age` | 2 | `crates/asset-production-vibe/src/plenum_pillar22_biomed_omics_sanctuary/mod.rs:120` | - | #605 `qualia.genomics.profile_bisulfite_methylation_atac_chromatin_and_epigenetic_age` |
| `impl AssetHost<'_>::invoke_decompose_multilead_hd_emg_eeg_ecg_motor_units` | 2 | `crates/asset-production-vibe/src/plenum_pillar22_biomed_omics_sanctuary/mod.rs:178` | - | #606 `qualia.medical.decompose_multilead_hd_emg_eeg_ecg_motor_units` |
| `impl AssetHost<'_>::invoke_calibrate_personalized_musculoskeletal_twin_from_emg_and_kinematics` | 2 | `crates/asset-production-vibe/src/plenum_pillar22_biomed_omics_sanctuary/mod.rs:246` | - | #607 `qualia.anatomy.calibrate_personalized_musculoskeletal_twin_from_emg_and_kinematics` |
| `impl AssetHost<'_>::invoke_couple_watershed_ecohydrology_l_system_phenology_and_edna` | 2 | `crates/asset-production-vibe/src/plenum_pillar22_biomed_omics_sanctuary/mod.rs:304` | - | #608 `qualia.biosphere.couple_watershed_ecohydrology_l_system_phenology_and_edna` |
| `impl AssetHost<'_>::invoke_seal_revocable_zk_biometric_fuzzy_extractor_anchor` | 2 | `crates/asset-production-vibe/src/plenum_pillar22_biomed_omics_sanctuary/mod.rs:377` | - | #609 `qualia.privacy.seal_revocable_zk_biometric_fuzzy_extractor_anchor` |
| `impl AssetHost<'_>::invoke_audit_biometric_shacl_anti_surveillance_invariants` | 2 | `crates/asset-production-vibe/src/plenum_pillar22_biomed_omics_sanctuary/mod.rs:444` | - | #610 `qualia.privacy.audit_biometric_shacl_anti_surveillance_invariants` |
| `impl AssetHost<'_>::invoke_curate_indigenous_biocultural_genomic_data_custody` | 2 | `crates/asset-production-vibe/src/plenum_pillar22_biomed_omics_sanctuary/mod.rs:503` | - | #611 `qualia.genomics.curate_indigenous_biocultural_genomic_data_custody` |
| `impl AssetHost<'_>::invoke_model_spaceflight_microgravity_bone_fluid_and_radiation_physiology` | 2 | `crates/asset-production-vibe/src/plenum_pillar22_biomed_omics_sanctuary/mod.rs:551` | - | #612 `qualia.bio.model_spaceflight_microgravity_bone_fluid_and_radiation_physiology` |
| `empty_args` | 0 | `crates/asset-production-vibe/src/plenum_pillar22_biomed_omics_sanctuary/tests.rs:8` | - |  |
| `make_host` | 2 | `crates/asset-production-vibe/src/plenum_pillar22_biomed_omics_sanctuary/tests.rs:12` | - |  |
| `pillar22_epigenomics_hd_emg_msk_watershed_biometrics_and_spaceflight_invoke_and_verify` | 0 | `crates/asset-production-vibe/src/plenum_pillar22_biomed_omics_sanctuary/tests.rs:23` | - |  |
| `check_fields` | 2 | `crates/asset-production-vibe/src/plenum_pillar23_fiduciary_law_heritage/mod.rs:24` | - |  |
| `sha256_hex` | 1 | `crates/asset-production-vibe/src/plenum_pillar23_fiduciary_law_heritage/mod.rs:29` | - |  |
| `store_encoded` | 4 | `crates/asset-production-vibe/src/plenum_pillar23_fiduciary_law_heritage/mod.rs:41` | - |  |
| `opt_str` | 3 | `crates/asset-production-vibe/src/plenum_pillar23_fiduciary_law_heritage/mod.rs:72` | - |  |
| `opt_bool` | 3 | `crates/asset-production-vibe/src/plenum_pillar23_fiduciary_law_heritage/mod.rs:80` | - |  |
| `opt_i64` | 5 | `crates/asset-production-vibe/src/plenum_pillar23_fiduciary_law_heritage/mod.rs:88` | - |  |
| `opt_f64` | 5 | `crates/asset-production-vibe/src/plenum_pillar23_fiduciary_law_heritage/mod.rs:101` | - |  |
| `impl AssetHost<'_>::invoke_compile_rdfs_shacl_shex_and_n3logic_statute_graph` | 2 | `crates/asset-production-vibe/src/plenum_pillar23_fiduciary_law_heritage/mod.rs:118` | graph | #613 `qualia.governance.compile_rdfs_shacl_shex_and_n3logic_statute_graph` |
| `impl AssetHost<'_>::invoke_enforce_contextual_discoverability_adversary_block_and_guardianship` | 2 | `crates/asset-production-vibe/src/plenum_pillar23_fiduciary_law_heritage/mod.rs:186` | - | #614 `qualia.governance.enforce_contextual_discoverability_adversary_block_and_guardianship` |
| `impl AssetHost<'_>::invoke_issue_and_verify_pq_enumerated_identifier_and_title_proofs` | 2 | `crates/asset-production-vibe/src/plenum_pillar23_fiduciary_law_heritage/mod.rs:239` | - | #615 `qualia.rights.issue_and_verify_pq_enumerated_identifier_and_title_proofs` |
| `impl AssetHost<'_>::invoke_step_commercial_recoupment_to_permissive_commons_state_machine` | 2 | `crates/asset-production-vibe/src/plenum_pillar23_fiduciary_law_heritage/mod.rs:299` | - | #616 `qualia.rights.step_commercial_recoupment_to_permissive_commons_state_machine` |
| `impl AssetHost<'_>::invoke_compile_transitive_sbom_hbom_and_supply_custody_tree` | 2 | `crates/asset-production-vibe/src/plenum_pillar23_fiduciary_law_heritage/mod.rs:358` | economics | #617 `qualia.provenance.compile_transitive_sbom_hbom_and_supply_custody_tree` |
| `impl AssetHost<'_>::invoke_align_non_anglocentric_cross_mother_tongue_concept_graph` | 2 | `crates/asset-production-vibe/src/plenum_pillar23_fiduciary_law_heritage/mod.rs:407` | graph | #618 `qualia.linguistics.align_non_anglocentric_cross_mother_tongue_concept_graph` |
| `impl AssetHost<'_>::invoke_curate_oral_history_prosodic_archive_with_tk_bc_boundaries` | 2 | `crates/asset-production-vibe/src/plenum_pillar23_fiduciary_law_heritage/mod.rs:459` | - | #619 `qualia.linguistics.curate_oral_history_prosodic_archive_with_tk_bc_boundaries` |
| `impl AssetHost<'_>::invoke_simulate_treaty_commons_resource_quota_and_dispute_escrow` | 2 | `crates/asset-production-vibe/src/plenum_pillar23_fiduciary_law_heritage/mod.rs:508` | physics | #620 `qualia.governance.simulate_treaty_commons_resource_quota_and_dispute_escrow` |
| `empty_args` | 0 | `crates/asset-production-vibe/src/plenum_pillar23_fiduciary_law_heritage/tests.rs:8` | - |  |
| `make_host` | 2 | `crates/asset-production-vibe/src/plenum_pillar23_fiduciary_law_heritage/tests.rs:12` | - |  |
| `pillar23_statutes_fiduciary_recoupment_sbom_heritage_and_treaty_invoke_and_verify` | 0 | `crates/asset-production-vibe/src/plenum_pillar23_fiduciary_law_heritage/tests.rs:23` | - |  |
| `check_fields` | 2 | `crates/asset-production-vibe/src/plenum_pillar24_mindware_silicon_millennial/mod.rs:26` | - |  |
| `sha256_hex` | 1 | `crates/asset-production-vibe/src/plenum_pillar24_mindware_silicon_millennial/mod.rs:31` | - |  |
| `store_encoded` | 4 | `crates/asset-production-vibe/src/plenum_pillar24_mindware_silicon_millennial/mod.rs:43` | - |  |
| `opt_str` | 3 | `crates/asset-production-vibe/src/plenum_pillar24_mindware_silicon_millennial/mod.rs:74` | - |  |
| `opt_bool` | 3 | `crates/asset-production-vibe/src/plenum_pillar24_mindware_silicon_millennial/mod.rs:82` | - |  |
| `opt_i64` | 5 | `crates/asset-production-vibe/src/plenum_pillar24_mindware_silicon_millennial/mod.rs:90` | - |  |
| `opt_f64` | 5 | `crates/asset-production-vibe/src/plenum_pillar24_mindware_silicon_millennial/mod.rs:103` | - |  |
| `encode_balanced_dna` | 1 | `crates/asset-production-vibe/src/plenum_pillar24_mindware_silicon_millennial/mod.rs:120` | - | Self-synchronizing rotating quaternary DNA encoder guaranteeing max homopolymer run <= 1 |
| `decode_balanced_dna` | 1 | `crates/asset-production-vibe/src/plenum_pillar24_mindware_silicon_millennial/mod.rs:143` | - |  |
| `impl AssetHost<'_>::invoke_step_deterministic_pulse_comm_and_aura_state_automaton` | 2 | `crates/asset-production-vibe/src/plenum_pillar24_mindware_silicon_millennial/mod.rs:182` | - | #621 `qualia.vibe.step_deterministic_pulse_comm_and_aura_state_automaton` |
| `impl AssetHost<'_>::invoke_step_neuromorphic_snn_lif_izhikevich_p64_topology` | 2 | `crates/asset-production-vibe/src/plenum_pillar24_mindware_silicon_millennial/mod.rs:237` | physics | #622 `qualia.ai.step_neuromorphic_snn_lif_izhikevich_p64_topology` |
| `impl AssetHost<'_>::invoke_bridge_neurosymbolic_latent_to_verified_q42_nquin_grounding` | 2 | `crates/asset-production-vibe/src/plenum_pillar24_mindware_silicon_millennial/mod.rs:326` | - | #623 `qualia.ai.bridge_neurosymbolic_latent_to_verified_q42_nquin_grounding` |
| `impl AssetHost<'_>::invoke_synthesize_and_verify_fpga_rtl_bitstream_and_wcet` | 2 | `crates/asset-production-vibe/src/plenum_pillar24_mindware_silicon_millennial/mod.rs:380` | - | #624 `qualia.anvil.synthesize_and_verify_fpga_rtl_bitstream_and_wcet` |
| `impl AssetHost<'_>::invoke_compile_openqasm3_pulse_and_route_heterogeneous_npu_dsp_qpu` | 2 | `crates/asset-production-vibe/src/plenum_pillar24_mindware_silicon_millennial/mod.rs:433` | - | #625 `qualia.anvil.compile_openqasm3_pulse_and_route_heterogeneous_npu_dsp_qpu` |
| `impl AssetHost<'_>::invoke_encode_decode_synthetic_dna_quaternary_fountain_archive` | 2 | `crates/asset-production-vibe/src/plenum_pillar24_mindware_silicon_millennial/mod.rs:500` | - | #626 `qualia.storage.encode_decode_synthetic_dna_quaternary_fountain_archive` |
| `impl AssetHost<'_>::invoke_layout_5d_femtosecond_fused_silica_quartz_and_rosetta_microetch` | 2 | `crates/asset-production-vibe/src/plenum_pillar24_mindware_silicon_millennial/mod.rs:553` | - | #627 `qualia.storage.layout_5d_femtosecond_fused_silica_quartz_and_rosetta_microetch` |
| `impl AssetHost<'_>::invoke_verify_zero_dependency_millennial_bootstrap_decoder_chain` | 2 | `crates/asset-production-vibe/src/plenum_pillar24_mindware_silicon_millennial/mod.rs:605` | - | #628 `qualia.storage.verify_zero_dependency_millennial_bootstrap_decoder_chain` |
| `empty_args` | 0 | `crates/asset-production-vibe/src/plenum_pillar24_mindware_silicon_millennial/tests.rs:8` | - |  |
| `make_host` | 2 | `crates/asset-production-vibe/src/plenum_pillar24_mindware_silicon_millennial/tests.rs:12` | - |  |
| `pillar24_vibe_snn_neurosymbolic_anvil_dna_quartz_and_millennial_invoke_and_verify` | 0 | `crates/asset-production-vibe/src/plenum_pillar24_mindware_silicon_millennial/tests.rs:23` | - |  |
| `escape` | 1 | `crates/asset-production-vibe/src/preview.rs:4` | - |  |
| `impl AssetHost<'_>::gallery` | 2 | `crates/asset-production-vibe/src/preview.rs:12` | - |  |
| `counter_uniform` | 3 | `crates/asset-production-vibe/src/primal_replay.rs:7` | - | An open-interval uniform draw addressed by one seed, stream and counter. |
| `mix` | 1 | `crates/asset-production-vibe/src/primal_replay.rs:13` | - |  |
| `review_graph` | 1 | `crates/asset-production-vibe/src/privacy_provenance_and_accessibility.rs:21` | graph |  |
| `review_fact` | 3 | `crates/asset-production-vibe/src/privacy_provenance_and_accessibility.rs:27` | graph |  |
| `review_number` | 3 | `crates/asset-production-vibe/src/privacy_provenance_and_accessibility.rs:31` | graph |  |
| `retained` | 2 | `crates/asset-production-vibe/src/privacy_provenance_and_accessibility.rs:35` | - |  |
| `sha256` | 1 | `crates/asset-production-vibe/src/privacy_provenance_and_accessibility.rs:46` | - |  |
| `digest_iri` | 1 | `crates/asset-production-vibe/src/privacy_provenance_and_accessibility.rs:50` | semantics |  |
| `encode_hex` | 1 | `crates/asset-production-vibe/src/privacy_provenance_and_accessibility.rs:54` | - |  |
| `parse_hex` | 2 | `crates/asset-production-vibe/src/privacy_provenance_and_accessibility.rs:64` | - |  |
| `impl AssetHost<'_>::admit_review` | 2 | `crates/asset-production-vibe/src/privacy_provenance_and_accessibility.rs:77` | graph |  |
| `impl AssetHost<'_>::certify_pse_cvd_and_plain_language` | 2 | `crates/asset-production-vibe/src/privacy_provenance_and_accessibility/accessibility.rs:21` | - |  |
| `impl AssetHost<'_>::review_cvd` | 2 | `crates/asset-production-vibe/src/privacy_provenance_and_accessibility/accessibility.rs:33` | - |  |
| `impl AssetHost<'_>::review_flashes` | 2 | `crates/asset-production-vibe/src/privacy_provenance_and_accessibility/accessibility.rs:95` | - |  |
| `impl AssetHost<'_>::review_plain_language` | 2 | `crates/asset-production-vibe/src/privacy_provenance_and_accessibility/accessibility.rs:211` | - |  |
| `lattice` | 2 | `crates/asset-production-vibe/src/privacy_provenance_and_accessibility/accessibility.rs:263` | - |  |
| `impl LinearPixels<'a>::new` | 1 | `crates/asset-production-vibe/src/privacy_provenance_and_accessibility/accessibility.rs:279` | - |  |
| `impl LinearPixels<'a>::len` | 1 | `crates/asset-production-vibe/src/privacy_provenance_and_accessibility/accessibility.rs:305` | - |  |
| `impl LinearPixels<'a>::iter` | 1 | `crates/asset-production-vibe/src/privacy_provenance_and_accessibility/accessibility.rs:309` | - |  |
| `impl LinearPixels<'a>::pixel` | 2 | `crates/asset-production-vibe/src/privacy_provenance_and_accessibility/accessibility.rs:315` | 2d |  |
| `impl LinearPixels<'a>::normalized_rgb` | 1 | `crates/asset-production-vibe/src/privacy_provenance_and_accessibility/accessibility.rs:323` | 2d |  |
| `simulation_matrix` | 2 | `crates/asset-production-vibe/src/privacy_provenance_and_accessibility/accessibility.rs:341` | numerics |  |
| `dot` | 2 | `crates/asset-production-vibe/src/privacy_provenance_and_accessibility/accessibility.rs:395` | - |  |
| `saturated_red_change` | 2 | `crates/asset-production-vibe/src/privacy_provenance_and_accessibility/accessibility.rs:399` | - |  |
| `cie_uv` | 1 | `crates/asset-production-vibe/src/privacy_provenance_and_accessibility/accessibility.rs:415` | - |  |
| `impl RollingTransitions::observe` | 5 | `crates/asset-production-vibe/src/privacy_provenance_and_accessibility/accessibility.rs:430` | - |  |
| `impl AssetHost<'_>::issue_pq_vc_and_agent_state` | 2 | `crates/asset-production-vibe/src/privacy_provenance_and_accessibility/credential.rs:36` | - |  |
| `impl AssetHost<'_>::prepare_credential` | 2 | `crates/asset-production-vibe/src/privacy_provenance_and_accessibility/credential.rs:46` | - |  |
| `impl AssetHost<'_>::verify_credential` | 2 | `crates/asset-production-vibe/src/privacy_provenance_and_accessibility/credential.rs:132` | - |  |
| `impl AssetHost<'_>::credential_binding` | 4 | `crates/asset-production-vibe/src/privacy_provenance_and_accessibility/credential.rs:206` | - |  |
| `match_asset_digest` | 3 | `crates/asset-production-vibe/src/privacy_provenance_and_accessibility/credential.rs:259` | - |  |
| `read_proof` | 3 | `crates/asset-production-vibe/src/privacy_provenance_and_accessibility/credential.rs:275` | - |  |
| `parse_quin` | 1 | `crates/asset-production-vibe/src/privacy_provenance_and_accessibility/credential.rs:312` | - |  |
| `exact_u64` | 1 | `crates/asset-production-vibe/src/privacy_provenance_and_accessibility/credential.rs:330` | - |  |
| `impl AssetHost<'_>::encode_creation_tree_payload` | 2 | `crates/asset-production-vibe/src/privacy_provenance_and_accessibility/lineage.rs:23` | - |  |
| `impl AssetHost<'_>::decode_stego_and_verify_lineage` | 2 | `crates/asset-production-vibe/src/privacy_provenance_and_accessibility/lineage.rs:40` | - |  |
| `impl AssetHost<'_>::read_creation_binding` | 2 | `crates/asset-production-vibe/src/privacy_provenance_and_accessibility/lineage.rs:89` | - |  |
| `creation_anchor` | 4 | `crates/asset-production-vibe/src/privacy_provenance_and_accessibility/lineage.rs:125` | graph |  |
| `check_graph_root` | 2 | `crates/asset-production-vibe/src/privacy_provenance_and_accessibility/lineage.rs:138` | graph |  |
| `impl AssetHost<'_>::verify_microstructure_puf_fuzzy` | 2 | `crates/asset-production-vibe/src/privacy_provenance_and_accessibility/optical.rs:18` | - |  |
| `sample_indices` | 2 | `crates/asset-production-vibe/src/privacy_provenance_and_accessibility/optical.rs:175` | - |  |
| `registered_capture` | 3 | `crates/asset-production-vibe/src/privacy_provenance_and_accessibility/optical.rs:200` | - |  |
| `capture_sha256` | 1 | `crates/asset-production-vibe/src/privacy_provenance_and_accessibility/optical.rs:212` | - |  |
| `contrast_sign` | 4 | `crates/asset-production-vibe/src/privacy_provenance_and_accessibility/optical.rs:229` | - |  |
| `impl AssetHost<'_>::extract_biometrics_and_pose468` | 2 | `crates/asset-production-vibe/src/privacy_provenance_and_accessibility/pose.rs:31` | - |  |
| `read_bindings` | 2 | `crates/asset-production-vibe/src/privacy_provenance_and_accessibility/pose.rs:177` | - |  |
| `pose_digest` | 3 | `crates/asset-production-vibe/src/privacy_provenance_and_accessibility/pose.rs:216` | - |  |
| `canonical_f64` | 1 | `crates/asset-production-vibe/src/privacy_provenance_and_accessibility/pose.rs:236` | - |  |
| `impl AssetHost<'_>::seal_qecp_and_work_graph` | 2 | `crates/asset-production-vibe/src/privacy_provenance_and_accessibility/quorum.rs:32` | graph |  |
| `trusted_host_epoch` | 0 | `crates/asset-production-vibe/src/privacy_provenance_and_accessibility/quorum.rs:192` | - |  |
| `trusted_host_epoch` | 0 | `crates/asset-production-vibe/src/privacy_provenance_and_accessibility/quorum.rs:201` | - |  |
| `parse_members` | 2 | `crates/asset-production-vibe/src/privacy_provenance_and_accessibility/quorum.rs:205` | - |  |
| `policy_digest` | 2 | `crates/asset-production-vibe/src/privacy_provenance_and_accessibility/quorum.rs:267` | - |  |
| `impl AssetHost<'_>::redact_clinical_and_biometric_phi` | 2 | `crates/asset-production-vibe/src/privacy_provenance_and_accessibility/redaction.rs:35` | - |  |
| `impl AssetHost<'_>::redact_authored_frames` | 2 | `crates/asset-production-vibe/src/privacy_provenance_and_accessibility/redaction.rs:51` | - |  |
| `impl AssetHost<'_>::redact_dicom_raster` | 2 | `crates/asset-production-vibe/src/privacy_provenance_and_accessibility/redaction.rs:111` | - |  |
| `impl AssetHost<'_>::admit_redaction_receipt` | 4 | `crates/asset-production-vibe/src/privacy_provenance_and_accessibility/redaction.rs:217` | - |  |
| `image_area` | 2 | `crates/asset-production-vibe/src/privacy_provenance_and_accessibility/redaction.rs:235` | - |  |
| `validate_frame_layout` | 2 | `crates/asset-production-vibe/src/privacy_provenance_and_accessibility/redaction.rs:242` | - |  |
| `parse_regions` | 2 | `crates/asset-production-vibe/src/privacy_provenance_and_accessibility/redaction.rs:268` | - |  |
| `build_mask` | 3 | `crates/asset-production-vibe/src/privacy_provenance_and_accessibility/redaction.rs:313` | - |  |
| `impl AssetHost<'_>::attest_vdf_roughtime_and_pq_threshold` | 2 | `crates/asset-production-vibe/src/privacy_provenance_and_accessibility/timestamp.rs:19` | - |  |
| `impl AssetHost<'_>::check_timestamp_imprint` | 2 | `crates/asset-production-vibe/src/privacy_provenance_and_accessibility/timestamp.rs:34` | - |  |
| `impl AssetHost<'_>::time_witness` | 3 | `crates/asset-production-vibe/src/privacy_provenance_and_accessibility/timestamp.rs:99` | - |  |
| `impl AssetHost<'_>::timestamp_asset_digest` | 3 | `crates/asset-production-vibe/src/privacy_provenance_and_accessibility/timestamp.rs:218` | - |  |
| `canonical_oid` | 1 | `crates/asset-production-vibe/src/privacy_provenance_and_accessibility/timestamp.rs:232` | - |  |
| `oid_arc` | 1 | `crates/asset-production-vibe/src/privacy_provenance_and_accessibility/timestamp.rs:246` | - |  |
| `utc_generalized_time` | 1 | `crates/asset-production-vibe/src/privacy_provenance_and_accessibility/timestamp.rs:256` | - |  |
| `impl AssetHost<'_>::evaluate_clinical_burden_and_vault` | 2 | `crates/asset-production-vibe/src/privacy_provenance_and_accessibility/wellfare_fixture.rs:19` | - |  |
| `all_systems_fixture` | 0 | `crates/asset-production-vibe/src/privacy_provenance_and_accessibility/wellfare_fixture.rs:173` | - |  |
| `shared_targets_fixture` | 0 | `crates/asset-production-vibe/src/privacy_provenance_and_accessibility/wellfare_fixture.rs:193` | - |  |
| `fixture_factor` | 2 | `crates/asset-production-vibe/src/privacy_provenance_and_accessibility/wellfare_fixture.rs:217` | - |  |
| `is_semantic_mode` | 1 | `crates/asset-production-vibe/src/production_simplify.rs:40` | semantics |  |
| `is_optimize_mode` | 1 | `crates/asset-production-vibe/src/production_simplify.rs:44` | - |  |
| `is_admitted_tessellation_dead_end` | 1 | `crates/asset-production-vibe/src/production_simplify.rs:50` | semantics | Admitted search finished without a legal collapse. `mode=optimize` may then |
| `parse_semantic_request` | 1 | `crates/asset-production-vibe/src/production_simplify.rs:60` | semantics |  |
| `validate_semantic_input` | 3 | `crates/asset-production-vibe/src/production_simplify.rs:82` | 3d, semantics |  |
| `parse_domain_list` | 2 | `crates/asset-production-vibe/src/production_simplify.rs:98` | 3d |  |
| `parse_lock_list` | 2 | `crates/asset-production-vibe/src/production_simplify.rs:112` | 3d |  |
| `decode_domain_bytes` | 2 | `crates/asset-production-vibe/src/production_simplify.rs:146` | 3d |  |
| `decode_lock_bytes` | 2 | `crates/asset-production-vibe/src/production_simplify.rs:162` | 3d |  |
| `transfer_entry_count` | 1 | `crates/asset-production-vibe/src/production_simplify.rs:181` | 3d |  |
| `estimated_scratch_bytes` | 2 | `crates/asset-production-vibe/src/production_simplify.rs:187` | 3d |  |
| `reason_status` | 1 | `crates/asset-production-vibe/src/production_simplify.rs:225` | - |  |
| `transfer_status` | 1 | `crates/asset-production-vibe/src/production_simplify.rs:235` | - |  |
| `admission_status` | 1 | `crates/asset-production-vibe/src/production_simplify.rs:240` | - |  |
| `receipt_status` | 2 | `crates/asset-production-vibe/src/production_simplify.rs:256` | - |  |
| `mesh_from_admitted` | 2 | `crates/asset-production-vibe/src/production_simplify.rs:293` | computational geometry |  |
| `compile_admitted_to_10d` | 1 | `crates/asset-production-vibe/src/production_simplify.rs:320` | computational geometry |  |
| `decode_independent_10d` | 1 | `crates/asset-production-vibe/src/production_simplify.rs:326` | - |  |
| `verify_decoded_matches_admission` | 2 | `crates/asset-production-vibe/src/production_simplify.rs:338` | - |  |
| `verify_sealed_container` | 1 | `crates/asset-production-vibe/src/production_simplify.rs:348` | - |  |
| `seal_admitted_10d` | 3 | `crates/asset-production-vibe/src/production_simplify.rs:355` | - |  |
| `decimate_semantic_admitted_10d` | 9 | `crates/asset-production-vibe/src/production_simplify.rs:380` | semantics |  |
| `decimate_semantic_admitted` | 9 | `crates/asset-production-vibe/src/production_simplify.rs:566` | semantics |  |
| `args` | 1 | `crates/asset-production-vibe/src/production_simplify.rs:598` | - |  |
| `unit_cube` | 0 | `crates/asset-production-vibe/src/production_simplify.rs:602` | - |  |
| `semantic_request_requires_target_and_optional_max_error` | 0 | `crates/asset-production-vibe/src/production_simplify.rs:632` | semantics |  |
| `empty_mesh_and_impossible_target_are_invalid_input` | 0 | `crates/asset-production-vibe/src/production_simplify.rs:665` | computational geometry |  |
| `domain_and_lock_lists_validate_length_and_indices` | 0 | `crates/asset-production-vibe/src/production_simplify.rs:675` | - |  |
| `encoded_domain_and_lock_handles_roundtrip` | 0 | `crates/asset-production-vibe/src/production_simplify.rs:690` | - |  |
| `admitted_driver_rejects_empty_and_impossible_targets_without_success_mesh` | 0 | `crates/asset-production-vibe/src/production_simplify.rs:706` | computational geometry |  |
| `admitted_success_is_independently_decoded_from_compiled_10d` | 0 | `crates/asset-production-vibe/src/production_simplify.rs:771` | - |  |
| `independent_decode_10d_mesh_rejects_non_container_and_count_mismatch` | 0 | `crates/asset-production-vibe/src/production_simplify.rs:799` | computational geometry |  |
| `catalog_and_help_list_semantic_mode` | 0 | `crates/asset-production-vibe/src/production_simplify.rs:854` | semantics |  |
| `semantic_and_admitted_are_the_admitted_mode` | 0 | `crates/asset-production-vibe/src/production_simplify.rs:873` | semantics |  |
| `impl AssetHost<'_>::enact_safeguards_dead_mans_and_accountability` | 2 | `crates/asset-production-vibe/src/qualia_domain_bridges.rs:17` | - |  |
| `impl AssetHost<'_>::decompile_merge_and_legislate_cof` | 2 | `crates/asset-production-vibe/src/qualia_domain_bridges.rs:29` | - |  |
| `impl AssetHost<'_>::super_resolve_and_compile_10d_observations` | 2 | `crates/asset-production-vibe/src/qualia_domain_bridges.rs:41` | - |  |
| `impl AssetHost<'_>::evaluate_gis_gp_terrain_and_datacubes` | 2 | `crates/asset-production-vibe/src/qualia_domain_bridges.rs:53` | - |  |
| `impl AssetHost<'_>::bridge_qac_ultrasound_haptic_and_bioacoustics` | 2 | `crates/asset-production-vibe/src/qualia_domain_bridges.rs:66` | - |  |
| `impl AssetHost<'_>::solve_macro_market_portfolio_and_engineering` | 2 | `crates/asset-production-vibe/src/qualia_domain_bridges.rs:78` | economics, numerics |  |
| `impl AssetHost<'_>::encode_spatial_predicates_and_situated_place_time` | 2 | `crates/asset-production-vibe/src/qualia_domain_bridges.rs:90` | - |  |
| `impl AssetHost<'_>::evaluate_graph_opt_active_learning_and_special_fns` | 2 | `crates/asset-production-vibe/src/qualia_domain_bridges.rs:102` | graph |  |
| `evaluate` | 3 | `crates/asset-production-vibe/src/qualia_domain_bridges/acoustics.rs:40` | - |  |
| `resource` | 3 | `crates/asset-production-vibe/src/qualia_domain_bridges/acoustics.rs:55` | - |  |
| `unsigned` | 1 | `crates/asset-production-vibe/src/qualia_domain_bridges/acoustics.rs:74` | - |  |
| `u32_value` | 1 | `crates/asset-production-vibe/src/qualia_domain_bridges/acoustics.rs:82` | - |  |
| `f32_value` | 1 | `crates/asset-production-vibe/src/qualia_domain_bridges/acoustics.rs:86` | - |  |
| `identifier` | 1 | `crates/asset-production-vibe/src/qualia_domain_bridges/acoustics.rs:94` | - |  |
| `rational` | 1 | `crates/asset-production-vibe/src/qualia_domain_bridges/acoustics.rs:102` | - |  |
| `limits` | 1 | `crates/asset-production-vibe/src/qualia_domain_bridges/acoustics.rs:110` | - |  |
| `clock` | 1 | `crates/asset-production-vibe/src/qualia_domain_bridges/acoustics.rs:123` | - |  |
| `impl RawCapture::borrow` | 1 | `crates/asset-production-vibe/src/qualia_domain_bridges/acoustics.rs:163` | - |  |
| `floats` | 1 | `crates/asset-production-vibe/src/qualia_domain_bridges/acoustics.rs:179` | - |  |
| `raw_capture` | 2 | `crates/asset-production-vibe/src/qualia_domain_bridges/acoustics.rs:196` | - |  |
| `ultrasound_write` | 2 | `crates/asset-production-vibe/src/qualia_domain_bridges/acoustics.rs:235` | - |  |
| `ultrasound_read` | 2 | `crates/asset-production-vibe/src/qualia_domain_bridges/acoustics.rs:338` | - |  |
| `haptic_measurement_write` | 2 | `crates/asset-production-vibe/src/qualia_domain_bridges/acoustics.rs:429` | - |  |
| `haptic_read` | 2 | `crates/asset-production-vibe/src/qualia_domain_bridges/acoustics.rs:512` | - |  |
| `migrate_hrir` | 2 | `crates/asset-production-vibe/src/qualia_domain_bridges/acoustics.rs:578` | - |  |
| `zwicker_sones` | 2 | `crates/asset-production-vibe/src/qualia_domain_bridges/acoustics.rs:592` | - |  |
| `biot_dispersion` | 1 | `crates/asset-production-vibe/src/qualia_domain_bridges/acoustics.rs:663` | - |  |
| `tensor_voice` | 2 | `crates/asset-production-vibe/src/qualia_domain_bridges/acoustics.rs:715` | - |  |
| `vocalizations` | 2 | `crates/asset-production-vibe/src/qualia_domain_bridges/acoustics.rs:786` | - |  |
| `evaluate` | 3 | `crates/asset-production-vibe/src/qualia_domain_bridges/economics.rs:14` | - |  |
| `series` | 2 | `crates/asset-production-vibe/src/qualia_domain_bridges/economics.rs:28` | - |  |
| `scalar_record` | 1 | `crates/asset-production-vibe/src/qualia_domain_bridges/economics.rs:38` | - |  |
| `series_value` | 1 | `crates/asset-production-vibe/src/qualia_domain_bridges/economics.rs:52` | - |  |
| `matching` | 2 | `crates/asset-production-vibe/src/qualia_domain_bridges/economics.rs:59` | - |  |
| `interbank` | 2 | `crates/asset-production-vibe/src/qualia_domain_bridges/economics.rs:107` | - |  |
| `floor` | 2 | `crates/asset-production-vibe/src/qualia_domain_bridges/economics.rs:154` | - |  |
| `option` | 1 | `crates/asset-production-vibe/src/qualia_domain_bridges/economics.rs:173` | - |  |
| `historical_risk` | 2 | `crates/asset-production-vibe/src/qualia_domain_bridges/economics.rs:212` | - |  |
| `fatigue` | 2 | `crates/asset-production-vibe/src/qualia_domain_bridges/economics.rs:231` | - |  |
| `auction` | 3 | `crates/asset-production-vibe/src/qualia_domain_bridges/economics.rs:266` | - |  |
| `impl AssetHost<'_>::repair_polygon_soup_and_ddg_poisson` | 2 | `crates/asset-production-vibe/src/qualia_domain_bridges/geometry.rs:40` | computational geometry |  |
| `mesh` | 2 | `crates/asset-production-vibe/src/qualia_domain_bridges/geometry.rs:109` | computational geometry |  |
| `validate_mesh` | 3 | `crates/asset-production-vibe/src/qualia_domain_bridges/geometry.rs:122` | computational geometry |  |
| `mesh_digest` | 1 | `crates/asset-production-vibe/src/qualia_domain_bridges/geometry.rs:139` | computational geometry |  |
| `repair` | 2 | `crates/asset-production-vibe/src/qualia_domain_bridges/geometry.rs:152` | - |  |
| `has_attributes` | 1 | `crates/asset-production-vibe/src/qualia_domain_bridges/geometry.rs:282` | computational geometry |  |
| `poisson` | 2 | `crates/asset-production-vibe/src/qualia_domain_bridges/geometry.rs:296` | - |  |
| `natural` | 2 | `crates/asset-production-vibe/src/qualia_domain_bridges/geometry.rs:419` | - |  |
| `cloud_operation` | 3 | `crates/asset-production-vibe/src/qualia_domain_bridges/geometry.rs:462` | - |  |
| `point` | 1 | `crates/asset-production-vibe/src/qualia_domain_bridges/geometry.rs:569` | - |  |
| `point_value` | 1 | `crates/asset-production-vibe/src/qualia_domain_bridges/geometry.rs:577` | - |  |
| `bounded_alpha` | 1 | `crates/asset-production-vibe/src/qualia_domain_bridges/geometry.rs:585` | - |  |
| `planar` | 1 | `crates/asset-production-vibe/src/qualia_domain_bridges/geometry.rs:593` | - |  |
| `alpha_2d` | 2 | `crates/asset-production-vibe/src/qualia_domain_bridges/geometry.rs:601` | - |  |
| `alpha_3d` | 2 | `crates/asset-production-vibe/src/qualia_domain_bridges/geometry.rs:657` | - |  |
| `power` | 2 | `crates/asset-production-vibe/src/qualia_domain_bridges/geometry.rs:699` | - |  |
| `indices` | 1 | `crates/asset-production-vibe/src/qualia_domain_bridges/geometry.rs:751` | - |  |
| `floats` | 1 | `crates/asset-production-vibe/src/qualia_domain_bridges/geometry.rs:760` | - |  |
| `evaluate` | 3 | `crates/asset-production-vibe/src/qualia_domain_bridges/gis.rs:40` | - |  |
| `impl Grid::parse` | 1 | `crates/asset-production-vibe/src/qualia_domain_bridges/gis.rs:105` | - |  |
| `impl Grid::len` | 1 | `crates/asset-production-vibe/src/qualia_domain_bridges/gis.rs:119` | - |  |
| `impl Grid::axes` | 1 | `crates/asset-production-vibe/src/qualia_domain_bridges/gis.rs:122` | - |  |
| `geomorph` | 2 | `crates/asset-production-vibe/src/qualia_domain_bridges/gis.rs:127` | - |  |
| `geomorphons` | 2 | `crates/asset-production-vibe/src/qualia_domain_bridges/gis.rs:222` | - |  |
| `d8` | 2 | `crates/asset-production-vibe/src/qualia_domain_bridges/gis.rs:265` | - |  |
| `rusle` | 2 | `crates/asset-production-vibe/src/qualia_domain_bridges/gis.rs:315` | - |  |
| `moran` | 2 | `crates/asset-production-vibe/src/qualia_domain_bridges/gis.rs:361` | - |  |
| `gwr` | 2 | `crates/asset-production-vibe/src/qualia_domain_bridges/gis.rs:383` | - |  |
| `kriging` | 2 | `crates/asset-production-vibe/src/qualia_domain_bridges/gis.rs:408` | - |  |
| `ahp` | 2 | `crates/asset-production-vibe/src/qualia_domain_bridges/gis.rs:467` | - |  |
| `network_stats` | 3 | `crates/asset-production-vibe/src/qualia_domain_bridges/gis.rs:505` | - |  |
| `decode` | 3 | `crates/asset-production-vibe/src/qualia_domain_bridges/gis.rs:564` | - |  |
| `zarr` | 3 | `crates/asset-production-vibe/src/qualia_domain_bridges/gis.rs:597` | - |  |
| `axes_json` | 1 | `crates/asset-production-vibe/src/qualia_domain_bridges/gis.rs:731` | - |  |
| `impl Nc<'a>::take` | 2 | `crates/asset-production-vibe/src/qualia_domain_bridges/gis.rs:753` | - |  |
| `impl Nc<'a>::u32` | 1 | `crates/asset-production-vibe/src/qualia_domain_bridges/gis.rs:766` | - |  |
| `impl Nc<'a>::count` | 3 | `crates/asset-production-vibe/src/qualia_domain_bridges/gis.rs:771` | - |  |
| `impl Nc<'a>::aligned` | 2 | `crates/asset-production-vibe/src/qualia_domain_bridges/gis.rs:781` | - |  |
| `impl Nc<'a>::name` | 1 | `crates/asset-production-vibe/src/qualia_domain_bridges/gis.rs:789` | - |  |
| `impl Nc<'a>::attributes` | 1 | `crates/asset-production-vibe/src/qualia_domain_bridges/gis.rs:797` | - |  |
| `netcdf` | 1 | `crates/asset-production-vibe/src/qualia_domain_bridges/gis.rs:818` | - |  |
| `grib` | 1 | `crates/asset-production-vibe/src/qualia_domain_bridges/gis.rs:893` | - |  |
| `seal_raster` | 2 | `crates/asset-production-vibe/src/qualia_domain_bridges/gis.rs:963` | - |  |
| `raster_metadata` | 4 | `crates/asset-production-vibe/src/qualia_domain_bridges/gis.rs:1052` | - |  |
| `attach_raster` | 4 | `crates/asset-production-vibe/src/qualia_domain_bridges/gis.rs:1098` | semantics |  |
| `resource` | 2 | `crates/asset-production-vibe/src/qualia_domain_bridges/gis.rs:1172` | - |  |
| `iri` | 1 | `crates/asset-production-vibe/src/qualia_domain_bridges/gis.rs:1183` | semantics |  |
| `exact` | 1 | `crates/asset-production-vibe/src/qualia_domain_bridges/gis.rs:1204` | - |  |
| `index` | 1 | `crates/asset-production-vibe/src/qualia_domain_bridges/gis.rs:1214` | - |  |
| `dimension` | 3 | `crates/asset-production-vibe/src/qualia_domain_bridges/gis.rs:1218` | - |  |
| `number` | 4 | `crates/asset-production-vibe/src/qualia_domain_bridges/gis.rs:1226` | - |  |
| `bounded_list` | 2 | `crates/asset-production-vibe/src/qualia_domain_bridges/gis.rs:1234` | - |  |
| `cell_count` | 1 | `crates/asset-production-vibe/src/qualia_domain_bridges/gis.rs:1242` | - |  |
| `raster` | 5 | `crates/asset-production-vibe/src/qualia_domain_bridges/gis.rs:1252` | - |  |
| `points` | 3 | `crates/asset-production-vibe/src/qualia_domain_bridges/gis.rs:1299` | - |  |
| `numeric` | 1 | `crates/asset-production-vibe/src/qualia_domain_bridges/gis.rs:1312` | - |  |
| `decimals` | 1 | `crates/asset-production-vibe/src/qualia_domain_bridges/gis.rs:1324` | - |  |
| `uvalues` | 1 | `crates/asset-production-vibe/src/qualia_domain_bridges/gis.rs:1338` | - |  |
| `scalar_report` | 1 | `crates/asset-production-vibe/src/qualia_domain_bridges/gis.rs:1342` | - |  |
| `add_field` | 5 | `crates/asset-production-vibe/src/qualia_domain_bridges/gis.rs:1359` | - |  |
| `evaluate` | 3 | `crates/asset-production-vibe/src/qualia_domain_bridges/safeguards.rs:19` | - |  |
| `uint` | 2 | `crates/asset-production-vibe/src/qualia_domain_bridges/safeguards.rs:30` | - |  |
| `context` | 1 | `crates/asset-production-vibe/src/qualia_domain_bridges/safeguards.rs:38` | - |  |
| `sensitivity` | 2 | `crates/asset-production-vibe/src/qualia_domain_bridges/safeguards.rs:46` | - |  |
| `sensitivity_name` | 1 | `crates/asset-production-vibe/src/qualia_domain_bridges/safeguards.rs:55` | - |  |
| `gate_code` | 1 | `crates/asset-production-vibe/src/qualia_domain_bridges/safeguards.rs:64` | - |  |
| `quin` | 4 | `crates/asset-production-vibe/src/qualia_domain_bridges/safeguards.rs:81` | - |  |
| `cohort_access` | 2 | `crates/asset-production-vibe/src/qualia_domain_bridges/safeguards.rs:94` | - |  |
| `bounded_index` | 3 | `crates/asset-production-vibe/src/qualia_domain_bridges/safeguards.rs:198` | - |  |
| `check_ctl` | 3 | `crates/asset-production-vibe/src/qualia_domain_bridges/safeguards.rs:206` | - |  |
| `impl AssetHost<'_>::validate_c02_passivity_and_oracles` | 2 | `crates/asset-production-vibe/src/qualia_domain_bridges/science.rs:20` | - |  |
| `evaluate` | 3 | `crates/asset-production-vibe/src/qualia_domain_bridges/science.rs:67` | - |  |
| `yee_spatial_invariants` | 2 | `crates/asset-production-vibe/src/qualia_domain_bridges/science.rs:374` | - |  |
| `ensure_finite` | 1 | `crates/asset-production-vibe/src/qualia_domain_bridges/science.rs:459` | - |  |
| `index3` | 2 | `crates/asset-production-vibe/src/qualia_domain_bridges/science.rs:470` | - |  |
| `components` | 2 | `crates/asset-production-vibe/src/qualia_domain_bridges/science.rs:477` | - |  |
| `canonical_iri` | 1 | `crates/asset-production-vibe/src/qualia_domain_bridges/science.rs:491` | semantics |  |
| `square_rows` | 1 | `crates/asset-production-vibe/src/qualia_domain_bridges/science.rs:500` | - |  |
| `evaluate` | 3 | `crates/asset-production-vibe/src/qualia_domain_bridges/solvers.rs:41` | - |  |
| `emit_result` | 3 | `crates/asset-production-vibe/src/qualia_domain_bridges/solvers.rs:55` | - |  |
| `flatten` | 4 | `crates/asset-production-vibe/src/qualia_domain_bridges/solvers.rs:102` | - |  |
| `numbers` | 1 | `crates/asset-production-vibe/src/qualia_domain_bridges/solvers.rs:138` | - |  |
| `numeric_input` | 2 | `crates/asset-production-vibe/src/qualia_domain_bridges/solvers.rs:146` | - |  |
| `finite` | 1 | `crates/asset-production-vibe/src/qualia_domain_bridges/solvers.rs:175` | - |  |
| `numeric_list` | 1 | `crates/asset-production-vibe/src/qualia_domain_bridges/solvers.rs:183` | - |  |
| `activation` | 2 | `crates/asset-production-vibe/src/qualia_domain_bridges/solvers.rs:191` | - |  |
| `committee` | 2 | `crates/asset-production-vibe/src/qualia_domain_bridges/solvers.rs:274` | - |  |
| `som` | 2 | `crates/asset-production-vibe/src/qualia_domain_bridges/solvers.rs:307` | - |  |
| `report` | 1 | `crates/asset-production-vibe/src/qualia_domain_bridges/solvers.rs:368` | - |  |
| `regression` | 2 | `crates/asset-production-vibe/src/qualia_domain_bridges/solvers.rs:397` | - |  |
| `special` | 2 | `crates/asset-production-vibe/src/qualia_domain_bridges/solvers.rs:474` | - |  |
| `commitment` | 2 | `crates/asset-production-vibe/src/qualia_domain_bridges/solvers.rs:507` | - |  |
| `alignment_guard` | 2 | `crates/asset-production-vibe/src/qualia_domain_bridges/solvers.rs:548` | - |  |
| `evaluate` | 3 | `crates/asset-production-vibe/src/qualia_domain_bridges/spatial.rs:29` | - |  |
| `unsigned` | 1 | `crates/asset-production-vibe/src/qualia_domain_bridges/spatial.rs:40` | - |  |
| `epoch` | 1 | `crates/asset-production-vibe/src/qualia_domain_bridges/spatial.rs:48` | - |  |
| `graph` | 1 | `crates/asset-production-vibe/src/qualia_domain_bridges/spatial.rs:59` | graph |  |
| `bind` | 2 | `crates/asset-production-vibe/src/qualia_domain_bridges/spatial.rs:63` | graph, semantics |  |
| `encode` | 3 | `crates/asset-production-vibe/src/qualia_domain_bridges/spatial.rs:70` | graph |  |
| `coordinate` | 2 | `crates/asset-production-vibe/src/qualia_domain_bridges/spatial.rs:97` | - |  |
| `link` | 2 | `crates/asset-production-vibe/src/qualia_domain_bridges/spatial.rs:148` | - |  |
| `load_resource` | 3 | `crates/asset-production-vibe/src/qualia_domain_bridges/spatial.rs:207` | - |  |
| `situated` | 2 | `crates/asset-production-vibe/src/qualia_domain_bridges/spatial.rs:226` | - |  |
| `substrate` | 2 | `crates/asset-production-vibe/src/qualia_domain_bridges/spatial.rs:345` | - |  |
| `weights_bytes` | 2 | `crates/asset-production-vibe/src/qualia_domain_bridges/spatial.rs:403` | - |  |
| `car_block` | 2 | `crates/asset-production-vibe/src/qualia_domain_bridges/spatial.rs:417` | - |  |
| `validate_car_header` | 1 | `crates/asset-production-vibe/src/qualia_domain_bridges/spatial.rs:449` | - |  |
| `evaluate` | 3 | `crates/asset-production-vibe/src/qualia_domain_bridges/vibe_tools.rs:29` | - |  |
| `resource` | 3 | `crates/asset-production-vibe/src/qualia_domain_bridges/vibe_tools.rs:43` | - |  |
| `source` | 2 | `crates/asset-production-vibe/src/qualia_domain_bridges/vibe_tools.rs:55` | - |  |
| `parse_source` | 1 | `crates/asset-production-vibe/src/qualia_domain_bridges/vibe_tools.rs:63` | - |  |
| `bound_source_syntax` | 1 | `crates/asset-production-vibe/src/qualia_domain_bridges/vibe_tools.rs:77` | - |  |
| `semantic_tree` | 1 | `crates/asset-production-vibe/src/qualia_domain_bridges/vibe_tools.rs:130` | semantics |  |
| `erase_spans` | 1 | `crates/asset-production-vibe/src/qualia_domain_bridges/vibe_tools.rs:131` | - |  |
| `formatted` | 1 | `crates/asset-production-vibe/src/qualia_domain_bridges/vibe_tools.rs:151` | - |  |
| `write_source_string` | 2 | `crates/asset-production-vibe/src/qualia_domain_bridges/vibe_tools.rs:191` | - |  |
| `decompile_ast` | 2 | `crates/asset-production-vibe/src/qualia_domain_bridges/vibe_tools.rs:207` | - |  |
| `compile_bytecode` | 2 | `crates/asset-production-vibe/src/qualia_domain_bridges/vibe_tools.rs:217` | - |  |
| `decompile_bytecode` | 2 | `crates/asset-production-vibe/src/qualia_domain_bridges/vibe_tools.rs:231` | - |  |
| `conflict_value` | 1 | `crates/asset-production-vibe/src/qualia_domain_bridges/vibe_tools.rs:278` | - |  |
| `preamble` | 1 | `crates/asset-production-vibe/src/qualia_domain_bridges/vibe_tools.rs:287` | - |  |
| `require_unique_merge_items` | 1 | `crates/asset-production-vibe/src/qualia_domain_bridges/vibe_tools.rs:293` | - |  |
| `merge_ast` | 2 | `crates/asset-production-vibe/src/qualia_domain_bridges/vibe_tools.rs:324` | - |  |
| `integer` | 1 | `crates/asset-production-vibe/src/qualia_domain_bridges/vibe_tools.rs:371` | - |  |
| `unsigned` | 1 | `crates/asset-production-vibe/src/qualia_domain_bridges/vibe_tools.rs:379` | - |  |
| `u32_value` | 1 | `crates/asset-production-vibe/src/qualia_domain_bridges/vibe_tools.rs:387` | - |  |
| `orbital` | 2 | `crates/asset-production-vibe/src/qualia_domain_bridges/vibe_tools.rs:391` | - |  |
| `valid_compressed_block` | 2 | `crates/asset-production-vibe/src/qualia_domain_bridges/vibe_tools.rs:429` | - |  |
| `transcode_ktx2` | 2 | `crates/asset-production-vibe/src/qualia_domain_bridges/vibe_tools.rs:447` | - |  |
| `plan_texture_mip` | 2 | `crates/asset-production-vibe/src/qualia_domain_bridges/vibe_tools.rs:497` | - |  |
| `evaluate` | 3 | `crates/asset-production-vibe/src/qualia_domain_bridges/vision.rs:25` | - |  |
| `retained` | 4 | `crates/asset-production-vibe/src/qualia_domain_bridges/vision.rs:35` | - |  |
| `dimensions` | 1 | `crates/asset-production-vibe/src/qualia_domain_bridges/vision.rs:50` | - |  |
| `super_resolve` | 2 | `crates/asset-production-vibe/src/qualia_domain_bridges/vision.rs:64` | - |  |
| `spectrum` | 2 | `crates/asset-production-vibe/src/qualia_domain_bridges/vision.rs:153` | - |  |
| `spectral_unmix` | 2 | `crates/asset-production-vibe/src/qualia_domain_bridges/vision.rs:171` | - |  |
| `isotropic_volume` | 2 | `crates/asset-production-vibe/src/qualia_domain_bridges/vision.rs:209` | - |  |
| `positive_index` | 2 | `crates/asset-production-vibe/src/qualia_domain_bridges/vision.rs:253` | - |  |
| `sizes` | 1 | `crates/asset-production-vibe/src/qualia_domain_bridges/vision.rs:303` | - |  |
| `impl AssetHost<'_>::solve_symbolic_cas_and_ode` | 2 | `crates/asset-production-vibe/src/qualia_symbolic_and_network_ops.rs:24` | numerics |  |
| `external_resource` | 2 | `crates/asset-production-vibe/src/qualia_symbolic_and_network_ops.rs:51` | - |  |
| `exact_u64` | 1 | `crates/asset-production-vibe/src/qualia_symbolic_and_network_ops.rs:59` | - |  |
| `impl ReceiptGraph::new` | 1 | `crates/asset-production-vibe/src/qualia_symbolic_and_network_ops.rs:74` | - |  |
| `impl ReceiptGraph::fact` | 4 | `crates/asset-production-vibe/src/qualia_symbolic_and_network_ops.rs:81` | - |  |
| `impl ReceiptGraph::seal` | 2 | `crates/asset-production-vibe/src/qualia_symbolic_and_network_ops.rs:95` | - |  |
| `work` | 1 | `crates/asset-production-vibe/src/qualia_symbolic_and_network_ops/cas.rs:32` | - |  |
| `key` | 1 | `crates/asset-production-vibe/src/qualia_symbolic_and_network_ops/cas.rs:40` | - |  |
| `parse` | 2 | `crates/asset-production-vibe/src/qualia_symbolic_and_network_ops/cas.rs:44` | - |  |
| `real` | 1 | `crates/asset-production-vibe/src/qualia_symbolic_and_network_ops/cas.rs:52` | - |  |
| `variable` | 1 | `crates/asset-production-vibe/src/qualia_symbolic_and_network_ops/cas.rs:56` | - |  |
| `parameter_variable` | 3 | `crates/asset-production-vibe/src/qualia_symbolic_and_network_ops/cas.rs:64` | - |  |
| `ode_result` | 1 | `crates/asset-production-vibe/src/qualia_symbolic_and_network_ops/cas.rs:68` | - |  |
| `evaluate` | 2 | `crates/asset-production-vibe/src/qualia_symbolic_and_network_ops/cas.rs:75` | - |  |
| `record_expression` | 2 | `crates/asset-production-vibe/src/qualia_symbolic_and_network_ops/cas.rs:224` | graph |  |
| `output` | 2 | `crates/asset-production-vibe/src/qualia_symbolic_and_network_ops/cas.rs:239` | - |  |
| `load` | 2 | `crates/asset-production-vibe/src/qualia_symbolic_and_network_ops/cas.rs:260` | - |  |
| `checked_expression` | 1 | `crates/asset-production-vibe/src/qualia_symbolic_and_network_ops/cas.rs:305` | - | Validate an exact post-order tree before entering the recursive core decoder. |
| `expression_roundtrips_through_q42_and_can_be_cited` | 0 | `crates/asset-production-vibe/src/qualia_symbolic_and_network_ops/cas.rs:336` | - |  |
| `a_shared_child_cannot_amplify_a_malformed_ast` | 0 | `crates/asset-production-vibe/src/qualia_symbolic_and_network_ops/cas.rs:347` | - |  |
| `require_bool` | 2 | `crates/asset-production-vibe/src/qualia_symbolic_and_network_ops/conditioning.rs:16` | - |  |
| `read_requirement` | 1 | `crates/asset-production-vibe/src/qualia_symbolic_and_network_ops/conditioning.rs:23` | - |  |
| `disposition` | 1 | `crates/asset-production-vibe/src/qualia_symbolic_and_network_ops/conditioning.rs:44` | - |  |
| `profile` | 3 | `crates/asset-production-vibe/src/qualia_symbolic_and_network_ops/conditioning.rs:54` | - |  |
| `impl AssetHost<'_>::audit_research_and_grounding` | 2 | `crates/asset-production-vibe/src/qualia_symbolic_and_network_ops/epistemics.rs:35` | - |  |
| `check_model_size` | 1 | `crates/asset-production-vibe/src/qualia_symbolic_and_network_ops/epistemics.rs:95` | - |  |
| `related` | 3 | `crates/asset-production-vibe/src/qualia_symbolic_and_network_ops/epistemics.rs:102` | - |  |
| `rdf_text` | 2 | `crates/asset-production-vibe/src/qualia_symbolic_and_network_ops/epistemics.rs:109` | semantics |  |
| `content` | 4 | `crates/asset-production-vibe/src/qualia_symbolic_and_network_ops/epistemics.rs:124` | - |  |
| `hypothesis` | 4 | `crates/asset-production-vibe/src/qualia_symbolic_and_network_ops/epistemics.rs:131` | - |  |
| `dark_links` | 4 | `crates/asset-production-vibe/src/qualia_symbolic_and_network_ops/epistemics.rs:171` | - |  |
| `selected_texts` | 4 | `crates/asset-production-vibe/src/qualia_symbolic_and_network_ops/epistemics.rs:211` | - |  |
| `provenance` | 4 | `crates/asset-production-vibe/src/qualia_symbolic_and_network_ops/epistemics.rs:225` | - |  |
| `strings` | 1 | `crates/asset-production-vibe/src/qualia_symbolic_and_network_ops/epistemics.rs:249` | - |  |
| `sentiment` | 4 | `crates/asset-production-vibe/src/qualia_symbolic_and_network_ops/epistemics.rs:253` | - |  |
| `perspectives` | 4 | `crates/asset-production-vibe/src/qualia_symbolic_and_network_ops/epistemics.rs:282` | - |  |
| `grounding` | 4 | `crates/asset-production-vibe/src/qualia_symbolic_and_network_ops/epistemics.rs:305` | - |  |
| `forensic` | 4 | `crates/asset-production-vibe/src/qualia_symbolic_and_network_ops/epistemics.rs:339` | - |  |
| `grounding_reports_only_exact_claims_in_the_selected_graph` | 0 | `crates/asset-production-vibe/src/qualia_symbolic_and_network_ops/epistemics.rs:382` | graph |  |
| `impl AssetHost<'_>::synthesize_corridor_and_isogloss` | 2 | `crates/asset-production-vibe/src/qualia_symbolic_and_network_ops/geospatial.rs:34` | - |  |
| `impl AssetHost<'_>::grade_hermite_corridor` | 2 | `crates/asset-production-vibe/src/qualia_symbolic_and_network_ops/geospatial.rs:51` | - |  |
| `impl AssetHost<'_>::evaluate_isogloss` | 2 | `crates/asset-production-vibe/src/qualia_symbolic_and_network_ops/geospatial.rs:219` | - |  |
| `impl AssetHost<'_>::export_sonic_toponym` | 2 | `crates/asset-production-vibe/src/qualia_symbolic_and_network_ops/geospatial.rs:278` | - |  |
| `impl AssetHost<'_>::map_geologic_layer` | 2 | `crates/asset-production-vibe/src/qualia_symbolic_and_network_ops/geospatial.rs:443` | - |  |
| `terrain_bytes` | 2 | `crates/asset-production-vibe/src/qualia_symbolic_and_network_ops/geospatial.rs:514` | - |  |
| `hilbert_index` | 1 | `crates/asset-production-vibe/src/qualia_symbolic_and_network_ops/geospatial.rs:528` | - |  |
| `iri` | 1 | `crates/asset-production-vibe/src/qualia_symbolic_and_network_ops/geospatial.rs:566` | semantics |  |
| `signed_mm` | 1 | `crates/asset-production-vibe/src/qualia_symbolic_and_network_ops/geospatial.rs:587` | - |  |
| `coordinate` | 1 | `crates/asset-production-vibe/src/qualia_symbolic_and_network_ops/geospatial.rs:595` | - |  |
| `geodetic_frame` | 1 | `crates/asset-production-vibe/src/qualia_symbolic_and_network_ops/geospatial.rs:606` | - |  |
| `control_point` | 1 | `crates/asset-production-vibe/src/qualia_symbolic_and_network_ops/geospatial.rs:636` | - |  |
| `corridor_width` | 1 | `crates/asset-production-vibe/src/qualia_symbolic_and_network_ops/geospatial.rs:657` | - |  |
| `segment` | 1 | `crates/asset-production-vibe/src/qualia_symbolic_and_network_ops/geospatial.rs:665` | - |  |
| `geologic_unit` | 1 | `crates/asset-production-vibe/src/qualia_symbolic_and_network_ops/geospatial.rs:721` | - |  |
| `impl SceneSurface::strip` | 2 | `crates/asset-production-vibe/src/qualia_symbolic_and_network_ops/geospatial.rs:768` | - |  |
| `impl SceneSurface::seal` | 2 | `crates/asset-production-vibe/src/qualia_symbolic_and_network_ops/geospatial.rs:796` | - |  |
| `values` | 1 | `crates/asset-production-vibe/src/qualia_symbolic_and_network_ops/geospatial.rs:829` | - |  |
| `grades_retained_raster_and_preserves_repeated_padding` | 0 | `crates/asset-production-vibe/src/qualia_symbolic_and_network_ops/geospatial.rs:834` | - |  |
| `preserves_full_hilbert_key_at_high_order` | 0 | `crates/asset-production-vibe/src/qualia_symbolic_and_network_ops/geospatial.rs:876` | - |  |
| `evaluate` | 3 | `crates/asset-production-vibe/src/qualia_symbolic_and_network_ops/graph_decode.rs:12` | - |  |
| `bias` | 2 | `crates/asset-production-vibe/src/qualia_symbolic_and_network_ops/graph_decode.rs:16` | - |  |
| `dictionary` | 2 | `crates/asset-production-vibe/src/qualia_symbolic_and_network_ops/graph_decode.rs:65` | - |  |
| `finite_f32` | 1 | `crates/asset-production-vibe/src/qualia_symbolic_and_network_ops/graph_decode.rs:100` | - |  |
| `floats` | 1 | `crates/asset-production-vibe/src/qualia_symbolic_and_network_ops/graph_decode.rs:105` | - |  |
| `impl AssetHost<'_>::compile_conditioning_and_q42_journal` | 2 | `crates/asset-production-vibe/src/qualia_symbolic_and_network_ops/journal.rs:24` | - |  |
| `resource` | 4 | `crates/asset-production-vibe/src/qualia_symbolic_and_network_ops/journal.rs:94` | - |  |
| `check_cancelled` | 1 | `crates/asset-production-vibe/src/qualia_symbolic_and_network_ops/journal.rs:104` | - |  |
| `parse_rows` | 2 | `crates/asset-production-vibe/src/qualia_symbolic_and_network_ops/journal.rs:111` | - |  |
| `items` | 2 | `crates/asset-production-vibe/src/qualia_symbolic_and_network_ops/journal.rs:134` | - |  |
| `stage_and_apply` | 7 | `crates/asset-production-vibe/src/qualia_symbolic_and_network_ops/journal.rs:148` | - |  |
| `recover` | 6 | `crates/asset-production-vibe/src/qualia_symbolic_and_network_ops/journal.rs:237` | - |  |
| `committed_prefix` | 2 | `crates/asset-production-vibe/src/qualia_symbolic_and_network_ops/journal.rs:282` | - | Check all lengths and transaction boundaries before native recovery reads payloads. |
| `make_output` | 8 | `crates/asset-production-vibe/src/qualia_symbolic_and_network_ops/journal.rs:355` | - |  |
| `native_recovery_uses_complete_commits_and_rejects_bad_crc` | 0 | `crates/asset-production-vibe/src/qualia_symbolic_and_network_ops/journal.rs:381` | - |  |
| `staged_rollback_keeps_exact_base_and_commit_has_recoverable_projection` | 0 | `crates/asset-production-vibe/src/qualia_symbolic_and_network_ops/journal.rs:397` | 3d |  |
| `impl AssetHost<'_>::author_dmx_hbbtv_and_portal_world` | 2 | `crates/asset-production-vibe/src/qualia_symbolic_and_network_ops/live.rs:30` | - |  |
| `asset` | 4 | `crates/asset-production-vibe/src/qualia_symbolic_and_network_ops/live.rs:150` | - |  |
| `admit_hmc` | 2 | `crates/asset-production-vibe/src/qualia_symbolic_and_network_ops/live.rs:165` | - |  |
| `bundle_assets` | 1 | `crates/asset-production-vibe/src/qualia_symbolic_and_network_ops/live.rs:169` | - |  |
| `dmx_manifest` | 3 | `crates/asset-production-vibe/src/qualia_symbolic_and_network_ops/live.rs:180` | graph |  |
| `hbbtv_manifest` | 4 | `crates/asset-production-vibe/src/qualia_symbolic_and_network_ops/live.rs:381` | graph |  |
| `trigger` | 1 | `crates/asset-production-vibe/src/qualia_symbolic_and_network_ops/live.rs:482` | - |  |
| `world_manifest` | 4 | `crates/asset-production-vibe/src/qualia_symbolic_and_network_ops/live.rs:496` | graph |  |
| `xr_manifest` | 3 | `crates/asset-production-vibe/src/qualia_symbolic_and_network_ops/live.rs:676` | graph |  |
| `rows` | 3 | `crates/asset-production-vibe/src/qualia_symbolic_and_network_ops/live.rs:756` | - |  |
| `optional_rows` | 3 | `crates/asset-production-vibe/src/qualia_symbolic_and_network_ops/live.rs:764` | - |  |
| `f32_vector` | 1 | `crates/asset-production-vibe/src/qualia_symbolic_and_network_ops/live.rs:772` | - |  |
| `rotation` | 1 | `crates/asset-production-vibe/src/qualia_symbolic_and_network_ops/live.rs:780` | - |  |
| `inside` | 3 | `crates/asset-production-vibe/src/qualia_symbolic_and_network_ops/live.rs:789` | - |  |
| `label` | 1 | `crates/asset-production-vibe/src/qualia_symbolic_and_network_ops/live.rs:793` | - |  |
| `uri` | 1 | `crates/asset-production-vibe/src/qualia_symbolic_and_network_ops/live.rs:801` | - |  |
| `string` | 1 | `crates/asset-production-vibe/src/qualia_symbolic_and_network_ops/live.rs:824` | - |  |
| `dmx_fixture_uses_the_last_universe_address_without_shifting_it` | 0 | `crates/asset-production-vibe/src/qualia_symbolic_and_network_ops/live.rs:829` | - |  |
| `hbbtv_rejects_an_unresolved_navigation_target` | 0 | `crates/asset-production-vibe/src/qualia_symbolic_and_network_ops/live.rs:873` | - |  |
| `impl AssetHost<'_>::evaluate_epistemic_jural_and_blackboard` | 2 | `crates/asset-production-vibe/src/qualia_symbolic_and_network_ops/modalities.rs:35` | - |  |
| `impl Model<'a>::new` | 1 | `crates/asset-production-vibe/src/qualia_symbolic_and_network_ops/modalities.rs:77` | - |  |
| `impl Model<'a>::term` | 2 | `crates/asset-production-vibe/src/qualia_symbolic_and_network_ops/modalities.rs:90` | - |  |
| `impl Model<'a>::iri` | 2 | `crates/asset-production-vibe/src/qualia_symbolic_and_network_ops/modalities.rs:100` | semantics |  |
| `impl Model<'a>::context` | 3 | `crates/asset-production-vibe/src/qualia_symbolic_and_network_ops/modalities.rs:108` | semantics |  |
| `input_iri` | 2 | `crates/asset-production-vibe/src/qualia_symbolic_and_network_ops/modalities.rs:127` | semantics |  |
| `admitted_iri` | 3 | `crates/asset-production-vibe/src/qualia_symbolic_and_network_ops/modalities.rs:135` | semantics |  |
| `yes_no` | 1 | `crates/asset-production-vibe/src/qualia_symbolic_and_network_ops/modalities.rs:143` | - |  |
| `tbox` | 1 | `crates/asset-production-vibe/src/qualia_symbolic_and_network_ops/modalities.rs:147` | - |  |
| `evaluate` | 5 | `crates/asset-production-vibe/src/qualia_symbolic_and_network_ops/modalities.rs:151` | - |  |
| `dung` | 4 | `crates/asset-production-vibe/src/qualia_symbolic_and_network_ops/modalities.rs:171` | - |  |
| `abduct` | 4 | `crates/asset-production-vibe/src/qualia_symbolic_and_network_ops/modalities.rs:192` | - |  |
| `subsumption` | 4 | `crates/asset-production-vibe/src/qualia_symbolic_and_network_ops/modalities.rs:222` | - |  |
| `literal` | 1 | `crates/asset-production-vibe/src/qualia_symbolic_and_network_ops/modalities.rs:232` | - |  |
| `object` | 3 | `crates/asset-production-vibe/src/qualia_symbolic_and_network_ops/modalities.rs:242` | - |  |
| `fuzzy` | 4 | `crates/asset-production-vibe/src/qualia_symbolic_and_network_ops/modalities.rs:249` | - |  |
| `stance` | 4 | `crates/asset-production-vibe/src/qualia_symbolic_and_network_ops/modalities.rs:280` | - |  |
| `socratic` | 4 | `crates/asset-production-vibe/src/qualia_symbolic_and_network_ops/modalities.rs:317` | - |  |
| `hohfeld` | 4 | `crates/asset-production-vibe/src/qualia_symbolic_and_network_ops/modalities.rs:338` | - |  |
| `agency` | 4 | `crates/asset-production-vibe/src/qualia_symbolic_and_network_ops/modalities.rs:398` | - |  |
| `capacity_status` | 1 | `crates/asset-production-vibe/src/qualia_symbolic_and_network_ops/modalities.rs:435` | - |  |
| `contract_accrual` | 4 | `crates/asset-production-vibe/src/qualia_symbolic_and_network_ops/modalities.rs:444` | - |  |
| `inline_uint` | 3 | `crates/asset-production-vibe/src/qualia_symbolic_and_network_ops/modalities.rs:475` | - |  |
| `accrual_loss` | 3 | `crates/asset-production-vibe/src/qualia_symbolic_and_network_ops/modalities.rs:483` | - |  |
| `reconcile` | 4 | `crates/asset-production-vibe/src/qualia_symbolic_and_network_ops/modalities.rs:519` | - |  |
| `requires_correlative_and_refuses_the_personhood_category_error` | 0 | `crates/asset-production-vibe/src/qualia_symbolic_and_network_ops/modalities.rs:567` | - |  |
| `impl AssetHost<'_>::sync_solid_pod_and_qdnf_peer` | 2 | `crates/asset-production-vibe/src/qualia_symbolic_and_network_ops/network.rs:23` | - |  |
| `impl AssetHost<'_>::import_turtle` | 2 | `crates/asset-production-vibe/src/qualia_symbolic_and_network_ops/network.rs:35` | - |  |
| `impl AssetHost<'_>::nym_packet` | 3 | `crates/asset-production-vibe/src/qualia_symbolic_and_network_ops/network.rs:69` | - |  |
| `validate_qframe` | 1 | `crates/asset-production-vibe/src/qualia_symbolic_and_network_ops/network.rs:103` | - |  |
| `wrap_nym` | 2 | `crates/asset-production-vibe/src/qualia_symbolic_and_network_ops/network.rs:111` | - |  |
| `unwrap_nym` | 1 | `crates/asset-production-vibe/src/qualia_symbolic_and_network_ops/network.rs:123` | - |  |
| `record_admission` | 3 | `crates/asset-production-vibe/src/qualia_symbolic_and_network_ops/network.rs:140` | graph |  |
| `wraps_and_unwraps_native_qdnf_frame_with_exact_bounds` | 0 | `crates/asset-production-vibe/src/qualia_symbolic_and_network_ops/network.rs:155` | - |  |
| `rank` | 2 | `crates/asset-production-vibe/src/qualia_symbolic_and_network_ops/network/corpus.rs:38` | - |  |
| `hex_key` | 1 | `crates/asset-production-vibe/src/qualia_symbolic_and_network_ops/network/corpus.rs:119` | - |  |
| `artifact_bytes` | 2 | `crates/asset-production-vibe/src/qualia_symbolic_and_network_ops/network/corpus.rs:123` | - |  |
| `semantic_facts` | 4 | `crates/asset-production-vibe/src/qualia_symbolic_and_network_ops/network/corpus.rs:134` | semantics |  |
| `compare` | 3 | `crates/asset-production-vibe/src/qualia_symbolic_and_network_ops/network/corpus.rs:159` | - |  |
| `structural_comparison_exposes_duplicate_and_highest_novelty` | 0 | `crates/asset-production-vibe/src/qualia_symbolic_and_network_ops/network/corpus.rs:200` | - |  |
| `impl AssetHost<'_>::evaluate_inference_and_econometrics` | 2 | `crates/asset-production-vibe/src/qualia_symbolic_and_network_ops/statistics.rs:22` | - |  |
| `project_model` | 3 | `crates/asset-production-vibe/src/qualia_symbolic_and_network_ops/statistics.rs:110` | - |  |
| `validate_parameters` | 2 | `crates/asset-production-vibe/src/qualia_symbolic_and_network_ops/statistics.rs:185` | - |  |
| `project` | 3 | `crates/asset-production-vibe/src/qualia_symbolic_and_network_ops/statistics.rs:221` | - |  |
| `visit` | 5 | `crates/asset-production-vibe/src/qualia_symbolic_and_network_ops/statistics.rs:250` | - |  |
| `scalar` | 1 | `crates/asset-production-vibe/src/qualia_symbolic_and_network_ops/statistics.rs:274` | - |  |
| `integer_cell` | 2 | `crates/asset-production-vibe/src/qualia_symbolic_and_network_ops/statistics.rs:286` | - |  |
| `escape` | 1 | `crates/asset-production-vibe/src/qualia_symbolic_and_network_ops/statistics.rs:294` | - |  |
| `impl AssetHost<'_>::prove_equivalence_scrub_and_rdf_star` | 2 | `crates/asset-production-vibe/src/qualia_topology_ternary_and_twins.rs:24` | semantics |  |
| `impl AssetHost<'_>::homogenize_multiphase_and_cartoon_kinetics` | 2 | `crates/asset-production-vibe/src/qualia_topology_ternary_and_twins.rs:33` | - |  |
| `physics` | 2 | `crates/asset-production-vibe/src/qualia_topology_ternary_and_twins.rs:60` | physics |  |
| `numeric` | 1 | `crates/asset-production-vibe/src/qualia_topology_ternary_and_twins.rs:166` | - |  |
| `positive` | 2 | `crates/asset-production-vibe/src/qualia_topology_ternary_and_twins.rs:170` | - |  |
| `nonnegative` | 2 | `crates/asset-production-vibe/src/qualia_topology_ternary_and_twins.rs:174` | - |  |
| `fraction` | 2 | `crates/asset-production-vibe/src/qualia_topology_ternary_and_twins.rs:178` | - |  |
| `fractions` | 1 | `crates/asset-production-vibe/src/qualia_topology_ternary_and_twins.rs:182` | - |  |
| `phases` | 4 | `crates/asset-production-vibe/src/qualia_topology_ternary_and_twins.rs:190` | - |  |
| `kinetics_config` | 1 | `crates/asset-production-vibe/src/qualia_topology_ternary_and_twins.rs:199` | - |  |
| `impl AssetHost<'_>::advanced_cg_arrangements_and_meshing` | 2 | `crates/asset-production-vibe/src/qualia_topology_ternary_and_twins/geometry.rs:32` | - |  |
| `snap` | 3 | `crates/asset-production-vibe/src/qualia_topology_ternary_and_twins/geometry.rs:51` | - |  |
| `octree` | 3 | `crates/asset-production-vibe/src/qualia_topology_ternary_and_twins/geometry.rs:94` | - |  |
| `tetrahedron` | 1 | `crates/asset-production-vibe/src/qualia_topology_ternary_and_twins/geometry.rs:152` | - |  |
| `improve` | 3 | `crates/asset-production-vibe/src/qualia_topology_ternary_and_twins/geometry.rs:161` | - |  |
| `csg` | 3 | `crates/asset-production-vibe/src/qualia_topology_ternary_and_twins/geometry.rs:209` | - |  |
| `locate` | 3 | `crates/asset-production-vibe/src/qualia_topology_ternary_and_twins/geometry.rs:248` | - |  |
| `attributed` | 2 | `crates/asset-production-vibe/src/qualia_topology_ternary_and_twins/geometry.rs:273` | - |  |
| `points` | 1 | `crates/asset-production-vibe/src/qualia_topology_ternary_and_twins/geometry.rs:287` | computational geometry |  |
| `positive` | 2 | `crates/asset-production-vibe/src/qualia_topology_ternary_and_twins/geometry.rs:294` | - |  |
| `front_2d` | 3 | `crates/asset-production-vibe/src/qualia_topology_ternary_and_twins/geometry.rs:300` | - |  |
| `front_3d` | 3 | `crates/asset-production-vibe/src/qualia_topology_ternary_and_twins/geometry.rs:322` | - |  |
| `carries_attributes` | 1 | `crates/asset-production-vibe/src/qualia_topology_ternary_and_twins/geometry.rs:342` | computational geometry |  |
| `corefine` | 3 | `crates/asset-production-vibe/src/qualia_topology_ternary_and_twins/geometry.rs:350` | - |  |
| `weld_exact` | 1 | `crates/asset-production-vibe/src/qualia_topology_ternary_and_twins/geometry.rs:393` | - |  |
| `xyz` | 1 | `crates/asset-production-vibe/src/qualia_topology_ternary_and_twins/geometry.rs:424` | - |  |
| `indices` | 1 | `crates/asset-production-vibe/src/qualia_topology_ternary_and_twins/geometry.rs:425` | - |  |
| `admit_plain_mesh` | 3 | `crates/asset-production-vibe/src/qualia_topology_ternary_and_twins/geometry.rs:427` | computational geometry |  |
| `provenance` | 1 | `crates/asset-production-vibe/src/qualia_topology_ternary_and_twins/geometry.rs:450` | - |  |
| `u32_arg` | 2 | `crates/asset-production-vibe/src/qualia_topology_ternary_and_twins/geometry.rs:457` | - |  |
| `fem_cert` | 3 | `crates/asset-production-vibe/src/qualia_topology_ternary_and_twins/geometry.rs:461` | - |  |
| `certify` | 6 | `crates/asset-production-vibe/src/qualia_topology_ternary_and_twins/geometry.rs:520` | - |  |
| `seals_fem_boundary_and_distinct_volume_extrema` | 0 | `crates/asset-production-vibe/src/qualia_topology_ternary_and_twins/geometry.rs:571` | - |  |
| `impl RestrictionMatrix::as_spec` | 1 | `crates/asset-production-vibe/src/qualia_topology_ternary_and_twins/gtop.rs:39` | - |  |
| `impl AssetHost<'_>::harbour_gtop_geometry_graphs` | 2 | `crates/asset-production-vibe/src/qualia_topology_ternary_and_twins/gtop.rs:48` | - |  |
| `impl AssetHost<'_>::restriction_matrix` | 3 | `crates/asset-production-vibe/src/qualia_topology_ternary_and_twins/gtop.rs:212` | numerics |  |
| `list_size` | 2 | `crates/asset-production-vibe/src/qualia_topology_ternary_and_twins/gtop.rs:243` | - |  |
| `iri` | 1 | `crates/asset-production-vibe/src/qualia_topology_ternary_and_twins/gtop.rs:247` | semantics |  |
| `register` | 2 | `crates/asset-production-vibe/src/qualia_topology_ternary_and_twins/gtop.rs:253` | - |  |
| `cell_iri` | 3 | `crates/asset-production-vibe/src/qualia_topology_ternary_and_twins/gtop.rs:260` | semantics |  |
| `estimate_surface` | 3 | `crates/asset-production-vibe/src/qualia_topology_ternary_and_twins/gtop.rs:264` | - |  |
| `validate_coordinates` | 2 | `crates/asset-production-vibe/src/qualia_topology_ternary_and_twins/gtop.rs:272` | - |  |
| `surface` | 5 | `crates/asset-production-vibe/src/qualia_topology_ternary_and_twins/gtop.rs:288` | - |  |
| `closed_face_components` | 1 | `crates/asset-production-vibe/src/qualia_topology_ternary_and_twins/gtop.rs:308` | - |  |
| `lattice` | 5 | `crates/asset-production-vibe/src/qualia_topology_ternary_and_twins/gtop.rs:335` | - |  |
| `evidence_word` | 1 | `crates/asset-production-vibe/src/qualia_topology_ternary_and_twins/gtop.rs:384` | - |  |
| `read_evidence` | 1 | `crates/asset-production-vibe/src/qualia_topology_ternary_and_twins/gtop.rs:392` | - |  |
| `index` | 2 | `crates/asset-production-vibe/src/qualia_topology_ternary_and_twins/gtop.rs:406` | - |  |
| `domain` | 1 | `crates/asset-production-vibe/src/qualia_topology_ternary_and_twins/gtop.rs:410` | - |  |
| `validate_cell` | 4 | `crates/asset-production-vibe/src/qualia_topology_ternary_and_twins/gtop.rs:414` | - |  |
| `parse_graph` | 4 | `crates/asset-production-vibe/src/qualia_topology_ternary_and_twins/gtop.rs:424` | graph |  |
| `mutation` | 5 | `crates/asset-production-vibe/src/qualia_topology_ternary_and_twins/gtop.rs:497` | - |  |
| `validate_graph` | 2 | `crates/asset-production-vibe/src/qualia_topology_ternary_and_twins/gtop.rs:535` | graph |  |
| `graph_records` | 2 | `crates/asset-production-vibe/src/qualia_topology_ternary_and_twins/gtop.rs:566` | graph |  |
| `requested_hops` | 2 | `crates/asset-production-vibe/src/qualia_topology_ternary_and_twins/gtop.rs:591` | - |  |
| `anchor_key` | 1 | `crates/asset-production-vibe/src/qualia_topology_ternary_and_twins/gtop.rs:623` | - |  |
| `encode_lexicon` | 3 | `crates/asset-production-vibe/src/qualia_topology_ternary_and_twins/gtop.rs:631` | - |  |
| `torus_seals_as_two_cycles_with_a_cross_graph_cell_hop` | 0 | `crates/asset-production-vibe/src/qualia_topology_ternary_and_twins/gtop.rs:654` | graph |  |
| `evaluate` | 3 | `crates/asset-production-vibe/src/qualia_topology_ternary_and_twins/rdf_temporal.rs:22` | - |  |
| `unsigned` | 1 | `crates/asset-production-vibe/src/qualia_topology_ternary_and_twins/rdf_temporal.rs:34` | - |  |
| `row` | 1 | `crates/asset-production-vibe/src/qualia_topology_ternary_and_twins/rdf_temporal.rs:42` | - |  |
| `columns` | 1 | `crates/asset-production-vibe/src/qualia_topology_ternary_and_twins/rdf_temporal.rs:60` | - |  |
| `rows` | 1 | `crates/asset-production-vibe/src/qualia_topology_ternary_and_twins/rdf_temporal.rs:65` | - |  |
| `temporal` | 3 | `crates/asset-production-vibe/src/qualia_topology_ternary_and_twins/rdf_temporal.rs:69` | - |  |
| `hex` | 1 | `crates/asset-production-vibe/src/qualia_topology_ternary_and_twins/rdf_temporal.rs:128` | - |  |
| `iri` | 1 | `crates/asset-production-vibe/src/qualia_topology_ternary_and_twins/rdf_temporal.rs:137` | semantics |  |
| `term` | 2 | `crates/asset-production-vibe/src/qualia_topology_ternary_and_twins/rdf_temporal.rs:154` | - |  |
| `annotate` | 2 | `crates/asset-production-vibe/src/qualia_topology_ternary_and_twins/rdf_temporal.rs:169` | - |  |
| `resolve_crdt` | 1 | `crates/asset-production-vibe/src/qualia_topology_ternary_and_twins/rdf_temporal.rs:218` | - |  |
| `filter` | 2 | `crates/asset-production-vibe/src/qualia_topology_ternary_and_twins/rdf_temporal.rs:239` | - |  |
| `prove` | 2 | `crates/asset-production-vibe/src/qualia_topology_ternary_and_twins/rdf_temporal.rs:273` | - |  |
| `impl Workspace::new` | 1 | `crates/asset-production-vibe/src/qualia_topology_ternary_and_twins/rdf_temporal.rs:308` | - |  |
| `impl Workspace::stage` | 2 | `crates/asset-production-vibe/src/qualia_topology_ternary_and_twins/rdf_temporal.rs:334` | - |  |
| `impl Drop for Workspace::drop` | 1 | `crates/asset-production-vibe/src/qualia_topology_ternary_and_twins/rdf_temporal.rs:348` | - |  |
| `resource` | 2 | `crates/asset-production-vibe/src/qualia_topology_ternary_and_twins/rdf_temporal.rs:355` | - |  |
| `prove` | 2 | `crates/asset-production-vibe/src/qualia_topology_ternary_and_twins/rdf_temporal.rs:363` | - |  |
| `impl AssetHost<'_>::transcode_p64_ternary_and_sieve` | 2 | `crates/asset-production-vibe/src/qualia_topology_ternary_and_twins/ternary.rs:22` | - |  |
| `impl AssetHost<'_>::quantize_ternary_weights` | 2 | `crates/asset-production-vibe/src/qualia_topology_ternary_and_twins/ternary.rs:35` | - |  |
| `impl AssetHost<'_>::transcode_ternary_safetensors` | 2 | `crates/asset-production-vibe/src/qualia_topology_ternary_and_twins/ternary.rs:58` | - |  |
| `impl AssetHost<'_>::rebake_ternary_tensor` | 2 | `crates/asset-production-vibe/src/qualia_topology_ternary_and_twins/ternary.rs:81` | - |  |
| `impl AssetHost<'_>::sieve_nquin` | 2 | `crates/asset-production-vibe/src/qualia_topology_ternary_and_twins/ternary.rs:129` | - |  |
| `token` | 1 | `crates/asset-production-vibe/src/qualia_topology_ternary_and_twins/ternary.rs:190` | - |  |
| `resource_bytes` | 3 | `crates/asset-production-vibe/src/qualia_topology_ternary_and_twins/ternary.rs:194` | - |  |
| `validate_blob` | 2 | `crates/asset-production-vibe/src/qualia_topology_ternary_and_twins/ternary.rs:208` | - |  |
| `receipt` | 3 | `crates/asset-production-vibe/src/qualia_topology_ternary_and_twins/ternary.rs:223` | - |  |
| `impl Write for BoundedWriter::write` | 2 | `crates/asset-production-vibe/src/qualia_topology_ternary_and_twins/ternary.rs:236` | - |  |
| `impl Write for BoundedWriter::flush` | 1 | `crates/asset-production-vibe/src/qualia_topology_ternary_and_twins/ternary.rs:244` | - |  |
| `impl AssetHost<'_>::evaluate_ethogram_and_entity_affordance` | 2 | `crates/asset-production-vibe/src/qualia_topology_ternary_and_twins/twin.rs:62` | - |  |
| `self_admit_bound` | 2 | `crates/asset-production-vibe/src/qualia_topology_ternary_and_twins/twin.rs:435` | - |  |
| `source_size` | 2 | `crates/asset-production-vibe/src/qualia_topology_ternary_and_twins/twin.rs:442` | - |  |
| `source_10d` | 2 | `crates/asset-production-vibe/src/qualia_topology_ternary_and_twins/twin.rs:446` | - |  |
| `bounded_text` | 1 | `crates/asset-production-vibe/src/qualia_topology_ternary_and_twins/twin.rs:464` | - |  |
| `iri` | 1 | `crates/asset-production-vibe/src/qualia_topology_ternary_and_twins/twin.rs:472` | semantics |  |
| `absolute_iri` | 1 | `crates/asset-production-vibe/src/qualia_topology_ternary_and_twins/twin.rs:480` | semantics |  |
| `exact_unsigned` | 1 | `crates/asset-production-vibe/src/qualia_topology_ternary_and_twins/twin.rs:494` | - |  |
| `u32_value` | 3 | `crates/asset-production-vibe/src/qualia_topology_ternary_and_twins/twin.rs:504` | - |  |
| `u16_value` | 3 | `crates/asset-production-vibe/src/qualia_topology_ternary_and_twins/twin.rs:513` | - |  |
| `meter` | 3 | `crates/asset-production-vibe/src/qualia_topology_ternary_and_twins/twin.rs:522` | - |  |
| `delta` | 2 | `crates/asset-production-vibe/src/qualia_topology_ternary_and_twins/twin.rs:530` | - |  |
| `optional_binding` | 3 | `crates/asset-production-vibe/src/qualia_topology_ternary_and_twins/twin.rs:541` | - |  |
| `impl Observer<'a>::new` | 2 | `crates/asset-production-vibe/src/qualia_topology_ternary_and_twins/twin.rs:567` | - |  |
| `action_metadata` | 2 | `crates/asset-production-vibe/src/qualia_topology_ternary_and_twins/twin.rs:590` | semantics |  |
| `insert_action` | 4 | `crates/asset-production-vibe/src/qualia_topology_ternary_and_twins/twin.rs:631` | semantics |  |
| `read_eont` | 3 | `crates/asset-production-vibe/src/qualia_topology_ternary_and_twins/twin.rs:656` | - |  |
| `apply_wire_action` | 2 | `crates/asset-production-vibe/src/qualia_topology_ternary_and_twins/twin.rs:737` | - |  |
| `state_from_header` | 1 | `crates/asset-production-vibe/src/qualia_topology_ternary_and_twins/twin.rs:792` | - |  |
| `state_from_value` | 2 | `crates/asset-production-vibe/src/qualia_topology_ternary_and_twins/twin.rs:815` | - |  |
| `state_value` | 1 | `crates/asset-production-vibe/src/qualia_topology_ternary_and_twins/twin.rs:859` | - |  |
| `evaluate` | 4 | `crates/asset-production-vibe/src/qualia_topology_ternary_and_twins/twin.rs:892` | semantics |  |
| `apply_verdict` | 2 | `crates/asset-production-vibe/src/qualia_topology_ternary_and_twins/twin.rs:921` | - |  |
| `stimulus_category` | 1 | `crates/asset-production-vibe/src/qualia_topology_ternary_and_twins/twin.rs:929` | - |  |
| `trigger` | 7 | `crates/asset-production-vibe/src/qualia_topology_ternary_and_twins/twin.rs:950` | semantics |  |
| `wing_label` | 1 | `crates/asset-production-vibe/src/qualia_topology_ternary_and_twins/twin.rs:1059` | - |  |
| `projection` | 3 | `crates/asset-production-vibe/src/qualia_topology_ternary_and_twins/twin.rs:1067` | 3d |  |
| `action_receipt` | 9 | `crates/asset-production-vibe/src/qualia_topology_ternary_and_twins/twin.rs:1143` | - |  |
| `read_transition_clip` | 2 | `crates/asset-production-vibe/src/qualia_topology_ternary_and_twins/twin.rs:1246` | - |  |
| `warm_cinema_preset` | 1 | `crates/asset-production-vibe/src/radiance_color.rs:10` | - |  |
| `cool_teal_orange_preset` | 1 | `crates/asset-production-vibe/src/radiance_color.rs:21` | - |  |
| `monochrome_contrast_preset` | 1 | `crates/asset-production-vibe/src/radiance_color.rs:31` | - |  |
| `cyber_neon_preset` | 1 | `crates/asset-production-vibe/src/radiance_color.rs:38` | - |  |
| `parse_transfer` | 1 | `crates/asset-production-vibe/src/radiance_color.rs:45` | - |  |
| `impl AssetHost<'_>::radiance_color_op` | 3 | `crates/asset-production-vibe/src/radiance_color.rs:59` | - |  |
| `impl AssetHost<'_>::radiance_modify_mask` | 2 | `crates/asset-production-vibe/src/radiance_color.rs:75` | - |  |
| `impl AssetHost<'_>::radiance_apply_lut` | 2 | `crates/asset-production-vibe/src/radiance_color.rs:185` | - |  |
| `impl AssetHost<'_>::radiance_grade_color` | 2 | `crates/asset-production-vibe/src/radiance_color.rs:252` | - |  |
| `impl AssetHost<'_>::radiance_convert_transfer` | 2 | `crates/asset-production-vibe/src/radiance_color.rs:386` | - |  |
| `impl AssetHost<'_>::radiance_filter_kuwahara_anisotropic` | 2 | `crates/asset-production-vibe/src/radiance_compositor_gi/filters_cryptomatte.rs:10` | graph | 1. Anisotropic Kuwahara structure-tensor edge-preserving filter |
| `impl AssetHost<'_>::radiance_decode_cryptomatte_q42` | 2 | `crates/asset-production-vibe/src/radiance_compositor_gi/filters_cryptomatte.rs:234` | - | 2. Cryptomatte Q42 ID coverage matte extraction and isolated compositing |
| `impl AssetHost<'_>::radiance_vector_motion_blur` | 2 | `crates/asset-production-vibe/src/radiance_compositor_gi/filters_cryptomatte.rs:311` | - | 3. Vector motion blur line-integral convolution with Hann shutter window |
| `dispatch_gpu_sdfgi` | 2 | `crates/asset-production-vibe/src/radiance_compositor_gi/gpu_gi.rs:272` | - | Dispatch cascaded irradiance probes and GGX/HG froxel shading on GPU. |
| `dispatch_gpu_sdfgi_native` | 2 | `crates/asset-production-vibe/src/radiance_compositor_gi/gpu_gi.rs:291` | - |  |
| `block_on` | 1 | `crates/asset-production-vibe/src/radiance_compositor_gi/gpu_gi.rs:311` | - |  |
| `impl Wake for ThreadWake::wake` | 1 | `crates/asset-production-vibe/src/radiance_compositor_gi/gpu_gi.rs:314` | - |  |
| `cryptomatte_murmur3` | 1 | `crates/asset-production-vibe/src/radiance_compositor_gi/mod.rs:16` | - |  |
| `smoothstep` | 3 | `crates/asset-production-vibe/src/radiance_compositor_gi/mod.rs:55` | - |  |
| `impl AssetHost<'_>::radiance_compositor_gi_op` | 3 | `crates/asset-production-vibe/src/radiance_compositor_gi/mod.rs:69` | - |  |
| `create_test_host` | 3 | `crates/asset-production-vibe/src/radiance_compositor_gi/mod.rs:104` | - |  |
| `test_filter_kuwahara_anisotropic` | 0 | `crates/asset-production-vibe/src/radiance_compositor_gi/mod.rs:119` | - |  |
| `test_decode_cryptomatte_q42` | 0 | `crates/asset-production-vibe/src/radiance_compositor_gi/mod.rs:165` | - |  |
| `test_vector_motion_blur` | 0 | `crates/asset-production-vibe/src/radiance_compositor_gi/mod.rs:215` | - |  |
| `test_solve_sdfgi_froxel` | 0 | `crates/asset-production-vibe/src/radiance_compositor_gi/mod.rs:249` | numerics |  |
| `test_solve_sdfgi_froxel_backend_cpu` | 0 | `crates/asset-production-vibe/src/radiance_compositor_gi/mod.rs:298` | numerics |  |
| `test_solve_sdfgi_froxel_backend_gpu` | 0 | `crates/asset-production-vibe/src/radiance_compositor_gi/mod.rs:325` | numerics |  |
| `test_solve_sdfgi_froxel_unknown_backend` | 0 | `crates/asset-production-vibe/src/radiance_compositor_gi/mod.rs:373` | numerics |  |
| `test_solve_sdfgi_froxel_unknown_arg_fail_closed` | 0 | `crates/asset-production-vibe/src/radiance_compositor_gi/mod.rs:394` | numerics |  |
| `test_build_light_tree` | 0 | `crates/asset-production-vibe/src/radiance_compositor_gi/mod.rs:415` | - |  |
| `test_error_handling` | 0 | `crates/asset-production-vibe/src/radiance_compositor_gi/mod.rs:481` | - |  |
| `impl LightTreeMeasure::from_light` | 1 | `crates/asset-production-vibe/src/radiance_compositor_gi/sdfgi_light_tree.rs:43` | - |  |
| `impl LightTreeMeasure::merge` | 2 | `crates/asset-production-vibe/src/radiance_compositor_gi/sdfgi_light_tree.rs:54` | - |  |
| `impl LightTreeNode::measure` | 1 | `crates/asset-production-vibe/src/radiance_compositor_gi/sdfgi_light_tree.rs:157` | - |  |
| `impl LightTreeNode::node_and_leaf_count` | 1 | `crates/asset-production-vibe/src/radiance_compositor_gi/sdfgi_light_tree.rs:164` | graph |  |
| `build_bvh_recursive` | 2 | `crates/asset-production-vibe/src/radiance_compositor_gi/sdfgi_light_tree.rs:176` | - |  |
| `evaluate_tree_lighting` | 5 | `crates/asset-production-vibe/src/radiance_compositor_gi/sdfgi_light_tree.rs:227` | 3d, graph |  |
| `impl AssetHost<'_>::radiance_solve_sdfgi_froxel` | 2 | `crates/asset-production-vibe/src/radiance_compositor_gi/sdfgi_light_tree.rs:283` | numerics | 4. Cascaded SDFGI irradiance probes and 3D froxel atmospheric scattering |
| `impl AssetHost<'_>::radiance_build_light_tree` | 2 | `crates/asset-production-vibe/src/radiance_compositor_gi/sdfgi_light_tree.rs:538` | 3d | 5. Hierarchical light tree bounding-cone clustering and direct lighting preview |
| `impl AssetHost<'_>::develop_photo` | 2 | `crates/asset-production-vibe/src/radiance_photo/develop.rs:9` | - |  |
| `impl AssetHost<'_>::radiance_photo_op` | 3 | `crates/asset-production-vibe/src/radiance_photo/mod.rs:10` | - |  |
| `parse_dimensions` | 1 | `crates/asset-production-vibe/src/radiance_photo/mod.rs:20` | - |  |
| `store_u16be_as_u8` | 2 | `crates/asset-production-vibe/src/radiance_photo/mod.rs:27` | - |  |
| `decode_psd_channel` | 5 | `crates/asset-production-vibe/src/radiance_photo/mod.rs:38` | - |  |
| `decode_packbits` | 2 | `crates/asset-production-vibe/src/radiance_photo/mod.rs:94` | - |  |
| `srgb_to_linear_f32` | 1 | `crates/asset-production-vibe/src/radiance_photo/mod.rs:126` | numerics |  |
| `linear_to_srgb_f32` | 1 | `crates/asset-production-vibe/src/radiance_photo/mod.rs:136` | numerics |  |
| `create_test_host` | 3 | `crates/asset-production-vibe/src/radiance_photo/mod.rs:150` | - |  |
| `test_packbits_decode` | 0 | `crates/asset-production-vibe/src/radiance_photo/mod.rs:165` | - |  |
| `test_srgb_roundtrip` | 0 | `crates/asset-production-vibe/src/radiance_photo/mod.rs:174` | - |  |
| `test_psd_encode_import_roundtrip` | 0 | `crates/asset-production-vibe/src/radiance_photo/mod.rs:185` | - |  |
| `test_develop_photo_default_identity` | 0 | `crates/asset-production-vibe/src/radiance_photo/mod.rs:262` | - |  |
| `test_develop_photo_adjustments` | 0 | `crates/asset-production-vibe/src/radiance_photo/mod.rs:286` | - |  |
| `impl AssetHost<'_>::encode_psd` | 2 | `crates/asset-production-vibe/src/radiance_photo/psd_codec.rs:8` | - |  |
| `impl AssetHost<'_>::import_psd` | 2 | `crates/asset-production-vibe/src/radiance_photo/psd_codec.rs:193` | - |  |
| `impl AssetHost<'_>::store_rgba16` | 5 | `crates/asset-production-vibe/src/radiance_precision.rs:14` | - |  |
| `impl AssetHost<'_>::rgba16` | 2 | `crates/asset-production-vibe/src/radiance_precision.rs:25` | - |  |
| `impl AssetHost<'_>::encode_rgba16_png` | 2 | `crates/asset-production-vibe/src/radiance_precision.rs:29` | - |  |
| `impl AssetHost<'_>::grade_rgba16` | 2 | `crates/asset-production-vibe/src/radiance_precision.rs:58` | - |  |
| `impl AssetHost<'_>::transfer_rgba16` | 2 | `crates/asset-production-vibe/src/radiance_precision.rs:89` | - |  |
| `quantize` | 1 | `crates/asset-production-vibe/src/radiance_precision.rs:108` | - |  |
| `transfer_name` | 1 | `crates/asset-production-vibe/src/radiance_precision.rs:109` | - |  |
| `parse_transfer` | 1 | `crates/asset-production-vibe/src/radiance_precision.rs:110` | - |  |
| `bounded` | 5 | `crates/asset-production-vibe/src/radiance_precision.rs:111` | - |  |
| `grade_vector` | 5 | `crates/asset-production-vibe/src/radiance_precision.rs:112` | - |  |
| `declared_unsupported_png_profile_refuses_and_untagged_grade_requires_interpretation` | 0 | `crates/asset-production-vibe/src/radiance_precision.rs:123` | - |  |
| `imported_gradient_keeps_more_than_8bit_precision_through_grade_transfer_and_png_reload` | 0 | `crates/asset-production-vibe/src/radiance_precision.rs:146` | - |  |
| `impl AssetHost<'_>::develop_camera_raw_hdr` | 2 | `crates/asset-production-vibe/src/radiance_raw_cdl_trace.rs:8` | 3d | 128: `hypermedia.radiance.develop_camera_raw_hdr` |
| `impl AssetHost<'_>::grade_cdl_scopes` | 2 | `crates/asset-production-vibe/src/radiance_raw_cdl_trace.rs:124` | - | 129: `hypermedia.radiance.grade_cdl_scopes` |
| `impl AssetHost<'_>::trace_vector_contours` | 2 | `crates/asset-production-vibe/src/radiance_raw_cdl_trace.rs:264` | - | 130: `hypermedia.radiance.trace_vector_contours` |
| `host` | 2 | `crates/asset-production-vibe/src/radiance_raw_cdl_trace.rs:373` | - |  |
| `test_radiance_raw_hdr_nontrivial_pixel` | 0 | `crates/asset-production-vibe/src/radiance_raw_cdl_trace.rs:384` | 2d |  |
| `test_radiance_cdl_scopes_nontrivial_pixel` | 0 | `crates/asset-production-vibe/src/radiance_raw_cdl_trace.rs:414` | 2d |  |
| `test_radiance_raw_hdr_profile_refuses_outside_lattice` | 0 | `crates/asset-production-vibe/src/radiance_raw_cdl_trace.rs:445` | - |  |
| `test_radiance_cdl_scopes_profile_admit_and_charge` | 0 | `crates/asset-production-vibe/src/radiance_raw_cdl_trace.rs:476` | - |  |
| `impl AssetHost<'_>::raster` | 3 | `crates/asset-production-vibe/src/raster.rs:8` | - |  |
| `impl AssetHost<'_>::image` | 2 | `crates/asset-production-vibe/src/raster.rs:246` | - |  |
| `impl AssetHost<'_>::render` | 2 | `crates/asset-production-vibe/src/raster.rs:252` | - |  |
| `pixels` | 3 | `crates/asset-production-vibe/src/raster.rs:333` | - |  |
| `rgb_view` | 1 | `crates/asset-production-vibe/src/raster.rs:339` | - |  |
| `impl AssetHost<'_>::transcode_scientific_cae_bio_and_qudt` | 2 | `crates/asset-production-vibe/src/scientific_qudt_interchange.rs:10` | - |  |
| `impl AssetHost<'_>::compile_scene_focus_graph` | 2 | `crates/asset-production-vibe/src/semantic_metrology_and_curation/accessibility_focus_and_affordances.rs:17` | graph | #242 `qualia.accessibility.compile_scene_focus_graph` |
| `impl AssetHost<'_>::audit_affordance_equivalence` | 2 | `crates/asset-production-vibe/src/semantic_metrology_and_curation/accessibility_focus_and_affordances.rs:182` | - | #245 `qualia.accessibility.audit_affordance_equivalence` |
| `impl AssetHost<'_>::bind_timed_semantic_cues` | 2 | `crates/asset-production-vibe/src/semantic_metrology_and_curation/chronicle_cues_and_evidence.rs:21` | semantics | #247 `hypermedia.chronicle.bind_timed_semantic_cues` |
| `impl AssetHost<'_>::bind_evidence_fragments` | 2 | `crates/asset-production-vibe/src/semantic_metrology_and_curation/chronicle_cues_and_evidence.rs:176` | - | #248 `hypermedia.discourse.bind_evidence_fragments` |
| `impl AssetHost<'_>::plan_hmc_semantic_working_set` | 2 | `crates/asset-production-vibe/src/semantic_metrology_and_curation/hmc_working_set_and_anchors.rs:22` | semantics | #243 `qualia.container.plan_hmc_semantic_working_set` |
| `impl AssetHost<'_>::rebase_hmc_review_anchors` | 2 | `crates/asset-production-vibe/src/semantic_metrology_and_curation/hmc_working_set_and_anchors.rs:167` | - | #244 `qualia.provenance.rebase_hmc_review_anchors` |
| `tabular_handle` | 3 | `crates/asset-production-vibe/src/semantic_metrology_and_curation/mod.rs:22` | - |  |
| `wp40_specialist_morphisms_241_to_250_and_239_pass_acceptance_gates` | 0 | `crates/asset-production-vibe/src/semantic_metrology_and_curation/mod.rs:56` | - |  |
| `impl AssetHost<'_>::measure_semantic_sections` | 2 | `crates/asset-production-vibe/src/semantic_metrology_and_curation/section_metrology_and_lod.rs:16` | semantics | #241 `hypermedia.manifold.measure_semantic_sections` |
| `impl AssetHost<'_>::verify_semantic_lod_transition` | 2 | `crates/asset-production-vibe/src/semantic_metrology_and_curation/section_metrology_and_lod.rs:174` | semantics | #246 `hypermedia.manifold.verify_semantic_lod_transition` |
| `append_box_to_studio_mesh` | 3 | `crates/asset-production-vibe/src/semantic_metrology_and_curation/viewpoints_and_clip_retargeting.rs:40` | computational geometry |  |
| `load_studio_mesh_from_arg` | 2 | `crates/asset-production-vibe/src/semantic_metrology_and_curation/viewpoints_and_clip_retargeting.rs:76` | computational geometry |  |
| `select_nbv_rig_mode` | 2 | `crates/asset-production-vibe/src/semantic_metrology_and_curation/viewpoints_and_clip_retargeting.rs:108` | computational geometry |  |
| `build_surface_samples` | 2 | `crates/asset-production-vibe/src/semantic_metrology_and_curation/viewpoints_and_clip_retargeting.rs:157` | computational geometry |  |
| `generate_candidate_viewpoints` | 4 | `crates/asset-production-vibe/src/semantic_metrology_and_curation/viewpoints_and_clip_retargeting.rs:214` | - |  |
| `plan_submodular_nbv` | 4 | `crates/asset-production-vibe/src/semantic_metrology_and_curation/viewpoints_and_clip_retargeting.rs:257` | computational geometry |  |
| `impl AssetHost<'_>::plan_semantic_viewpoints` | 2 | `crates/asset-production-vibe/src/semantic_metrology_and_curation/viewpoints_and_clip_retargeting.rs:346` | semantics | #249 `hypermedia.radiance.plan_semantic_viewpoints` |
| `impl AssetHost<'_>::retarget_semantic_clip` | 2 | `crates/asset-production-vibe/src/semantic_metrology_and_curation/viewpoints_and_clip_retargeting.rs:538` | semantics | #250 `hypermedia.kinetics.retarget_semantic_clip` |
| `make_host` | 2 | `crates/asset-production-vibe/src/semantic_metrology_and_curation/viewpoints_and_clip_retargeting.rs:660` | - |  |
| `nbv_auto_selects_ground_overhang_vs_full_sphere_and_has_monotone_submodular_gains` | 0 | `crates/asset-production-vibe/src/semantic_metrology_and_curation/viewpoints_and_clip_retargeting.rs:671` | - |  |
| `impl AssetHost<'_>::sound` | 3 | `crates/asset-production-vibe/src/sound.rs:4` | - |  |
| `impl AssetHost<'_>::resolve_qac_bytes` | 2 | `crates/asset-production-vibe/src/sound.rs:152` | - |  |
| `qac_stft_fft_size` | 1 | `crates/asset-production-vibe/src/sound.rs:171` | numerics |  |
| `deterministic_hoa_angles` | 2 | `crates/asset-production-vibe/src/sound.rs:186` | - |  |
| `extract_audio_energy_and_modals` | 5 | `crates/asset-production-vibe/src/sound.rs:204` | numerics |  |
| `produce_qac_v1_from_pcm` | 5 | `crates/asset-production-vibe/src/sound.rs:295` | - |  |
| `verify_qac_chunk_samples` | 5 | `crates/asset-production-vibe/src/sound.rs:418` | - |  |
| `inspect_and_verify_qac_v1_bytes` | 1 | `crates/asset-production-vibe/src/sound.rs:510` | - |  |
| `host` | 2 | `crates/asset-production-vibe/src/sound.rs:715` | - |  |
| `compile_green_dipole` | 1 | `crates/asset-production-vibe/src/sound.rs:725` | - |  |
| `audio_peak` | 2 | `crates/asset-production-vibe/src/sound.rs:760` | - |  |
| `test_acoustics_bus_loudness_emf_sonic_objects` | 0 | `crates/asset-production-vibe/src/sound.rs:768` | - |  |
| `impl AssetHost<'_>::filter_gpu_vbd_contact_and_seam_links` | 2 | `crates/asset-production-vibe/src/studio_solver_and_format_ops.rs:21` | - |  |
| `impl AssetHost<'_>::roundtrip_psd_smart_filters_and_multi_app_brushes` | 2 | `crates/asset-production-vibe/src/studio_solver_and_format_ops.rs:30` | - |  |
| `impl AssetHost<'_>::segment_slic_grabcut_sky_and_roto_matte` | 2 | `crates/asset-production-vibe/src/studio_solver_and_format_ops.rs:39` | - |  |
| `impl AssetHost<'_>::ingest_office_smartart_xlsb_ods_and_formcalc` | 2 | `crates/asset-production-vibe/src/studio_solver_and_format_ops.rs:48` | - |  |
| `impl AssetHost<'_>::solve_explicit_dynamic_fem_and_buckling` | 2 | `crates/asset-production-vibe/src/studio_solver_and_format_ops.rs:89` | numerics |  |
| `impl AssetHost<'_>::compute_rolling_ball_concave_hull_and_offset` | 2 | `crates/asset-production-vibe/src/studio_solver_and_format_ops.rs:115` | - |  |
| `impl AssetHost<'_>::erode_multires_rivers_and_ce_droplets` | 2 | `crates/asset-production-vibe/src/studio_solver_and_format_ops.rs:124` | - |  |
| `impl AssetHost<'_>::reconcile_landed_cost_retainage_and_web_gis` | 2 | `crates/asset-production-vibe/src/studio_solver_and_format_ops.rs:133` | - |  |
| `impl AssetHost<'_>::optimize_csi_privshield_and_bvp` | 2 | `crates/asset-production-vibe/src/studio_solver_and_format_ops.rs:142` | - |  |
| `impl AssetHost<'_>::interchange_aaf_omf_mxf_and_yin_midi` | 2 | `crates/asset-production-vibe/src/studio_solver_and_format_ops.rs:151` | - |  |
| `evaluate` | 3 | `crates/asset-production-vibe/src/studio_solver_and_format_ops/contact.rs:24` | - |  |
| `extract_seam_links` | 2 | `crates/asset-production-vibe/src/studio_solver_and_format_ops/contact.rs:35` | - |  |
| `valid_iri` | 1 | `crates/asset-production-vibe/src/studio_solver_and_format_ops/contact.rs:165` | semantics |  |
| `boundary_edges` | 2 | `crates/asset-production-vibe/src/studio_solver_and_format_ops/contact.rs:170` | - |  |
| `validate_area` | 2 | `crates/asset-production-vibe/src/studio_solver_and_format_ops/contact.rs:180` | - |  |
| `ordered_vertices` | 2 | `crates/asset-production-vibe/src/studio_solver_and_format_ops/contact.rs:191` | - |  |
| `oriented_boundary` | 3 | `crates/asset-production-vibe/src/studio_solver_and_format_ops/contact.rs:200` | - |  |
| `distance` | 2 | `crates/asset-production-vibe/src/studio_solver_and_format_ops/contact.rs:212` | - |  |
| `mesh_iri` | 2 | `crates/asset-production-vibe/src/studio_solver_and_format_ops/contact.rs:216` | computational geometry, semantics |  |
| `vertex_iri` | 2 | `crates/asset-production-vibe/src/studio_solver_and_format_ops/contact.rs:225` | 3d, semantics |  |
| `anchor` | 6 | `crates/asset-production-vibe/src/studio_solver_and_format_ops/contact.rs:227` | - |  |
| `add_edge` | 3 | `crates/asset-production-vibe/src/studio_solver_and_format_ops/contact.rs:246` | graph |  |
| `relation` | 3 | `crates/asset-production-vibe/src/studio_solver_and_format_ops/contact.rs:251` | - |  |
| `seal_receipt` | 3 | `crates/asset-production-vibe/src/studio_solver_and_format_ops/contact.rs:255` | - |  |
| `admit` | 2 | `crates/asset-production-vibe/src/studio_solver_and_format_ops/contact.rs:291` | - |  |
| `seals_authored_stitches_on_drape_boundary_and_binds_receipt_to_gtop` | 0 | `crates/asset-production-vibe/src/studio_solver_and_format_ops/contact.rs:303` | - |  |
| `spatial_filter` | 2 | `crates/asset-production-vibe/src/studio_solver_and_format_ops/contact/gpu.rs:25` | - |  |
| `frame_positions` | 3 | `crates/asset-production-vibe/src/studio_solver_and_format_ops/contact/gpu.rs:184` | computational geometry |  |
| `validate_positions` | 1 | `crates/asset-production-vibe/src/studio_solver_and_format_ops/contact/gpu.rs:212` | - |  |
| `filter_error` | 1 | `crates/asset-production-vibe/src/studio_solver_and_format_ops/contact/gpu.rs:223` | - |  |
| `evaluate` | 3 | `crates/asset-production-vibe/src/studio_solver_and_format_ops/cooperative.rs:11` | - |  |
| `landed_cost` | 2 | `crates/asset-production-vibe/src/studio_solver_and_format_ops/cooperative.rs:25` | - |  |
| `account` | 1 | `crates/asset-production-vibe/src/studio_solver_and_format_ops/cooperative.rs:124` | - |  |
| `unsigned` | 1 | `crates/asset-production-vibe/src/studio_solver_and_format_ops/cooperative.rs:132` | - |  |
| `basis_points` | 1 | `crates/asset-production-vibe/src/studio_solver_and_format_ops/cooperative.rs:140` | - |  |
| `evaluate` | 3 | `crates/asset-production-vibe/src/studio_solver_and_format_ops/fem.rs:21` | - |  |
| `explicit_truss` | 2 | `crates/asset-production-vibe/src/studio_solver_and_format_ops/fem.rs:29` | - |  |
| `lanes` | 3 | `crates/asset-production-vibe/src/studio_solver_and_format_ops/fem.rs:172` | - |  |
| `matvec` | 2 | `crates/asset-production-vibe/src/studio_solver_and_format_ops/fem.rs:179` | numerics |  |
| `energy` | 4 | `crates/asset-production-vibe/src/studio_solver_and_format_ops/fem.rs:183` | physics |  |
| `buckling_inertia` | 2 | `crates/asset-production-vibe/src/studio_solver_and_format_ops/fem.rs:189` | - |  |
| `symmetric_positive` | 3 | `crates/asset-production-vibe/src/studio_solver_and_format_ops/fem.rs:242` | - |  |
| `generalized_modes` | 6 | `crates/asset-production-vibe/src/studio_solver_and_format_ops/fem.rs:272` | - | Dense generalized modes for SPD pencils by Cholesky congruence and native |
| `host` | 2 | `crates/asset-production-vibe/src/studio_solver_and_format_ops/fem.rs:346` | - |  |
| `row` | 1 | `crates/asset-production-vibe/src/studio_solver_and_format_ops/fem.rs:350` | - |  |
| `planar_axial_mode_preserves_energy_and_static_supports` | 0 | `crates/asset-production-vibe/src/studio_solver_and_format_ops/fem.rs:355` | - |  |
| `shifted_native_inertia_counts_and_validates_generalized_modes` | 0 | `crates/asset-production-vibe/src/studio_solver_and_format_ops/fem.rs:378` | - |  |
| `evaluate` | 3 | `crates/asset-production-vibe/src/studio_solver_and_format_ops/hydrology.rs:20` | - |  |
| `seal_terrain_plane` | 2 | `crates/asset-production-vibe/src/studio_solver_and_format_ops/hydrology.rs:30` | - |  |
| `impl Grid::parse` | 2 | `crates/asset-production-vibe/src/studio_solver_and_format_ops/hydrology.rs:71` | - |  |
| `impl Grid::len` | 1 | `crates/asset-production-vibe/src/studio_solver_and_format_ops/hydrology.rs:83` | - |  |
| `impl Grid::scale_down` | 1 | `crates/asset-production-vibe/src/studio_solver_and_format_ops/hydrology.rs:87` | - |  |
| `raster` | 4 | `crates/asset-production-vibe/src/studio_solver_and_format_ops/hydrology.rs:95` | - |  |
| `parameter` | 4 | `crates/asset-production-vibe/src/studio_solver_and_format_ops/hydrology.rs:126` | - |  |
| `maps` | 3 | `crates/asset-production-vibe/src/studio_solver_and_format_ops/hydrology.rs:134` | - |  |
| `gaussian_reduce` | 2 | `crates/asset-production-vibe/src/studio_solver_and_format_ops/hydrology.rs:165` | - |  |
| `expand` | 3 | `crates/asset-production-vibe/src/studio_solver_and_format_ops/hydrology.rs:185` | - |  |
| `drainage` | 4 | `crates/asset-production-vibe/src/studio_solver_and_format_ops/hydrology.rs:210` | - |  |
| `rivers` | 2 | `crates/asset-production-vibe/src/studio_solver_and_format_ops/hydrology.rs:240` | - |  |
| `blend_delta` | 6 | `crates/asset-production-vibe/src/studio_solver_and_format_ops/hydrology.rs:341` | - |  |
| `positive_count` | 4 | `crates/asset-production-vibe/src/studio_solver_and_format_ops/hydrology.rs:365` | - |  |
| `droplets` | 2 | `crates/asset-production-vibe/src/studio_solver_and_format_ops/hydrology.rs:376` | - |  |
| `mask_geometry` | 3 | `crates/asset-production-vibe/src/studio_solver_and_format_ops/hydrology.rs:433` | computational geometry |  |
| `pixel_surface` | 3 | `crates/asset-production-vibe/src/studio_solver_and_format_ops/hydrology.rs:526` | computational geometry, 2d |  |
| `evaluate` | 3 | `crates/asset-production-vibe/src/studio_solver_and_format_ops/image_masks.rs:19` | - |  |
| `impl Grid::for_lattice` | 1 | `crates/asset-production-vibe/src/studio_solver_and_format_ops/image_masks.rs:34` | - |  |
| `impl Grid::len` | 1 | `crates/asset-production-vibe/src/studio_solver_and_format_ops/image_masks.rs:46` | - |  |
| `impl Grid::axes` | 1 | `crates/asset-production-vibe/src/studio_solver_and_format_ops/image_masks.rs:49` | - |  |
| `lattice` | 2 | `crates/asset-production-vibe/src/studio_solver_and_format_ops/image_masks.rs:54` | - |  |
| `scalar` | 4 | `crates/asset-production-vibe/src/studio_solver_and_format_ops/image_masks.rs:61` | - |  |
| `count` | 4 | `crates/asset-production-vibe/src/studio_solver_and_format_ops/image_masks.rs:69` | - |  |
| `sample_len` | 1 | `crates/asset-production-vibe/src/studio_solver_and_format_ops/image_masks.rs:81` | - |  |
| `half_to_f32` | 1 | `crates/asset-production-vibe/src/studio_solver_and_format_ops/image_masks.rs:89` | - |  |
| `sample` | 2 | `crates/asset-production-vibe/src/studio_solver_and_format_ops/image_masks.rs:100` | - |  |
| `colour` | 2 | `crates/asset-production-vibe/src/studio_solver_and_format_ops/image_masks.rs:113` | - |  |
| `linear_rgb` | 4 | `crates/asset-production-vibe/src/studio_solver_and_format_ops/image_masks.rs:129` | numerics |  |
| `field` | 3 | `crates/asset-production-vibe/src/studio_solver_and_format_ops/image_masks.rs:147` | - |  |
| `superpixels` | 2 | `crates/asset-production-vibe/src/studio_solver_and_format_ops/image_masks.rs:156` | - |  |
| `impl Centre::distance` | 5 | `crates/asset-production-vibe/src/studio_solver_and_format_ops/image_masks.rs:221` | - |  |
| `difference` | 2 | `crates/asset-production-vibe/src/studio_solver_and_format_ops/image_masks.rs:227` | - |  |
| `near_gradient` | 4 | `crates/asset-production-vibe/src/studio_solver_and_format_ops/image_masks.rs:231` | - |  |
| `slic` | 5 | `crates/asset-production-vibe/src/studio_solver_and_format_ops/image_masks.rs:239` | - |  |
| `connected_labels` | 3 | `crates/asset-production-vibe/src/studio_solver_and_format_ops/image_masks.rs:341` | - |  |
| `impl Rect::expand` | 3 | `crates/asset-production-vibe/src/studio_solver_and_format_ops/image_masks.rs:399` | - |  |
| `impl Rect::pixels` | 1 | `crates/asset-production-vibe/src/studio_solver_and_format_ops/image_masks.rs:407` | - |  |
| `impl Rect::prefix_cells` | 1 | `crates/asset-production-vibe/src/studio_solver_and_format_ops/image_masks.rs:410` | - |  |
| `impl Integral<N>::new` | 2 | `crates/asset-production-vibe/src/studio_solver_and_format_ops/image_masks.rs:422` | 2d |  |
| `impl Integral<N>::mean` | 2 | `crates/asset-production-vibe/src/studio_solver_and_format_ops/image_masks.rs:443` | 2d |  |
| `coverage` | 3 | `crates/asset-production-vibe/src/studio_solver_and_format_ops/image_masks.rs:456` | - |  |
| `guided_filter` | 2 | `crates/asset-production-vibe/src/studio_solver_and_format_ops/image_masks.rs:487` | - |  |
| `evaluate` | 3 | `crates/asset-production-vibe/src/studio_solver_and_format_ops/office.rs:16` | - |  |
| `resource` | 2 | `crates/asset-production-vibe/src/studio_solver_and_format_ops/office.rs:26` | - |  |
| `u16_at` | 2 | `crates/asset-production-vibe/src/studio_solver_and_format_ops/office.rs:38` | - |  |
| `u32_at` | 2 | `crates/asset-production-vibe/src/studio_solver_and_format_ops/office.rs:44` | - |  |
| `stored_member` | 2 | `crates/asset-production-vibe/src/studio_solver_and_format_ops/office.rs:50` | - |  |
| `xml` | 1 | `crates/asset-production-vibe/src/studio_solver_and_format_ops/office.rs:111` | - |  |
| `attr` | 2 | `crates/asset-production-vibe/src/studio_solver_and_format_ops/office.rs:158` | graph |  |
| `children` | 2 | `crates/asset-production-vibe/src/studio_solver_and_format_ops/office.rs:162` | graph |  |
| `repeat` | 2 | `crates/asset-production-vibe/src/studio_solver_and_format_ops/office.rs:169` | graph |  |
| `finite` | 1 | `crates/asset-production-vibe/src/studio_solver_and_format_ops/office.rs:177` | - |  |
| `bounded_text` | 1 | `crates/asset-production-vibe/src/studio_solver_and_format_ops/office.rs:182` | - |  |
| `odf_value` | 1 | `crates/asset-production-vibe/src/studio_solver_and_format_ops/office.rs:189` | - |  |
| `ods` | 2 | `crates/asset-production-vibe/src/studio_solver_and_format_ops/office.rs:223` | - |  |
| `collect_odf_rows` | 2 | `crates/asset-production-vibe/src/studio_solver_and_format_ops/office.rs:319` | graph |  |
| `next_biff` | 1 | `crates/asset-production-vibe/src/studio_solver_and_format_ops/office.rs:333` | - |  |
| `biff_string` | 1 | `crates/asset-production-vibe/src/studio_solver_and_format_ops/office.rs:362` | - |  |
| `biff_sst` | 1 | `crates/asset-production-vibe/src/studio_solver_and_format_ops/office.rs:372` | - |  |
| `biff_cell` | 3 | `crates/asset-production-vibe/src/studio_solver_and_format_ops/office.rs:396` | - |  |
| `biff_row_spans` | 2 | `crates/asset-production-vibe/src/studio_solver_and_format_ops/office.rs:429` | - |  |
| `xlsb` | 2 | `crates/asset-production-vibe/src/studio_solver_and_format_ops/office.rs:448` | - |  |
| `drawingml` | 2 | `crates/asset-production-vibe/src/studio_solver_and_format_ops/office.rs:549` | - |  |
| `sparkline` | 2 | `crates/asset-production-vibe/src/studio_solver_and_format_ops/office.rs:635` | - |  |
| `evaluate` | 3 | `crates/asset-production-vibe/src/studio_solver_and_format_ops/psd.rs:14` | - |  |
| `resource` | 2 | `crates/asset-production-vibe/src/studio_solver_and_format_ops/psd.rs:24` | - |  |
| `impl Cursor<'a>::take` | 2 | `crates/asset-production-vibe/src/studio_solver_and_format_ops/psd.rs:43` | - |  |
| `impl Cursor<'a>::scope` | 2 | `crates/asset-production-vibe/src/studio_solver_and_format_ops/psd.rs:52` | - |  |
| `impl Cursor<'a>::u8` | 1 | `crates/asset-production-vibe/src/studio_solver_and_format_ops/psd.rs:58` | - |  |
| `impl Cursor<'a>::u16` | 1 | `crates/asset-production-vibe/src/studio_solver_and_format_ops/psd.rs:62` | - |  |
| `impl Cursor<'a>::i32` | 1 | `crates/asset-production-vibe/src/studio_solver_and_format_ops/psd.rs:66` | - |  |
| `impl Cursor<'a>::len` | 2 | `crates/asset-production-vibe/src/studio_solver_and_format_ops/psd.rs:70` | - |  |
| `impl Cursor<'a>::sized` | 2 | `crates/asset-production-vibe/src/studio_solver_and_format_ops/psd.rs:79` | - |  |
| `impl Cursor<'a>::padding` | 2 | `crates/asset-production-vibe/src/studio_solver_and_format_ops/psd.rs:84` | - |  |
| `impl Inspection<'a>::add_block` | 2 | `crates/asset-production-vibe/src/studio_solver_and_format_ops/psd.rs:115` | - |  |
| `resource_blocks` | 2 | `crates/asset-production-vibe/src/studio_solver_and_format_ops/psd.rs:124` | - |  |
| `tagged_blocks` | 5 | `crates/asset-production-vibe/src/studio_solver_and_format_ops/psd.rs:147` | - |  |
| `parse_layers` | 4 | `crates/asset-production-vibe/src/studio_solver_and_format_ops/psd.rs:192` | - |  |
| `parse_document` | 1 | `crates/asset-production-vibe/src/studio_solver_and_format_ops/psd.rs:252` | - |  |
| `hex` | 1 | `crates/asset-production-vibe/src/studio_solver_and_format_ops/psd.rs:287` | - |  |
| `fourcc` | 1 | `crates/asset-production-vibe/src/studio_solver_and_format_ops/psd.rs:296` | - |  |
| `block_metadata` | 2 | `crates/asset-production-vibe/src/studio_solver_and_format_ops/psd.rs:304` | - |  |
| `inspect` | 3 | `crates/asset-production-vibe/src/studio_solver_and_format_ops/psd.rs:340` | - |  |
| `extract` | 2 | `crates/asset-production-vibe/src/studio_solver_and_format_ops/psd.rs:368` | - |  |
| `admit_brush_file` | 1 | `crates/asset-production-vibe/src/studio_solver_and_format_ops/psd.rs:383` | - |  |
| `import_abr` | 2 | `crates/asset-production-vibe/src/studio_solver_and_format_ops/psd.rs:436` | - |  |
| `evaluate` | 3 | `crates/asset-production-vibe/src/studio_solver_and_format_ops/rf.rs:13` | - |  |
| `point` | 1 | `crates/asset-production-vibe/src/studio_solver_and_format_ops/rf.rs:85` | - |  |
| `difference` | 2 | `crates/asset-production-vibe/src/studio_solver_and_format_ops/rf.rs:93` | - |  |
| `length` | 1 | `crates/asset-production-vibe/src/studio_solver_and_format_ops/rf.rs:97` | - |  |
| `dot` | 2 | `crates/asset-production-vibe/src/studio_solver_and_format_ops/rf.rs:101` | - |  |
| `word` | 1 | `crates/asset-production-vibe/src/studio_solver_and_format_ops/rf.rs:105` | - |  |
| `evaluate` | 3 | `crates/asset-production-vibe/src/studio_solver_and_format_ops/timeline.rs:18` | - |  |
| `yin_midi` | 2 | `crates/asset-production-vibe/src/studio_solver_and_format_ops/timeline.rs:36` | - |  |
| `audio_shape` | 6 | `crates/asset-production-vibe/src/studio_solver_and_format_ops/timeline.rs:110` | - |  |
| `audio_metadata` | 3 | `crates/asset-production-vibe/src/studio_solver_and_format_ops/timeline.rs:123` | - |  |
| `wave_bytes` | 2 | `crates/asset-production-vibe/src/studio_solver_and_format_ops/timeline.rs:137` | - |  |
| `wave_info` | 2 | `crates/asset-production-vibe/src/studio_solver_and_format_ops/timeline.rs:145` | - |  |
| `word32` | 1 | `crates/asset-production-vibe/src/studio_solver_and_format_ops/timeline.rs:192` | - |  |
| `read_channel` | 5 | `crates/asset-production-vibe/src/studio_solver_and_format_ops/timeline.rs:196` | - |  |
| `smf` | 3 | `crates/asset-production-vibe/src/studio_solver_and_format_ops/timeline.rs:217` | - |  |
| `delta` | 2 | `crates/asset-production-vibe/src/studio_solver_and_format_ops/timeline.rs:243` | - |  |
| `append_track` | 2 | `crates/asset-production-vibe/src/studio_solver_and_format_ops/timeline.rs:257` | - |  |
| `inspect_mxf` | 2 | `crates/asset-production-vibe/src/studio_solver_and_format_ops/timeline.rs:265` | - |  |
| `evaluate` | 3 | `crates/asset-production-vibe/src/studio_solver_and_format_ops/vector.rs:14` | - |  |
| `profiles` | 2 | `crates/asset-production-vibe/src/studio_solver_and_format_ops/vector.rs:22` | - |  |
| `admitted_path` | 2 | `crates/asset-production-vibe/src/studio_solver_and_format_ops/vector.rs:49` | - |  |
| `signed_metrics` | 2 | `crates/asset-production-vibe/src/studio_solver_and_format_ops/vector.rs:63` | - |  |
| `moments` | 1 | `crates/asset-production-vibe/src/studio_solver_and_format_ops/vector.rs:92` | - |  |
| `coefficients` | 1 | `crates/asset-production-vibe/src/studio_solver_and_format_ops/vector.rs:164` | - |  |
| `offsets` | 2 | `crates/asset-production-vibe/src/studio_solver_and_format_ops/vector.rs:173` | - |  |
| `impl AssetHost<'_>::compile_bsdf_graph` | 2 | `crates/asset-production-vibe/src/surface_bsdf_uv/bsdf_procedural.rs:14` | graph |  |
| `impl AssetHost<'_>::sample_procedural_field` | 2 | `crates/asset-production-vibe/src/surface_bsdf_uv/bsdf_procedural.rs:330` | - |  |
| `hash2d` | 3 | `crates/asset-production-vibe/src/surface_bsdf_uv/bsdf_procedural.rs:387` | - |  |
| `blackbody_rgb` | 1 | `crates/asset-production-vibe/src/surface_bsdf_uv/bsdf_procedural.rs:401` | - |  |
| `wavelength_to_srgb` | 1 | `crates/asset-production-vibe/src/surface_bsdf_uv/bsdf_procedural.rs:428` | - |  |
| `g` | 4 | `crates/asset-production-vibe/src/surface_bsdf_uv/bsdf_procedural.rs:430` | - |  |
| `srgb_curve` | 1 | `crates/asset-production-vibe/src/surface_bsdf_uv/bsdf_procedural.rs:449` | - |  |
| `v_sub` | 2 | `crates/asset-production-vibe/src/surface_bsdf_uv/mod.rs:20` | - |  |
| `v_dot` | 2 | `crates/asset-production-vibe/src/surface_bsdf_uv/mod.rs:25` | - |  |
| `v_cross` | 2 | `crates/asset-production-vibe/src/surface_bsdf_uv/mod.rs:30` | - |  |
| `v_len` | 1 | `crates/asset-production-vibe/src/surface_bsdf_uv/mod.rs:39` | - |  |
| `v_norm` | 1 | `crates/asset-production-vibe/src/surface_bsdf_uv/mod.rs:44` | - |  |
| `compute_smooth_vertex_normals` | 1 | `crates/asset-production-vibe/src/surface_bsdf_uv/mod.rs:54` | computational geometry, 3d | Compute smooth area-weighted per-vertex unit normals for a 3D mesh. |
| `build_rest_tris` | 1 | `crates/asset-production-vibe/src/surface_bsdf_uv/mod.rs:88` | computational geometry |  |
| `eval_tri_sd` | 2 | `crates/asset-production-vibe/src/surface_bsdf_uv/mod.rs:137` | - |  |
| `parse_vertex_uvs` | 3 | `crates/asset-production-vibe/src/surface_bsdf_uv/mod.rs:163` | computational geometry, 3d | Vertex-aligned UVs from a list, unwrap record, or named profile (island outline |
| `uv_island_hull` | 1 | `crates/asset-production-vibe/src/surface_bsdf_uv/mod.rs:202` | - | Monotone-chain hull of a SLIM UV island. Sorted, so iteration is produce-safe. |
| `cross` | 3 | `crates/asset-production-vibe/src/surface_bsdf_uv/mod.rs:223` | - |  |
| `rasterize_uv_chart` | 4 | `crates/asset-production-vibe/src/surface_bsdf_uv/mod.rs:251` | 2d | Rasterize UV triangles into a still map so a non-trivial island pixel is observable. |
| `seal_mesh_10d_with_slim_uvs` | 3 | `crates/asset-production-vibe/src/surface_bsdf_uv/mod.rs:310` | computational geometry | Seal SLIM TEXCOORD_0 into a QualiaDB `.10d` so unwrap feeds `compile_10d_pbr`. |
| `impl AssetHost<'_>::surface_bsdf_uv_op` | 3 | `crates/asset-production-vibe/src/surface_bsdf_uv/mod.rs:340` | - | Categorical operations dispatch for surface BSDF, UV, and procedural field synthesis. |
| `make_test_host` | 3 | `crates/asset-production-vibe/src/surface_bsdf_uv/mod.rs:373` | - |  |
| `store_quad_mesh` | 1 | `crates/asset-production-vibe/src/surface_bsdf_uv/mod.rs:387` | computational geometry |  |
| `store_tetrahedron_mesh` | 1 | `crates/asset-production-vibe/src/surface_bsdf_uv/mod.rs:410` | computational geometry |  |
| `test_unwrap_slim_planar_quad` | 0 | `crates/asset-production-vibe/src/surface_bsdf_uv/mod.rs:440` | - |  |
| `test_unwrap_slim_mode_slim_default_and_atlas` | 0 | `crates/asset-production-vibe/src/surface_bsdf_uv/mod.rs:482` | - |  |
| `slim_preserves_imported_normals_and_material_and_rebuilds_tangents` | 0 | `crates/asset-production-vibe/src/surface_bsdf_uv/mod.rs:553` | - |  |
| `test_compute_mikktspace_tetrahedron` | 0 | `crates/asset-production-vibe/src/surface_bsdf_uv/mod.rs:585` | - |  |
| `atlas_returns_split_mesh_and_vertex_remap_for_seam` | 0 | `crates/asset-production-vibe/src/surface_bsdf_uv/mod.rs:633` | computational geometry, 3d |  |
| `atlas_preserves_imported_frames_material_ranges_and_tangent_basis` | 0 | `crates/asset-production-vibe/src/surface_bsdf_uv/mod.rs:659` | - |  |
| `test_compile_bsdf_graph_all_closures` | 0 | `crates/asset-production-vibe/src/surface_bsdf_uv/mod.rs:690` | graph |  |
| `test_sample_procedural_field_all_bases` | 0 | `crates/asset-production-vibe/src/surface_bsdf_uv/mod.rs:745` | - |  |
| `still_has_nontrivial_pixel` | 2 | `crates/asset-production-vibe/src/surface_bsdf_uv/mod.rs:770` | 2d |  |
| `test_unwrap_slim_uv_island_10d_roundtrip` | 0 | `crates/asset-production-vibe/src/surface_bsdf_uv/mod.rs:775` | - |  |
| `test_bsdf_and_brush_nontrivial_preview_pixels` | 0 | `crates/asset-production-vibe/src/surface_bsdf_uv/mod.rs:869` | - |  |
| `test_compile_bsdf_graph_ior_affects_preview` | 0 | `crates/asset-production-vibe/src/surface_bsdf_uv/mod.rs:910` | graph |  |
| `compute_normalized_mesh` | 1 | `crates/asset-production-vibe/src/surface_bsdf_uv/slim_mikktspace.rs:26` | computational geometry |  |
| `point3_sub` | 2 | `crates/asset-production-vibe/src/surface_bsdf_uv/slim_mikktspace.rs:82` | - |  |
| `point3_cross` | 2 | `crates/asset-production-vibe/src/surface_bsdf_uv/slim_mikktspace.rs:87` | - |  |
| `point3_dot` | 2 | `crates/asset-production-vibe/src/surface_bsdf_uv/slim_mikktspace.rs:96` | - |  |
| `normalized_face_normal` | 2 | `crates/asset-production-vibe/src/surface_bsdf_uv/slim_mikktspace.rs:100` | 3d |  |
| `visibility_direction_bin` | 1 | `crates/asset-production-vibe/src/surface_bsdf_uv/slim_mikktspace.rs:114` | - |  |
| `is_subset_simple_disk` | 2 | `crates/asset-production-vibe/src/surface_bsdf_uv/slim_mikktspace.rs:131` | graph | Checks whether a subset of triangle indices forms a single valid topological disk |
| `auto_segment_chart_seams` | 3 | `crates/asset-production-vibe/src/surface_bsdf_uv/slim_mikktspace.rs:214` | computational geometry | Automatically partitions an orientable manifold mesh into dihedral/visibility disk charts |
| `refine_chart_lscm_slim` | 7 | `crates/asset-production-vibe/src/surface_bsdf_uv/slim_mikktspace.rs:387` | - | Refines a single packed atlas chart in-place with conformal LSCM alignment + |
| `impl AssetHost<'_>::unwrap_slim` | 2 | `crates/asset-production-vibe/src/surface_bsdf_uv/slim_mikktspace.rs:617` | - |  |
| `impl AssetHost<'_>::unwrap_slim_parameterize` | 2 | `crates/asset-production-vibe/src/surface_bsdf_uv/slim_mikktspace.rs:645` | - |  |
| `impl AssetHost<'_>::unwrap_atlas_parameterize` | 2 | `crates/asset-production-vibe/src/surface_bsdf_uv/slim_mikktspace.rs:987` | - |  |
| `impl AssetHost<'_>::unwrap_box_parameterize` | 2 | `crates/asset-production-vibe/src/surface_bsdf_uv/slim_mikktspace.rs:1293` | 3d | World-scale 6-plane box-planar UV projection (`mode = "box"`). |
| `impl AssetHost<'_>::compute_mikktspace` | 2 | `crates/asset-production-vibe/src/surface_bsdf_uv/slim_mikktspace.rs:1530` | - |  |
| `make_host` | 2 | `crates/asset-production-vibe/src/surface_bsdf_uv/slim_mikktspace.rs:1666` | - |  |
| `sub_metre_bevel_box_auto_seams_to_4096_atlas_without_degenerate_uvs` | 0 | `crates/asset-production-vibe/src/surface_bsdf_uv/slim_mikktspace.rs:1677` | - |  |
| `test_unwrap_box_world_scale_uniform_density_and_zero_flips` | 0 | `crates/asset-production-vibe/src/surface_bsdf_uv/slim_mikktspace.rs:1754` | - |  |
| `opt_str` | 3 | `crates/asset-production-vibe/src/surface_pbr_brush.rs:5` | - |  |
| `impl AssetHost<'_>::bake_pbr_materialx` | 2 | `crates/asset-production-vibe/src/surface_pbr_brush.rs:15` | - | 126: `hypermedia.surface.bake_pbr_materialx` |
| `impl AssetHost<'_>::expand_procedural_brush` | 2 | `crates/asset-production-vibe/src/surface_pbr_brush.rs:186` | - | 127: `hypermedia.surface.expand_procedural_brush` |
| `to_pbr_mesh` | 1 | `crates/asset-production-vibe/src/surface_procedural_and_bake/cage_bake_and_pad.rs:16` | computational geometry |  |
| `raster_to_rgba8` | 1 | `crates/asset-production-vibe/src/surface_procedural_and_bake/cage_bake_and_pad.rs:59` | - |  |
| `impl AssetHost<'_>::bake_mesh_maps_cage` | 2 | `crates/asset-production-vibe/src/surface_procedural_and_bake/cage_bake_and_pad.rs:72` | computational geometry | #286: `hypermedia.surface.bake_mesh_maps_cage` |
| `impl AssetHost<'_>::pad_uv_seams` | 2 | `crates/asset-production-vibe/src/surface_procedural_and_bake/cage_bake_and_pad.rs:230` | - | #287: `hypermedia.surface.pad_uv_seams` |
| `impl AssetHost<'_>::height_to_normal` | 2 | `crates/asset-production-vibe/src/surface_procedural_and_bake/cage_bake_and_pad.rs:351` | 3d | #290: `hypermedia.surface.height_to_normal` |
| `sha256_hex` | 1 | `crates/asset-production-vibe/src/surface_procedural_and_bake/hmc_chronicle_packager.rs:58` | - |  |
| `bytes_to_hex` | 1 | `crates/asset-production-vibe/src/surface_procedural_and_bake/hmc_chronicle_packager.rs:62` | - |  |
| `package_canonical_chronicle_hmc` | 1 | `crates/asset-production-vibe/src/surface_procedural_and_bake/hmc_chronicle_packager.rs:74` | - | Package a canonical 4 KB-aligned `QBDL` v1 `.hmc` Chronicle whose |
| `build_reference_multiscale_chronicle_request` | 3 | `crates/asset-production-vibe/src/surface_procedural_and_bake/hmc_chronicle_packager.rs:197` | - | Build a canonical multi-scale (`10^2 m -> 10^-3 m -> 10^-6 m`), 5-tier (`Tier-0..4`), |
| `packager_emits_zero_drift_4096_chronicle_readable_via_small_range_fetches` | 0 | `crates/asset-production-vibe/src/surface_procedural_and_bake/hmc_chronicle_packager.rs:338` | - |  |
| `packager_fails_closed_on_m2_or_m3_maturity_violations` | 0 | `crates/asset-production-vibe/src/surface_procedural_and_bake/hmc_chronicle_packager.rs:365` | - |  |
| `eval_3d_procedural` | 3 | `crates/asset-production-vibe/src/surface_procedural_and_bake/masks_and_projection.rs:11` | - |  |
| `impl AssetHost<'_>::generate_mesh_mask` | 2 | `crates/asset-production-vibe/src/surface_procedural_and_bake/masks_and_projection.rs:68` | computational geometry | #288: `hypermedia.surface.generate_mesh_mask` |
| `impl AssetHost<'_>::project_3d_pattern` | 2 | `crates/asset-production-vibe/src/surface_procedural_and_bake/masks_and_projection.rs:235` | - | #289: `hypermedia.surface.project_3d_pattern` |
| `impl Lattice::filled` | 3 | `crates/asset-production-vibe/src/surface_procedural_and_bake/material_dag.rs:22` | - |  |
| `impl Lattice::sample_wrap` | 3 | `crates/asset-production-vibe/src/surface_procedural_and_bake/material_dag.rs:30` | - |  |
| `impl Lattice::to_rgba8` | 1 | `crates/asset-production-vibe/src/surface_procedural_and_bake/material_dag.rs:36` | - |  |
| `parse_color4` | 2 | `crates/asset-production-vibe/src/surface_procedural_and_bake/material_dag.rs:44` | - |  |
| `node_f32` | 4 | `crates/asset-production-vibe/src/surface_procedural_and_bake/material_dag.rs:57` | graph |  |
| `topo_sort` | 1 | `crates/asset-production-vibe/src/surface_procedural_and_bake/material_dag.rs:71` | - |  |
| `visit` | 4 | `crates/asset-production-vibe/src/surface_procedural_and_bake/material_dag.rs:77` | - |  |
| `eval_material_node` | 9 | `crates/asset-production-vibe/src/surface_procedural_and_bake/material_dag.rs:107` | graph |  |
| `impl AssetHost<'_>::cook_material_graph` | 2 | `crates/asset-production-vibe/src/surface_procedural_and_bake/material_dag.rs:376` | graph | #283: `hypermedia.surface.cook_material_graph` |
| `impl AssetHost<'_>::eval_fx_pattern` | 2 | `crates/asset-production-vibe/src/surface_procedural_and_bake/material_dag.rs:706` | - | #284: `hypermedia.surface.eval_fx_pattern` |
| `impl AssetHost<'_>::transcode_sbs_mcmat` | 2 | `crates/asset-production-vibe/src/surface_procedural_and_bake/material_dag.rs:833` | - | #285: `hypermedia.surface.transcode_sbs_mcmat` |
| `clamp01` | 1 | `crates/asset-production-vibe/src/surface_procedural_and_bake/mod.rs:35` | - |  |
| `u8_from_unit` | 1 | `crates/asset-production-vibe/src/surface_procedural_and_bake/mod.rs:44` | - |  |
| `unit_from_u8` | 1 | `crates/asset-production-vibe/src/surface_procedural_and_bake/mod.rs:49` | - |  |
| `srgb_to_linear` | 1 | `crates/asset-production-vibe/src/surface_procedural_and_bake/mod.rs:54` | numerics |  |
| `linear_to_srgb` | 1 | `crates/asset-production-vibe/src/surface_procedural_and_bake/mod.rs:64` | numerics |  |
| `luma_linear` | 1 | `crates/asset-production-vibe/src/surface_procedural_and_bake/mod.rs:74` | numerics |  |
| `hash_u32` | 1 | `crates/asset-production-vibe/src/surface_procedural_and_bake/mod.rs:79` | - |  |
| `hash_3i` | 4 | `crates/asset-production-vibe/src/surface_procedural_and_bake/mod.rs:89` | - |  |
| `smoothstep` | 3 | `crates/asset-production-vibe/src/surface_procedural_and_bake/mod.rs:101` | - |  |
| `periodic_value_noise_2d` | 4 | `crates/asset-production-vibe/src/surface_procedural_and_bake/mod.rs:111` | - | Seamless periodic 2D value noise on a toroidal `[0, period)^2` integer lattice. |
| `periodic_fbm_2d` | 5 | `crates/asset-production-vibe/src/surface_procedural_and_bake/mod.rs:136` | - | Seamless multi-octave toroidal fBm in `[0, 1]`. |
| `periodic_voronoi_2d` | 4 | `crates/asset-production-vibe/src/surface_procedural_and_bake/mod.rs:151` | computational geometry | Seamless toroidal Worley/Voronoi F1 distance in `[0, 1]`. |
| `value_noise_3d` | 2 | `crates/asset-production-vibe/src/surface_procedural_and_bake/mod.rs:177` | - | 3D value noise for seamless world-space procedural projections and smart masks. |
| `fbm_3d` | 3 | `crates/asset-production-vibe/src/surface_procedural_and_bake/mod.rs:206` | - |  |
| `sample_toroidal_rgba` | 5 | `crates/asset-production-vibe/src/surface_procedural_and_bake/mod.rs:224` | - |  |
| `encode_rgba8_png` | 3 | `crates/asset-production-vibe/src/surface_procedural_and_bake/mod.rs:245` | - |  |
| `encode_rgba16_png` | 3 | `crates/asset-production-vibe/src/surface_procedural_and_bake/mod.rs:262` | - |  |
| `opt_str` | 3 | `crates/asset-production-vibe/src/surface_procedural_and_bake/mod.rs:284` | - |  |
| `opt_bool` | 3 | `crates/asset-production-vibe/src/surface_procedural_and_bake/mod.rs:291` | - |  |
| `opt_u32` | 5 | `crates/asset-production-vibe/src/surface_procedural_and_bake/mod.rs:299` | - |  |
| `val_f32` | 2 | `crates/asset-production-vibe/src/surface_procedural_and_bake/mod.rs:312` | - |  |
| `store_encoded_resource` | 4 | `crates/asset-production-vibe/src/surface_procedural_and_bake/mod.rs:321` | - |  |
| `record_from_map` | 1 | `crates/asset-production-vibe/src/surface_procedural_and_bake/mod.rs:337` | - |  |
| `uplift_rgb_to_jakob_spectral` | 1 | `crates/asset-production-vibe/src/surface_procedural_and_bake/mod.rs:343` | numerics | Smooth Jakob-Hanika (2019) style visible-spectrum quadratic sigmoid uplift `[c0, c1, c2]` |
| `eval_jakob_reflectance` | 2 | `crates/asset-production-vibe/src/surface_procedural_and_bake/mod.rs:359` | - | Evaluate uplifted spectral reflectance `R(lambda)` at wavelength `lambda_nm` in `[380, 780]`. |
| `build_emf_surface_binding` | 4 | `crates/asset-production-vibe/src/surface_procedural_and_bake/mod.rs:370` | numerics | Validate EMF Schema 134 `epistemic_class` and `emf_standpoint` fail-closed. |
| `mean_linear_rgb_from_rgba8` | 1 | `crates/asset-production-vibe/src/surface_procedural_and_bake/mod.rs:421` | numerics |  |
| `impl SvtTileRequest::for_tier` | 4 | `crates/asset-production-vibe/src/surface_procedural_and_bake/svt_dag_cook.rs:35` | - |  |
| `impl SvtPbrChannel::as_str` | 1 | `crates/asset-production-vibe/src/surface_procedural_and_bake/svt_dag_cook.rs:83` | - |  |
| `impl SvtPbrChannel::vk_format` | 1 | `crates/asset-production-vibe/src/surface_procedural_and_bake/svt_dag_cook.rs:91` | - |  |
| `impl ApronBuffer::get` | 3 | `crates/asset-production-vibe/src/surface_procedural_and_bake/svt_dag_cook.rs:109` | - |  |
| `cook_dag_tile` | 2 | `crates/asset-production-vibe/src/surface_procedural_and_bake/svt_dag_cook.rs:122` | - | Evaluate a single bounded SVT tile `(mip, tile_x, tile_y, tile_size)` from a canonical |
| `push_exr_attr_raw` | 4 | `crates/asset-production-vibe/src/surface_procedural_and_bake/svt_dag_cook_negative_tests.rs:16` | - |  |
| `build_valid_ktx2_64` | 0 | `crates/asset-production-vibe/src/surface_procedural_and_bake/svt_dag_cook_negative_tests.rs:25` | - |  |
| `exr_rejects_version_flags_oom_overflows_duplicate_channels_and_bad_scanlines` | 0 | `crates/asset-production-vibe/src/surface_procedural_and_bake/svt_dag_cook_negative_tests.rs:50` | - |  |
| `ktx2_rejects_bad_format_supercompression_mismatched_dims_bad_tile_and_kvd_tampering` | 0 | `crates/asset-production-vibe/src/surface_procedural_and_bake/svt_dag_cook_negative_tests.rs:148` | - |  |
| `dag_recipe_rejects_dangling_inputs_node_overflow_and_wrong_json_types` | 0 | `crates/asset-production-vibe/src/surface_procedural_and_bake/svt_dag_cook_negative_tests.rs:233` | graph |  |
| `sample_granite_recipe` | 2 | `crates/asset-production-vibe/src/surface_procedural_and_bake/svt_dag_cook_tests.rs:21` | - |  |
| `svt_ktx2_roundtrip_and_fail_closed_validation` | 0 | `crates/asset-production-vibe/src/surface_procedural_and_bake/svt_dag_cook_tests.rs:94` | - |  |
| `openexr2_rgba16f_roundtrip_and_fail_closed_validation` | 0 | `crates/asset-production-vibe/src/surface_procedural_and_bake/svt_dag_cook_tests.rs:139` | - |  |
| `material_dag_recipe_canonical_determinism_and_cycle_rejection` | 0 | `crates/asset-production-vibe/src/surface_procedural_and_bake/svt_dag_cook_tests.rs:166` | - |  |
| `zero_seam_tile_continuity_across_512_to_16384_and_udim` | 0 | `crates/asset-production-vibe/src/surface_procedural_and_bake/svt_dag_cook_tests.rs:195` | - |  |
| `vibe_cook_material_graph_emits_master_dag_svt_ktx2_exr_and_16k_tile` | 0 | `crates/asset-production-vibe/src/surface_procedural_and_bake/svt_dag_cook_tests.rs:323` | graph |  |
| `json_f32` | 4 | `crates/asset-production-vibe/src/surface_procedural_and_bake/svt_dag_eval.rs:11` | - |  |
| `json_str` | 3 | `crates/asset-production-vibe/src/surface_procedural_and_bake/svt_dag_eval.rs:30` | - |  |
| `json_color4` | 2 | `crates/asset-production-vibe/src/surface_procedural_and_bake/svt_dag_eval.rs:34` | - |  |
| `svt_value_noise_2d` | 6 | `crates/asset-production-vibe/src/surface_procedural_and_bake/svt_dag_eval.rs:49` | - | Seamless toroidal value noise across `[0, udim_cols) x [0, udim_rows)` with zero seam errors. |
| `svt_fbm_2d` | 9 | `crates/asset-production-vibe/src/surface_procedural_and_bake/svt_dag_eval.rs:82` | - | Nyquist-aware multi-octave seamless fBm supporting up to `16384^2` micro-detail without aliasing. |
| `svt_voronoi_2d` | 6 | `crates/asset-production-vibe/src/surface_procedural_and_bake/svt_dag_eval.rs:125` | computational geometry |  |
| `impl EvalCtx<'a>::uv_for` | 3 | `crates/asset-production-vibe/src/surface_procedural_and_bake/svt_dag_eval.rs:170` | - |  |
| `impl EvalCtx<'a>::eval_point` | 5 | `crates/asset-production-vibe/src/surface_procedural_and_bake/svt_dag_eval.rs:176` | graph |  |
| `impl EvalCtx<'a>::eval_op` | 7 | `crates/asset-production-vibe/src/surface_procedural_and_bake/svt_dag_eval.rs:194` | graph |  |
| `impl HardwareDensityTier::parse` | 1 | `crates/asset-production-vibe/src/surface_procedural_and_bake/svt_dag_recipe.rs:31` | - |  |
| `impl HardwareDensityTier::as_str` | 1 | `crates/asset-production-vibe/src/surface_procedural_and_bake/svt_dag_recipe.rs:39` | - |  |
| `impl HardwareDensityTier::target_resolution` | 1 | `crates/asset-production-vibe/src/surface_procedural_and_bake/svt_dag_recipe.rs:45` | - |  |
| `impl HardwareDensityTier::default_tile_size` | 1 | `crates/asset-production-vibe/src/surface_procedural_and_bake/svt_dag_recipe.rs:51` | - |  |
| `impl HardwareDensityTier::tier_profile` | 1 | `crates/asset-production-vibe/src/surface_procedural_and_bake/svt_dag_recipe.rs:52` | - |  |
| `vibe_value_to_json` | 1 | `crates/asset-production-vibe/src/surface_procedural_and_bake/svt_dag_recipe.rs:85` | - | Convert a VibeScript `Value` into a deterministic canonical `serde_json::Value`. |
| `canonicalize_json` | 1 | `crates/asset-production-vibe/src/surface_procedural_and_bake/svt_dag_recipe.rs:121` | - |  |
| `parse_opt_u32_strict` | 3 | `crates/asset-production-vibe/src/surface_procedural_and_bake/svt_dag_recipe.rs:139` | - |  |
| `impl MaterialDagRecipe::from_vibe_graph` | 7 | `crates/asset-production-vibe/src/surface_procedural_and_bake/svt_dag_recipe.rs:151` | 3d, graph | Construct a canonical recipe from VibeScript `cook_material_graph` parameters. |
| `impl MaterialDagRecipe::validate` | 1 | `crates/asset-production-vibe/src/surface_procedural_and_bake/svt_dag_recipe.rs:197` | graph | Fail-closed validation: schema, graph bounds, unique node IDs, supported ops, |
| `visit` | 4 | `crates/asset-production-vibe/src/surface_procedural_and_bake/svt_dag_recipe.rs:262` | - |  |
| `impl MaterialDagRecipe::to_canonical_json_bytes` | 1 | `crates/asset-production-vibe/src/surface_procedural_and_bake/svt_dag_recipe.rs:294` | - | Deterministically serialize this recipe into canonical UTF-8 JSON bytes. |
| `impl MaterialDagRecipe::sha256_hex` | 1 | `crates/asset-production-vibe/src/surface_procedural_and_bake/svt_dag_recipe.rs:341` | - | Compute the deterministic lowercase 64-hex SHA-256 content address of this Master recipe. |
| `impl MaterialDagRecipe::hmc_entry_key` | 1 | `crates/asset-production-vibe/src/surface_procedural_and_bake/svt_dag_recipe.rs:347` | - | Canonical `.hmc` bundle entry path: `materials/dag/<sha256>.json`. |
| `impl MaterialDagRecipe::from_canonical_json_bytes` | 1 | `crates/asset-production-vibe/src/surface_procedural_and_bake/svt_dag_recipe.rs:353` | - | Fail-closed parser and validator for `materials/dag/<sha256>.json`. |
| `f32_to_f16_bits` | 1 | `crates/asset-production-vibe/src/surface_procedural_and_bake/svt_exr.rs:26` | - | Pure-Rust IEEE 754 single-precision (`f32`) to half-precision (`f16` / `u16`) conversion |
| `f16_bits_to_f32` | 1 | `crates/asset-production-vibe/src/surface_procedural_and_bake/svt_exr.rs:71` | - | Pure-Rust IEEE 754 half-precision (`f16` / `u16`) to single-precision (`f32`) conversion. |
| `push_exr_attr` | 4 | `crates/asset-production-vibe/src/surface_procedural_and_bake/svt_exr.rs:97` | - |  |
| `encode_openexr2_rgba16f` | 3 | `crates/asset-production-vibe/src/surface_procedural_and_bake/svt_exr.rs:107` | - | Encode a lossless 16-bit half-float (`HALF` / `RGBA16F`) scanline OpenEXR 2.0 image. |
| `decode_openexr2_rgba16f` | 1 | `crates/asset-production-vibe/src/surface_procedural_and_bake/svt_exr.rs:183` | - | Fail-closed decoder and validator for lossless 16-bit half-float (`RGBA16F`) scanline OpenEXR 2.0. |
| `is_valid_svt_tile_size` | 1 | `crates/asset-production-vibe/src/surface_procedural_and_bake/svt_ktx2.rs:35` | - | Strict tile size invariant matching `etalon-render::texture_codec::svt_pyramid`. |
| `validate_svt_metadata` | 1 | `crates/asset-production-vibe/src/surface_procedural_and_bake/svt_ktx2.rs:76` | - |  |
| `mip_chain_dimensions` | 2 | `crates/asset-production-vibe/src/surface_procedural_and_bake/svt_ktx2.rs:115` | - | Compute expected mip chain dimensions from `(width, height)` down to `1x1`. |
| `encode_svt_ktx2` | 2 | `crates/asset-production-vibe/src/surface_procedural_and_bake/svt_ktx2.rs:131` | - | Encode a standard Khronos KTX2 v2.0 mip pyramid (`level 0` base down to `1x1`) |
| `decode_and_validate_svt_ktx2` | 1 | `crates/asset-production-vibe/src/surface_procedural_and_bake/svt_ktx2.rs:280` | - | Fail-closed validator and header parser for Qualia SVT KTX2 v2.0 pyramids. |
| `downsample_rgba8_2x` | 4 | `crates/asset-production-vibe/src/surface_procedural_and_bake/svt_pyramid_cook.rs:14` | 3d |  |
| `cook_svt_ktx2_pyramid` | 7 | `crates/asset-production-vibe/src/surface_procedural_and_bake/svt_pyramid_cook.rs:66` | - | Cook a resident KTX2 v2.0 SVT mip pyramid (`base_res` down to `1x1`) in bounded tiles. |
| `cook_exr_16bit_layer` | 6 | `crates/asset-production-vibe/src/surface_procedural_and_bake/svt_pyramid_cook.rs:162` | numerics | Cook a lossless 16-bit half-float (`RGBA16F`) OpenEXR 2.0 master layer (`RGB = linear albedo`, |
| `test_host` | 2 | `crates/asset-production-vibe/src/surface_procedural_and_bake/tests.rs:6` | - |  |
| `unit_quad_mesh` | 1 | `crates/asset-production-vibe/src/surface_procedural_and_bake/tests.rs:16` | computational geometry |  |
| `wave3c_material_dag_fx_pattern_and_sbs_roundtrip` | 0 | `crates/asset-production-vibe/src/surface_procedural_and_bake/tests.rs:45` | - |  |
| `wave3c_cage_bake_pad_masks_projection_normal_validate_and_export` | 0 | `crates/asset-production-vibe/src/surface_procedural_and_bake/tests.rs:212` | 3d |  |
| `wave3c_emf_schema134_fail_closed_and_jakob_uplift` | 0 | `crates/asset-production-vibe/src/surface_procedural_and_bake/tests.rs:382` | - |  |
| `impl AssetHost<'_>::validate_pbr_albedo` | 2 | `crates/asset-production-vibe/src/surface_procedural_and_bake/validate_and_export.rs:13` | - | #291: `hypermedia.surface.validate_pbr_albedo` |
| `impl AssetHost<'_>::export_packed_texture_set` | 2 | `crates/asset-production-vibe/src/surface_procedural_and_bake/validate_and_export.rs:95` | - | #292: `hypermedia.surface.export_packed_texture_set` |
| `impl FixtureParts::add` | 6 | `crates/asset-production-vibe/src/synthetic_chamber_resection.rs:38` | - |  |
| `impl AssetHost<'_>::synthesize_organ_system_10d` | 2 | `crates/asset-production-vibe/src/synthetic_chamber_resection.rs:60` | - |  |
| `impl AssetHost<'_>::incise_resect_and_suture` | 2 | `crates/asset-production-vibe/src/synthetic_chamber_resection.rs:197` | - |  |
| `impl AssetHost<'_>::fit_fixture_box` | 3 | `crates/asset-production-vibe/src/synthetic_chamber_resection.rs:267` | - |  |
| `impl AssetHost<'_>::finish_fixture` | 4 | `crates/asset-production-vibe/src/synthetic_chamber_resection.rs:298` | - |  |
| `fixture_entity` | 1 | `crates/asset-production-vibe/src/synthetic_chamber_resection.rs:336` | - |  |
| `string` | 1 | `crates/asset-production-vibe/src/synthetic_chamber_resection.rs:353` | - |  |
| `package_row` | 2 | `crates/asset-production-vibe/src/synthetic_chamber_resection.rs:357` | - |  |
| `append_ellipsoid` | 4 | `crates/asset-production-vibe/src/synthetic_chamber_resection.rs:364` | - |  |
| `verify_lumen_probe` | 2 | `crates/asset-production-vibe/src/synthetic_chamber_resection.rs:410` | - |  |
| `opt_str` | 3 | `crates/asset-production-vibe/src/tier2_containers_and_abi/mod.rs:25` | - |  |
| `opt_bool` | 3 | `crates/asset-production-vibe/src/tier2_containers_and_abi/mod.rs:32` | - |  |
| `opt_usize` | 5 | `crates/asset-production-vibe/src/tier2_containers_and_abi/mod.rs:40` | - |  |
| `opt_u64` | 5 | `crates/asset-production-vibe/src/tier2_containers_and_abi/mod.rs:59` | - |  |
| `sha256_bytes` | 1 | `crates/asset-production-vibe/src/tier2_containers_and_abi/mod.rs:79` | - |  |
| `hex_encode` | 1 | `crates/asset-production-vibe/src/tier2_containers_and_abi/mod.rs:86` | - |  |
| `sha256_hex` | 1 | `crates/asset-production-vibe/src/tier2_containers_and_abi/mod.rs:95` | - |  |
| `crc32c` | 1 | `crates/asset-production-vibe/src/tier2_containers_and_abi/mod.rs:99` | - |  |
| `fnv1a_u64` | 1 | `crates/asset-production-vibe/src/tier2_containers_and_abi/mod.rs:103` | - |  |
| `rec` | 1 | `crates/asset-production-vibe/src/tier2_containers_and_abi/mod.rs:112` | - |  |
| `store_encoded` | 4 | `crates/asset-production-vibe/src/tier2_containers_and_abi/mod.rs:116` | - |  |
| `gf_mul` | 2 | `crates/asset-production-vibe/src/tier2_containers_and_abi/q42j_hcf_and_abi_audit.rs:23` | - | GF(2^8) multiplication modulo AES irreducible polynomial x^8 + x^4 + x^3 + x + 1 (0x11b). |
| `gf_inv` | 1 | `crates/asset-production-vibe/src/tier2_containers_and_abi/q42j_hcf_and_abi_audit.rs:40` | - | GF(2^8) multiplicative inverse via Fermat's Little Theorem: a^254 = a^-1. |
| `gf_div` | 2 | `crates/asset-production-vibe/src/tier2_containers_and_abi/q42j_hcf_and_abi_audit.rs:57` | - |  |
| `eval_poly_gf256` | 2 | `crates/asset-production-vibe/src/tier2_containers_and_abi/q42j_hcf_and_abi_audit.rs:61` | - |  |
| `shamir_split_deterministic` | 4 | `crates/asset-production-vibe/src/tier2_containers_and_abi/q42j_hcf_and_abi_audit.rs:69` | - |  |
| `shamir_combine_gf256` | 1 | `crates/asset-production-vibe/src/tier2_containers_and_abi/q42j_hcf_and_abi_audit.rs:105` | - |  |
| `xor_keystream` | 3 | `crates/asset-production-vibe/src/tier2_containers_and_abi/q42j_hcf_and_abi_audit.rs:144` | - | Deterministic BLAKE3 keystream XOR cipher for offline .q42j backup shard sealing. |
| `impl AssetHost<'_>::backup_and_restore_shamir_q42j` | 2 | `crates/asset-production-vibe/src/tier2_containers_and_abi/q42j_hcf_and_abi_audit.rs:158` | - | #496 `qualia.container.backup_and_restore_shamir_q42j` |
| `impl AssetHost<'_>::compile_hcf_and_yaml_ld_q42` | 2 | `crates/asset-production-vibe/src/tier2_containers_and_abi/q42j_hcf_and_abi_audit.rs:293` | - | #497 `qualia.interchange.compile_hcf_and_yaml_ld_q42` |
| `impl AssetHost<'_>::validate_qudt_bounds_and_reversibility_sidecar` | 2 | `crates/asset-production-vibe/src/tier2_containers_and_abi/q42j_hcf_and_abi_audit.rs:347` | - | #511 `qualia.vibe.validate_qudt_bounds_and_reversibility_sidecar` |
| `impl AssetHost<'_>::pack_and_verify_qap_package` | 2 | `crates/asset-production-vibe/src/tier2_containers_and_abi/qap_qar_qnf.rs:58` | - | #493 `qualia.container.pack_and_verify_qap_package` |
| `impl AssetHost<'_>::archive_and_prune_bitemporal_qar` | 2 | `crates/asset-production-vibe/src/tier2_containers_and_abi/qap_qar_qnf.rs:243` | - | #494 `qualia.container.archive_and_prune_bitemporal_qar` |
| `impl AssetHost<'_>::seal_and_verify_qnf_evidence_bundle` | 2 | `crates/asset-production-vibe/src/tier2_containers_and_abi/qap_qar_qnf.rs:403` | - | #495 `qualia.network.seal_and_verify_qnf_evidence_bundle` |
| `make_args` | 1 | `crates/asset-production-vibe/src/tier2_containers_and_abi/tests.rs:10` | - |  |
| `invoke` | 2 | `crates/asset-production-vibe/src/tier2_containers_and_abi/tests.rs:18` | - |  |
| `wave_4c_qap_qar_and_qnf_containers_succeed` | 0 | `crates/asset-production-vibe/src/tier2_containers_and_abi/tests.rs:32` | - |  |
| `wave_4c_shamir_q42j_hcf_and_abi_audit_succeed` | 0 | `crates/asset-production-vibe/src/tier2_containers_and_abi/tests.rs:108` | - |  |
| `wave_4c_determinism_and_fail_closed_checks` | 0 | `crates/asset-production-vibe/src/tier2_containers_and_abi/tests.rs:169` | - |  |
| `impl AssetHost<'_>::invoke_compile_p64_moe_and_deltanet_cartridge` | 2 | `crates/asset-production-vibe/src/tier2_crypto_governance_and_studio/compute_p64_aether_hud_and_colab.rs:30` | - | #509 `qualia.compute.compile_p64_moe_and_deltanet_cartridge` |
| `impl AssetHost<'_>::invoke_compile_aether_holo_glyph_and_hud_256` | 2 | `crates/asset-production-vibe/src/tier2_crypto_governance_and_studio/compute_p64_aether_hud_and_colab.rs:178` | - | #510 `hypermedia.layout.compile_aether_holo_glyph_and_hud_256` |
| `impl AssetHost<'_>::invoke_orchestrate_colab_burst_quarantine_wave` | 2 | `crates/asset-production-vibe/src/tier2_crypto_governance_and_studio/compute_p64_aether_hud_and_colab.rs:297` | - | #512 `qualia.compute.orchestrate_colab_burst_quarantine_wave` |
| `slh_dsa_stateless_archival_proof` | 2 | `crates/asset-production-vibe/src/tier2_crypto_governance_and_studio/crypto_pq_vault_and_bfv.rs:37` | - | Compute a deterministic FIPS 205-style stateless hash-based Merkle-WOTS+ archival commitment |
| `mod_pow` | 3 | `crates/asset-production-vibe/src/tier2_crypto_governance_and_studio/crypto_pq_vault_and_bfv.rs:73` | - |  |
| `mod_inv` | 2 | `crates/asset-production-vibe/src/tier2_crypto_governance_and_studio/crypto_pq_vault_and_bfv.rs:88` | - |  |
| `ntt_in_place` | 2 | `crates/asset-production-vibe/src/tier2_crypto_governance_and_studio/crypto_pq_vault_and_bfv.rs:92` | - |  |
| `poly_mul_negacyclic` | 2 | `crates/asset-production-vibe/src/tier2_crypto_governance_and_studio/crypto_pq_vault_and_bfv.rs:137` | - | Negacyclic polynomial multiplication in Z_q[X]/(X^N + 1) using twisted NTT (O(N log N)). |
| `bfv_scale_tensor_mul` | 3 | `crates/asset-production-vibe/src/tier2_crypto_governance_and_studio/crypto_pq_vault_and_bfv.rs:166` | - | Exact integer polynomial multiplication mod (X^N + 1) in Z[X]/(X^N + 1) via double-width CRT / i128 |
| `poly_add` | 2 | `crates/asset-production-vibe/src/tier2_crypto_governance_and_studio/crypto_pq_vault_and_bfv.rs:309` | - |  |
| `poly_sub` | 2 | `crates/asset-production-vibe/src/tier2_crypto_governance_and_studio/crypto_pq_vault_and_bfv.rs:323` | - |  |
| `seeded_uniform_poly` | 3 | `crates/asset-production-vibe/src/tier2_crypto_governance_and_studio/crypto_pq_vault_and_bfv.rs:330` | - |  |
| `seeded_ternary_poly` | 3 | `crates/asset-production-vibe/src/tier2_crypto_governance_and_studio/crypto_pq_vault_and_bfv.rs:342` | - |  |
| `seeded_small_error_poly` | 3 | `crates/asset-production-vibe/src/tier2_crypto_governance_and_studio/crypto_pq_vault_and_bfv.rs:358` | - |  |
| `impl AssetHost<'_>::invoke_encapsulate_xwing_mlkem768_and_sign_mldsa87` | 2 | `crates/asset-production-vibe/src/tier2_crypto_governance_and_studio/crypto_pq_vault_and_bfv.rs:377` | - | #498 `qualia.crypto.encapsulate_xwing_mlkem768_and_sign_mldsa87` |
| `impl AssetHost<'_>::invoke_seal_anti_coercion_vault_v2` | 2 | `crates/asset-production-vibe/src/tier2_crypto_governance_and_studio/crypto_pq_vault_and_bfv.rs:596` | - | #499 `qualia.crypto.seal_anti_coercion_vault_v2` |
| `impl AssetHost<'_>::invoke_evaluate_bfv_homomorphic_circuit` | 2 | `crates/asset-production-vibe/src/tier2_crypto_governance_and_studio/crypto_pq_vault_and_bfv.rs:823` | - | #500 `qualia.crypto.evaluate_bfv_homomorphic_circuit` |
| `impl AssetHost<'_>::invoke_validate_triad_and_relational_directory` | 2 | `crates/asset-production-vibe/src/tier2_crypto_governance_and_studio/governance_economics_and_coop.rs:26` | - | #501 `qualia.governance.validate_triad_and_relational_directory` |
| `impl AssetHost<'_>::invoke_meter_five_orthogonal_usage_and_six_currencies` | 2 | `crates/asset-production-vibe/src/tier2_crypto_governance_and_studio/governance_economics_and_coop.rs:168` | - | #502 `qualia.economics.meter_five_orthogonal_usage_and_six_currencies` |
| `impl AssetHost<'_>::invoke_settle_five_rail_wallet_and_iso20022` | 2 | `crates/asset-production-vibe/src/tier2_crypto_governance_and_studio/governance_economics_and_coop.rs:312` | - | #503 `qualia.cooperative.settle_five_rail_wallet_and_iso20022` |
| `impl AssetHost<'_>::invoke_enforce_dom_ax1_intenteco_poiesis_dossier` | 2 | `crates/asset-production-vibe/src/tier2_crypto_governance_and_studio/governance_economics_and_coop.rs:458` | - | #508 `qualia.governance.enforce_dom_ax1_intenteco_poiesis_dossier` |
| `check_fields` | 2 | `crates/asset-production-vibe/src/tier2_crypto_governance_and_studio/mod.rs:24` | - |  |
| `sha256_hex` | 1 | `crates/asset-production-vibe/src/tier2_crypto_governance_and_studio/mod.rs:29` | - |  |
| `blake3_hex` | 1 | `crates/asset-production-vibe/src/tier2_crypto_governance_and_studio/mod.rs:41` | - |  |
| `crc32c` | 1 | `crates/asset-production-vibe/src/tier2_crypto_governance_and_studio/mod.rs:45` | - |  |
| `hex_encode` | 1 | `crates/asset-production-vibe/src/tier2_crypto_governance_and_studio/mod.rs:57` | - |  |
| `store_encoded` | 4 | `crates/asset-production-vibe/src/tier2_crypto_governance_and_studio/mod.rs:66` | - |  |
| `map_get_opt_str` | 3 | `crates/asset-production-vibe/src/tier2_crypto_governance_and_studio/mod.rs:82` | - |  |
| `map_get_opt_i64` | 5 | `crates/asset-production-vibe/src/tier2_crypto_governance_and_studio/mod.rs:94` | - |  |
| `map_get_opt_f64` | 5 | `crates/asset-production-vibe/src/tier2_crypto_governance_and_studio/mod.rs:115` | - |  |
| `map_get_opt_bool` | 3 | `crates/asset-production-vibe/src/tier2_crypto_governance_and_studio/mod.rs:136` | - |  |
| `map_get_opt_i64_list` | 4 | `crates/asset-production-vibe/src/tier2_crypto_governance_and_studio/mod.rs:148` | - |  |
| `map_get_opt_str_list` | 4 | `crates/asset-production-vibe/src/tier2_crypto_governance_and_studio/mod.rs:177` | - |  |
| `map_val` | 1 | `crates/asset-production-vibe/src/tier2_crypto_governance_and_studio/tests.rs:11` | - |  |
| `get_bool` | 2 | `crates/asset-production-vibe/src/tier2_crypto_governance_and_studio/tests.rs:19` | - |  |
| `get_str` | 2 | `crates/asset-production-vibe/src/tier2_crypto_governance_and_studio/tests.rs:26` | - |  |
| `get_i64` | 2 | `crates/asset-production-vibe/src/tier2_crypto_governance_and_studio/tests.rs:36` | - |  |
| `wave_4d_crypto_pq_vault_and_bfv_succeed` | 0 | `crates/asset-production-vibe/src/tier2_crypto_governance_and_studio/tests.rs:47` | - |  |
| `wave_4d_governance_economics_coop_and_dom_ax1_succeed` | 0 | `crates/asset-production-vibe/src/tier2_crypto_governance_and_studio/tests.rs:109` | - |  |
| `wave_4d_poet_wellfair_vision_p64_aether_and_colab_succeed` | 0 | `crates/asset-production-vibe/src/tier2_crypto_governance_and_studio/tests.rs:169` | - |  |
| `wave_4d_fail_closed_gates_and_determinism` | 0 | `crates/asset-production-vibe/src/tier2_crypto_governance_and_studio/tests.rs:265` | - |  |
| `impl AssetHost<'_>::invoke_project_thoughtware_galaxy_and_utf_lexicon` | 2 | `crates/asset-production-vibe/src/tier2_crypto_governance_and_studio/wellfair_poet_and_vision.rs:30` | - | #504 `qualia.poet.project_thoughtware_galaxy_and_utf_lexicon` |
| `impl AssetHost<'_>::invoke_model_maternal_fetal_dyad_and_birth_record` | 2 | `crates/asset-production-vibe/src/tier2_crypto_governance_and_studio/wellfair_poet_and_vision.rs:198` | - | #505 `qualia.wellfair.model_maternal_fetal_dyad_and_birth_record` |
| `impl AssetHost<'_>::invoke_compile_visible_human_17system_atlas_10d` | 2 | `crates/asset-production-vibe/src/tier2_crypto_governance_and_studio/wellfair_poet_and_vision.rs:351` | - | #506 `qualia.wellfair.compile_visible_human_17system_atlas_10d` |
| `impl AssetHost<'_>::invoke_extract_consent_gated_rppg_evm_and_pad` | 2 | `crates/asset-production-vibe/src/tier2_crypto_governance_and_studio/wellfair_poet_and_vision.rs:496` | - | #507 `qualia.vision.extract_consent_gated_rppg_evm_and_pad` |
| `impl AssetHost<'_>::invoke_invert_procedural_grammar_and_allometry` | 2 | `crates/asset-production-vibe/src/tier3_adjoint_inverses/grammar_cnc_chem_material_inverse.rs:20` | - | #531 `hypermedia.manifold.invert_procedural_grammar_and_allometry` |
| `impl AssetHost<'_>::invoke_reconstruct_5axis_cnc_and_dexel_swept_volume` | 2 | `crates/asset-production-vibe/src/tier3_adjoint_inverses/grammar_cnc_chem_material_inverse.rs:114` | - | #533 `hypermedia.fabrication.reconstruct_5axis_cnc_and_dexel_swept_volume` |
| `impl AssetHost<'_>::invoke_fit_ab_initio_forcefield_and_reaction_kinetics` | 2 | `crates/asset-production-vibe/src/tier3_adjoint_inverses/grammar_cnc_chem_material_inverse.rs:284` | physics | #534 `qualia.chemistry.fit_ab_initio_forcefield_and_reaction_kinetics` |
| `impl AssetHost<'_>::invoke_inverse_cook_material_graph_params` | 2 | `crates/asset-production-vibe/src/tier3_adjoint_inverses/grammar_cnc_chem_material_inverse.rs:431` | graph, numerics | #536 `hypermedia.surface.inverse_cook_material_graph_params` |
| `impl AssetHost<'_>::invoke_solve_3d_navier_stokes_and_contact_adjoint` | 2 | `crates/asset-production-vibe/src/tier3_adjoint_inverses/kinetics_geodesy_simp_adjoint.rs:19` | numerics | #527 `hypermedia.kinetics.solve_3d_navier_stokes_and_contact_adjoint` |
| `impl AssetHost<'_>::invoke_solve_3d_viscoelastic_fwi_tomography` | 2 | `crates/asset-production-vibe/src/tier3_adjoint_inverses/kinetics_geodesy_simp_adjoint.rs:120` | numerics | #528 `hypermedia.geodesy.solve_3d_viscoelastic_fwi_tomography` |
| `impl AssetHost<'_>::invoke_optimize_structural_simp_and_eigenmode_adjoint` | 2 | `crates/asset-production-vibe/src/tier3_adjoint_inverses/kinetics_geodesy_simp_adjoint.rs:255` | - | #529 `hypermedia.kinetics.optimize_structural_simp_and_eigenmode_adjoint` |
| `impl AssetHost<'_>::invoke_invert_motion_capture_to_pga_dynamics` | 2 | `crates/asset-production-vibe/src/tier3_adjoint_inverses/kinetics_geodesy_simp_adjoint.rs:427` | physics | #535 `hypermedia.kinetics.invert_motion_capture_to_pga_dynamics` |
| `check_fields` | 2 | `crates/asset-production-vibe/src/tier3_adjoint_inverses/mod.rs:31` | - |  |
| `sha256_hex` | 1 | `crates/asset-production-vibe/src/tier3_adjoint_inverses/mod.rs:36` | - |  |
| `store_encoded` | 4 | `crates/asset-production-vibe/src/tier3_adjoint_inverses/mod.rs:48` | - |  |
| `opt_str` | 3 | `crates/asset-production-vibe/src/tier3_adjoint_inverses/mod.rs:64` | - |  |
| `opt_i64` | 5 | `crates/asset-production-vibe/src/tier3_adjoint_inverses/mod.rs:72` | - |  |
| `opt_f64` | 5 | `crates/asset-production-vibe/src/tier3_adjoint_inverses/mod.rs:93` | - |  |
| `build_box_mesh` | 3 | `crates/asset-production-vibe/src/tier3_adjoint_inverses/mod.rs:114` | computational geometry |  |
| `seal_mesh_10d_holo` | 4 | `crates/asset-production-vibe/src/tier3_adjoint_inverses/mod.rs:147` | computational geometry, semantics |  |
| `impl AssetHost<'_>::invoke_solve_full_prb_svbrdf_and_sdf_inverse` | 2 | `crates/asset-production-vibe/src/tier3_adjoint_inverses/radiance_em_acoustics_adjoint.rs:20` | 3d, graph, numerics | #524 `hypermedia.radiance.solve_full_prb_svbrdf_and_sdf_inverse` |
| `impl AssetHost<'_>::invoke_solve_3d_avm_fdtd_topology_inverse` | 2 | `crates/asset-production-vibe/src/tier3_adjoint_inverses/radiance_em_acoustics_adjoint.rs:201` | 3d, numerics | #525 `hypermedia.electromagnetics.solve_3d_avm_fdtd_topology_inverse` |
| `impl AssetHost<'_>::invoke_separate_convolutive_ilrma_and_3d_rir_inverse` | 2 | `crates/asset-production-vibe/src/tier3_adjoint_inverses/radiance_em_acoustics_adjoint.rs:404` | 3d | #526 `hypermedia.acoustics.separate_convolutive_ilrma_and_3d_rir_inverse` |
| `impl AssetHost<'_>::invoke_invert_synthesizer_patch_and_articulatory_tract` | 2 | `crates/asset-production-vibe/src/tier3_adjoint_inverses/radiance_em_acoustics_adjoint.rs:570` | - | #530 `hypermedia.acoustics.invert_synthesizer_patch_and_articulatory_tract` |
| `empty_args` | 0 | `crates/asset-production-vibe/src/tier3_adjoint_inverses/tests.rs:11` | - |  |
| `make_host` | 2 | `crates/asset-production-vibe/src/tier3_adjoint_inverses/tests.rs:15` | - |  |
| `wave_4g_radiance_em_acoustics_and_tract_adjoints_converge_and_fail_closed` | 0 | `crates/asset-production-vibe/src/tier3_adjoint_inverses/tests.rs:26` | - |  |
| `wave_4g_kinetics_geodesy_simp_and_rnea_adjoints_converge` | 0 | `crates/asset-production-vibe/src/tier3_adjoint_inverses/tests.rs:77` | - |  |
| `wave_4g_grammar_cnc_forcefield_and_material_graph_inverses` | 0 | `crates/asset-production-vibe/src/tier3_adjoint_inverses/tests.rs:113` | graph |  |
| `xml_attr` | 2 | `crates/asset-production-vibe/src/tier3_structural_inverses/cad_bim_robotics_and_docs_decompile.rs:24` | - |  |
| `box_tris` | 2 | `crates/asset-production-vibe/src/tier3_structural_inverses/cad_bim_robotics_and_docs_decompile.rs:35` | - |  |
| `impl AssetHost<'_>::invoke_import_urdf_sdf_and_3mf` | 2 | `crates/asset-production-vibe/src/tier3_structural_inverses/cad_bim_robotics_and_docs_decompile.rs:66` | - | #521 `hypermedia.interchange.import_urdf_sdf_and_3mf` |
| `impl AssetHost<'_>::invoke_import_ifc4x3_bim_to_10d` | 2 | `crates/asset-production-vibe/src/tier3_structural_inverses/cad_bim_robotics_and_docs_decompile.rs:212` | - | #522 `hypermedia.manifold.import_ifc4x3_bim_to_10d` |
| `impl AssetHost<'_>::invoke_decompile_docx_pptx_and_pdf_tables` | 2 | `crates/asset-production-vibe/src/tier3_structural_inverses/cad_bim_robotics_and_docs_decompile.rs:335` | - | #532 `hypermedia.discourse.decompile_docx_pptx_and_pdf_tables` |
| `impl AssetHost<'_>::invoke_decompile_10d_to_workspace_handles` | 2 | `crates/asset-production-vibe/src/tier3_structural_inverses/core_containers_decompile.rs:33` | - | #514 `hypermedia.manifold.decompile_10d_to_workspace_handles` |
| `impl AssetHost<'_>::invoke_decompile_m64_to_heightfield_and_strata` | 2 | `crates/asset-production-vibe/src/tier3_structural_inverses/core_containers_decompile.rs:160` | - | #515 `hypermedia.geodesy.decompile_m64_to_heightfield_and_strata` |
| `impl AssetHost<'_>::invoke_decompile_emf_to_field_and_dipoles` | 2 | `crates/asset-production-vibe/src/tier3_structural_inverses/core_containers_decompile.rs:272` | - | #516 `hypermedia.electromagnetics.decompile_emf_to_field_and_dipoles` |
| `impl AssetHost<'_>::invoke_decode_qac_and_flac_to_multichannel` | 2 | `crates/asset-production-vibe/src/tier3_structural_inverses/core_containers_decompile.rs:376` | - | #517 `hypermedia.acoustics.decode_qac_and_flac_to_multichannel` |
| `impl AssetHost<'_>::invoke_unpack_hmc_and_apply_delta` | 2 | `crates/asset-production-vibe/src/tier3_structural_inverses/core_containers_decompile.rs:498` | - | #518 `qualia.container.unpack_hmc_and_apply_delta` |
| `check_fields` | 2 | `crates/asset-production-vibe/src/tier3_structural_inverses/mod.rs:29` | - |  |
| `sha256_hex` | 1 | `crates/asset-production-vibe/src/tier3_structural_inverses/mod.rs:34` | - |  |
| `crc32c` | 1 | `crates/asset-production-vibe/src/tier3_structural_inverses/mod.rs:46` | - |  |
| `store_encoded` | 4 | `crates/asset-production-vibe/src/tier3_structural_inverses/mod.rs:50` | - |  |
| `get_resource_bytes` | 3 | `crates/asset-production-vibe/src/tier3_structural_inverses/mod.rs:66` | - |  |
| `opt_str` | 3 | `crates/asset-production-vibe/src/tier3_structural_inverses/mod.rs:81` | - |  |
| `opt_bool` | 3 | `crates/asset-production-vibe/src/tier3_structural_inverses/mod.rs:89` | - |  |
| `opt_i64` | 5 | `crates/asset-production-vibe/src/tier3_structural_inverses/mod.rs:97` | - |  |
| `opt_f64` | 5 | `crates/asset-production-vibe/src/tier3_structural_inverses/mod.rs:118` | - |  |
| `rec` | 1 | `crates/asset-production-vibe/src/tier3_structural_inverses/tests.rs:10` | - |  |
| `get_bool` | 2 | `crates/asset-production-vibe/src/tier3_structural_inverses/tests.rs:18` | - |  |
| `get_i64` | 2 | `crates/asset-production-vibe/src/tier3_structural_inverses/tests.rs:22` | - |  |
| `get_str` | 2 | `crates/asset-production-vibe/src/tier3_structural_inverses/tests.rs:32` | - |  |
| `wave_4e_core_container_inverses_succeed` | 0 | `crates/asset-production-vibe/src/tier3_structural_inverses/tests.rs:43` | - |  |
| `wave_4e_vector_lottie_materialx_lut_bim_and_docs_inverses_succeed` | 0 | `crates/asset-production-vibe/src/tier3_structural_inverses/tests.rs:107` | - |  |
| `wave_4e_fail_closed_and_determinism` | 0 | `crates/asset-production-vibe/src/tier3_structural_inverses/tests.rs:191` | - |  |
| `extract_xml_attr` | 2 | `crates/asset-production-vibe/src/tier3_structural_inverses/vector_lottie_materialx_and_lut.rs:19` | - |  |
| `parse_svg_path_points` | 1 | `crates/asset-production-vibe/src/tier3_structural_inverses/vector_lottie_materialx_and_lut.rs:37` | - |  |
| `ensure_ccw` | 1 | `crates/asset-production-vibe/src/tier3_structural_inverses/vector_lottie_materialx_and_lut.rs:197` | - |  |
| `impl AssetHost<'_>::invoke_import_svg_to_locus_and_gradient_tree` | 2 | `crates/asset-production-vibe/src/tier3_structural_inverses/vector_lottie_materialx_and_lut.rs:215` | - | #513 `hypermedia.locus.import_svg_to_locus_and_gradient_tree` |
| `impl AssetHost<'_>::invoke_import_lottie_and_retarget_vector` | 2 | `crates/asset-production-vibe/src/tier3_structural_inverses/vector_lottie_materialx_and_lut.rs:373` | - | #519 `hypermedia.kinetics.import_lottie_and_retarget_vector` |
| `impl AssetHost<'_>::invoke_decompile_materialx_and_openpbr` | 2 | `crates/asset-production-vibe/src/tier3_structural_inverses/vector_lottie_materialx_and_lut.rs:489` | - | #520 `hypermedia.surface.decompile_materialx_and_openpbr` |
| `impl AssetHost<'_>::invoke_invert_lut_and_fit_color_profile` | 2 | `crates/asset-production-vibe/src/tier3_structural_inverses/vector_lottie_materialx_and_lut.rs:564` | - | #523 `hypermedia.radiance.invert_lut_and_fit_color_profile` |
| `impl EGraph::new` | 0 | `crates/asset-production-vibe/src/tier4_formal_and_interchange/categorical_and_smt_egraph.rs:31` | - |  |
| `impl EGraph::find` | 2 | `crates/asset-production-vibe/src/tier4_formal_and_interchange/categorical_and_smt_egraph.rs:39` | - |  |
| `impl EGraph::canonicalize` | 2 | `crates/asset-production-vibe/src/tier4_formal_and_interchange/categorical_and_smt_egraph.rs:48` | graph |  |
| `impl EGraph::add` | 2 | `crates/asset-production-vibe/src/tier4_formal_and_interchange/categorical_and_smt_egraph.rs:57` | graph |  |
| `impl EGraph::union` | 3 | `crates/asset-production-vibe/src/tier4_formal_and_interchange/categorical_and_smt_egraph.rs:71` | - |  |
| `impl EGraph::rebuild` | 1 | `crates/asset-production-vibe/src/tier4_formal_and_interchange/categorical_and_smt_egraph.rs:85` | - |  |
| `impl EGraph::saturate` | 2 | `crates/asset-production-vibe/src/tier4_formal_and_interchange/categorical_and_smt_egraph.rs:103` | - |  |
| `impl EGraph::class_has_const` | 3 | `crates/asset-production-vibe/src/tier4_formal_and_interchange/categorical_and_smt_egraph.rs:166` | - |  |
| `impl EGraph::min_cost` | 3 | `crates/asset-production-vibe/src/tier4_formal_and_interchange/categorical_and_smt_egraph.rs:172` | - |  |
| `impl AssetHost<'_>::invoke_compute_10d_gtop_pushout_and_multiscale_kan` | 2 | `crates/asset-production-vibe/src/tier4_formal_and_interchange/categorical_and_smt_egraph.rs:218` | - | #537 `qualia.category.compute_10d_gtop_pushout_and_multiscale_kan` |
| `impl AssetHost<'_>::invoke_saturate_relational_egraph_and_smt_theories` | 2 | `crates/asset-production-vibe/src/tier4_formal_and_interchange/categorical_and_smt_egraph.rs:351` | - | #538 `qualia.logic.saturate_relational_egraph_and_smt_theories` |
| `check_fields` | 2 | `crates/asset-production-vibe/src/tier4_formal_and_interchange/mod.rs:25` | - |  |
| `sha256_hex` | 1 | `crates/asset-production-vibe/src/tier4_formal_and_interchange/mod.rs:30` | - |  |
| `store_encoded` | 4 | `crates/asset-production-vibe/src/tier4_formal_and_interchange/mod.rs:42` | - |  |
| `opt_str` | 3 | `crates/asset-production-vibe/src/tier4_formal_and_interchange/mod.rs:58` | - |  |
| `opt_i64` | 5 | `crates/asset-production-vibe/src/tier4_formal_and_interchange/mod.rs:66` | - |  |
| `opt_f64` | 5 | `crates/asset-production-vibe/src/tier4_formal_and_interchange/mod.rs:87` | - |  |
| `opt_bool` | 3 | `crates/asset-production-vibe/src/tier4_formal_and_interchange/mod.rs:108` | - |  |
| `bspline_basis` | 4 | `crates/asset-production-vibe/src/tier4_formal_and_interchange/musicxml_and_nurbs_step_ap242.rs:18` | - | Cox-de Boor B-spline basis function N_{i,p}(u) |
| `eval_nurbs_surface` | 5 | `crates/asset-production-vibe/src/tier4_formal_and_interchange/musicxml_and_nurbs_step_ap242.rs:46` | - | Evaluate rational tensor-product NURBS surface S(u, v) = (Sum w_ij N_i(u) N_j(v) P_ij) / (Sum w_ij N_i(u) N_j(v)) |
| `impl AssetHost<'_>::invoke_roundtrip_polyphonic_musicxml_mei_and_smufl` | 2 | `crates/asset-production-vibe/src/tier4_formal_and_interchange/musicxml_and_nurbs_step_ap242.rs:72` | - | #542 `hypermedia.interchange.roundtrip_polyphonic_musicxml_mei_and_smufl` |
| `impl AssetHost<'_>::invoke_roundtrip_nurbs_step_ap242_pmi_brep` | 2 | `crates/asset-production-vibe/src/tier4_formal_and_interchange/musicxml_and_nurbs_step_ap242.rs:143` | - | #543 `hypermedia.manifold.roundtrip_nurbs_step_ap242_pmi_brep` |
| `rec` | 1 | `crates/asset-production-vibe/src/tier4_formal_and_interchange/tests.rs:10` | - |  |
| `get_bool` | 2 | `crates/asset-production-vibe/src/tier4_formal_and_interchange/tests.rs:18` | - |  |
| `get_i64` | 2 | `crates/asset-production-vibe/src/tier4_formal_and_interchange/tests.rs:22` | - |  |
| `get_str` | 2 | `crates/asset-production-vibe/src/tier4_formal_and_interchange/tests.rs:32` | - |  |
| `wave_4f_categorical_smt_and_universal_interchange_succeed` | 0 | `crates/asset-production-vibe/src/tier4_formal_and_interchange/tests.rs:43` | - |  |
| `wave_4f_fail_closed_and_determinism` | 0 | `crates/asset-production-vibe/src/tier4_formal_and_interchange/tests.rs:145` | - |  |
| `impl AssetHost<'_>::invoke_roundtrip_openusd_livrps_and_alembic` | 2 | `crates/asset-production-vibe/src/tier4_formal_and_interchange/universal_interchange_usd_cae_eda.rs:22` | - | #539 `hypermedia.interchange.roundtrip_openusd_livrps_and_alembic` |
| `impl AssetHost<'_>::invoke_roundtrip_cgns_exodus_vtkhdf_sbml_and_edf` | 2 | `crates/asset-production-vibe/src/tier4_formal_and_interchange/universal_interchange_usd_cae_eda.rs:121` | - | #540 `qualia.interchange.roundtrip_cgns_exodus_vtkhdf_sbml_and_edf` |
| `impl AssetHost<'_>::invoke_roundtrip_gerber_x3_odb_ipc2581_and_ac_spice` | 2 | `crates/asset-production-vibe/src/tier4_formal_and_interchange/universal_interchange_usd_cae_eda.rs:216` | - | #541 `hypermedia.interchange.roundtrip_gerber_x3_odb_ipc2581_and_ac_spice` |
| `impl AssetHost<'_>::invoke_transcode_arrow_parquet_and_duckdb_cube` | 2 | `crates/asset-production-vibe/src/tier4_formal_and_interchange/universal_interchange_usd_cae_eda.rs:289` | - | #574 `hypermedia.interchange.transcode_arrow_parquet_and_duckdb_cube` |
| `impl AssetHost<'_>::invoke_reconstruct_clinical_dicom_mri_pet_ultrasound` | 2 | `crates/asset-production-vibe/src/tier4_multiphysics_clinical_civic/clinical_neuro_pbpk_morpho.rs:22` | - | #548 `qualia.medical.reconstruct_clinical_dicom_mri_pet_ultrasound` |
| `impl AssetHost<'_>::invoke_solve_branched_hines_connectome_and_ephaptics` | 2 | `crates/asset-production-vibe/src/tier4_multiphysics_clinical_civic/clinical_neuro_pbpk_morpho.rs:133` | numerics | #549 `qualia.neuro.solve_branched_hines_connectome_and_ephaptics` |
| `impl AssetHost<'_>::invoke_solve_whole_body_pbpk_ddi_and_organ_perfusion` | 2 | `crates/asset-production-vibe/src/tier4_multiphysics_clinical_civic/clinical_neuro_pbpk_morpho.rs:245` | numerics | #550 `qualia.bio.solve_whole_body_pbpk_ddi_and_organ_perfusion` |
| `impl AssetHost<'_>::invoke_fold_coarse_grained_biopolymer_and_morphoelastic_tissue` | 2 | `crates/asset-production-vibe/src/tier4_multiphysics_clinical_civic/clinical_neuro_pbpk_morpho.rs:348` | - | #551 `qualia.biology.fold_coarse_grained_biopolymer_and_morphoelastic_tissue` |
| `impl AssetHost<'_>::invoke_simulate_chemotactic_wound_repair_and_metapopulation_seir` | 2 | `crates/asset-production-vibe/src/tier4_multiphysics_clinical_civic/clinical_neuro_pbpk_morpho.rs:446` | physics | #552 `qualia.bio.simulate_chemotactic_wound_repair_and_metapopulation_seir` |
| `impl AssetHost<'_>::invoke_simulate_anatomical_resection_and_cosserat_suture` | 2 | `crates/asset-production-vibe/src/tier4_multiphysics_clinical_civic/clinical_neuro_pbpk_morpho.rs:540` | physics, graph | #553 `qualia.anatomy.simulate_anatomical_resection_and_cosserat_suture` |
| `impl AssetHost<'_>::invoke_simulate_3d_moldflow_cross_wlf_and_composite_drape` | 2 | `crates/asset-production-vibe/src/tier4_multiphysics_clinical_civic/fabrication_geodesy_infra_accessibility.rs:21` | physics | #554 `hypermedia.fabrication.simulate_3d_moldflow_cross_wlf_and_composite_drape` |
| `impl AssetHost<'_>::invoke_plan_5axis_cnc_trochoidal_and_collision_cam` | 2 | `crates/asset-production-vibe/src/tier4_multiphysics_clinical_civic/fabrication_geodesy_infra_accessibility.rs:87` | - | #555 `hypermedia.fabrication.plan_5axis_cnc_trochoidal_and_collision_cam` |
| `impl AssetHost<'_>::invoke_solve_3d_full_stokes_glaciology_and_seismogenic_rupture` | 2 | `crates/asset-production-vibe/src/tier4_multiphysics_clinical_civic/fabrication_geodesy_infra_accessibility.rs:152` | numerics | #556 `hypermedia.geodesy.solve_3d_full_stokes_glaciology_and_seismogenic_rupture` |
| `impl AssetHost<'_>::invoke_solve_network_traffic_epanet_gga_and_moc_surge` | 2 | `crates/asset-production-vibe/src/tier4_multiphysics_clinical_civic/fabrication_geodesy_infra_accessibility.rs:214` | numerics | #557 `hypermedia.infrastructure.solve_network_traffic_epanet_gga_and_moc_surge` |
| `impl AssetHost<'_>::invoke_transcribe_ueb_nemeth_braille_and_bt1702_hdr` | 2 | `crates/asset-production-vibe/src/tier4_multiphysics_clinical_civic/fabrication_geodesy_infra_accessibility.rs:285` | - | #558 `qualia.accessibility.transcribe_ueb_nemeth_braille_and_bt1702_hdr` |
| `check_fields` | 2 | `crates/asset-production-vibe/src/tier4_multiphysics_clinical_civic/mod.rs:34` | - |  |
| `sha256_hex` | 1 | `crates/asset-production-vibe/src/tier4_multiphysics_clinical_civic/mod.rs:39` | - |  |
| `store_encoded` | 4 | `crates/asset-production-vibe/src/tier4_multiphysics_clinical_civic/mod.rs:51` | - |  |
| `opt_str` | 3 | `crates/asset-production-vibe/src/tier4_multiphysics_clinical_civic/mod.rs:67` | - |  |
| `opt_bool` | 3 | `crates/asset-production-vibe/src/tier4_multiphysics_clinical_civic/mod.rs:75` | - |  |
| `opt_i64` | 5 | `crates/asset-production-vibe/src/tier4_multiphysics_clinical_civic/mod.rs:83` | - |  |
| `opt_f64` | 5 | `crates/asset-production-vibe/src/tier4_multiphysics_clinical_civic/mod.rs:104` | - |  |
| `build_box_mesh` | 3 | `crates/asset-production-vibe/src/tier4_multiphysics_clinical_civic/mod.rs:125` | computational geometry |  |
| `seal_mesh_10d_holo` | 4 | `crates/asset-production-vibe/src/tier4_multiphysics_clinical_civic/mod.rs:158` | computational geometry, semantics |  |
| `erfc_approx` | 1 | `crates/asset-production-vibe/src/tier4_multiphysics_clinical_civic/quantum_plasma_md_radiation.rs:15` | - |  |
| `impl AssetHost<'_>::invoke_solve_3d_boltzmann_sn_mc_and_cram_bateman` | 2 | `crates/asset-production-vibe/src/tier4_multiphysics_clinical_civic/quantum_plasma_md_radiation.rs:37` | physics, numerics | #544 `qualia.physics.solve_3d_boltzmann_sn_mc_and_cram_bateman` |
| `impl AssetHost<'_>::invoke_solve_3d3v_relativistic_pic_and_mhd` | 2 | `crates/asset-production-vibe/src/tier4_multiphysics_clinical_civic/quantum_plasma_md_radiation.rs:132` | economics, numerics | #545 `hypermedia.electromagnetics.solve_3d3v_relativistic_pic_and_mhd` |
| `impl AssetHost<'_>::invoke_solve_3d_ab_initio_molecular_and_periodic_dft` | 2 | `crates/asset-production-vibe/src/tier4_multiphysics_clinical_civic/quantum_plasma_md_radiation.rs:221` | numerics | #546 `qualia.quantum.solve_3d_ab_initio_molecular_and_periodic_dft` |
| `impl AssetHost<'_>::invoke_step_all_atom_reactive_md_and_pme` | 2 | `crates/asset-production-vibe/src/tier4_multiphysics_clinical_civic/quantum_plasma_md_radiation.rs:374` | physics, computational geometry | #547 `qualia.chemistry.step_all_atom_reactive_md_and_pme` |
| `empty_args` | 0 | `crates/asset-production-vibe/src/tier4_multiphysics_clinical_civic/tests.rs:11` | - |  |
| `make_host` | 2 | `crates/asset-production-vibe/src/tier4_multiphysics_clinical_civic/tests.rs:15` | - |  |
| `wave_4h_quantum_plasma_md_and_radiation_pass_invariants` | 0 | `crates/asset-production-vibe/src/tier4_multiphysics_clinical_civic/tests.rs:26` | - |  |
| `wave_4h_clinical_neuro_pbpk_morpho_wound_and_resection` | 0 | `crates/asset-production-vibe/src/tier4_multiphysics_clinical_civic/tests.rs:72` | - |  |
| `wave_4h_fabrication_geodesy_infra_and_accessibility_pass` | 0 | `crates/asset-production-vibe/src/tier4_multiphysics_clinical_civic/tests.rs:130` | - |  |
| `check_fields` | 2 | `crates/asset-production-vibe/src/tier5_extreme_physics_and_phonology/mod.rs:20` | - |  |
| `sha256_hex` | 1 | `crates/asset-production-vibe/src/tier5_extreme_physics_and_phonology/mod.rs:25` | - |  |
| `store_encoded` | 4 | `crates/asset-production-vibe/src/tier5_extreme_physics_and_phonology/mod.rs:37` | - |  |
| `opt_str` | 3 | `crates/asset-production-vibe/src/tier5_extreme_physics_and_phonology/mod.rs:53` | - |  |
| `opt_bool` | 3 | `crates/asset-production-vibe/src/tier5_extreme_physics_and_phonology/mod.rs:61` | - |  |
| `opt_i64` | 5 | `crates/asset-production-vibe/src/tier5_extreme_physics_and_phonology/mod.rs:69` | - |  |
| `opt_f64` | 5 | `crates/asset-production-vibe/src/tier5_extreme_physics_and_phonology/mod.rs:82` | - |  |
| `impl AssetHost<'_>::invoke_solve_combustion_reacting_navier_stokes_soot` | 2 | `crates/asset-production-vibe/src/tier5_extreme_physics_and_phonology/mod.rs:99` | physics, numerics | #576 `qualia.physics.solve_combustion_reacting_navier_stokes_soot` |
| `impl AssetHost<'_>::invoke_solve_non_newtonian_viscoelastic_foam_and_phase_field` | 2 | `crates/asset-production-vibe/src/tier5_extreme_physics_and_phonology/mod.rs:169` | physics, numerics | #577 `qualia.physics.solve_non_newtonian_viscoelastic_foam_and_phase_field` |
| `impl AssetHost<'_>::invoke_solve_stellar_radiative_transfer_and_kerr_geodesics` | 2 | `crates/asset-production-vibe/src/tier5_extreme_physics_and_phonology/mod.rs:255` | numerics | #578 `qualia.cosmos.solve_stellar_radiative_transfer_and_kerr_geodesics` |
| `impl AssetHost<'_>::invoke_solve_open_quantum_lindblad_and_tensor_network_mps` | 2 | `crates/asset-production-vibe/src/tier5_extreme_physics_and_phonology/mod.rs:359` | numerics | #579 `qualia.quantum.solve_open_quantum_lindblad_and_tensor_network_mps` |
| `impl AssetHost<'_>::invoke_align_phonological_ipa_prosody_and_first_nations_lexicon` | 2 | `crates/asset-production-vibe/src/tier5_extreme_physics_and_phonology/mod.rs:427` | - | #580 `qualia.linguistics.align_phonological_ipa_prosody_and_first_nations_lexicon` |
| `empty_args` | 0 | `crates/asset-production-vibe/src/tier5_extreme_physics_and_phonology/tests.rs:11` | - |  |
| `make_host` | 2 | `crates/asset-production-vibe/src/tier5_extreme_physics_and_phonology/tests.rs:15` | - |  |
| `wave_4j_extreme_physics_kerr_lindblad_and_phonology_pass_and_fail_closed` | 0 | `crates/asset-production-vibe/src/tier5_extreme_physics_and_phonology/tests.rs:26` | physics |  |
| `sfnt_checksum` | 1 | `crates/asset-production-vibe/src/tier5_vfx_3dgs_rigging_xr/font_epub_openxr.rs:13` | - |  |
| `build_stored_zip` | 1 | `crates/asset-production-vibe/src/tier5_vfx_3dgs_rigging_xr/font_epub_openxr.rs:30` | - | Minimal deterministic Store (method 0) ZIP writer for W3C EPUB 3.3 OCF archives. |
| `crc32` | 1 | `crates/asset-production-vibe/src/tier5_vfx_3dgs_rigging_xr/font_epub_openxr.rs:31` | - |  |
| `impl AssetHost<'_>::invoke_compile_variable_opentype_and_colrv1_font` | 2 | `crates/asset-production-vibe/src/tier5_vfx_3dgs_rigging_xr/font_epub_openxr.rs:107` | - | #572 `hypermedia.glyph.compile_variable_opentype_and_colrv1_font` |
| `impl AssetHost<'_>::invoke_compile_epub3_accessible_media_overlay` | 2 | `crates/asset-production-vibe/src/tier5_vfx_3dgs_rigging_xr/font_epub_openxr.rs:225` | - | #573 `hypermedia.discourse.compile_epub3_accessible_media_overlay` |
| `impl AssetHost<'_>::invoke_compile_openxr_hand_eye_foveated_session` | 2 | `crates/asset-production-vibe/src/tier5_vfx_3dgs_rigging_xr/font_epub_openxr.rs:306` | - | #575 `hypermedia.live.compile_openxr_hand_eye_foveated_session` |
| `check_fields` | 2 | `crates/asset-production-vibe/src/tier5_vfx_3dgs_rigging_xr/mod.rs:35` | - |  |
| `sha256_hex` | 1 | `crates/asset-production-vibe/src/tier5_vfx_3dgs_rigging_xr/mod.rs:40` | - |  |
| `store_encoded` | 4 | `crates/asset-production-vibe/src/tier5_vfx_3dgs_rigging_xr/mod.rs:52` | - |  |
| `opt_str` | 3 | `crates/asset-production-vibe/src/tier5_vfx_3dgs_rigging_xr/mod.rs:68` | - |  |
| `opt_bool` | 3 | `crates/asset-production-vibe/src/tier5_vfx_3dgs_rigging_xr/mod.rs:76` | - |  |
| `opt_i64` | 5 | `crates/asset-production-vibe/src/tier5_vfx_3dgs_rigging_xr/mod.rs:84` | - |  |
| `opt_f64` | 5 | `crates/asset-production-vibe/src/tier5_vfx_3dgs_rigging_xr/mod.rs:105` | - |  |
| `build_box_mesh` | 3 | `crates/asset-production-vibe/src/tier5_vfx_3dgs_rigging_xr/mod.rs:126` | computational geometry |  |
| `seal_mesh_10d_holo` | 4 | `crates/asset-production-vibe/src/tier5_vfx_3dgs_rigging_xr/mod.rs:159` | computational geometry, semantics |  |
| `impl AssetHost<'_>::invoke_remesh_intrinsic_quad_field_and_boolean_sdf_csg` | 2 | `crates/asset-production-vibe/src/tier5_vfx_3dgs_rigging_xr/remesh_dqs_facs_rbd_audio.rs:21` | - | #566 `hypermedia.manifold.remesh_intrinsic_quad_field_and_boolean_sdf_csg` |
| `impl AssetHost<'_>::invoke_solve_dual_quaternion_cage_and_jiggle_secondary` | 2 | `crates/asset-production-vibe/src/tier5_vfx_3dgs_rigging_xr/remesh_dqs_facs_rbd_audio.rs:88` | 3d, numerics | #567 `hypermedia.kinetics.solve_dual_quaternion_cage_and_jiggle_secondary` |
| `impl AssetHost<'_>::invoke_retarget_viseme_lip_sync_and_facial_facs` | 2 | `crates/asset-production-vibe/src/tier5_vfx_3dgs_rigging_xr/remesh_dqs_facs_rbd_audio.rs:163` | - | #568 `hypermedia.kinetics.retarget_viseme_lip_sync_and_facial_facs` |
| `impl AssetHost<'_>::invoke_fracture_clustered_rbd_and_constraint_glue` | 2 | `crates/asset-production-vibe/src/tier5_vfx_3dgs_rigging_xr/remesh_dqs_facs_rbd_audio.rs:235` | graph | #569 `hypermedia.kinetics.fracture_clustered_rbd_and_constraint_glue` |
| `impl AssetHost<'_>::invoke_synthesize_physical_modal_waveguide_and_granular` | 2 | `crates/asset-production-vibe/src/tier5_vfx_3dgs_rigging_xr/remesh_dqs_facs_rbd_audio.rs:287` | - | #570 `hypermedia.acoustics.synthesize_physical_modal_waveguide_and_granular` |
| `impl AssetHost<'_>::invoke_binauralize_personalized_sofa_hrtf_and_dolby_adm` | 2 | `crates/asset-production-vibe/src/tier5_vfx_3dgs_rigging_xr/remesh_dqs_facs_rbd_audio.rs:355` | - | #571 `hypermedia.acoustics.binauralize_personalized_sofa_hrtf_and_dolby_adm` |
| `empty_args` | 0 | `crates/asset-production-vibe/src/tier5_vfx_3dgs_rigging_xr/tests.rs:11` | - |  |
| `make_host` | 2 | `crates/asset-production-vibe/src/tier5_vfx_3dgs_rigging_xr/tests.rs:15` | - |  |
| `wave_4i_vfx_inpaint_flow_3dgs_and_svgf_pass` | 0 | `crates/asset-production-vibe/src/tier5_vfx_3dgs_rigging_xr/tests.rs:26` | - |  |
| `wave_4i_remesh_dqs_facs_rbd_and_audio_pass` | 0 | `crates/asset-production-vibe/src/tier5_vfx_3dgs_rigging_xr/tests.rs:87` | - |  |
| `wave_4i_font_epub_and_openxr_pass_and_fail_closed` | 0 | `crates/asset-production-vibe/src/tier5_vfx_3dgs_rigging_xr/tests.rs:139` | - |  |
| `impl AssetHost<'_>::invoke_solve_sfm_slam_camera_matchmove` | 2 | `crates/asset-production-vibe/src/tier5_vfx_3dgs_rigging_xr/vfx_inpaint_flow_3dgs_denoise.rs:22` | 3d, numerics | #559 `hypermedia.chronicle.solve_sfm_slam_camera_matchmove` |
| `impl AssetHost<'_>::invoke_key_chroma_spill_and_deep_exr_merge` | 2 | `crates/asset-production-vibe/src/tier5_vfx_3dgs_rigging_xr/vfx_inpaint_flow_3dgs_denoise.rs:113` | 2d, graph, numerics | #560 `hypermedia.radiance.key_chroma_spill_and_deep_exr_merge` |
| `impl AssetHost<'_>::invoke_inpaint_patchmatch_and_poisson_seamless_clone` | 2 | `crates/asset-production-vibe/src/tier5_vfx_3dgs_rigging_xr/vfx_inpaint_flow_3dgs_denoise.rs:197` | - | #561 `hypermedia.radiance.inpaint_patchmatch_and_poisson_seamless_clone` |
| `impl AssetHost<'_>::invoke_retouch_frequency_separation_and_liquify_cage` | 2 | `crates/asset-production-vibe/src/tier5_vfx_3dgs_rigging_xr/vfx_inpaint_flow_3dgs_denoise.rs:267` | numerics | #562 `hypermedia.radiance.retouch_frequency_separation_and_liquify_cage` |
| `impl AssetHost<'_>::invoke_interpolate_optical_flow_frames_and_deflicker` | 2 | `crates/asset-production-vibe/src/tier5_vfx_3dgs_rigging_xr/vfx_inpaint_flow_3dgs_denoise.rs:346` | - | #563 `hypermedia.chronicle.interpolate_optical_flow_frames_and_deflicker` |
| `impl AssetHost<'_>::invoke_train_and_prune_3dgs_2dgs_radiance_splats` | 2 | `crates/asset-production-vibe/src/tier5_vfx_3dgs_rigging_xr/vfx_inpaint_flow_3dgs_denoise.rs:429` | - | #564 `hypermedia.manifold.train_and_prune_3dgs_2dgs_radiance_splats` |
| `impl AssetHost<'_>::invoke_denoise_oidn_svgf_aov_guided` | 2 | `crates/asset-production-vibe/src/tier5_vfx_3dgs_rigging_xr/vfx_inpaint_flow_3dgs_denoise.rs:517` | 3d, numerics | #565 `hypermedia.radiance.denoise_oidn_svgf_aov_guided` |
| `impl AssetHost<'_>::preflight_and_tile_print` | 2 | `crates/asset-production-vibe/src/vector_drafting_and_print/drafting_and_print.rs:17` | - | #306: `hypermedia.discourse.preflight_and_tile_print` |
| `impl AssetHost<'_>::deduplicate_overkill_and_hatch` | 2 | `crates/asset-production-vibe/src/vector_drafting_and_print/drafting_and_print.rs:112` | - | #308: `hypermedia.locus.deduplicate_overkill_and_hatch` |
| `impl AssetHost<'_>::transcode_dxf_dwg_eps` | 2 | `crates/asset-production-vibe/src/vector_drafting_and_print/drafting_and_print.rs:205` | - | #309: `hypermedia.interchange.transcode_dxf_dwg_eps` |
| `impl AssetHost<'_>::plot_paper_space_sheet` | 2 | `crates/asset-production-vibe/src/vector_drafting_and_print/drafting_and_print.rs:300` | - | #310: `hypermedia.discourse.plot_paper_space_sheet` |
| `opt_str` | 3 | `crates/asset-production-vibe/src/vector_drafting_and_print/mod.rs:17` | - |  |
| `opt_usize` | 5 | `crates/asset-production-vibe/src/vector_drafting_and_print/mod.rs:24` | - |  |
| `parse_pts_2d` | 1 | `crates/asset-production-vibe/src/vector_drafting_and_print/mod.rs:43` | - |  |
| `parse_rgb` | 2 | `crates/asset-production-vibe/src/vector_drafting_and_print/mod.rs:59` | - |  |
| `point_in_poly` | 2 | `crates/asset-production-vibe/src/vector_drafting_and_print/mod.rs:73` | - |  |
| `store_encoded` | 4 | `crates/asset-production-vibe/src/vector_drafting_and_print/mod.rs:94` | - |  |
| `rec` | 1 | `crates/asset-production-vibe/src/vector_drafting_and_print/mod.rs:110` | - |  |
| `test_host` | 2 | `crates/asset-production-vibe/src/vector_drafting_and_print/tests.rs:6` | - |  |
| `wave3e_vector_blends_perspective_gradient_mesh_and_kashida` | 0 | `crates/asset-production-vibe/src/vector_drafting_and_print/tests.rs:17` | computational geometry |  |
| `wave3e_preflight_overkill_hatch_dxf_eps_and_paper_space` | 0 | `crates/asset-production-vibe/src/vector_drafting_and_print/tests.rs:105` | - |  |
| `impl AssetHost<'_>::interpolate_vector_blend` | 2 | `crates/asset-production-vibe/src/vector_drafting_and_print/vector_blends_and_mesh.rs:17` | - | #303: `hypermedia.locus.interpolate_vector_blend` |
| `impl AssetHost<'_>::project_perspective_grid` | 2 | `crates/asset-production-vibe/src/vector_drafting_and_print/vector_blends_and_mesh.rs:149` | - | #304: `hypermedia.locus.project_perspective_grid` |
| `impl AssetHost<'_>::synthesize_gradient_mesh` | 2 | `crates/asset-production-vibe/src/vector_drafting_and_print/vector_blends_and_mesh.rs:232` | computational geometry | #305: `hypermedia.radiance.synthesize_gradient_mesh` |
| `impl AssetHost<'_>::shape_kashida_and_type_on_path` | 2 | `crates/asset-production-vibe/src/vector_drafting_and_print/vector_blends_and_mesh.rs:306` | - | #307: `hypermedia.glyph.shape_kashida_and_type_on_path` |
| `impl AssetHost<'_>::try_invoke_w12_part2` | 3 | `crates/asset-production-vibe/src/vol2_pillars1_to_4_imaging_3d_surface/manifold_surface_rig.rs:26` | - |  |
| `impl AssetHost<'_>::v2_995_bridge_grid_fill` | 2 | `crates/asset-production-vibe/src/vol2_pillars1_to_4_imaging_3d_surface/manifold_surface_rig.rs:76` | - |  |
| `impl AssetHost<'_>::v2_996_mirror_weld` | 2 | `crates/asset-production-vibe/src/vol2_pillars1_to_4_imaging_3d_surface/manifold_surface_rig.rs:97` | - |  |
| `impl AssetHost<'_>::v2_997_array_curve_fit` | 2 | `crates/asset-production-vibe/src/vol2_pillars1_to_4_imaging_3d_surface/manifold_surface_rig.rs:120` | - |  |
| `impl AssetHost<'_>::v2_998_knife_project` | 2 | `crates/asset-production-vibe/src/vol2_pillars1_to_4_imaging_3d_surface/manifold_surface_rig.rs:142` | - |  |
| `impl AssetHost<'_>::v2_999_weighted_normals` | 2 | `crates/asset-production-vibe/src/vol2_pillars1_to_4_imaging_3d_surface/manifold_surface_rig.rs:162` | - |  |
| `impl AssetHost<'_>::v2_1000_lattice_ffd` | 2 | `crates/asset-production-vibe/src/vol2_pillars1_to_4_imaging_3d_surface/manifold_surface_rig.rs:184` | - |  |
| `impl AssetHost<'_>::v2_1001_barr_deformer` | 2 | `crates/asset-production-vibe/src/vol2_pillars1_to_4_imaging_3d_surface/manifold_surface_rig.rs:206` | - |  |
| `impl AssetHost<'_>::v2_1002_shrinkwrap` | 2 | `crates/asset-production-vibe/src/vol2_pillars1_to_4_imaging_3d_surface/manifold_surface_rig.rs:229` | - |  |
| `impl AssetHost<'_>::v2_1003_skin_quads` | 2 | `crates/asset-production-vibe/src/vol2_pillars1_to_4_imaging_3d_surface/manifold_surface_rig.rs:250` | - |  |
| `impl AssetHost<'_>::v2_1004_wireframe_tissue` | 2 | `crates/asset-production-vibe/src/vol2_pillars1_to_4_imaging_3d_surface/manifold_surface_rig.rs:270` | - |  |
| `impl AssetHost<'_>::v2_1005_sculpt_brush` | 2 | `crates/asset-production-vibe/src/vol2_pillars1_to_4_imaging_3d_surface/manifold_surface_rig.rs:291` | - |  |
| `impl AssetHost<'_>::v2_1006_remesh_voxel` | 2 | `crates/asset-production-vibe/src/vol2_pillars1_to_4_imaging_3d_surface/manifold_surface_rig.rs:314` | - |  |
| `impl AssetHost<'_>::v2_1007_quad_miq` | 2 | `crates/asset-production-vibe/src/vol2_pillars1_to_4_imaging_3d_surface/manifold_surface_rig.rs:336` | - |  |
| `impl AssetHost<'_>::v2_1008_alpha_wrap` | 2 | `crates/asset-production-vibe/src/vol2_pillars1_to_4_imaging_3d_surface/manifold_surface_rig.rs:356` | - |  |
| `impl AssetHost<'_>::v2_1009_auto_seam_uv` | 2 | `crates/asset-production-vibe/src/vol2_pillars1_to_4_imaging_3d_surface/manifold_surface_rig.rs:378` | - |  |
| `impl AssetHost<'_>::v2_1010_pack_uv_udim` | 2 | `crates/asset-production-vibe/src/vol2_pillars1_to_4_imaging_3d_surface/manifold_surface_rig.rs:399` | - |  |
| `impl AssetHost<'_>::v2_1011_bake_cage` | 2 | `crates/asset-production-vibe/src/vol2_pillars1_to_4_imaging_3d_surface/manifold_surface_rig.rs:422` | - |  |
| `impl AssetHost<'_>::v2_1012_geo_proximity` | 2 | `crates/asset-production-vibe/src/vol2_pillars1_to_4_imaging_3d_surface/manifold_surface_rig.rs:442` | - |  |
| `impl AssetHost<'_>::v2_1013_convert_pcv` | 2 | `crates/asset-production-vibe/src/vol2_pillars1_to_4_imaging_3d_surface/manifold_surface_rig.rs:462` | - |  |
| `impl AssetHost<'_>::v2_1014_cloth_inflate` | 2 | `crates/asset-production-vibe/src/vol2_pillars1_to_4_imaging_3d_surface/manifold_surface_rig.rs:483` | - |  |
| `impl AssetHost<'_>::v2_1015_garment_drape` | 2 | `crates/asset-production-vibe/src/vol2_pillars1_to_4_imaging_3d_surface/manifold_surface_rig.rs:504` | - |  |
| `impl AssetHost<'_>::v2_1016_strand_groom` | 2 | `crates/asset-production-vibe/src/vol2_pillars1_to_4_imaging_3d_surface/manifold_surface_rig.rs:529` | - |  |
| `impl AssetHost<'_>::v2_1017_photogrammetry` | 2 | `crates/asset-production-vibe/src/vol2_pillars1_to_4_imaging_3d_surface/manifold_surface_rig.rs:551` | - |  |
| `impl AssetHost<'_>::v2_1018_nerf_hashgrid` | 2 | `crates/asset-production-vibe/src/vol2_pillars1_to_4_imaging_3d_surface/manifold_surface_rig.rs:573` | - |  |
| `impl AssetHost<'_>::v2_1019_vdb_alembic_cache` | 2 | `crates/asset-production-vibe/src/vol2_pillars1_to_4_imaging_3d_surface/manifold_surface_rig.rs:595` | - |  |
| `impl AssetHost<'_>::v2_1020_decal_stencil_3d` | 2 | `crates/asset-production-vibe/src/vol2_pillars1_to_4_imaging_3d_surface/manifold_surface_rig.rs:617` | - |  |
| `impl AssetHost<'_>::v2_1021_geodesic_paint` | 2 | `crates/asset-production-vibe/src/vol2_pillars1_to_4_imaging_3d_surface/manifold_surface_rig.rs:632` | - |  |
| `impl AssetHost<'_>::v2_1022_hex_triplanar` | 2 | `crates/asset-production-vibe/src/vol2_pillars1_to_4_imaging_3d_surface/manifold_surface_rig.rs:646` | - |  |
| `impl AssetHost<'_>::v2_1023_layer_anchors` | 2 | `crates/asset-production-vibe/src/vol2_pillars1_to_4_imaging_3d_surface/manifold_surface_rig.rs:660` | - |  |
| `impl AssetHost<'_>::v2_1024_udim_stream` | 2 | `crates/asset-production-vibe/src/vol2_pillars1_to_4_imaging_3d_surface/manifold_surface_rig.rs:674` | - |  |
| `impl AssetHost<'_>::v2_1025_delight_albedo` | 2 | `crates/asset-production-vibe/src/vol2_pillars1_to_4_imaging_3d_surface/manifold_surface_rig.rs:689` | - |  |
| `impl AssetHost<'_>::v2_1026_trim_sheet` | 2 | `crates/asset-production-vibe/src/vol2_pillars1_to_4_imaging_3d_surface/manifold_surface_rig.rs:704` | - |  |
| `impl AssetHost<'_>::v2_1027_hair_foliage_cards` | 2 | `crates/asset-production-vibe/src/vol2_pillars1_to_4_imaging_3d_surface/manifold_surface_rig.rs:719` | - |  |
| `impl AssetHost<'_>::v2_1028_lightmap_sh` | 2 | `crates/asset-production-vibe/src/vol2_pillars1_to_4_imaging_3d_surface/manifold_surface_rig.rs:732` | - |  |
| `impl AssetHost<'_>::v2_1029_ktx2_astc_bc7` | 2 | `crates/asset-production-vibe/src/vol2_pillars1_to_4_imaging_3d_surface/manifold_surface_rig.rs:748` | - |  |
| `impl AssetHost<'_>::v2_1030_openpbr_carpaint` | 2 | `crates/asset-production-vibe/src/vol2_pillars1_to_4_imaging_3d_surface/manifold_surface_rig.rs:769` | - |  |
| `impl AssetHost<'_>::v2_1031_flowmap_gen` | 2 | `crates/asset-production-vibe/src/vol2_pillars1_to_4_imaging_3d_surface/manifold_surface_rig.rs:792` | - |  |
| `impl AssetHost<'_>::v2_1032_modular_control_rig` | 2 | `crates/asset-production-vibe/src/vol2_pillars1_to_4_imaging_3d_surface/manifold_surface_rig.rs:806` | - |  |
| `impl AssetHost<'_>::v2_1033_fk_ik_seamless` | 2 | `crates/asset-production-vibe/src/vol2_pillars1_to_4_imaging_3d_surface/manifold_surface_rig.rs:827` | - |  |
| `impl AssetHost<'_>::v2_1034_dual_quat_skin` | 2 | `crates/asset-production-vibe/src/vol2_pillars1_to_4_imaging_3d_surface/manifold_surface_rig.rs:847` | - |  |
| `impl AssetHost<'_>::try_invoke_vol2_wave12` | 3 | `crates/asset-production-vibe/src/vol2_pillars1_to_4_imaging_3d_surface/mod.rs:16` | - |  |
| `check_fields` | 2 | `crates/asset-production-vibe/src/vol2_pillars1_to_4_imaging_3d_surface/mod.rs:28` | - |  |
| `opt_str` | 3 | `crates/asset-production-vibe/src/vol2_pillars1_to_4_imaging_3d_surface/mod.rs:33` | - |  |
| `opt_i64` | 5 | `crates/asset-production-vibe/src/vol2_pillars1_to_4_imaging_3d_surface/mod.rs:41` | - |  |
| `opt_f64` | 5 | `crates/asset-production-vibe/src/vol2_pillars1_to_4_imaging_3d_surface/mod.rs:55` | - |  |
| `opt_bool` | 3 | `crates/asset-production-vibe/src/vol2_pillars1_to_4_imaging_3d_surface/mod.rs:69` | - |  |
| `impl AssetHost<'_>::try_invoke_w12_part1` | 3 | `crates/asset-production-vibe/src/vol2_pillars1_to_4_imaging_3d_surface/radiance_vector.rs:24` | - |  |
| `impl AssetHost<'_>::v2_955_crop_resize` | 2 | `crates/asset-production-vibe/src/vol2_pillars1_to_4_imaging_3d_surface/radiance_vector.rs:74` | - |  |
| `impl AssetHost<'_>::v2_956_perspective_keystone` | 2 | `crates/asset-production-vibe/src/vol2_pillars1_to_4_imaging_3d_surface/radiance_vector.rs:94` | - |  |
| `impl AssetHost<'_>::v2_957_web_print_codec` | 2 | `crates/asset-production-vibe/src/vol2_pillars1_to_4_imaging_3d_surface/radiance_vector.rs:111` | - |  |
| `impl AssetHost<'_>::v2_958_focus_stack` | 2 | `crates/asset-production-vibe/src/vol2_pillars1_to_4_imaging_3d_surface/radiance_vector.rs:136` | - |  |
| `impl AssetHost<'_>::v2_959_curves_levels` | 2 | `crates/asset-production-vibe/src/vol2_pillars1_to_4_imaging_3d_surface/radiance_vector.rs:152` | - |  |
| `impl AssetHost<'_>::v2_960_hsl_hue_curves` | 2 | `crates/asset-production-vibe/src/vol2_pillars1_to_4_imaging_3d_surface/radiance_vector.rs:168` | - |  |
| `impl AssetHost<'_>::v2_961_gradient_split_tone` | 2 | `crates/asset-production-vibe/src/vol2_pillars1_to_4_imaging_3d_surface/radiance_vector.rs:185` | - |  |
| `impl AssetHost<'_>::v2_962_match_color_wb` | 2 | `crates/asset-production-vibe/src/vol2_pillars1_to_4_imaging_3d_surface/radiance_vector.rs:202` | - |  |
| `impl AssetHost<'_>::v2_963_dither_halftone` | 2 | `crates/asset-production-vibe/src/vol2_pillars1_to_4_imaging_3d_surface/radiance_vector.rs:218` | - |  |
| `impl AssetHost<'_>::v2_964_select_flood_lasso` | 2 | `crates/asset-production-vibe/src/vol2_pillars1_to_4_imaging_3d_surface/radiance_vector.rs:234` | - |  |
| `impl AssetHost<'_>::v2_965_alpha_hair_matting` | 2 | `crates/asset-production-vibe/src/vol2_pillars1_to_4_imaging_3d_surface/radiance_vector.rs:250` | - |  |
| `impl AssetHost<'_>::v2_966_poisson_heal` | 2 | `crates/asset-production-vibe/src/vol2_pillars1_to_4_imaging_3d_surface/radiance_vector.rs:268` | - |  |
| `impl AssetHost<'_>::v2_967_exemplar_inpaint` | 2 | `crates/asset-production-vibe/src/vol2_pillars1_to_4_imaging_3d_surface/radiance_vector.rs:283` | - |  |
| `impl AssetHost<'_>::v2_968_freq_sep_dodge` | 2 | `crates/asset-production-vibe/src/vol2_pillars1_to_4_imaging_3d_surface/radiance_vector.rs:297` | - |  |
| `impl AssetHost<'_>::v2_969_liquify_cage` | 2 | `crates/asset-production-vibe/src/vol2_pillars1_to_4_imaging_3d_surface/radiance_vector.rs:315` | - |  |
| `impl AssetHost<'_>::v2_970_layer_styles` | 2 | `crates/asset-production-vibe/src/vol2_pillars1_to_4_imaging_3d_surface/radiance_vector.rs:329` | - |  |
| `impl AssetHost<'_>::v2_971_lens_bokeh_tilt` | 2 | `crates/asset-production-vibe/src/vol2_pillars1_to_4_imaging_3d_surface/radiance_vector.rs:343` | - |  |
| `impl AssetHost<'_>::v2_972_wavelet_deconv` | 2 | `crates/asset-production-vibe/src/vol2_pillars1_to_4_imaging_3d_surface/radiance_vector.rs:360` | - |  |
| `impl AssetHost<'_>::v2_973_bloom_halation` | 2 | `crates/asset-production-vibe/src/vol2_pillars1_to_4_imaging_3d_surface/radiance_vector.rs:375` | - |  |
| `impl AssetHost<'_>::v2_974_polar_kaleidoscope` | 2 | `crates/asset-production-vibe/src/vol2_pillars1_to_4_imaging_3d_surface/radiance_vector.rs:391` | - |  |
| `impl AssetHost<'_>::v2_975_photo_to_pbr` | 2 | `crates/asset-production-vibe/src/vol2_pillars1_to_4_imaging_3d_surface/radiance_vector.rs:405` | - |  |
| `impl AssetHost<'_>::v2_976_flip_ssim_diff` | 2 | `crates/asset-production-vibe/src/vol2_pillars1_to_4_imaging_3d_surface/radiance_vector.rs:419` | - |  |
| `impl AssetHost<'_>::v2_977_pixel_art_rotsprite` | 2 | `crates/asset-production-vibe/src/vol2_pillars1_to_4_imaging_3d_surface/radiance_vector.rs:445` | 2d |  |
| `impl AssetHost<'_>::v2_978_sprite_atlas_9slice` | 2 | `crates/asset-production-vibe/src/vol2_pillars1_to_4_imaging_3d_surface/radiance_vector.rs:461` | 2d |  |
| `impl AssetHost<'_>::v2_979_dmp_cards` | 2 | `crates/asset-production-vibe/src/vol2_pillars1_to_4_imaging_3d_surface/radiance_vector.rs:479` | - |  |
| `impl AssetHost<'_>::v2_980_lookdev_turntable` | 2 | `crates/asset-production-vibe/src/vol2_pillars1_to_4_imaging_3d_surface/radiance_vector.rs:493` | - |  |
| `impl AssetHost<'_>::v2_981_var_width_stroke` | 2 | `crates/asset-production-vibe/src/vol2_pillars1_to_4_imaging_3d_surface/radiance_vector.rs:509` | - |  |
| `impl AssetHost<'_>::v2_982_dash_arrowheads` | 2 | `crates/asset-production-vibe/src/vol2_pillars1_to_4_imaging_3d_surface/radiance_vector.rs:526` | - |  |
| `impl AssetHost<'_>::v2_983_scissors_join` | 2 | `crates/asset-production-vibe/src/vol2_pillars1_to_4_imaging_3d_surface/radiance_vector.rs:543` | - |  |
| `impl AssetHost<'_>::v2_984_bezier_simplify` | 2 | `crates/asset-production-vibe/src/vol2_pillars1_to_4_imaging_3d_surface/radiance_vector.rs:560` | - |  |
| `impl AssetHost<'_>::v2_985_expand_paintbucket` | 2 | `crates/asset-production-vibe/src/vol2_pillars1_to_4_imaging_3d_surface/radiance_vector.rs:577` | - |  |
| `impl AssetHost<'_>::v2_986_wallpaper_symmetry` | 2 | `crates/asset-production-vibe/src/vol2_pillars1_to_4_imaging_3d_surface/radiance_vector.rs:593` | - |  |
| `impl AssetHost<'_>::v2_987_vector_modifiers` | 2 | `crates/asset-production-vibe/src/vol2_pillars1_to_4_imaging_3d_surface/radiance_vector.rs:615` | - |  |
| `impl AssetHost<'_>::v2_988_vector_guilloche` | 2 | `crates/asset-production-vibe/src/vol2_pillars1_to_4_imaging_3d_surface/radiance_vector.rs:632` | - |  |
| `impl AssetHost<'_>::v2_989_nesting_voronoi` | 2 | `crates/asset-production-vibe/src/vol2_pillars1_to_4_imaging_3d_surface/radiance_vector.rs:651` | computational geometry |  |
| `impl AssetHost<'_>::v2_990_diagram_routing` | 2 | `crates/asset-production-vibe/src/vol2_pillars1_to_4_imaging_3d_surface/radiance_vector.rs:668` | - |  |
| `impl AssetHost<'_>::v2_991_qr_barcodes` | 2 | `crates/asset-production-vibe/src/vol2_pillars1_to_4_imaging_3d_surface/radiance_vector.rs:685` | - |  |
| `impl AssetHost<'_>::v2_992_import_svg_dom` | 2 | `crates/asset-production-vibe/src/vol2_pillars1_to_4_imaging_3d_surface/radiance_vector.rs:702` | - |  |
| `impl AssetHost<'_>::v2_993_rig_2d_vector_mesh` | 2 | `crates/asset-production-vibe/src/vol2_pillars1_to_4_imaging_3d_surface/radiance_vector.rs:717` | computational geometry |  |
| `impl AssetHost<'_>::v2_994_straight_skeleton` | 2 | `crates/asset-production-vibe/src/vol2_pillars1_to_4_imaging_3d_surface/radiance_vector.rs:735` | - |  |
| `vol2_wave12_all_80_morphisms_deterministic_and_fail_closed` | 0 | `crates/asset-production-vibe/src/vol2_pillars1_to_4_imaging_3d_surface/tests.rs:94` | - |  |
| `vol2_wave12_m3_binary_handles_and_holo_10d_verified` | 0 | `crates/asset-production-vibe/src/vol2_pillars1_to_4_imaging_3d_surface/tests.rs:122` | - |  |
| `impl AssetHost<'_>::try_invoke_vol2_wave13` | 3 | `crates/asset-production-vibe/src/vol2_pillars5_to_8_rig_game_vfx_nle/mod.rs:16` | - |  |
| `check_fields` | 2 | `crates/asset-production-vibe/src/vol2_pillars5_to_8_rig_game_vfx_nle/mod.rs:28` | - |  |
| `opt_str` | 3 | `crates/asset-production-vibe/src/vol2_pillars5_to_8_rig_game_vfx_nle/mod.rs:33` | - |  |
| `opt_i64` | 5 | `crates/asset-production-vibe/src/vol2_pillars5_to_8_rig_game_vfx_nle/mod.rs:41` | - |  |
| `opt_f64` | 5 | `crates/asset-production-vibe/src/vol2_pillars5_to_8_rig_game_vfx_nle/mod.rs:55` | - |  |
| `opt_bool` | 3 | `crates/asset-production-vibe/src/vol2_pillars5_to_8_rig_game_vfx_nle/mod.rs:69` | - |  |
| `impl AssetHost<'_>::try_invoke_w13_part1` | 3 | `crates/asset-production-vibe/src/vol2_pillars5_to_8_rig_game_vfx_nle/rig_and_game_engine.rs:18` | - |  |
| `impl AssetHost<'_>::v2_1035_psd_rbf` | 2 | `crates/asset-production-vibe/src/vol2_pillars5_to_8_rig_game_vfx_nle/rig_and_game_engine.rs:68` | - |  |
| `impl AssetHost<'_>::v2_1036_facs_viseme` | 2 | `crates/asset-production-vibe/src/vol2_pillars5_to_8_rig_game_vfx_nle/rig_and_game_engine.rs:90` | - |  |
| `impl AssetHost<'_>::v2_1037_mocap_cleanup` | 2 | `crates/asset-production-vibe/src/vol2_pillars5_to_8_rig_game_vfx_nle/rig_and_game_engine.rs:113` | - |  |
| `impl AssetHost<'_>::v2_1038_ballistic_com` | 2 | `crates/asset-production-vibe/src/vol2_pillars5_to_8_rig_game_vfx_nle/rig_and_game_engine.rs:136` | - |  |
| `impl AssetHost<'_>::v2_1039_spring_bones` | 2 | `crates/asset-production-vibe/src/vol2_pillars5_to_8_rig_game_vfx_nle/rig_and_game_engine.rs:159` | - |  |
| `impl AssetHost<'_>::v2_1040_active_ragdoll` | 2 | `crates/asset-production-vibe/src/vol2_pillars5_to_8_rig_game_vfx_nle/rig_and_game_engine.rs:183` | - |  |
| `impl AssetHost<'_>::v2_1041_retarget_ik` | 2 | `crates/asset-production-vibe/src/vol2_pillars5_to_8_rig_game_vfx_nle/rig_and_game_engine.rs:207` | - |  |
| `impl AssetHost<'_>::v2_1042_motion_matching` | 2 | `crates/asset-production-vibe/src/vol2_pillars5_to_8_rig_game_vfx_nle/rig_and_game_engine.rs:230` | - |  |
| `impl AssetHost<'_>::v2_1043_crowd_flocking` | 2 | `crates/asset-production-vibe/src/vol2_pillars5_to_8_rig_game_vfx_nle/rig_and_game_engine.rs:253` | - |  |
| `impl AssetHost<'_>::v2_1044_squash_smear` | 2 | `crates/asset-production-vibe/src/vol2_pillars5_to_8_rig_game_vfx_nle/rig_and_game_engine.rs:275` | - |  |
| `impl AssetHost<'_>::v2_1045_bvh_fbx_curves` | 2 | `crates/asset-production-vibe/src/vol2_pillars5_to_8_rig_game_vfx_nle/rig_and_game_engine.rs:298` | - |  |
| `impl AssetHost<'_>::v2_1046_fbx_roundtrip` | 2 | `crates/asset-production-vibe/src/vol2_pillars5_to_8_rig_game_vfx_nle/rig_and_game_engine.rs:316` | - |  |
| `impl AssetHost<'_>::v2_1047_physics_2d` | 2 | `crates/asset-production-vibe/src/vol2_pillars5_to_8_rig_game_vfx_nle/rig_and_game_engine.rs:334` | physics |  |
| `impl AssetHost<'_>::v2_1048_wang_wfc_level` | 2 | `crates/asset-production-vibe/src/vol2_pillars5_to_8_rig_game_vfx_nle/rig_and_game_engine.rs:349` | - |  |
| `impl AssetHost<'_>::v2_1049_sdf_2d_lights` | 2 | `crates/asset-production-vibe/src/vol2_pillars5_to_8_rig_game_vfx_nle/rig_and_game_engine.rs:363` | - |  |
| `impl AssetHost<'_>::v2_1050_kinematic_char_3d` | 2 | `crates/asset-production-vibe/src/vol2_pillars5_to_8_rig_game_vfx_nle/rig_and_game_engine.rs:380` | - |  |
| `impl AssetHost<'_>::v2_1051_pacejka_vehicle` | 2 | `crates/asset-production-vibe/src/vol2_pillars5_to_8_rig_game_vfx_nle/rig_and_game_engine.rs:403` | - |  |
| `impl AssetHost<'_>::v2_1052_cinemachine_rig` | 2 | `crates/asset-production-vibe/src/vol2_pillars5_to_8_rig_game_vfx_nle/rig_and_game_engine.rs:428` | - |  |
| `impl AssetHost<'_>::v2_1053_gpu_particles` | 2 | `crates/asset-production-vibe/src/vol2_pillars5_to_8_rig_game_vfx_nle/rig_and_game_engine.rs:443` | - |  |
| `impl AssetHost<'_>::v2_1054_clustered_decals` | 2 | `crates/asset-production-vibe/src/vol2_pillars5_to_8_rig_game_vfx_nle/rig_and_game_engine.rs:458` | - |  |
| `impl AssetHost<'_>::v2_1055_rbd_destruction` | 2 | `crates/asset-production-vibe/src/vol2_pillars5_to_8_rig_game_vfx_nle/rig_and_game_engine.rs:474` | - |  |
| `impl AssetHost<'_>::v2_1056_behavior_tree_hsm` | 2 | `crates/asset-production-vibe/src/vol2_pillars5_to_8_rig_game_vfx_nle/rig_and_game_engine.rs:498` | - |  |
| `impl AssetHost<'_>::v2_1057_ai_tactical_eqs` | 2 | `crates/asset-production-vibe/src/vol2_pillars5_to_8_rig_game_vfx_nle/rig_and_game_engine.rs:511` | - |  |
| `impl AssetHost<'_>::v2_1058_dynamic_navmesh` | 2 | `crates/asset-production-vibe/src/vol2_pillars5_to_8_rig_game_vfx_nle/rig_and_game_engine.rs:526` | - |  |
| `impl AssetHost<'_>::v2_1059_csm_vsm_shadows` | 2 | `crates/asset-production-vibe/src/vol2_pillars5_to_8_rig_game_vfx_nle/rig_and_game_engine.rs:548` | - |  |
| `impl AssetHost<'_>::v2_1060_ssr_gtao_vol` | 2 | `crates/asset-production-vibe/src/vol2_pillars5_to_8_rig_game_vfx_nle/rig_and_game_engine.rs:571` | - |  |
| `impl AssetHost<'_>::v2_1061_postprocess_taa` | 2 | `crates/asset-production-vibe/src/vol2_pillars5_to_8_rig_game_vfx_nle/rig_and_game_engine.rs:589` | - |  |
| `impl AssetHost<'_>::v2_1062_hlod_umbrellas` | 2 | `crates/asset-production-vibe/src/vol2_pillars5_to_8_rig_game_vfx_nle/rig_and_game_engine.rs:608` | - |  |
| `impl AssetHost<'_>::v2_1063_hitbox_hurtbox` | 2 | `crates/asset-production-vibe/src/vol2_pillars5_to_8_rig_game_vfx_nle/rig_and_game_engine.rs:630` | - |  |
| `impl AssetHost<'_>::v2_1064_inventory_recipes` | 2 | `crates/asset-production-vibe/src/vol2_pillars5_to_8_rig_game_vfx_nle/rig_and_game_engine.rs:647` | - | #1064 `hypermedia.live.evaluate_inventory_recipes_and_loot_tables` |
| `impl AssetHost<'_>::v2_1065_icu_localization` | 2 | `crates/asset-production-vibe/src/vol2_pillars5_to_8_rig_game_vfx_nle/rig_and_game_engine.rs:663` | - |  |
| `impl AssetHost<'_>::v2_1066_gamepad_haptics` | 2 | `crates/asset-production-vibe/src/vol2_pillars5_to_8_rig_game_vfx_nle/rig_and_game_engine.rs:677` | - |  |
| `impl AssetHost<'_>::v2_1067_rollback_netcode` | 2 | `crates/asset-production-vibe/src/vol2_pillars5_to_8_rig_game_vfx_nle/rig_and_game_engine.rs:691` | - |  |
| `impl AssetHost<'_>::v2_1068_cutscene_sequencer` | 2 | `crates/asset-production-vibe/src/vol2_pillars5_to_8_rig_game_vfx_nle/rig_and_game_engine.rs:706` | - |  |
| `impl AssetHost<'_>::v2_1069_bruneton_sky` | 2 | `crates/asset-production-vibe/src/vol2_pillars5_to_8_rig_game_vfx_nle/rig_and_game_engine.rs:720` | - |  |
| `impl AssetHost<'_>::v2_1070_verlet_rope_net` | 2 | `crates/asset-production-vibe/src/vol2_pillars5_to_8_rig_game_vfx_nle/rig_and_game_engine.rs:740` | - |  |
| `impl AssetHost<'_>::v2_1071_nested_prefabs` | 2 | `crates/asset-production-vibe/src/vol2_pillars5_to_8_rig_game_vfx_nle/rig_and_game_engine.rs:766` | - |  |
| `impl AssetHost<'_>::v2_1072_shader_transpile` | 2 | `crates/asset-production-vibe/src/vol2_pillars5_to_8_rig_game_vfx_nle/rig_and_game_engine.rs:779` | 3d |  |
| `impl AssetHost<'_>::v2_1073_unreal_unity_10d` | 2 | `crates/asset-production-vibe/src/vol2_pillars5_to_8_rig_game_vfx_nle/rig_and_game_engine.rs:797` | - |  |
| `impl AssetHost<'_>::v2_1074_cook_pak_pso` | 2 | `crates/asset-production-vibe/src/vol2_pillars5_to_8_rig_game_vfx_nle/rig_and_game_engine.rs:820` | - |  |
| `vol2_wave13_all_78_morphisms_deterministic_and_fail_closed` | 0 | `crates/asset-production-vibe/src/vol2_pillars5_to_8_rig_game_vfx_nle/tests.rs:92` | - |  |
| `vol2_wave13_m3_bvh_wgsl_exr_and_cborld_verified` | 0 | `crates/asset-production-vibe/src/vol2_pillars5_to_8_rig_game_vfx_nle/tests.rs:139` | - |  |
| `impl AssetHost<'_>::try_invoke_w13_part2` | 3 | `crates/asset-production-vibe/src/vol2_pillars5_to_8_rig_game_vfx_nle/vfx_and_cinema_nle.rs:21` | - |  |
| `impl AssetHost<'_>::v2_1075_camera_matchmove` | 2 | `crates/asset-production-vibe/src/vol2_pillars5_to_8_rig_game_vfx_nle/vfx_and_cinema_nle.rs:143` | 3d |  |
| `impl AssetHost<'_>::v2_1076_chroma_ibk_key` | 2 | `crates/asset-production-vibe/src/vol2_pillars5_to_8_rig_game_vfx_nle/vfx_and_cinema_nle.rs:168` | - |  |
| `impl AssetHost<'_>::v2_1077_planar_roto` | 2 | `crates/asset-production-vibe/src/vol2_pillars5_to_8_rig_game_vfx_nle/vfx_and_cinema_nle.rs:204` | - |  |
| `impl AssetHost<'_>::v2_1078_stabilize_rolling` | 2 | `crates/asset-production-vibe/src/vol2_pillars5_to_8_rig_game_vfx_nle/vfx_and_cinema_nle.rs:228` | - |  |
| `impl AssetHost<'_>::v2_1079_stmap_warp` | 2 | `crates/asset-production-vibe/src/vol2_pillars5_to_8_rig_game_vfx_nle/vfx_and_cinema_nle.rs:253` | - |  |
| `impl AssetHost<'_>::v2_1080_cleanplate_rig` | 2 | `crates/asset-production-vibe/src/vol2_pillars5_to_8_rig_game_vfx_nle/vfx_and_cinema_nle.rs:274` | - |  |
| `impl AssetHost<'_>::v2_1081_deep_exr_comp` | 2 | `crates/asset-production-vibe/src/vol2_pillars5_to_8_rig_game_vfx_nle/vfx_and_cinema_nle.rs:294` | - |  |
| `impl AssetHost<'_>::v2_1082_relight_25d` | 2 | `crates/asset-production-vibe/src/vol2_pillars5_to_8_rig_game_vfx_nle/vfx_and_cinema_nle.rs:328` | - |  |
| `impl AssetHost<'_>::v2_1083_zdepth_bokeh` | 2 | `crates/asset-production-vibe/src/vol2_pillars5_to_8_rig_game_vfx_nle/vfx_and_cinema_nle.rs:349` | - |  |
| `impl AssetHost<'_>::v2_1084_sensor_grain_match` | 2 | `crates/asset-production-vibe/src/vol2_pillars5_to_8_rig_game_vfx_nle/vfx_and_cinema_nle.rs:375` | - |  |
| `impl AssetHost<'_>::v2_1085_smart_vector_paint` | 2 | `crates/asset-production-vibe/src/vol2_pillars5_to_8_rig_game_vfx_nle/vfx_and_cinema_nle.rs:399` | - |  |
| `impl AssetHost<'_>::v2_1086_channel_shuffle` | 2 | `crates/asset-production-vibe/src/vol2_pillars5_to_8_rig_game_vfx_nle/vfx_and_cinema_nle.rs:423` | - |  |
| `impl AssetHost<'_>::v2_1087_project_360` | 2 | `crates/asset-production-vibe/src/vol2_pillars5_to_8_rig_game_vfx_nle/vfx_and_cinema_nle.rs:445` | - |  |
| `impl AssetHost<'_>::v2_1088_stereo_disparity` | 2 | `crates/asset-production-vibe/src/vol2_pillars5_to_8_rig_game_vfx_nle/vfx_and_cinema_nle.rs:466` | - |  |
| `impl AssetHost<'_>::v2_1089_anamorphic_flare` | 2 | `crates/asset-production-vibe/src/vol2_pillars5_to_8_rig_game_vfx_nle/vfx_and_cinema_nle.rs:491` | - |  |
| `impl AssetHost<'_>::v2_1090_atmo_overlays` | 2 | `crates/asset-production-vibe/src/vol2_pillars5_to_8_rig_game_vfx_nle/vfx_and_cinema_nle.rs:517` | - |  |
| `impl AssetHost<'_>::v2_1091_animatic_compile` | 2 | `crates/asset-production-vibe/src/vol2_pillars5_to_8_rig_game_vfx_nle/vfx_and_cinema_nle.rs:539` | - |  |
| `impl AssetHost<'_>::v2_1092_cinema_raw_aces` | 2 | `crates/asset-production-vibe/src/vol2_pillars5_to_8_rig_game_vfx_nle/vfx_and_cinema_nle.rs:578` | - |  |
| `impl AssetHost<'_>::v2_1093_nle_trim_ops` | 2 | `crates/asset-production-vibe/src/vol2_pillars5_to_8_rig_game_vfx_nle/vfx_and_cinema_nle.rs:600` | - |  |
| `impl AssetHost<'_>::v2_1094_multicam_sync` | 2 | `crates/asset-production-vibe/src/vol2_pillars5_to_8_rig_game_vfx_nle/vfx_and_cinema_nle.rs:627` | - |  |
| `impl AssetHost<'_>::v2_1095_scene_cut_detect` | 2 | `crates/asset-production-vibe/src/vol2_pillars5_to_8_rig_game_vfx_nle/vfx_and_cinema_nle.rs:657` | - |  |
| `impl AssetHost<'_>::v2_1096_speed_ramp_flow` | 2 | `crates/asset-production-vibe/src/vol2_pillars5_to_8_rig_game_vfx_nle/vfx_and_cinema_nle.rs:676` | - |  |
| `impl AssetHost<'_>::v2_1097_editorial_transition` | 2 | `crates/asset-production-vibe/src/vol2_pillars5_to_8_rig_game_vfx_nle/vfx_and_cinema_nle.rs:694` | - |  |
| `impl AssetHost<'_>::v2_1098_secondary_hsl_grade` | 2 | `crates/asset-production-vibe/src/vol2_pillars5_to_8_rig_game_vfx_nle/vfx_and_cinema_nle.rs:716` | - |  |
| `impl AssetHost<'_>::v2_1099_dolby_pq_trim` | 2 | `crates/asset-production-vibe/src/vol2_pillars5_to_8_rig_game_vfx_nle/vfx_and_cinema_nle.rs:740` | - |  |
| `impl AssetHost<'_>::v2_1100_mograph_cloner` | 2 | `crates/asset-production-vibe/src/vol2_pillars5_to_8_rig_game_vfx_nle/vfx_and_cinema_nle.rs:765` | - |  |
| `impl AssetHost<'_>::v2_1101_kinetic_typography` | 2 | `crates/asset-production-vibe/src/vol2_pillars5_to_8_rig_game_vfx_nle/vfx_and_cinema_nle.rs:787` | - |  |
| `impl AssetHost<'_>::v2_1102_mogrt_capsule` | 2 | `crates/asset-production-vibe/src/vol2_pillars5_to_8_rig_game_vfx_nle/vfx_and_cinema_nle.rs:806` | - |  |
| `impl AssetHost<'_>::v2_1103_broadcast_bumper` | 2 | `crates/asset-production-vibe/src/vol2_pillars5_to_8_rig_game_vfx_nle/vfx_and_cinema_nle.rs:831` | - |  |
| `impl AssetHost<'_>::v2_1104_dailies_otio` | 2 | `crates/asset-production-vibe/src/vol2_pillars5_to_8_rig_game_vfx_nle/vfx_and_cinema_nle.rs:848` | - |  |
| `impl AssetHost<'_>::v2_1105_auto_reframe` | 2 | `crates/asset-production-vibe/src/vol2_pillars5_to_8_rig_game_vfx_nle/vfx_and_cinema_nle.rs:868` | - |  |
| `impl AssetHost<'_>::v2_1106_paper_cut_edit` | 2 | `crates/asset-production-vibe/src/vol2_pillars5_to_8_rig_game_vfx_nle/vfx_and_cinema_nle.rs:901` | - |  |
| `impl AssetHost<'_>::v2_1107_av1_hevc_vp9` | 2 | `crates/asset-production-vibe/src/vol2_pillars5_to_8_rig_game_vfx_nle/vfx_and_cinema_nle.rs:923` | - |  |
| `impl AssetHost<'_>::v2_1108_hls_dash_cmaf` | 2 | `crates/asset-production-vibe/src/vol2_pillars5_to_8_rig_game_vfx_nle/vfx_and_cinema_nle.rs:942` | - |  |
| `impl AssetHost<'_>::v2_1109_proxy_smart_cache` | 2 | `crates/asset-production-vibe/src/vol2_pillars5_to_8_rig_game_vfx_nle/vfx_and_cinema_nle.rs:967` | - |  |
| `impl AssetHost<'_>::v2_1110_multiview_pip` | 2 | `crates/asset-production-vibe/src/vol2_pillars5_to_8_rig_game_vfx_nle/vfx_and_cinema_nle.rs:985` | - |  |
| `impl AssetHost<'_>::v2_1111_broadcast_qc` | 2 | `crates/asset-production-vibe/src/vol2_pillars5_to_8_rig_game_vfx_nle/vfx_and_cinema_nle.rs:1008` | - |  |
| `impl AssetHost<'_>::v2_1112_chapter_menus` | 2 | `crates/asset-production-vibe/src/vol2_pillars5_to_8_rig_game_vfx_nle/vfx_and_cinema_nle.rs:1129` | - |  |
| `impl AssetHost<'_>::try_invoke_w14_part1` | 3 | `crates/asset-production-vibe/src/vol2_pillars9_to_12_audio_dtp_cad_hypermedia/audio_and_dtp.rs:22` | - |  |
| `impl AssetHost<'_>::v2_1113_compressor_gate` | 2 | `crates/asset-production-vibe/src/vol2_pillars9_to_12_audio_dtp_cad_hypermedia/audio_and_dtp.rs:78` | - |  |
| `impl AssetHost<'_>::v2_1114_multiband_eq` | 2 | `crates/asset-production-vibe/src/vol2_pillars9_to_12_audio_dtp_cad_hypermedia/audio_and_dtp.rs:99` | - |  |
| `impl AssetHost<'_>::v2_1115_transient_tp_limit` | 2 | `crates/asset-production-vibe/src/vol2_pillars9_to_12_audio_dtp_cad_hypermedia/audio_and_dtp.rs:117` | - |  |
| `impl AssetHost<'_>::v2_1116_spectral_dereverb` | 2 | `crates/asset-production-vibe/src/vol2_pillars9_to_12_audio_dtp_cad_hypermedia/audio_and_dtp.rs:136` | - |  |
| `impl AssetHost<'_>::v2_1117_psola_pitch` | 2 | `crates/asset-production-vibe/src/vol2_pillars9_to_12_audio_dtp_cad_hypermedia/audio_and_dtp.rs:154` | - |  |
| `impl AssetHost<'_>::v2_1118_partitioned_reverb` | 2 | `crates/asset-production-vibe/src/vol2_pillars9_to_12_audio_dtp_cad_hypermedia/audio_and_dtp.rs:173` | - |  |
| `impl AssetHost<'_>::v2_1119_mod_saturation` | 2 | `crates/asset-production-vibe/src/vol2_pillars9_to_12_audio_dtp_cad_hypermedia/audio_and_dtp.rs:193` | - |  |
| `impl AssetHost<'_>::v2_1120_phase_pocket_sync` | 2 | `crates/asset-production-vibe/src/vol2_pillars9_to_12_audio_dtp_cad_hypermedia/audio_and_dtp.rs:212` | - |  |
| `impl AssetHost<'_>::v2_1121_stem_separation` | 2 | `crates/asset-production-vibe/src/vol2_pillars9_to_12_audio_dtp_cad_hypermedia/audio_and_dtp.rs:229` | - |  |
| `impl AssetHost<'_>::v2_1122_wavetable_fm` | 2 | `crates/asset-production-vibe/src/vol2_pillars9_to_12_audio_dtp_cad_hypermedia/audio_and_dtp.rs:246` | - |  |
| `impl AssetHost<'_>::v2_1123_granular_resynth` | 2 | `crates/asset-production-vibe/src/vol2_pillars9_to_12_audio_dtp_cad_hypermedia/audio_and_dtp.rs:267` | - |  |
| `impl AssetHost<'_>::v2_1124_waveguide_foley` | 2 | `crates/asset-production-vibe/src/vol2_pillars9_to_12_audio_dtp_cad_hypermedia/audio_and_dtp.rs:285` | - |  |
| `impl AssetHost<'_>::v2_1125_multisample_rr` | 2 | `crates/asset-production-vibe/src/vol2_pillars9_to_12_audio_dtp_cad_hypermedia/audio_and_dtp.rs:304` | - |  |
| `impl AssetHost<'_>::v2_1126_slice_rex_patch` | 2 | `crates/asset-production-vibe/src/vol2_pillars9_to_12_audio_dtp_cad_hypermedia/audio_and_dtp.rs:321` | - |  |
| `impl AssetHost<'_>::v2_1127_ui_earcons` | 2 | `crates/asset-production-vibe/src/vol2_pillars9_to_12_audio_dtp_cad_hypermedia/audio_and_dtp.rs:340` | - |  |
| `impl AssetHost<'_>::v2_1128_adr_revoice` | 2 | `crates/asset-production-vibe/src/vol2_pillars9_to_12_audio_dtp_cad_hypermedia/audio_and_dtp.rs:359` | - |  |
| `impl AssetHost<'_>::v2_1129_consent_tts` | 2 | `crates/asset-production-vibe/src/vol2_pillars9_to_12_audio_dtp_cad_hypermedia/audio_and_dtp.rs:377` | - |  |
| `impl AssetHost<'_>::v2_1130_arp_groove` | 2 | `crates/asset-production-vibe/src/vol2_pillars9_to_12_audio_dtp_cad_hypermedia/audio_and_dtp.rs:399` | - |  |
| `impl AssetHost<'_>::v2_1131_poly_audio_midi` | 2 | `crates/asset-production-vibe/src/vol2_pillars9_to_12_audio_dtp_cad_hypermedia/audio_and_dtp.rs:418` | - |  |
| `impl AssetHost<'_>::v2_1132_sound_cue_rtpc` | 2 | `crates/asset-production-vibe/src/vol2_pillars9_to_12_audio_dtp_cad_hypermedia/audio_and_dtp.rs:435` | - |  |
| `impl AssetHost<'_>::v2_1133_music_stems` | 2 | `crates/asset-production-vibe/src/vol2_pillars9_to_12_audio_dtp_cad_hypermedia/audio_and_dtp.rs:453` | - |  |
| `impl AssetHost<'_>::v2_1134_portal_diffraction` | 2 | `crates/asset-production-vibe/src/vol2_pillars9_to_12_audio_dtp_cad_hypermedia/audio_and_dtp.rs:471` | - |  |
| `impl AssetHost<'_>::v2_1135_voice_steal_hdr` | 2 | `crates/asset-production-vibe/src/vol2_pillars9_to_12_audio_dtp_cad_hypermedia/audio_and_dtp.rs:492` | - |  |
| `impl AssetHost<'_>::v2_1136_sofa_hrtf_adm` | 2 | `crates/asset-production-vibe/src/vol2_pillars9_to_12_audio_dtp_cad_hypermedia/audio_and_dtp.rs:512` | - |  |
| `impl AssetHost<'_>::v2_1137_audio_codecs` | 2 | `crates/asset-production-vibe/src/vol2_pillars9_to_12_audio_dtp_cad_hypermedia/audio_and_dtp.rs:531` | - |  |
| `impl AssetHost<'_>::v2_1138_text_wrap_contour` | 2 | `crates/asset-production-vibe/src/vol2_pillars9_to_12_audio_dtp_cad_hypermedia/audio_and_dtp.rs:555` | - |  |
| `impl AssetHost<'_>::v2_1139_master_pages_toc` | 2 | `crates/asset-production-vibe/src/vol2_pillars9_to_12_audio_dtp_cad_hypermedia/audio_and_dtp.rs:568` | - |  |
| `impl AssetHost<'_>::v2_1140_cjk_vertical_ruby` | 2 | `crates/asset-production-vibe/src/vol2_pillars9_to_12_audio_dtp_cad_hypermedia/audio_and_dtp.rs:584` | - |  |
| `impl AssetHost<'_>::v2_1141_cmyk_impose` | 2 | `crates/asset-production-vibe/src/vol2_pillars9_to_12_audio_dtp_cad_hypermedia/audio_and_dtp.rs:599` | - |  |
| `impl AssetHost<'_>::v2_1142_fefco_dieline` | 2 | `crates/asset-production-vibe/src/vol2_pillars9_to_12_audio_dtp_cad_hypermedia/audio_and_dtp.rs:617` | - |  |
| `impl AssetHost<'_>::v2_1143_epub3_bundle` | 2 | `crates/asset-production-vibe/src/vol2_pillars9_to_12_audio_dtp_cad_hypermedia/audio_and_dtp.rs:643` | - |  |
| `impl AssetHost<'_>::v2_1144_var_colrv1_font` | 2 | `crates/asset-production-vibe/src/vol2_pillars9_to_12_audio_dtp_cad_hypermedia/audio_and_dtp.rs:657` | - |  |
| `impl AssetHost<'_>::v2_1145_subset_woff2` | 2 | `crates/asset-production-vibe/src/vol2_pillars9_to_12_audio_dtp_cad_hypermedia/audio_and_dtp.rs:672` | - |  |
| `impl AssetHost<'_>::v2_1146_scientific_plot` | 2 | `crates/asset-production-vibe/src/vol2_pillars9_to_12_audio_dtp_cad_hypermedia/audio_and_dtp.rs:686` | - |  |
| `impl AssetHost<'_>::v2_1147_sankey_network` | 2 | `crates/asset-production-vibe/src/vol2_pillars9_to_12_audio_dtp_cad_hypermedia/audio_and_dtp.rs:702` | - |  |
| `impl AssetHost<'_>::v2_1148_carto_map_sheet` | 2 | `crates/asset-production-vibe/src/vol2_pillars9_to_12_audio_dtp_cad_hypermedia/audio_and_dtp.rs:719` | - |  |
| `impl AssetHost<'_>::v2_1149_domain_notation` | 2 | `crates/asset-production-vibe/src/vol2_pillars9_to_12_audio_dtp_cad_hypermedia/audio_and_dtp.rs:736` | - |  |
| `impl AssetHost<'_>::v2_1150_design_tokens` | 2 | `crates/asset-production-vibe/src/vol2_pillars9_to_12_audio_dtp_cad_hypermedia/audio_and_dtp.rs:751` | - |  |
| `impl AssetHost<'_>::v2_1151_penpot_figma` | 2 | `crates/asset-production-vibe/src/vol2_pillars9_to_12_audio_dtp_cad_hypermedia/audio_and_dtp.rs:765` | - |  |
| `impl AssetHost<'_>::v2_1152_export_web_bundle` | 2 | `crates/asset-production-vibe/src/vol2_pillars9_to_12_audio_dtp_cad_hypermedia/audio_and_dtp.rs:779` | - |  |
| `impl AssetHost<'_>::v2_1153_smart_animate` | 2 | `crates/asset-production-vibe/src/vol2_pillars9_to_12_audio_dtp_cad_hypermedia/audio_and_dtp.rs:792` | - |  |
| `impl AssetHost<'_>::v2_1154_breakpoints_audit` | 2 | `crates/asset-production-vibe/src/vol2_pillars9_to_12_audio_dtp_cad_hypermedia/audio_and_dtp.rs:809` | - |  |
| `impl AssetHost<'_>::v2_1155_prototype_fsm` | 2 | `crates/asset-production-vibe/src/vol2_pillars9_to_12_audio_dtp_cad_hypermedia/audio_and_dtp.rs:823` | - |  |
| `impl AssetHost<'_>::v2_1156_doc_redline` | 2 | `crates/asset-production-vibe/src/vol2_pillars9_to_12_audio_dtp_cad_hypermedia/audio_and_dtp.rs:836` | - |  |
| `impl AssetHost<'_>::v2_1157_multi_dpi_icons` | 2 | `crates/asset-production-vibe/src/vol2_pillars9_to_12_audio_dtp_cad_hypermedia/audio_and_dtp.rs:850` | - |  |
| `impl AssetHost<'_>::v2_1158_import_markup` | 2 | `crates/asset-production-vibe/src/vol2_pillars9_to_12_audio_dtp_cad_hypermedia/audio_and_dtp.rs:867` | - |  |
| `impl AssetHost<'_>::try_invoke_w14_part2` | 3 | `crates/asset-production-vibe/src/vol2_pillars9_to_12_audio_dtp_cad_hypermedia/cad_bim_hypermedia_ai.rs:21` | - |  |
| `impl AssetHost<'_>::v2_1159_brep_var_fillet` | 2 | `crates/asset-production-vibe/src/vol2_pillars9_to_12_audio_dtp_cad_hypermedia/cad_bim_hypermedia_ai.rs:59` | - |  |
| `impl AssetHost<'_>::v2_1160_brep_shell_draft` | 2 | `crates/asset-production-vibe/src/vol2_pillars9_to_12_audio_dtp_cad_hypermedia/cad_bim_hypermedia_ai.rs:82` | - |  |
| `impl AssetHost<'_>::v2_1161_helix_iso_thread` | 2 | `crates/asset-production-vibe/src/vol2_pillars9_to_12_audio_dtp_cad_hypermedia/cad_bim_hypermedia_ai.rs:106` | - |  |
| `impl AssetHost<'_>::v2_1162_nurbs_g2_zebra` | 2 | `crates/asset-production-vibe/src/vol2_pillars9_to_12_audio_dtp_cad_hypermedia/cad_bim_hypermedia_ai.rs:135` | - |  |
| `impl AssetHost<'_>::v2_1163_gear_cam_powertrain` | 2 | `crates/asset-production-vibe/src/vol2_pillars9_to_12_audio_dtp_cad_hypermedia/cad_bim_hypermedia_ai.rs:158` | - |  |
| `impl AssetHost<'_>::v2_1164_cad_mates_bom` | 2 | `crates/asset-production-vibe/src/vol2_pillars9_to_12_audio_dtp_cad_hypermedia/cad_bim_hypermedia_ai.rs:186` | - |  |
| `impl AssetHost<'_>::v2_1165_sheet_metal_kfactor` | 2 | `crates/asset-production-vibe/src/vol2_pillars9_to_12_audio_dtp_cad_hypermedia/cad_bim_hypermedia_ai.rs:211` | - |  |
| `impl AssetHost<'_>::v2_1166_bim_roof_curtainwall` | 2 | `crates/asset-production-vibe/src/vol2_pillars9_to_12_audio_dtp_cad_hypermedia/cad_bim_hypermedia_ai.rs:236` | - |  |
| `impl AssetHost<'_>::v2_1167_bim_solar_daylight` | 2 | `crates/asset-production-vibe/src/vol2_pillars9_to_12_audio_dtp_cad_hypermedia/cad_bim_hypermedia_ai.rs:263` | - |  |
| `impl AssetHost<'_>::v2_1168_bim_thermal_hvac` | 2 | `crates/asset-production-vibe/src/vol2_pillars9_to_12_audio_dtp_cad_hypermedia/cad_bim_hypermedia_ai.rs:291` | - |  |
| `impl AssetHost<'_>::v2_1169_bim_qto_schedule` | 2 | `crates/asset-production-vibe/src/vol2_pillars9_to_12_audio_dtp_cad_hypermedia/cad_bim_hypermedia_ai.rs:322` | - |  |
| `impl AssetHost<'_>::v2_1170_scan_to_bim` | 2 | `crates/asset-production-vibe/src/vol2_pillars9_to_12_audio_dtp_cad_hypermedia/cad_bim_hypermedia_ai.rs:348` | - |  |
| `impl AssetHost<'_>::v2_1171_hypervideo_hotspots` | 2 | `crates/asset-production-vibe/src/vol2_pillars9_to_12_audio_dtp_cad_hypermedia/cad_bim_hypermedia_ai.rs:372` | - |  |
| `impl AssetHost<'_>::v2_1172_forced_phoneme_align` | 2 | `crates/asset-production-vibe/src/vol2_pillars9_to_12_audio_dtp_cad_hypermedia/cad_bim_hypermedia_ai.rs:385` | - |  |
| `impl AssetHost<'_>::v2_1173_branching_lesson` | 2 | `crates/asset-production-vibe/src/vol2_pillars9_to_12_audio_dtp_cad_hypermedia/cad_bim_hypermedia_ai.rs:399` | - |  |
| `impl AssetHost<'_>::v2_1174_audio_description` | 2 | `crates/asset-production-vibe/src/vol2_pillars9_to_12_audio_dtp_cad_hypermedia/cad_bim_hypermedia_ai.rs:412` | - |  |
| `impl AssetHost<'_>::v2_1175_second_screen_sync` | 2 | `crates/asset-production-vibe/src/vol2_pillars9_to_12_audio_dtp_cad_hypermedia/cad_bim_hypermedia_ai.rs:427` | - |  |
| `impl AssetHost<'_>::v2_1176_scrollytelling_3d` | 2 | `crates/asset-production-vibe/src/vol2_pillars9_to_12_audio_dtp_cad_hypermedia/cad_bim_hypermedia_ai.rs:441` | - |  |
| `impl AssetHost<'_>::v2_1177_multimodal_diff` | 2 | `crates/asset-production-vibe/src/vol2_pillars9_to_12_audio_dtp_cad_hypermedia/cad_bim_hypermedia_ai.rs:454` | - |  |
| `impl AssetHost<'_>::v2_1178_multi_embodiment` | 2 | `crates/asset-production-vibe/src/vol2_pillars9_to_12_audio_dtp_cad_hypermedia/cad_bim_hypermedia_ai.rs:471` | - |  |
| `impl AssetHost<'_>::v2_1179_replay_capsule` | 2 | `crates/asset-production-vibe/src/vol2_pillars9_to_12_audio_dtp_cad_hypermedia/cad_bim_hypermedia_ai.rs:483` | - |  |
| `impl AssetHost<'_>::v2_1180_attribution_bill` | 2 | `crates/asset-production-vibe/src/vol2_pillars9_to_12_audio_dtp_cad_hypermedia/cad_bim_hypermedia_ai.rs:497` | - |  |
| `impl AssetHost<'_>::v2_1181_conditioning_dag` | 2 | `crates/asset-production-vibe/src/vol2_pillars9_to_12_audio_dtp_cad_hypermedia/cad_bim_hypermedia_ai.rs:512` | - |  |
| `impl AssetHost<'_>::v2_1182_hnsw_asset_search` | 2 | `crates/asset-production-vibe/src/vol2_pillars9_to_12_audio_dtp_cad_hypermedia/cad_bim_hypermedia_ai.rs:527` | - |  |
| `impl AssetHost<'_>::v2_1183_synthetic_dataset` | 2 | `crates/asset-production-vibe/src/vol2_pillars9_to_12_audio_dtp_cad_hypermedia/cad_bim_hypermedia_ai.rs:542` | - |  |
| `impl AssetHost<'_>::v2_1184_croissant_webdataset` | 2 | `crates/asset-production-vibe/src/vol2_pillars9_to_12_audio_dtp_cad_hypermedia/cad_bim_hypermedia_ai.rs:558` | - |  |
| `impl AssetHost<'_>::v2_1185_wiki_api_xliff` | 2 | `crates/asset-production-vibe/src/vol2_pillars9_to_12_audio_dtp_cad_hypermedia/cad_bim_hypermedia_ai.rs:573` | - |  |
| `impl AssetHost<'_>::v2_1186_xmp_c2pa_sidecars` | 2 | `crates/asset-production-vibe/src/vol2_pillars9_to_12_audio_dtp_cad_hypermedia/cad_bim_hypermedia_ai.rs:586` | - |  |
| `impl AssetHost<'_>::try_invoke_vol2_wave14` | 3 | `crates/asset-production-vibe/src/vol2_pillars9_to_12_audio_dtp_cad_hypermedia/mod.rs:16` | - |  |
| `check_fields` | 2 | `crates/asset-production-vibe/src/vol2_pillars9_to_12_audio_dtp_cad_hypermedia/mod.rs:28` | - |  |
| `opt_str` | 3 | `crates/asset-production-vibe/src/vol2_pillars9_to_12_audio_dtp_cad_hypermedia/mod.rs:33` | - |  |
| `opt_i64` | 5 | `crates/asset-production-vibe/src/vol2_pillars9_to_12_audio_dtp_cad_hypermedia/mod.rs:41` | - |  |
| `opt_f64` | 5 | `crates/asset-production-vibe/src/vol2_pillars9_to_12_audio_dtp_cad_hypermedia/mod.rs:55` | - |  |
| `opt_bool` | 3 | `crates/asset-production-vibe/src/vol2_pillars9_to_12_audio_dtp_cad_hypermedia/mod.rs:69` | - |  |
| `vol2_wave14_all_74_morphisms_deterministic_and_fail_closed` | 0 | `crates/asset-production-vibe/src/vol2_pillars9_to_12_audio_dtp_cad_hypermedia/tests.rs:88` | - |  |
| `vol2_wave14_m3_audio_wav_flac_fefco_bim_ifc_verified` | 0 | `crates/asset-production-vibe/src/vol2_pillars9_to_12_audio_dtp_cad_hypermedia/tests.rs:122` | - |  |
| `impl AssetHost<'_>::invoke_transform_crs_datum_and_geoid_undulation` | 2 | `crates/asset-production-vibe/src/vol3_pillar13a_openworld_geodesy_geospatial/geodesy_geospatial.rs:27` | - | #645 `hypermedia.geodesy.transform_crs_datum_and_geoid_undulation` |
| `impl AssetHost<'_>::invoke_fuse_multires_lidar_dem_and_bathymetry` | 2 | `crates/asset-production-vibe/src/vol3_pillar13a_openworld_geodesy_geospatial/geodesy_geospatial.rs:81` | - | #646 `hypermedia.geodesy.fuse_multires_lidar_dem_and_bathymetry` |
| `impl AssetHost<'_>::invoke_compute_multiscale_geomorphometry_landforms` | 2 | `crates/asset-production-vibe/src/vol3_pillar13a_openworld_geodesy_geospatial/geodesy_geospatial.rs:127` | - | #647 `hypermedia.geodesy.compute_multiscale_geomorphometry_landforms` |
| `impl AssetHost<'_>::invoke_solve_gravity_anomaly_and_magnetic_igrf` | 2 | `crates/asset-production-vibe/src/vol3_pillar13a_openworld_geodesy_geospatial/geodesy_geospatial.rs:175` | numerics | #648 `hypermedia.geodesy.solve_gravity_anomaly_and_magnetic_igrf` |
| `impl AssetHost<'_>::invoke_evolve_alluvial_meander_and_coastal_cliff` | 2 | `crates/asset-production-vibe/src/vol3_pillar13a_openworld_geodesy_geospatial/geodesy_geospatial.rs:219` | - | #649 `hypermedia.geodesy.evolve_alluvial_meander_and_coastal_cliff` |
| `impl AssetHost<'_>::invoke_synthesize_procedural_tectonic_continent` | 2 | `crates/asset-production-vibe/src/vol3_pillar13a_openworld_geodesy_geospatial/geodesy_geospatial.rs:260` | - | #650 `hypermedia.geodesy.synthesize_procedural_tectonic_continent` |
| `impl AssetHost<'_>::invoke_ingest_stac_cog_netcdf_zarr_datacube` | 2 | `crates/asset-production-vibe/src/vol3_pillar13a_openworld_geodesy_geospatial/geodesy_geospatial.rs:300` | - | #651 `qualia.geospatial.ingest_stac_cog_netcdf_zarr_datacube` |
| `impl AssetHost<'_>::invoke_build_pmtiles_mvt_vector_pyramid` | 2 | `crates/asset-production-vibe/src/vol3_pillar13a_openworld_geodesy_geospatial/geodesy_geospatial.rs:338` | - | #652 `qualia.geospatial.build_pmtiles_mvt_vector_pyramid` |
| `impl AssetHost<'_>::invoke_compute_viewshed_solar_horizon_and_fresnel` | 2 | `crates/asset-production-vibe/src/vol3_pillar13a_openworld_geodesy_geospatial/geodesy_geospatial.rs:374` | - | #653 `qualia.geospatial.compute_viewshed_solar_horizon_and_fresnel` |
| `impl AssetHost<'_>::invoke_delineate_watershed_strahler_and_flood_inundation` | 2 | `crates/asset-production-vibe/src/vol3_pillar13a_openworld_geodesy_geospatial/geodesy_geospatial.rs:413` | - | #654 `qualia.geospatial.delineate_watershed_strahler_and_flood_inundation` |
| `impl AssetHost<'_>::invoke_solve_circuitscape_habitat_and_least_cost_corridor` | 2 | `crates/asset-production-vibe/src/vol3_pillar13a_openworld_geodesy_geospatial/geodesy_geospatial.rs:453` | numerics | #655 `qualia.geospatial.solve_circuitscape_habitat_and_least_cost_corridor` |
| `impl AssetHost<'_>::invoke_map_match_gps_trajectories_and_spacetime_prism` | 2 | `crates/asset-production-vibe/src/vol3_pillar13a_openworld_geodesy_geospatial/geodesy_geospatial.rs:492` | - | #656 `qualia.geospatial.map_match_gps_trajectories_and_spacetime_prism` |
| `check_fields` | 2 | `crates/asset-production-vibe/src/vol3_pillar13a_openworld_geodesy_geospatial/mod.rs:15` | - |  |
| `sha256_hex` | 1 | `crates/asset-production-vibe/src/vol3_pillar13a_openworld_geodesy_geospatial/mod.rs:20` | - |  |
| `store_encoded` | 4 | `crates/asset-production-vibe/src/vol3_pillar13a_openworld_geodesy_geospatial/mod.rs:32` | - |  |
| `opt_str` | 3 | `crates/asset-production-vibe/src/vol3_pillar13a_openworld_geodesy_geospatial/mod.rs:48` | - |  |
| `opt_bool` | 3 | `crates/asset-production-vibe/src/vol3_pillar13a_openworld_geodesy_geospatial/mod.rs:56` | - |  |
| `opt_i64` | 5 | `crates/asset-production-vibe/src/vol3_pillar13a_openworld_geodesy_geospatial/mod.rs:64` | - |  |
| `opt_f64` | 5 | `crates/asset-production-vibe/src/vol3_pillar13a_openworld_geodesy_geospatial/mod.rs:77` | - |  |
| `geodetic_to_ecef` | 3 | `crates/asset-production-vibe/src/vol3_pillar13a_openworld_geodesy_geospatial/openworld.rs:22` | - |  |
| `impl AssetHost<'_>::invoke_rebase_floating_origin_ecef_enu` | 2 | `crates/asset-production-vibe/src/vol3_pillar13a_openworld_geodesy_geospatial/openworld.rs:37` | - | #629 `qualia.openworld.rebase_floating_origin_ecef_enu` |
| `impl AssetHost<'_>::invoke_build_spherical_clipmap_lod_rings` | 2 | `crates/asset-production-vibe/src/vol3_pillar13a_openworld_geodesy_geospatial/openworld.rs:104` | - | #630 `qualia.openworld.build_spherical_clipmap_lod_rings` |
| `impl AssetHost<'_>::invoke_stream_predictive_world_cells_hmc` | 2 | `crates/asset-production-vibe/src/vol3_pillar13a_openworld_geodesy_geospatial/openworld.rs:158` | - | #631 `qualia.openworld.stream_predictive_world_cells_hmc` |
| `impl AssetHost<'_>::invoke_partition_aoi_interest_and_priority_sync` | 2 | `crates/asset-production-vibe/src/vol3_pillar13a_openworld_geodesy_geospatial/openworld.rs:208` | - | #632 `qualia.openworld.partition_aoi_interest_and_priority_sync` |
| `impl AssetHost<'_>::invoke_handoff_seamless_zone_authority_lease` | 2 | `crates/asset-production-vibe/src/vol3_pillar13a_openworld_geodesy_geospatial/openworld.rs:255` | - | #633 `qualia.openworld.handoff_seamless_zone_authority_lease` |
| `impl AssetHost<'_>::invoke_reconcile_client_prediction_pga_dead_reckoning` | 2 | `crates/asset-production-vibe/src/vol3_pillar13a_openworld_geodesy_geospatial/openworld.rs:292` | - | #634 `qualia.openworld.reconcile_client_prediction_pga_dead_reckoning` |
| `impl AssetHost<'_>::invoke_merge_persistent_world_crdt_deltas` | 2 | `crates/asset-production-vibe/src/vol3_pillar13a_openworld_geodesy_geospatial/openworld.rs:329` | - | #635 `qualia.openworld.merge_persistent_world_crdt_deltas` |
| `impl AssetHost<'_>::invoke_witness_deterministic_physics_anticheat` | 2 | `crates/asset-production-vibe/src/vol3_pillar13a_openworld_geodesy_geospatial/openworld.rs:367` | physics | #636 `qualia.openworld.witness_deterministic_physics_anticheat` |
| `impl AssetHost<'_>::invoke_route_diegetic_spatial_voice_hoa_opus` | 2 | `crates/asset-production-vibe/src/vol3_pillar13a_openworld_geodesy_geospatial/openworld.rs:404` | - | #637 `qualia.openworld.route_diegetic_spatial_voice_hoa_opus` |
| `impl AssetHost<'_>::invoke_enforce_parcel_sanctuary_commons_boundary` | 2 | `crates/asset-production-vibe/src/vol3_pillar13a_openworld_geodesy_geospatial/openworld.rs:453` | - | #638 `qualia.openworld.enforce_parcel_sanctuary_commons_boundary` |
| `impl AssetHost<'_>::invoke_hydrate_dehydrate_offscreen_aliveness` | 2 | `crates/asset-production-vibe/src/vol3_pillar13a_openworld_geodesy_geospatial/openworld.rs:493` | - | #639 `qualia.openworld.hydrate_dehydrate_offscreen_aliveness` |
| `impl AssetHost<'_>::invoke_carve_spline_roads_rivers_bridges_tunnels` | 2 | `crates/asset-production-vibe/src/vol3_pillar13a_openworld_geodesy_geospatial/openworld.rs:530` | - | #640 `qualia.openworld.carve_spline_roads_rivers_bridges_tunnels` |
| `impl AssetHost<'_>::invoke_compose_enterable_interior_exterior_portals` | 2 | `crates/asset-production-vibe/src/vol3_pillar13a_openworld_geodesy_geospatial/openworld.rs:571` | - | #641 `qualia.openworld.compose_enterable_interior_exterior_portals` |
| `impl AssetHost<'_>::invoke_accumulate_dynamic_weather_surface_states` | 2 | `crates/asset-production-vibe/src/vol3_pillar13a_openworld_geodesy_geospatial/openworld.rs:608` | - | #642 `qualia.openworld.accumulate_dynamic_weather_surface_states` |
| `impl AssetHost<'_>::invoke_orchestrate_emergent_world_event_director` | 2 | `crates/asset-production-vibe/src/vol3_pillar13a_openworld_geodesy_geospatial/openworld.rs:654` | - | #643 `qualia.openworld.orchestrate_emergent_world_event_director` |
| `impl AssetHost<'_>::invoke_project_diegetic_wayfinding_and_cartography` | 2 | `crates/asset-production-vibe/src/vol3_pillar13a_openworld_geodesy_geospatial/openworld.rs:696` | - | #644 `qualia.openworld.project_diegetic_wayfinding_and_cartography` |
| `empty_args` | 0 | `crates/asset-production-vibe/src/vol3_pillar13a_openworld_geodesy_geospatial/tests.rs:8` | - |  |
| `make_host` | 2 | `crates/asset-production-vibe/src/vol3_pillar13a_openworld_geodesy_geospatial/tests.rs:12` | - |  |
| `vol3_pillar13a_all_28_openworld_geodesy_geospatial_morphisms_invoke_and_verify` | 0 | `crates/asset-production-vibe/src/vol3_pillar13a_openworld_geodesy_geospatial/tests.rs:23` | - |  |
| `impl AssetHost<'_>::invoke_integrate_symplectic_nbody_and_spice_ephemeris` | 2 | `crates/asset-production-vibe/src/vol3_pillar13b_cosmos_earth_urban/cosmos_env_infra.rs:16` | - | #657 `hypermedia.cosmos.integrate_symplectic_nbody_and_spice_ephemeris` |
| `impl AssetHost<'_>::invoke_synthesize_cratered_airless_regolith_and_exosphere` | 2 | `crates/asset-production-vibe/src/vol3_pillar13b_cosmos_earth_urban/cosmos_env_infra.rs:78` | - | #658 `hypermedia.cosmos.synthesize_cratered_airless_regolith_and_exosphere` |
| `impl AssetHost<'_>::invoke_step_magnetosphere_bowshock_and_aurora_oval` | 2 | `crates/asset-production-vibe/src/vol3_pillar13b_cosmos_earth_urban/cosmos_env_infra.rs:118` | - | #659 `hypermedia.cosmos.step_magnetosphere_bowshock_and_aurora_oval` |
| `impl AssetHost<'_>::invoke_model_exoplanet_transit_rv_and_transmission_spectrum` | 2 | `crates/asset-production-vibe/src/vol3_pillar13b_cosmos_earth_urban/cosmos_env_infra.rs:159` | - | #660 `hypermedia.cosmos.model_exoplanet_transit_rv_and_transmission_spectrum` |
| `impl AssetHost<'_>::invoke_project_gaia_hipparcos_starfield_and_constellations` | 2 | `crates/asset-production-vibe/src/vol3_pillar13b_cosmos_earth_urban/cosmos_env_infra.rs:201` | - | #661 `hypermedia.cosmos.project_gaia_hipparcos_starfield_and_constellations` |
| `impl AssetHost<'_>::invoke_solve_orbital_attitude_reaction_wheels_and_thermal` | 2 | `crates/asset-production-vibe/src/vol3_pillar13b_cosmos_earth_urban/cosmos_env_infra.rs:238` | numerics | #662 `hypermedia.cosmos.solve_orbital_attitude_reaction_wheels_and_thermal` |
| `impl AssetHost<'_>::invoke_solve_catchment_richards_vadose_and_groundwater` | 2 | `crates/asset-production-vibe/src/vol3_pillar13b_cosmos_earth_urban/cosmos_env_infra.rs:278` | numerics | #663 `qualia.environment.solve_catchment_richards_vadose_and_groundwater` |
| `impl AssetHost<'_>::invoke_simulate_wildland_urban_ember_spotfire_and_smoke` | 2 | `crates/asset-production-vibe/src/vol3_pillar13b_cosmos_earth_urban/cosmos_env_infra.rs:316` | physics | #664 `qualia.environment.simulate_wildland_urban_ember_spotfire_and_smoke` |
| `impl AssetHost<'_>::invoke_solve_coastal_swan_waves_rip_currents_and_sediment` | 2 | `crates/asset-production-vibe/src/vol3_pillar13b_cosmos_earth_urban/cosmos_env_infra.rs:352` | numerics | #665 `qualia.environment.solve_coastal_swan_waves_rip_currents_and_sediment` |
| `impl AssetHost<'_>::invoke_evaluate_urban_canyon_mrt_and_utci_comfort` | 2 | `crates/asset-production-vibe/src/vol3_pillar13b_cosmos_earth_urban/cosmos_env_infra.rs:393` | - | #666 `qualia.environment.evaluate_urban_canyon_mrt_and_utci_comfort` |
| `impl AssetHost<'_>::invoke_step_century_soil_carbon_nitrogen_phosphorus` | 2 | `crates/asset-production-vibe/src/vol3_pillar13b_cosmos_earth_urban/cosmos_env_infra.rs:439` | - | #667 `qualia.environment.step_century_soil_carbon_nitrogen_phosphorus` |
| `impl AssetHost<'_>::invoke_model_light_skyglow_and_noise_pollution_sheds` | 2 | `crates/asset-production-vibe/src/vol3_pillar13b_cosmos_earth_urban/cosmos_env_infra.rs:480` | - | #668 `qualia.environment.model_light_skyglow_and_noise_pollution_sheds` |
| `impl AssetHost<'_>::invoke_solve_ac_dc_optimal_power_flow_and_grid_stability` | 2 | `crates/asset-production-vibe/src/vol3_pillar13b_cosmos_earth_urban/cosmos_env_infra.rs:516` | numerics | #669 `qualia.infrastructure.solve_ac_dc_optimal_power_flow_and_grid_stability` |
| `impl AssetHost<'_>::invoke_assign_multimodal_equilibrium_transit_network` | 2 | `crates/asset-production-vibe/src/vol3_pillar13b_cosmos_earth_urban/cosmos_env_infra.rs:555` | economics | #670 `hypermedia.infrastructure.assign_multimodal_equilibrium_transit_network` |
| `impl AssetHost<'_>::invoke_solve_district_heating_cooling_and_sewer_swmm` | 2 | `crates/asset-production-vibe/src/vol3_pillar13b_cosmos_earth_urban/cosmos_env_infra.rs:591` | numerics | #671 `hypermedia.infrastructure.solve_district_heating_cooling_and_sewer_swmm` |
| `impl AssetHost<'_>::invoke_monitor_bridge_dam_structural_health_twin` | 2 | `crates/asset-production-vibe/src/vol3_pillar13b_cosmos_earth_urban/cosmos_env_infra.rs:627` | - | #672 `qualia.infrastructure.monitor_bridge_dam_structural_health_twin` |
| `impl AssetHost<'_>::invoke_plan_fiber_5g_lora_mesh_coverage` | 2 | `crates/asset-production-vibe/src/vol3_pillar13b_cosmos_earth_urban/cosmos_env_infra.rs:661` | computational geometry | #673 `qualia.infrastructure.plan_fiber_5g_lora_mesh_coverage` |
| `impl AssetHost<'_>::invoke_optimize_circular_material_waste_and_fleet_vrp` | 2 | `crates/asset-production-vibe/src/vol3_pillar13b_cosmos_earth_urban/cosmos_env_infra.rs:699` | - | #674 `qualia.infrastructure.optimize_circular_material_waste_and_fleet_vrp` |
| `check_fields` | 2 | `crates/asset-production-vibe/src/vol3_pillar13b_cosmos_earth_urban/mod.rs:16` | - |  |
| `sha256_hex` | 1 | `crates/asset-production-vibe/src/vol3_pillar13b_cosmos_earth_urban/mod.rs:21` | - |  |
| `opt_i64` | 5 | `crates/asset-production-vibe/src/vol3_pillar13b_cosmos_earth_urban/mod.rs:33` | - |  |
| `opt_f64` | 5 | `crates/asset-production-vibe/src/vol3_pillar13b_cosmos_earth_urban/mod.rs:46` | - |  |
| `impl AssetHost<'_>::invoke_step_baroclinic_ocean_circulation_and_upwelling` | 2 | `crates/asset-production-vibe/src/vol3_pillar13b_cosmos_earth_urban/ocean_meteo_geo_urban.rs:16` | - | #675 `qualia.oceanography.step_baroclinic_ocean_circulation_and_upwelling` |
| `impl AssetHost<'_>::invoke_synthesize_directional_jonswap_swell_and_rogue_waves` | 2 | `crates/asset-production-vibe/src/vol3_pillar13b_cosmos_earth_urban/ocean_meteo_geo_urban.rs:51` | - | #676 `qualia.oceanography.synthesize_directional_jonswap_swell_and_rogue_waves` |
| `impl AssetHost<'_>::invoke_solve_marine_carbonate_aragonite_and_npzd` | 2 | `crates/asset-production-vibe/src/vol3_pillar13b_cosmos_earth_urban/ocean_meteo_geo_urban.rs:88` | numerics | #677 `qualia.oceanography.solve_marine_carbonate_aragonite_and_npzd` |
| `impl AssetHost<'_>::invoke_propagate_acoustic_sofar_and_tsunami_shallow_water` | 2 | `crates/asset-production-vibe/src/vol3_pillar13b_cosmos_earth_urban/ocean_meteo_geo_urban.rs:125` | - | #678 `qualia.oceanography.propagate_acoustic_sofar_and_tsunami_shallow_water` |
| `impl AssetHost<'_>::invoke_step_mesoscale_compressible_weather_fronts` | 2 | `crates/asset-production-vibe/src/vol3_pillar13b_cosmos_earth_urban/ocean_meteo_geo_urban.rs:164` | - | #679 `qualia.meteorology.step_mesoscale_compressible_weather_fronts` |
| `impl AssetHost<'_>::invoke_step_two_moment_cloud_microphysics_and_lightning` | 2 | `crates/asset-production-vibe/src/vol3_pillar13b_cosmos_earth_urban/ocean_meteo_geo_urban.rs:203` | - | #680 `qualia.meteorology.step_two_moment_cloud_microphysics_and_lightning` |
| `impl AssetHost<'_>::invoke_render_volumetric_cloudscape_and_weather_radar` | 2 | `crates/asset-production-vibe/src/vol3_pillar13b_cosmos_earth_urban/ocean_meteo_geo_urban.rs:236` | - | #681 `qualia.meteorology.render_volumetric_cloudscape_and_weather_radar` |
| `impl AssetHost<'_>::invoke_generate_stochastic_weather_year_epw` | 2 | `crates/asset-production-vibe/src/vol3_pillar13b_cosmos_earth_urban/ocean_meteo_geo_urban.rs:270` | - | #682 `qualia.meteorology.generate_stochastic_weather_year_epw` |
| `impl AssetHost<'_>::invoke_build_implicit_3d_stratigraphic_fault_fold_model` | 2 | `crates/asset-production-vibe/src/vol3_pillar13b_cosmos_earth_urban/ocean_meteo_geo_urban.rs:313` | - | #683 `qualia.geology.build_implicit_3d_stratigraphic_fault_fold_model` |
| `impl AssetHost<'_>::invoke_grow_karst_cave_conduits_and_speleothems` | 2 | `crates/asset-production-vibe/src/vol3_pillar13b_cosmos_earth_urban/ocean_meteo_geo_urban.rs:352` | - | #684 `qualia.geology.grow_karst_cave_conduits_and_speleothems` |
| `impl AssetHost<'_>::invoke_simulate_lahar_debris_flow_and_ash_tephra` | 2 | `crates/asset-production-vibe/src/vol3_pillar13b_cosmos_earth_urban/ocean_meteo_geo_urban.rs:388` | physics | #685 `qualia.geology.simulate_lahar_debris_flow_and_ash_tephra` |
| `impl AssetHost<'_>::invoke_classify_petrology_mineral_assemblage_and_ore_grade` | 2 | `crates/asset-production-vibe/src/vol3_pillar13b_cosmos_earth_urban/ocean_meteo_geo_urban.rs:426` | - | #686 `qualia.geology.classify_petrology_mineral_assemblage_and_ore_grade` |
| `impl AssetHost<'_>::invoke_subdivide_cadastral_parcels_and_street_blocks` | 2 | `crates/asset-production-vibe/src/vol3_pillar13b_cosmos_earth_urban/ocean_meteo_geo_urban.rs:479` | - | #687 `qualia.urbanism.subdivide_cadastral_parcels_and_street_blocks` |
| `impl AssetHost<'_>::invoke_solve_solar_setback_envelope_and_form_code` | 2 | `crates/asset-production-vibe/src/vol3_pillar13b_cosmos_earth_urban/ocean_meteo_geo_urban.rs:517` | numerics | #688 `qualia.urbanism.solve_solar_setback_envelope_and_form_code` |
| `impl AssetHost<'_>::invoke_analyze_space_syntax_isovist_and_walkability` | 2 | `crates/asset-production-vibe/src/vol3_pillar13b_cosmos_earth_urban/ocean_meteo_geo_urban.rs:553` | - | #689 `qualia.urbanism.analyze_space_syntax_isovist_and_walkability` |
| `impl AssetHost<'_>::invoke_simulate_disaster_evacuation_and_shelter_siting` | 2 | `crates/asset-production-vibe/src/vol3_pillar13b_cosmos_earth_urban/ocean_meteo_geo_urban.rs:590` | physics | #690 `qualia.urbanism.simulate_disaster_evacuation_and_shelter_siting` |
| `empty_args` | 0 | `crates/asset-production-vibe/src/vol3_pillar13b_cosmos_earth_urban/tests.rs:8` | - |  |
| `make_host` | 2 | `crates/asset-production-vibe/src/vol3_pillar13b_cosmos_earth_urban/tests.rs:12` | - |  |
| `vol3_pillar13b_all_34_cosmos_env_infra_earth_urban_morphisms_invoke_and_verify` | 0 | `crates/asset-production-vibe/src/vol3_pillar13b_cosmos_earth_urban/tests.rs:23` | - |  |
| `impl AssetHost<'_>::try_invoke_part3` | 3 | `crates/asset-production-vibe/src/vol3_pillar14_life_sciences/biosphere_medical_wellfair_agro.rs:14` | - |  |
| `impl AssetHost<'_>::v3_739_trophic_web` | 2 | `crates/asset-production-vibe/src/vol3_pillar14_life_sciences/biosphere_medical_wellfair_agro.rs:47` | - | #739 `qualia.biosphere.step_allometric_trophic_web_and_keystone_cascades` |
| `impl AssetHost<'_>::v3_740_pollination` | 2 | `crates/asset-production-vibe/src/vol3_pillar14_life_sciences/biosphere_medical_wellfair_agro.rs:62` | numerics | #740 `qualia.biosphere.solve_pollination_dispersal_mutualistic_phenology` |
| `impl AssetHost<'_>::v3_741_pva_genetic_rescue` | 2 | `crates/asset-production-vibe/src/vol3_pillar14_life_sciences/biosphere_medical_wellfair_agro.rs:76` | - | #741 `qualia.biosphere.analyze_metacommunity_pva_and_genetic_rescue` |
| `impl AssetHost<'_>::v3_742_forest_gap` | 2 | `crates/asset-production-vibe/src/vol3_pillar14_life_sciences/biosphere_medical_wellfair_agro.rs:91` | - | #742 `qualia.biosphere.step_forest_gap_succession_and_biome_biogeography` |
| `impl AssetHost<'_>::v3_743_ecoacoustics` | 2 | `crates/asset-production-vibe/src/vol3_pillar14_life_sciences/biosphere_medical_wellfair_agro.rs:105` | - | #743 `qualia.biosphere.compute_ecoacoustic_soundscape_indices_and_guild_occupancy` |
| `impl AssetHost<'_>::v3_744_gibsonian_affordance` | 2 | `crates/asset-production-vibe/src/vol3_pillar14_life_sciences/biosphere_medical_wellfair_agro.rs:120` | - | #744 `qualia.twin.map_gibsonian_affordance_surface_for_morphology` |
| `impl AssetHost<'_>::v3_745_ethogram_needs` | 2 | `crates/asset-production-vibe/src/vol3_pillar14_life_sciences/biosphere_medical_wellfair_agro.rs:137` | - | #745 `qualia.twin.step_autonomous_ethogram_needs_memory_and_social_bonds` |
| `impl AssetHost<'_>::v3_746_enkf_twin` | 2 | `crates/asset-production-vibe/src/vol3_pillar14_life_sciences/biosphere_medical_wellfair_agro.rs:158` | numerics | #746 `qualia.twin.ground_twin_state_from_sparse_field_telemetry` |
| `impl AssetHost<'_>::v3_747_standpoint_views` | 2 | `crates/asset-production-vibe/src/vol3_pillar14_life_sciences/biosphere_medical_wellfair_agro.rs:175` | - | #747 `qualia.twin.project_multi_standpoint_epistemic_twin_views` |
| `impl AssetHost<'_>::v3_748_ecg_ecgi` | 2 | `crates/asset-production-vibe/src/vol3_pillar14_life_sciences/biosphere_medical_wellfair_agro.rs:191` | numerics | #748 `qualia.medical.solve_12lead_ecg_and_noninvasive_ecgi_inverse` |
| `impl AssetHost<'_>::v3_749_doppler_elastography` | 2 | `crates/asset-production-vibe/src/vol3_pillar14_life_sciences/biosphere_medical_wellfair_agro.rs:207` | - | #749 `qualia.medical.analyze_pulsatile_doppler_and_shearwave_elastography` |
| `impl AssetHost<'_>::v3_750_pgx_dosing` | 2 | `crates/asset-production-vibe/src/vol3_pillar14_life_sciences/biosphere_medical_wellfair_agro.rs:223` | - | #750 `qualia.medical.optimize_pharmacogenomic_bayesian_therapeutic_dosing` |
| `impl AssetHost<'_>::v3_751_prosthetic_socket` | 2 | `crates/asset-production-vibe/src/vol3_pillar14_life_sciences/biosphere_medical_wellfair_agro.rs:238` | - | #751 `qualia.medical.design_custom_prosthetic_socket_and_orthotic_lattice` |
| `impl AssetHost<'_>::v3_752_imrt_proton` | 2 | `crates/asset-production-vibe/src/vol3_pillar14_life_sciences/biosphere_medical_wellfair_agro.rs:252` | - | #752 `qualia.medical.optimize_imrt_proton_fluence_and_ntcp_tcp_plan` |
| `impl AssetHost<'_>::v3_753_wellfair_baseline` | 2 | `crates/asset-production-vibe/src/vol3_pillar14_life_sciences/biosphere_medical_wellfair_agro.rs:270` | - | #753 `qualia.wellfair.evaluate_longitudinal_personal_health_baseline_sanctuary` |
| `impl AssetHost<'_>::v3_754_care_circle` | 2 | `crates/asset-production-vibe/src/vol3_pillar14_life_sciences/biosphere_medical_wellfair_agro.rs:287` | - | #754 `qualia.wellfair.orchestrate_fiduciary_care_circle_and_supported_decision` |
| `impl AssetHost<'_>::v3_755_pediatric_growth` | 2 | `crates/asset-production-vibe/src/vol3_pillar14_life_sciences/biosphere_medical_wellfair_agro.rs:305` | - | #755 `qualia.wellfair.track_pediatric_developmental_growth_and_immunization` |
| `impl AssetHost<'_>::v3_756_polypharmacy` | 2 | `crates/asset-production-vibe/src/vol3_pillar14_life_sciences/biosphere_medical_wellfair_agro.rs:320` | - | #756 `qualia.wellfare.reconcile_polypharmacy_anticholinergic_and_treatment_burden` |
| `impl AssetHost<'_>::v3_757_icf_rehab` | 2 | `crates/asset-production-vibe/src/vol3_pillar14_life_sciences/biosphere_medical_wellfair_agro.rs:334` | - | #757 `qualia.wellfare.plan_icf_functional_rehabilitation_and_home_adaptation` |
| `impl AssetHost<'_>::v3_758_zk_entitlements` | 2 | `crates/asset-production-vibe/src/vol3_pillar14_life_sciences/biosphere_medical_wellfair_agro.rs:348` | - | #758 `qualia.wellfare.match_zero_knowledge_community_support_entitlements` |
| `impl AssetHost<'_>::v3_759_syntropic_agro` | 2 | `crates/asset-production-vibe/src/vol3_pillar14_life_sciences/biosphere_medical_wellfair_agro.rs:363` | physics | #759 `qualia.agronomy.simulate_syntropic_agroforestry_and_crop_rotation` |
| `impl AssetHost<'_>::v3_760_ipm_predator` | 2 | `crates/asset-production-vibe/src/vol3_pillar14_life_sciences/biosphere_medical_wellfair_agro.rs:381` | - | #760 `qualia.agronomy.model_integrated_pest_beneficial_predator_dynamics` |
| `impl AssetHost<'_>::v3_761_dated_phylogeny` | 2 | `crates/asset-production-vibe/src/vol3_pillar14_life_sciences/biosphere_medical_wellfair_agro.rs:397` | - | #761 `qualia.evolution.infer_dated_phylogeny_and_ancestral_character_states` |
| `impl AssetHost<'_>::v3_762_procrustes_fossil` | 2 | `crates/asset-production-vibe/src/vol3_pillar14_life_sciences/biosphere_medical_wellfair_agro.rs:411` | - | #762 `qualia.evolution.reconstruct_procrustes_morphospace_and_fossil_retrodeformation` |
| `impl AssetHost<'_>::v3_763_rula_niosh` | 2 | `crates/asset-production-vibe/src/vol3_pillar14_life_sciences/biosphere_medical_wellfair_agro.rs:428` | - | #763 `qualia.ergonomics.audit_rula_reba_niosh_cumulative_biomechanical_load` |
| `impl AssetHost<'_>::v3_764_reach_fit` | 2 | `crates/asset-production-vibe/src/vol3_pillar14_life_sciences/biosphere_medical_wellfair_agro.rs:449` | - | #764 `qualia.ergonomics.compute_reach_visibility_clearance_and_wearable_fit` |
| `impl AssetHost<'_>::try_invoke_vol3_pillar14` | 3 | `crates/asset-production-vibe/src/vol3_pillar14_life_sciences/mod.rs:18` | - |  |
| `check_fields` | 2 | `crates/asset-production-vibe/src/vol3_pillar14_life_sciences/mod.rs:29` | - |  |
| `sha256_hex` | 1 | `crates/asset-production-vibe/src/vol3_pillar14_life_sciences/mod.rs:35` | - |  |
| `store_encoded` | 4 | `crates/asset-production-vibe/src/vol3_pillar14_life_sciences/mod.rs:48` | - |  |
| `opt_str` | 3 | `crates/asset-production-vibe/src/vol3_pillar14_life_sciences/mod.rs:64` | - |  |
| `opt_bool` | 3 | `crates/asset-production-vibe/src/vol3_pillar14_life_sciences/mod.rs:72` | - |  |
| `opt_i64` | 5 | `crates/asset-production-vibe/src/vol3_pillar14_life_sciences/mod.rs:80` | - |  |
| `opt_f64` | 5 | `crates/asset-production-vibe/src/vol3_pillar14_life_sciences/mod.rs:93` | - |  |
| `impl AssetHost<'_>::try_invoke_part1` | 3 | `crates/asset-production-vibe/src/vol3_pillar14_life_sciences/molecular_genomics_bio_anatomy.rs:14` | - |  |
| `impl AssetHost<'_>::emit_json` | 4 | `crates/asset-production-vibe/src/vol3_pillar14_life_sciences/molecular_genomics_bio_anatomy.rs:45` | - |  |
| `impl AssetHost<'_>::v3_691_multimer_idr` | 2 | `crates/asset-production-vibe/src/vol3_pillar14_life_sciences/molecular_genomics_bio_anatomy.rs:55` | - | #691 `qualia.biology.predict_multimer_backbone_and_idr_ensemble` |
| `impl AssetHost<'_>::v3_692_ligand_fep` | 2 | `crates/asset-production-vibe/src/vol3_pillar14_life_sciences/molecular_genomics_bio_anatomy.rs:72` | - | #692 `qualia.biology.dock_flexible_ligand_pocket_and_alchemical_fep` |
| `impl AssetHost<'_>::v3_693_allosteric_enzyme` | 2 | `crates/asset-production-vibe/src/vol3_pillar14_life_sciences/molecular_genomics_bio_anatomy.rs:87` | numerics | #693 `qualia.biology.solve_allosteric_enzyme_kinetics_and_transporters` |
| `impl AssetHost<'_>::v3_694_organelle_traffic` | 2 | `crates/asset-production-vibe/src/vol3_pillar14_life_sciences/molecular_genomics_bio_anatomy.rs:102` | physics | #694 `qualia.biology.simulate_subcellular_organelle_trafficking_and_cytoskeleton` |
| `impl AssetHost<'_>::v3_695_cell_cycle` | 2 | `crates/asset-production-vibe/src/vol3_pillar14_life_sciences/molecular_genomics_bio_anatomy.rs:118` | - | #695 `qualia.biology.step_mitotic_meiotic_cell_cycle_and_spindle_mechanics` |
| `impl AssetHost<'_>::v3_696_cell_fate` | 2 | `crates/asset-production-vibe/src/vol3_pillar14_life_sciences/molecular_genomics_bio_anatomy.rs:134` | - | #696 `qualia.biology.evaluate_autophagy_senescence_and_apoptosis_fate` |
| `impl AssetHost<'_>::v3_697_pangenome_align` | 2 | `crates/asset-production-vibe/src/vol3_pillar14_life_sciences/molecular_genomics_bio_anatomy.rs:154` | graph | #697 `qualia.genomics.align_reads_to_variation_pangenome_graph` |
| `impl AssetHost<'_>::v3_698_phased_variants` | 2 | `crates/asset-production-vibe/src/vol3_pillar14_life_sciences/molecular_genomics_bio_anatomy.rs:169` | - | #698 `qualia.genomics.call_phased_variants_and_structural_rearrangements` |
| `impl AssetHost<'_>::v3_699_scrna_velocity` | 2 | `crates/asset-production-vibe/src/vol3_pillar14_life_sciences/molecular_genomics_bio_anatomy.rs:186` | physics | #699 `qualia.genomics.infer_single_cell_spatial_transcriptomics_velocity` |
| `impl AssetHost<'_>::v3_700_chromatin_hic` | 2 | `crates/asset-production-vibe/src/vol3_pillar14_life_sciences/molecular_genomics_bio_anatomy.rs:202` | - | #700 `qualia.genomics.reconstruct_3d_chromatin_hic_tad_and_epigenome` |
| `impl AssetHost<'_>::v3_701_metabolic_dfba` | 2 | `crates/asset-production-vibe/src/vol3_pillar14_life_sciences/molecular_genomics_bio_anatomy.rs:218` | numerics | #701 `qualia.genomics.solve_genome_scale_metabolic_dfba_and_isotope_mfa` |
| `impl AssetHost<'_>::v3_702_crispr_audit` | 2 | `crates/asset-production-vibe/src/vol3_pillar14_life_sciences/molecular_genomics_bio_anatomy.rs:235` | - | #702 `qualia.genomics.design_and_audit_crispr_prime_guide_specificity` |
| `impl AssetHost<'_>::v3_703_yap_taz_ecm` | 2 | `crates/asset-production-vibe/src/vol3_pillar14_life_sciences/molecular_genomics_bio_anatomy.rs:255` | - | #703 `qualia.bio.couple_mechanotransduction_yap_taz_and_ecm_remodeling` |
| `impl AssetHost<'_>::v3_704_angiogenesis` | 2 | `crates/asset-production-vibe/src/vol3_pillar14_life_sciences/molecular_genomics_bio_anatomy.rs:266` | - | #704 `qualia.bio.grow_sprouting_angiogenesis_and_microvascular_perfusion` |
| `impl AssetHost<'_>::v3_705_organoid` | 2 | `crates/asset-production-vibe/src/vol3_pillar14_life_sciences/molecular_genomics_bio_anatomy.rs:284` | physics | #705 `qualia.bio.simulate_stem_cell_niche_and_organoid_lumenogenesis` |
| `impl AssetHost<'_>::v3_706_germinal_center` | 2 | `crates/asset-production-vibe/src/vol3_pillar14_life_sciences/molecular_genomics_bio_anatomy.rs:300` | - | #706 `qualia.bio.evolve_germinal_center_affinity_maturation_and_repertoire` |
| `impl AssetHost<'_>::v3_707_within_host_pkpd` | 2 | `crates/asset-production-vibe/src/vol3_pillar14_life_sciences/molecular_genomics_bio_anatomy.rs:314` | - | #707 `qualia.bio.step_within_host_viral_bacterial_pkpd_dynamics` |
| `impl AssetHost<'_>::v3_708_circadian` | 2 | `crates/asset-production-vibe/src/vol3_pillar14_life_sciences/molecular_genomics_bio_anatomy.rs:331` | - | #708 `qualia.bio.entrain_multioscillator_circadian_and_endocrine_clocks` |
| `impl AssetHost<'_>::v3_709_cardiovascular` | 2 | `crates/asset-production-vibe/src/vol3_pillar14_life_sciences/molecular_genomics_bio_anatomy.rs:347` | numerics | #709 `qualia.anatomy.solve_1d_3d_cardiovascular_hemodynamics_and_valves` |
| `impl AssetHost<'_>::v3_710_respiratory_vq` | 2 | `crates/asset-production-vibe/src/vol3_pillar14_life_sciences/molecular_genomics_bio_anatomy.rs:368` | numerics | #710 `qualia.anatomy.solve_weibel_bronchial_airflow_and_vq_gas_exchange` |
| `impl AssetHost<'_>::v3_711_pennate_hill` | 2 | `crates/asset-production-vibe/src/vol3_pillar14_life_sciences/molecular_genomics_bio_anatomy.rs:395` | numerics | #711 `qualia.anatomy.solve_pennate_hill_muscle_fascia_and_joint_contact` |
| `impl AssetHost<'_>::v3_712_gi_digestion` | 2 | `crates/asset-production-vibe/src/vol3_pillar14_life_sciences/molecular_genomics_bio_anatomy.rs:420` | - | #712 `qualia.anatomy.step_gastrointestinal_motility_digestion_and_enterohepatic` |
| `impl AssetHost<'_>::v3_713_nephron_renal` | 2 | `crates/asset-production-vibe/src/vol3_pillar14_life_sciences/molecular_genomics_bio_anatomy.rs:445` | numerics | #713 `qualia.anatomy.solve_nephron_glomerular_tubular_and_acid_base_balance` |
| `impl AssetHost<'_>::v3_714_endocrine_hpa` | 2 | `crates/asset-production-vibe/src/vol3_pillar14_life_sciences/molecular_genomics_bio_anatomy.rs:471` | - | #714 `qualia.anatomy.couple_endocrine_hpa_hpt_pancreatic_homeostasis` |
| `impl AssetHost<'_>::v3_715_thermoregulation` | 2 | `crates/asset-production-vibe/src/vol3_pillar14_life_sciences/molecular_genomics_bio_anatomy.rs:494` | numerics | #715 `qualia.anatomy.solve_stolwijk_fiala_multinode_thermoregulation` |
| `impl AssetHost<'_>::try_invoke_part2` | 3 | `crates/asset-production-vibe/src/vol3_pillar14_life_sciences/neuro_botany_zoology_micro.rs:15` | - |  |
| `impl AssetHost<'_>::v3_716_thalamocortical` | 2 | `crates/asset-production-vibe/src/vol3_pillar14_life_sciences/neuro_botany_zoology_micro.rs:45` | - | #716 `qualia.neuro.step_thalamocortical_basal_ganglia_cerebellar_loops` |
| `impl AssetHost<'_>::v3_717_retinal_vision` | 2 | `crates/asset-production-vibe/src/vol3_pillar14_life_sciences/neuro_botany_zoology_micro.rs:60` | - | #717 `qualia.neuro.transduce_retinal_photoreceptor_and_early_vision` |
| `impl AssetHost<'_>::v3_718_cochlear_ohc` | 2 | `crates/asset-production-vibe/src/vol3_pillar14_life_sciences/neuro_botany_zoology_micro.rs:75` | - | #718 `qualia.neuro.transduce_cochlear_outer_hair_cell_and_auditory_nerve` |
| `impl AssetHost<'_>::v3_719_vestibular_spindle` | 2 | `crates/asset-production-vibe/src/vol3_pillar14_life_sciences/neuro_botany_zoology_micro.rs:91` | - | #719 `qualia.neuro.transduce_vestibular_otolith_and_proprioceptive_spindles` |
| `impl AssetHost<'_>::v3_720_astrocyte_glymphatic` | 2 | `crates/asset-production-vibe/src/vol3_pillar14_life_sciences/neuro_botany_zoology_micro.rs:106` | - | #720 `qualia.neuro.couple_astrocyte_tripartite_neurovascular_and_glymphatic` |
| `impl AssetHost<'_>::v3_721_neuromodulators` | 2 | `crates/asset-production-vibe/src/vol3_pillar14_life_sciences/neuro_botany_zoology_micro.rs:121` | - | #721 `qualia.neuro.modulate_dopamine_serotonin_ach_ne_plasticity` |
| `impl AssetHost<'_>::v3_722_farquhar_photosynthesis` | 2 | `crates/asset-production-vibe/src/vol3_pillar14_life_sciences/neuro_botany_zoology_micro.rs:134` | numerics | #722 `qualia.botany.solve_farquhar_c3_c4_cam_and_stomatal_optimality` |
| `impl AssetHost<'_>::v3_723_xylem_phloem` | 2 | `crates/asset-production-vibe/src/vol3_pillar14_life_sciences/neuro_botany_zoology_micro.rs:154` | - | #723 `qualia.botany.couple_cohesion_tension_xylem_and_munch_phloem_flow` |
| `impl AssetHost<'_>::v3_724_root_architecture` | 2 | `crates/asset-production-vibe/src/vol3_pillar14_life_sciences/neuro_botany_zoology_micro.rs:179` | - | #724 `qualia.botany.grow_3d_root_architecture_hydrotropism_and_exudates` |
| `impl AssetHost<'_>::v3_725_photoperiod_florigen` | 2 | `crates/asset-production-vibe/src/vol3_pillar14_life_sciences/neuro_botany_zoology_micro.rs:200` | - | #725 `qualia.botany.step_photoperiod_vernalization_florigen_and_fruiting` |
| `impl AssetHost<'_>::v3_726_wood_rings` | 2 | `crates/asset-production-vibe/src/vol3_pillar14_life_sciences/neuro_botany_zoology_micro.rs:228` | - | #726 `qualia.botany.grow_vascular_cambium_wood_rings_and_reaction_wood` |
| `impl AssetHost<'_>::v3_727_seed_dispersal` | 2 | `crates/asset-production-vibe/src/vol3_pillar14_life_sciences/neuro_botany_zoology_micro.rs:250` | physics | #727 `qualia.botany.simulate_seed_aerodynamics_hydrochory_and_dormancy_bank` |
| `impl AssetHost<'_>::v3_728_bauplan_allometry` | 2 | `crates/asset-production-vibe/src/vol3_pillar14_life_sciences/neuro_botany_zoology_micro.rs:270` | - | #728 `qualia.zoology.compile_comparative_bauplan_and_ontogenetic_allometry` |
| `impl AssetHost<'_>::v3_729_kooijman_deb` | 2 | `crates/asset-production-vibe/src/vol3_pillar14_life_sciences/neuro_botany_zoology_micro.rs:292` | - | #729 `qualia.zoology.step_kooijman_dynamic_energy_budget_life_history` |
| `impl AssetHost<'_>::v3_730_comparative_locomotion` | 2 | `crates/asset-production-vibe/src/vol3_pillar14_life_sciences/neuro_botany_zoology_micro.rs:315` | numerics | #730 `qualia.zoology.solve_comparative_aquatic_aerial_arboreal_fossorial_locomotion` |
| `impl AssetHost<'_>::v3_731_sensory_umwelt` | 2 | `crates/asset-production-vibe/src/vol3_pillar14_life_sciences/neuro_botany_zoology_micro.rs:343` | - | #731 `qualia.zoology.project_species_sensory_umwelt_and_perceptual_world` |
| `impl AssetHost<'_>::v3_732_foraging_homerange` | 2 | `crates/asset-production-vibe/src/vol3_pillar14_life_sciences/neuro_botany_zoology_micro.rs:370` | physics | #732 `qualia.zoology.simulate_foraging_territoriality_home_range_and_migration` |
| `impl AssetHost<'_>::v3_733_syrinx_biolum` | 2 | `crates/asset-production-vibe/src/vol3_pillar14_life_sciences/neuro_botany_zoology_micro.rs:386` | - | #733 `qualia.zoology.synthesize_syrinx_larynx_stridulation_and_bioluminescence` |
| `impl AssetHost<'_>::v3_734_biofilm_quorum` | 2 | `crates/asset-production-vibe/src/vol3_pillar14_life_sciences/neuro_botany_zoology_micro.rs:407` | - | #734 `qualia.microbiology.grow_multispecies_biofilm_eps_and_quorum_sensing` |
| `impl AssetHost<'_>::v3_735_microbiome_syntrophy` | 2 | `crates/asset-production-vibe/src/vol3_pillar14_life_sciences/neuro_botany_zoology_micro.rs:421` | numerics | #735 `qualia.microbiology.solve_microbiome_community_dfba_and_syntrophy` |
| `impl AssetHost<'_>::v3_736_phage_crispr` | 2 | `crates/asset-production-vibe/src/vol3_pillar14_life_sciences/neuro_botany_zoology_micro.rs:434` | - | #736 `qualia.microbiology.step_bacteriophage_lytic_lysogenic_crispr_dynamics` |
| `impl AssetHost<'_>::v3_737_mycorrhizal_trade` | 2 | `crates/asset-production-vibe/src/vol3_pillar14_life_sciences/neuro_botany_zoology_micro.rs:449` | - | #737 `qualia.microbiology.couple_mycorrhizal_rhizobial_nutrient_carbon_trade` |
| `impl AssetHost<'_>::v3_738_redox_tower` | 2 | `crates/asset-production-vibe/src/vol3_pillar14_life_sciences/neuro_botany_zoology_micro.rs:461` | - | #738 `qualia.microbiology.evaluate_chemolithoautotrophic_redox_tower_energetics` |
| `empty_args` | 0 | `crates/asset-production-vibe/src/vol3_pillar14_life_sciences/tests.rs:8` | - |  |
| `make_host` | 2 | `crates/asset-production-vibe/src/vol3_pillar14_life_sciences/tests.rs:12` | - |  |
| `vol3_pillar14_all_74_life_sciences_morphisms_invoke_and_verify` | 0 | `crates/asset-production-vibe/src/vol3_pillar14_life_sciences/tests.rs:23` | - |  |
| `impl AssetHost<'_>::try_invoke_p15_part1` | 3 | `crates/asset-production-vibe/src/vol3_pillar15_physics_quantum_robotics/em_physics_matter_chem.rs:15` | - |  |
| `impl AssetHost<'_>::v3_765_mie_scattering` | 2 | `crates/asset-production-vibe/src/vol3_pillar15_physics_quantum_robotics/em_physics_matter_chem.rs:42` | numerics | #765 `hypermedia.electromagnetics.solve_mie_tmatrix_aerosol_and_pigment_scattering` |
| `impl AssetHost<'_>::v3_766_optical_lens` | 2 | `crates/asset-production-vibe/src/vol3_pillar15_physics_quantum_robotics/em_physics_matter_chem.rs:72` | - | #766 `hypermedia.electromagnetics.trace_sequential_nonsequential_optical_lens_system` |
| `impl AssetHost<'_>::v3_767_bioem_sar_tms` | 2 | `crates/asset-production-vibe/src/vol3_pillar15_physics_quantum_robotics/em_physics_matter_chem.rs:99` | - | #767 `hypermedia.electromagnetics.compute_bioelectromagnetic_sar_and_tms_dosimetry` |
| `impl AssetHost<'_>::v3_768_sar_insar_rcs` | 2 | `crates/asset-production-vibe/src/vol3_pillar15_physics_quantum_robotics/em_physics_matter_chem.rs:120` | - | #768 `hypermedia.electromagnetics.synthesize_sar_insar_radar_and_rcs` |
| `impl AssetHost<'_>::v3_769_emi_emc_surge` | 2 | `crates/asset-production-vibe/src/vol3_pillar15_physics_quantum_robotics/em_physics_matter_chem.rs:142` | - | #769 `hypermedia.electromagnetics.couple_emi_emc_transmission_line_and_lightning_surge` |
| `impl AssetHost<'_>::v3_770_compressible_shock` | 2 | `crates/asset-production-vibe/src/vol3_pillar15_physics_quantum_robotics/em_physics_matter_chem.rs:164` | physics, numerics | #770 `qualia.physics.solve_compressible_euler_navier_stokes_shock_waves` |
| `impl AssetHost<'_>::v3_771_granular_dem` | 2 | `crates/asset-production-vibe/src/vol3_pillar15_physics_quantum_robotics/em_physics_matter_chem.rs:187` | physics | #771 `qualia.physics.step_discrete_element_granular_and_avalanche` |
| `impl AssetHost<'_>::v3_772_microfluidics` | 2 | `crates/asset-production-vibe/src/vol3_pillar15_physics_quantum_robotics/em_physics_matter_chem.rs:211` | physics, numerics | #772 `qualia.physics.solve_microfluidic_electrokinetic_and_capillary_lab_on_chip` |
| `impl AssetHost<'_>::v3_773_biot_poromech` | 2 | `crates/asset-production-vibe/src/vol3_pillar15_physics_quantum_robotics/em_physics_matter_chem.rs:238` | physics, numerics | #773 `qualia.physics.solve_coupled_biot_thermo_hydro_mechanical_poromechanics` |
| `impl AssetHost<'_>::v3_774_bond_graph_ph` | 2 | `crates/asset-production-vibe/src/vol3_pillar15_physics_quantum_robotics/em_physics_matter_chem.rs:258` | physics, graph | #774 `qualia.physics.compose_multiphysics_bond_graph_port_hamiltonian_system` |
| `impl AssetHost<'_>::v3_775_calphad_phase` | 2 | `crates/asset-production-vibe/src/vol3_pillar15_physics_quantum_robotics/em_physics_matter_chem.rs:283` | - | #775 `qualia.matter.minimize_calphad_multicomponent_phase_diagram` |
| `impl AssetHost<'_>::v3_776_grain_growth` | 2 | `crates/asset-production-vibe/src/vol3_pillar15_physics_quantum_robotics/em_physics_matter_chem.rs:309` | - | #776 `qualia.matter.evolve_polycrystal_sintering_and_grain_growth` |
| `impl AssetHost<'_>::v3_777_newman_battery` | 2 | `crates/asset-production-vibe/src/vol3_pillar15_physics_quantum_robotics/em_physics_matter_chem.rs:332` | numerics | #777 `qualia.matter.solve_newman_porous_electrode_battery_and_corrosion` |
| `impl AssetHost<'_>::v3_778_nucleate_boiling` | 2 | `crates/asset-production-vibe/src/vol3_pillar15_physics_quantum_robotics/em_physics_matter_chem.rs:359` | numerics | #778 `qualia.matter.solve_nucleate_boiling_condensation_and_heat_pipe` |
| `impl AssetHost<'_>::v3_779_membrane_sorption` | 2 | `crates/asset-production-vibe/src/vol3_pillar15_physics_quantum_robotics/em_physics_matter_chem.rs:384` | numerics | #779 `qualia.matter.solve_polymer_membrane_sorption_and_pervaporation` |
| `impl AssetHost<'_>::v3_780_catalytic_tof` | 2 | `crates/asset-production-vibe/src/vol3_pillar15_physics_quantum_robotics/em_physics_matter_chem.rs:408` | - | #780 `qualia.chemistry.generate_microkinetic_mechanism_and_catalytic_turnover` |
| `impl AssetHost<'_>::v3_781_aqueous_pourbaix` | 2 | `crates/asset-production-vibe/src/vol3_pillar15_physics_quantum_robotics/em_physics_matter_chem.rs:421` | numerics | #781 `qualia.chemistry.solve_aqueous_speciation_redox_ph_and_mineral_saturation` |
| `impl AssetHost<'_>::v3_782_distillation_fenske` | 2 | `crates/asset-production-vibe/src/vol3_pillar15_physics_quantum_robotics/em_physics_matter_chem.rs:438` | physics | #782 `qualia.chemistry.simulate_multistage_distillation_absorption_and_chromatography` |
| `impl AssetHost<'_>::v3_783_jablonski_fret` | 2 | `crates/asset-production-vibe/src/vol3_pillar15_physics_quantum_robotics/em_physics_matter_chem.rs:451` | numerics | #783 `qualia.chemistry.solve_photochemical_jablonski_fret_and_actinometry` |
| `impl AssetHost<'_>::v3_784_pxrd_bragg` | 2 | `crates/asset-production-vibe/src/vol3_pillar15_physics_quantum_robotics/em_physics_matter_chem.rs:467` | - | #784 `qualia.chemistry.analyze_crystallographic_spacegroup_cif_and_pxrd` |
| `impl AssetHost<'_>::try_invoke_vol3_pillar15` | 3 | `crates/asset-production-vibe/src/vol3_pillar15_physics_quantum_robotics/mod.rs:15` | - |  |
| `check_fields` | 2 | `crates/asset-production-vibe/src/vol3_pillar15_physics_quantum_robotics/mod.rs:23` | - |  |
| `opt_i64` | 5 | `crates/asset-production-vibe/src/vol3_pillar15_physics_quantum_robotics/mod.rs:28` | - |  |
| `opt_f64` | 5 | `crates/asset-production-vibe/src/vol3_pillar15_physics_quantum_robotics/mod.rs:41` | - |  |
| `impl AssetHost<'_>::try_invoke_p15_part2` | 3 | `crates/asset-production-vibe/src/vol3_pillar15_physics_quantum_robotics/quantum_sensing_control_robotics.rs:15` | - |  |
| `impl AssetHost<'_>::v3_785_surface_code_qec` | 2 | `crates/asset-production-vibe/src/vol3_pillar15_physics_quantum_robotics/quantum_sensing_control_robotics.rs:43` | physics | #785 `qualia.quantum.simulate_stabilizer_clifford_and_surface_code_qec` |
| `impl AssetHost<'_>::v3_786_vqe_qaoa` | 2 | `crates/asset-production-vibe/src/vol3_pillar15_physics_quantum_robotics/quantum_sensing_control_robotics.rs:64` | - | #786 `qualia.quantum.compile_and_optimize_vqe_qaoa_hardware_ansatz` |
| `impl AssetHost<'_>::v3_787_jaynes_cummings` | 2 | `crates/asset-production-vibe/src/vol3_pillar15_physics_quantum_robotics/quantum_sensing_control_robotics.rs:84` | numerics | #787 `qualia.quantum.solve_cavity_qed_jaynes_cummings_and_bosonic_fock` |
| `impl AssetHost<'_>::v3_788_negf_transport` | 2 | `crates/asset-production-vibe/src/vol3_pillar15_physics_quantum_robotics/quantum_sensing_control_robotics.rs:106` | numerics | #788 `qualia.quantum.solve_negf_keldysh_nanoscale_quantum_transport` |
| `impl AssetHost<'_>::v3_789_nmr_spin` | 2 | `crates/asset-production-vibe/src/vol3_pillar15_physics_quantum_robotics/quantum_sensing_control_robotics.rs:127` | physics | #789 `qualia.quantum.simulate_spin_hamiltonian_nmr_epr_pulse_sequences` |
| `impl AssetHost<'_>::v3_790_factor_graph_fusion` | 2 | `crates/asset-production-vibe/src/vol3_pillar15_physics_quantum_robotics/quantum_sensing_control_robotics.rs:148` | 3d, graph | #790 `qualia.sensing.calibrate_and_fuse_imu_gnss_lidar_camera_factor_graph` |
| `impl AssetHost<'_>::v3_791_sonar_ndt_beamform` | 2 | `crates/asset-production-vibe/src/vol3_pillar15_physics_quantum_robotics/quantum_sensing_control_robotics.rs:168` | 3d | #791 `qualia.sensing.beamform_phased_array_sonar_ndt_and_acoustic_camera` |
| `impl AssetHost<'_>::v3_792_hyperspectral_unmix` | 2 | `crates/asset-production-vibe/src/vol3_pillar15_physics_quantum_robotics/quantum_sensing_control_robotics.rs:185` | - | #792 `qualia.sensing.unmix_hyperspectral_endmembers_and_gas_plume_imaging` |
| `impl AssetHost<'_>::v3_793_event_camera_hdr` | 2 | `crates/asset-production-vibe/src/vol3_pillar15_physics_quantum_robotics/quantum_sensing_control_robotics.rs:201` | 3d | #793 `qualia.sensing.reconstruct_neuromorphic_event_camera_hdr_and_flow` |
| `impl AssetHost<'_>::v3_794_nv_magnetometry` | 2 | `crates/asset-production-vibe/src/vol3_pillar15_physics_quantum_robotics/quantum_sensing_control_robotics.rs:215` | - | #794 `qualia.sensing.invert_quantum_nv_magnetometry_and_gravimetry_tensors` |
| `impl AssetHost<'_>::v3_795_nmpc_cbf_qp` | 2 | `crates/asset-production-vibe/src/vol3_pillar15_physics_quantum_robotics/quantum_sensing_control_robotics.rs:232` | numerics | #795 `hypermedia.control.solve_realtime_nmpc_and_cbf_qp_safety_filter` |
| `impl AssetHost<'_>::v3_796_lqr_hinfinity` | 2 | `crates/asset-production-vibe/src/vol3_pillar15_physics_quantum_robotics/quantum_sensing_control_robotics.rs:253` | - | #796 `hypermedia.control.synthesize_hinfinity_lqr_and_mu_robust_controller` |
| `impl AssetHost<'_>::v3_797_stl_reachability` | 2 | `crates/asset-production-vibe/src/vol3_pillar15_physics_quantum_robotics/quantum_sensing_control_robotics.rs:278` | - | #797 `hypermedia.control.verify_hybrid_automata_and_stl_reachability` |
| `impl AssetHost<'_>::v3_798_fault_reconfig` | 2 | `crates/asset-production-vibe/src/vol3_pillar15_physics_quantum_robotics/quantum_sensing_control_robotics.rs:302` | - | #798 `hypermedia.control.diagnose_fault_isolation_and_reconfigure_allocation` |
| `impl AssetHost<'_>::v3_799_iec61131_tsn` | 2 | `crates/asset-production-vibe/src/vol3_pillar15_physics_quantum_robotics/quantum_sensing_control_robotics.rs:327` | - | #799 `hypermedia.control.compile_iec61131_st_sfc_and_opcua_tsn_twin` |
| `impl AssetHost<'_>::v3_800_legged_mpc` | 2 | `crates/asset-production-vibe/src/vol3_pillar15_physics_quantum_robotics/quantum_sensing_control_robotics.rs:348` | numerics | #800 `hypermedia.robotics.solve_centroidal_whole_body_legged_locomotion_mpc` |
| `impl AssetHost<'_>::v3_801_force_closure_grasp` | 2 | `crates/asset-production-vibe/src/vol3_pillar15_physics_quantum_robotics/quantum_sensing_control_robotics.rs:374` | physics | #801 `hypermedia.robotics.plan_dexterous_force_closure_grasp_and_tactile_manipulation` |
| `impl AssetHost<'_>::v3_802_soft_robot_cosserat` | 2 | `crates/asset-production-vibe/src/vol3_pillar15_physics_quantum_robotics/quantum_sensing_control_robotics.rs:399` | numerics | #802 `hypermedia.robotics.solve_cosserat_pneumatic_tendon_soft_robot_inverse` |
| `impl AssetHost<'_>::v3_803_crystal_plasticity` | 2 | `crates/asset-production-vibe/src/vol3_pillar15_physics_quantum_robotics/quantum_sensing_control_robotics.rs:423` | numerics | #803 `qualia.materials.solve_crystal_plasticity_fft_and_anisotropic_yield` |
| `impl AssetHost<'_>::v3_804_paris_fatigue_xfem` | 2 | `crates/asset-production-vibe/src/vol3_pillar15_physics_quantum_robotics/quantum_sensing_control_robotics.rs:449` | - | #804 `qualia.materials.propagate_xfem_cohesive_fracture_and_paris_fatigue` |
| `impl AssetHost<'_>::v3_805_archard_ehl_creep` | 2 | `crates/asset-production-vibe/src/vol3_pillar15_physics_quantum_robotics/quantum_sensing_control_robotics.rs:476` | - | #805 `qualia.materials.evaluate_archard_tribology_elastohydrodynamic_and_creep` |
| `empty_args` | 0 | `crates/asset-production-vibe/src/vol3_pillar15_physics_quantum_robotics/tests.rs:8` | - |  |
| `make_host` | 2 | `crates/asset-production-vibe/src/vol3_pillar15_physics_quantum_robotics/tests.rs:12` | - |  |
| `vol3_pillar15_all_41_physics_quantum_robotics_morphisms_invoke_and_verify` | 0 | `crates/asset-production-vibe/src/vol3_pillar15_physics_quantum_robotics/tests.rs:23` | physics |  |
| `impl AssetHost<'_>::try_invoke_p16_part1` | 3 | `crates/asset-production-vibe/src/vol3_pillar16_math_logic_fab/math_stats_topo_geom.rs:14` | - |  |
| `impl AssetHost<'_>::v3_806_groebner_cad` | 2 | `crates/asset-production-vibe/src/vol3_pillar16_math_logic_fab/math_stats_topo_geom.rs:45` | numerics | #806 `qualia.math.solve_groebner_basis_and_cylindrical_algebraic_decomposition` |
| `impl AssetHost<'_>::v3_807_clifford_ga` | 2 | `crates/asset-production-vibe/src/vol3_pillar16_math_logic_fab/math_stats_topo_geom.rs:79` | - | #807 `qualia.math.evaluate_clifford_geometric_algebra_and_exterior_calculus` |
| `impl AssetHost<'_>::v3_808_interval_taylor` | 2 | `crates/asset-production-vibe/src/vol3_pillar16_math_logic_fab/math_stats_topo_geom.rs:109` | - | #808 `qualia.math.certify_interval_affine_and_taylor_model_enclosures` |
| `impl AssetHost<'_>::v3_809_laplace_fourier_z` | 2 | `crates/asset-production-vibe/src/vol3_pillar16_math_logic_fab/math_stats_topo_geom.rs:140` | - | #809 `qualia.math.transform_symbolic_laplace_fourier_z_and_asymptotics` |
| `impl AssetHost<'_>::v3_810_matroids_polya` | 2 | `crates/asset-production-vibe/src/vol3_pillar16_math_logic_fab/math_stats_topo_geom.rs:165` | - | #810 `qualia.math.analyze_matroids_polya_symmetry_and_generating_functions` |
| `impl AssetHost<'_>::v3_811_hmc_nuts_smc` | 2 | `crates/asset-production-vibe/src/vol3_pillar16_math_logic_fab/math_stats_topo_geom.rs:200` | - | #811 `qualia.statistics.sample_bayesian_hmc_nuts_and_smc_tempering` |
| `impl AssetHost<'_>::v3_812_causal_do_calc` | 2 | `crates/asset-production-vibe/src/vol3_pillar16_math_logic_fab/math_stats_topo_geom.rs:248` | - | #812 `qualia.statistics.discover_causal_dag_and_estimate_do_calculus_effects` |
| `impl AssetHost<'_>::v3_813_gp_kriging` | 2 | `crates/asset-production-vibe/src/vol3_pillar16_math_logic_fab/math_stats_topo_geom.rs:273` | - | #813 `qualia.statistics.interpolate_gaussian_process_spatiotemporal_kriging` |
| `impl AssetHost<'_>::v3_814_gev_gpd_copula` | 2 | `crates/asset-production-vibe/src/vol3_pillar16_math_logic_fab/math_stats_topo_geom.rs:298` | - | #814 `qualia.statistics.fit_extreme_value_gev_gpd_and_vine_copulas` |
| `impl AssetHost<'_>::v3_815_conformal_pred` | 2 | `crates/asset-production-vibe/src/vol3_pillar16_math_logic_fab/math_stats_topo_geom.rs:325` | - | #815 `qualia.statistics.calibrate_split_adaptive_conformal_prediction_sets` |
| `impl AssetHost<'_>::v3_816_morse_persistence` | 2 | `crates/asset-production-vibe/src/vol3_pillar16_math_logic_fab/math_stats_topo_geom.rs:354` | - | #816 `qualia.topology.extract_discrete_morse_smale_complex_and_persistence_pairs` |
| `impl AssetHost<'_>::v3_817_reeb_mapper` | 2 | `crates/asset-production-vibe/src/vol3_pillar16_math_logic_fab/math_stats_topo_geom.rs:376` | - | #817 `qualia.topology.compute_reeb_contour_tree_and_multiscale_mapper` |
| `impl AssetHost<'_>::v3_818_hodge_helmholtz` | 2 | `crates/asset-production-vibe/src/vol3_pillar16_math_logic_fab/math_stats_topo_geom.rs:397` | - | #818 `qualia.topology.decompose_hodge_helmholtz_harmonic_kforms` |
| `impl AssetHost<'_>::v3_819_knot_writhe` | 2 | `crates/asset-production-vibe/src/vol3_pillar16_math_logic_fab/math_stats_topo_geom.rs:420` | - | #819 `qualia.topology.classify_knot_braid_invariants_and_polymer_writhe` |
| `impl AssetHost<'_>::v3_820_sheaf_laplacian` | 2 | `crates/asset-production-vibe/src/vol3_pillar16_math_logic_fab/math_stats_topo_geom.rs:446` | numerics | #820 `qualia.topology.solve_nonlinear_cellular_sheaf_laplacian_and_obstructions` |
| `impl AssetHost<'_>::v3_821_tet_hex_mesh` | 2 | `crates/asset-production-vibe/src/vol3_pillar16_math_logic_fab/math_stats_topo_geom.rs:472` | computational geometry | #821 `qualia.geometry.generate_quality_tetrahedral_and_hex_dominant_mesh` |
| `impl AssetHost<'_>::v3_822_polyhedral_geodesics` | 2 | `crates/asset-production-vibe/src/vol3_pillar16_math_logic_fab/math_stats_topo_geom.rs:496` | computational geometry | #822 `qualia.geometry.compute_exact_polyhedral_geodesics_and_voronoi` |
| `impl AssetHost<'_>::v3_823_minkowski_sum` | 2 | `crates/asset-production-vibe/src/vol3_pillar16_math_logic_fab/math_stats_topo_geom.rs:514` | - | #823 `qualia.geometry.compute_minkowski_sum_swept_volume_and_visibility` |
| `impl AssetHost<'_>::v3_824_wasserstein_ot` | 2 | `crates/asset-production-vibe/src/vol3_pillar16_math_logic_fab/math_stats_topo_geom.rs:534` | numerics | #824 `qualia.geometry.solve_wasserstein_optimal_transport_and_power_diagrams` |
| `impl AssetHost<'_>::v3_825_developable_origami` | 2 | `crates/asset-production-vibe/src/vol3_pillar16_math_logic_fab/math_stats_topo_geom.rs:558` | - | #825 `qualia.geometry.design_developable_surfaces_and_rigid_origami_kinematics` |
| `impl AssetHost<'_>::try_invoke_vol3_pillar16` | 3 | `crates/asset-production-vibe/src/vol3_pillar16_math_logic_fab/mod.rs:16` | - |  |
| `check_fields` | 2 | `crates/asset-production-vibe/src/vol3_pillar16_math_logic_fab/mod.rs:28` | - |  |
| `opt_str` | 3 | `crates/asset-production-vibe/src/vol3_pillar16_math_logic_fab/mod.rs:33` | - |  |
| `opt_i64` | 5 | `crates/asset-production-vibe/src/vol3_pillar16_math_logic_fab/mod.rs:41` | - |  |
| `opt_f64` | 5 | `crates/asset-production-vibe/src/vol3_pillar16_math_logic_fab/mod.rs:55` | - |  |
| `opt_bool` | 3 | `crates/asset-production-vibe/src/vol3_pillar16_math_logic_fab/mod.rs:69` | - |  |
| `impl AssetHost<'_>::try_invoke_p16_part2` | 3 | `crates/asset-production-vibe/src/vol3_pillar16_math_logic_fab/science_solvers_cat_logic_fab.rs:16` | - |  |
| `impl AssetHost<'_>::v3_826_buckingham_pi` | 2 | `crates/asset-production-vibe/src/vol3_pillar16_math_logic_fab/science_solvers_cat_logic_fab.rs:52` | - | #826 `qualia.science.derive_buckingham_pi_dimensionless_groups_and_scaling` |
| `impl AssetHost<'_>::v3_827_noether_audit` | 2 | `crates/asset-production-vibe/src/vol3_pillar16_math_logic_fab/science_solvers_cat_logic_fab.rs:74` | - | #827 `qualia.science.audit_noether_conservation_symplecticity_and_entropy` |
| `impl AssetHost<'_>::v3_828_sobol_pce_uq` | 2 | `crates/asset-production-vibe/src/vol3_pillar16_math_logic_fab/science_solvers_cat_logic_fab.rs:97` | - | #828 `qualia.science.compute_sobol_indices_and_polynomial_chaos_uq` |
| `impl AssetHost<'_>::v3_829_mms_richardson` | 2 | `crates/asset-production-vibe/src/vol3_pillar16_math_logic_fab/science_solvers_cat_logic_fab.rs:122` | - | #829 `qualia.science.certify_method_of_manufactured_solutions_order` |
| `impl AssetHost<'_>::v3_830_sparse_amg_krylov` | 2 | `crates/asset-production-vibe/src/vol3_pillar16_math_logic_fab/science_solvers_cat_logic_fab.rs:143` | numerics | #830 `qualia.solvers.solve_sparse_amg_krylov_and_shift_invert_eigen` |
| `impl AssetHost<'_>::v3_831_stiff_imex_bdf` | 2 | `crates/asset-production-vibe/src/vol3_pillar16_math_logic_fab/science_solvers_cat_logic_fab.rs:195` | - | #831 `qualia.solvers.integrate_stiff_imex_bdf_and_symplectic_dae` |
| `impl AssetHost<'_>::v3_832_conic_milp` | 2 | `crates/asset-production-vibe/src/vol3_pillar16_math_logic_fab/science_solvers_cat_logic_fab.rs:223` | numerics | #832 `qualia.solvers.solve_conic_socp_sdp_and_mixed_integer_branch_cut` |
| `impl AssetHost<'_>::v3_833_pareto_nsga3` | 2 | `crates/asset-production-vibe/src/vol3_pillar16_math_logic_fab/science_solvers_cat_logic_fab.rs:254` | - | #833 `qualia.solvers.optimize_multiobjective_pareto_nsga3_and_mobo` |
| `impl AssetHost<'_>::v3_834_hmatrix_tt` | 2 | `crates/asset-production-vibe/src/vol3_pillar16_math_logic_fab/science_solvers_cat_logic_fab.rs:286` | - | #834 `qualia.solvers.compress_hierarchical_hmatrix_fmm_and_tensor_train` |
| `impl AssetHost<'_>::v3_835_operad_wiring` | 2 | `crates/asset-production-vibe/src/vol3_pillar16_math_logic_fab/science_solvers_cat_logic_fab.rs:306` | - | #835 `qualia.category.compose_wiring_diagram_operad_and_open_systems` |
| `impl AssetHost<'_>::v3_836_cset_dpo` | 2 | `crates/asset-production-vibe/src/vol3_pillar16_math_logic_fab/science_solvers_cat_logic_fab.rs:327` | - | #836 `qualia.category.rewrite_attributed_cset_double_pushout_dpo` |
| `impl AssetHost<'_>::v3_837_lens_prism` | 2 | `crates/asset-production-vibe/src/vol3_pillar16_math_logic_fab/science_solvers_cat_logic_fab.rs:347` | - | #837 `qualia.category.evaluate_bidirectional_lens_prism_and_polynomial_coalgebra` |
| `impl AssetHost<'_>::v3_838_monoidal_zx` | 2 | `crates/asset-production-vibe/src/vol3_pillar16_math_logic_fab/science_solvers_cat_logic_fab.rs:370` | - | #838 `qualia.category.normalize_monoidal_string_diagram_and_frobenius_zx` |
| `impl AssetHost<'_>::v3_839_grothendieck_schema` | 2 | `crates/asset-production-vibe/src/vol3_pillar16_math_logic_fab/science_solvers_cat_logic_fab.rs:390` | - | #839 `qualia.category.synchronize_grothendieck_indexed_multimodel_schema` |
| `impl AssetHost<'_>::v3_840_ltl_ctl_mc` | 2 | `crates/asset-production-vibe/src/vol3_pillar16_math_logic_fab/science_solvers_cat_logic_fab.rs:412` | - | #840 `qualia.logic.model_check_ltl_ctl_and_timed_automata` |
| `impl AssetHost<'_>::v3_841_deontic_logic` | 2 | `crates/asset-production-vibe/src/vol3_pillar16_math_logic_fab/science_solvers_cat_logic_fab.rs:433` | - | #841 `qualia.logic.resolve_defeasible_deontic_obligation_permission_norms` |
| `impl AssetHost<'_>::v3_842_separation_logic` | 2 | `crates/asset-production-vibe/src/vol3_pillar16_math_logic_fab/science_solvers_cat_logic_fab.rs:457` | numerics | #842 `qualia.logic.verify_separation_logic_capabilities_and_linear_ownership` |
| `impl AssetHost<'_>::v3_843_datalog_asp` | 2 | `crates/asset-production-vibe/src/vol3_pillar16_math_logic_fab/science_solvers_cat_logic_fab.rs:476` | - | #843 `qualia.logic.evaluate_stratified_datalog_and_answer_set_programming` |
| `impl AssetHost<'_>::v3_844_drat_proof_check` | 2 | `crates/asset-production-vibe/src/vol3_pillar16_math_logic_fab/science_solvers_cat_logic_fab.rs:494` | - | #844 `qualia.logic.check_drat_frat_lfsc_and_inductive_proof_certificates` |
| `impl AssetHost<'_>::v3_845_clothoid_spiral` | 2 | `crates/asset-production-vibe/src/vol3_pillar16_math_logic_fab/science_solvers_cat_logic_fab.rs:512` | physics | #845 `hypermedia.vector.fit_clothoid_euler_spiral_and_log_aesthetic_curves` |
| `impl AssetHost<'_>::v3_846_bezier_intersect` | 2 | `crates/asset-production-vibe/src/vol3_pillar16_math_logic_fab/science_solvers_cat_logic_fab.rs:544` | numerics | #846 `hypermedia.vector.solve_exact_bezier_intersections_and_bitangents` |
| `impl AssetHost<'_>::v3_847_winding_green` | 2 | `crates/asset-production-vibe/src/vol3_pillar16_math_logic_fab/science_solvers_cat_logic_fab.rs:578` | - | #847 `hypermedia.vector.compute_generalized_winding_number_and_green_moments` |
| `impl AssetHost<'_>::v3_848_fff_sla_tree` | 2 | `crates/asset-production-vibe/src/vol3_pillar16_math_logic_fab/science_solvers_cat_logic_fab.rs:617` | - | #848 `hypermedia.fabrication.slice_multimaterial_fff_sla_and_organic_tree_supports` |
| `impl AssetHost<'_>::v3_849_laser_waterjet_cam` | 2 | `crates/asset-production-vibe/src/vol3_pillar16_math_logic_fab/science_solvers_cat_logic_fab.rs:652` | - | #849 `hypermedia.fabrication.plan_laser_plasma_waterjet_kerf_and_pierce_cam` |
| `impl AssetHost<'_>::v3_850_wire_edm_waam` | 2 | `crates/asset-production-vibe/src/vol3_pillar16_math_logic_fab/science_solvers_cat_logic_fab.rs:684` | - | #850 `hypermedia.fabrication.plan_4axis_wire_edm_and_6axis_robotic_waam` |
| `vol3_pillar16_all_45_morphisms_deterministic_and_fail_closed` | 0 | `crates/asset-production-vibe/src/vol3_pillar16_math_logic_fab/tests.rs:59` | - |  |
| `impl AssetHost<'_>::try_invoke_p17_part1` | 3 | `crates/asset-production-vibe/src/vol3_pillar17_knowledge_ai_vibe/knowledge_inference_q42_graph_ling.rs:15` | - |  |
| `impl AssetHost<'_>::v3_851_sparql12` | 2 | `crates/asset-production-vibe/src/vol3_pillar17_knowledge_ai_vibe/knowledge_inference_q42_graph_ling.rs:54` | - | #851 `qualia.knowledge.evaluate_sparql12_property_paths_and_aggregates` |
| `impl AssetHost<'_>::v3_852_owl2_el_rl` | 2 | `crates/asset-production-vibe/src/vol3_pillar17_knowledge_ai_vibe/knowledge_inference_q42_graph_ling.rs:74` | semantics | #852 `qualia.knowledge.classify_owl2_el_rl_description_logic_ontology` |
| `impl AssetHost<'_>::v3_853_aspic_dung` | 2 | `crates/asset-production-vibe/src/vol3_pillar17_knowledge_ai_vibe/knowledge_inference_q42_graph_ling.rs:94` | - | #853 `qualia.knowledge.resolve_aspic_dung_argumentation_and_agm_revision` |
| `impl AssetHost<'_>::v3_854_ontology_align` | 2 | `crates/asset-production-vibe/src/vol3_pillar17_knowledge_ai_vibe/knowledge_inference_q42_graph_ling.rs:114` | semantics | #854 `qualia.knowledge.align_ontologies_and_map_structural_analogies` |
| `impl AssetHost<'_>::v3_855_cfg_constrained_p64` | 2 | `crates/asset-production-vibe/src/vol3_pillar17_knowledge_ai_vibe/knowledge_inference_q42_graph_ling.rs:134` | - | #855 `qualia.inference.decode_cfg_shacl_qudt_constrained_p64_stream` |
| `impl AssetHost<'_>::v3_856_speculative_tree` | 2 | `crates/asset-production-vibe/src/vol3_pillar17_knowledge_ai_vibe/knowledge_inference_q42_graph_ling.rs:155` | - | #856 `qualia.inference.execute_medusa_eagle_speculative_tree_verification` |
| `impl AssetHost<'_>::v3_857_active_inference_efe` | 2 | `crates/asset-production-vibe/src/vol3_pillar17_knowledge_ai_vibe/knowledge_inference_q42_graph_ling.rs:176` | - | #857 `qualia.inference.plan_active_inference_expected_free_energy_pomdp` |
| `impl AssetHost<'_>::v3_858_episodic_consolidate` | 2 | `crates/asset-production-vibe/src/vol3_pillar17_knowledge_ai_vibe/knowledge_inference_q42_graph_ling.rs:199` | semantics | #858 `qualia.inference.consolidate_episodic_journal_to_semantic_q42` |
| `impl AssetHost<'_>::v3_859_verbatim_citation` | 2 | `crates/asset-production-vibe/src/vol3_pillar17_knowledge_ai_vibe/knowledge_inference_q42_graph_ling.rs:220` | - | #859 `qualia.epistemics.verify_verbatim_span_and_context_entailment` |
| `impl AssetHost<'_>::v3_860_josang_fusion` | 2 | `crates/asset-production-vibe/src/vol3_pillar17_knowledge_ai_vibe/knowledge_inference_q42_graph_ling.rs:240` | - | #860 `qualia.epistemics.fuse_josang_subjective_logic_dependent_sources` |
| `impl AssetHost<'_>::v3_861_gum_uncertainty` | 2 | `crates/asset-production-vibe/src/vol3_pillar17_knowledge_ai_vibe/knowledge_inference_q42_graph_ling.rs:270` | - | #861 `qualia.epistemics.trace_vim_gum_metrological_calibration_uncertainty` |
| `impl AssetHost<'_>::v3_862_premise_fragility` | 2 | `crates/asset-production-vibe/src/vol3_pillar17_knowledge_ai_vibe/knowledge_inference_q42_graph_ling.rs:295` | - | #862 `qualia.epistemics.stress_test_premise_fragility_and_abductive_hypotheses` |
| `impl AssetHost<'_>::v3_863_bitemporal_slice` | 2 | `crates/asset-production-vibe/src/vol3_pillar17_knowledge_ai_vibe/knowledge_inference_q42_graph_ling.rs:316` | - | #863 `qualia.q42.query_bitemporal_valid_and_transaction_time_slice` |
| `impl AssetHost<'_>::v3_864_hilbert_4d_rtree` | 2 | `crates/asset-production-vibe/src/vol3_pillar17_knowledge_ai_vibe/knowledge_inference_q42_graph_ling.rs:336` | - | #864 `qualia.q42.index_4d_hilbert_rtree_spatiotemporal_nquins` |
| `impl AssetHost<'_>::v3_865_q42lex_compact` | 2 | `crates/asset-production-vibe/src/vol3_pillar17_knowledge_ai_vibe/knowledge_inference_q42_graph_ling.rs:362` | - | #865 `qualia.q42.compact_and_rekey_q42lex_v4_dictionary` |
| `impl AssetHost<'_>::v3_866_q42_three_way_merge` | 2 | `crates/asset-production-vibe/src/vol3_pillar17_knowledge_ai_vibe/knowledge_inference_q42_graph_ling.rs:383` | semantics | #866 `qualia.q42.three_way_merge_named_graphs_with_semantic_conflict_ast` |
| `impl AssetHost<'_>::v3_867_vf3_motifs` | 2 | `crates/asset-production-vibe/src/vol3_pillar17_knowledge_ai_vibe/knowledge_inference_q42_graph_ling.rs:404` | graph | #867 `qualia.graph.mine_vf3_subgraph_isomorphism_and_frequent_motifs` |
| `impl AssetHost<'_>::v3_868_temporal_leiden` | 2 | `crates/asset-production-vibe/src/vol3_pillar17_knowledge_ai_vibe/knowledge_inference_q42_graph_ling.rs:423` | graph | #868 `qualia.graph.analyze_link_streams_and_temporal_community_evolution` |
| `impl AssetHost<'_>::v3_869_rdfc10_merkle` | 2 | `crates/asset-production-vibe/src/vol3_pillar17_knowledge_ai_vibe/knowledge_inference_q42_graph_ling.rs:441` | graph | #869 `qualia.graph.canonicalize_rdfc10_and_selective_merkle_proof` |
| `impl AssetHost<'_>::v3_870_spectral_ged` | 2 | `crates/asset-production-vibe/src/vol3_pillar17_knowledge_ai_vibe/knowledge_inference_q42_graph_ling.rs:460` | graph | #870 `qualia.graph.compute_spectral_laplacian_alignment_and_ged` |
| `impl AssetHost<'_>::v3_871_fst_morphology` | 2 | `crates/asset-production-vibe/src/vol3_pillar17_knowledge_ai_vibe/knowledge_inference_q42_graph_ling.rs:481` | - | #871 `qualia.linguistics.transduce_finite_state_morphology_and_polysynthetic_gloss` |
| `impl AssetHost<'_>::v3_872_ud_srl_parse` | 2 | `crates/asset-production-vibe/src/vol3_pillar17_knowledge_ai_vibe/knowledge_inference_q42_graph_ling.rs:494` | semantics | #872 `qualia.linguistics.parse_universal_dependencies_and_semantic_role_frames` |
| `impl AssetHost<'_>::v3_873_diachronic_sound` | 2 | `crates/asset-production-vibe/src/vol3_pillar17_knowledge_ai_vibe/knowledge_inference_q42_graph_ling.rs:506` | - | #873 `qualia.linguistics.reconstruct_diachronic_sound_laws_and_cognate_phylogeny` |
| `impl AssetHost<'_>::v3_874_coref_rst` | 2 | `crates/asset-production-vibe/src/vol3_pillar17_knowledge_ai_vibe/knowledge_inference_q42_graph_ling.rs:521` | - | #874 `qualia.linguistics.resolve_coreference_chains_and_rhetorical_structure_rst` |
| `impl AssetHost<'_>::v3_875_drama_tension` | 2 | `crates/asset-production-vibe/src/vol3_pillar17_knowledge_ai_vibe/knowledge_inference_q42_graph_ling.rs:534` | physics | #875 `qualia.narrative.direct_dramatic_tension_arc_and_social_physics` |
| `impl AssetHost<'_>::v3_876_npc_epistemic` | 2 | `crates/asset-production-vibe/src/vol3_pillar17_knowledge_ai_vibe/knowledge_inference_q42_graph_ling.rs:549` | - | #876 `qualia.narrative.maintain_epistemic_npc_belief_and_rumor_propagation` |
| `impl AssetHost<'_>::v3_877_quest_solvability` | 2 | `crates/asset-production-vibe/src/vol3_pillar17_knowledge_ai_vibe/knowledge_inference_q42_graph_ling.rs:568` | - | #877 `qualia.narrative.verify_procedural_quest_and_mystery_clue_solvability` |
| `impl AssetHost<'_>::v3_878_folklore_motifs` | 2 | `crates/asset-production-vibe/src/vol3_pillar17_knowledge_ai_vibe/knowledge_inference_q42_graph_ling.rs:584` | - | #878 `qualia.narrative.index_comparative_folklore_narratological_motifs` |
| `impl AssetHost<'_>::try_invoke_vol3_pillar17` | 3 | `crates/asset-production-vibe/src/vol3_pillar17_knowledge_ai_vibe/mod.rs:16` | - |  |
| `check_fields` | 2 | `crates/asset-production-vibe/src/vol3_pillar17_knowledge_ai_vibe/mod.rs:28` | - |  |
| `opt_str` | 3 | `crates/asset-production-vibe/src/vol3_pillar17_knowledge_ai_vibe/mod.rs:33` | - |  |
| `opt_i64` | 5 | `crates/asset-production-vibe/src/vol3_pillar17_knowledge_ai_vibe/mod.rs:41` | - |  |
| `opt_f64` | 5 | `crates/asset-production-vibe/src/vol3_pillar17_knowledge_ai_vibe/mod.rs:55` | - |  |
| `opt_bool` | 3 | `crates/asset-production-vibe/src/vol3_pillar17_knowledge_ai_vibe/mod.rs:69` | - |  |
| `impl AssetHost<'_>::try_invoke_p17_part2` | 3 | `crates/asset-production-vibe/src/vol3_pillar17_knowledge_ai_vibe/poet_vibe_vision_image_compute_ai.rs:14` | - |  |
| `impl AssetHost<'_>::v3_879_poet_outline` | 2 | `crates/asset-production-vibe/src/vol3_pillar17_knowledge_ai_vibe/poet_vibe_vision_image_compute_ai.rs:49` | - | #879 `qualia.poet.refactor_rhetorical_outline_and_weave_live_evidence` |
| `impl AssetHost<'_>::v3_880_literate_paper` | 2 | `crates/asset-production-vibe/src/vol3_pillar17_knowledge_ai_vibe/poet_vibe_vision_image_compute_ai.rs:69` | - | #880 `qualia.poet.compile_literate_vibe_notebook_to_reproducible_paper` |
| `impl AssetHost<'_>::v3_881_cognitive_density` | 2 | `crates/asset-production-vibe/src/vol3_pillar17_knowledge_ai_vibe/poet_vibe_vision_image_compute_ai.rs:88` | - | #881 `qualia.poet.adapt_workspace_density_to_sanctuary_cognitive_load` |
| `impl AssetHost<'_>::v3_882_semantic_undo_dag` | 2 | `crates/asset-production-vibe/src/vol3_pillar17_knowledge_ai_vibe/poet_vibe_vision_image_compute_ai.rs:108` | semantics | #882 `qualia.poet.branch_and_navigate_semantic_undo_provenance_dag` |
| `impl AssetHost<'_>::v3_883_vibe_qudt_typecheck` | 2 | `crates/asset-production-vibe/src/vol3_pillar17_knowledge_ai_vibe/poet_vibe_vision_image_compute_ai.rs:127` | numerics | #883 `qualia.vibe.typecheck_qudt_dimensions_linear_handles_and_effects` |
| `impl AssetHost<'_>::v3_884_vbc_superopt` | 2 | `crates/asset-production-vibe/src/vol3_pillar17_knowledge_ai_vibe/poet_vibe_vision_image_compute_ai.rs:151` | - | #884 `qualia.vibe.superoptimize_vbc_pipeline_and_bound_wcet_memory` |
| `impl AssetHost<'_>::v3_885_nodegraph_roundtrip` | 2 | `crates/asset-production-vibe/src/vol3_pillar17_knowledge_ai_vibe/poet_vibe_vision_image_compute_ai.rs:172` | - | #885 `qualia.vibe.roundtrip_visual_nodegraph_and_formatted_vibescript` |
| `impl AssetHost<'_>::v3_886_vibe_migrate` | 2 | `crates/asset-production-vibe/src/vol3_pillar17_knowledge_ai_vibe/poet_vibe_vision_image_compute_ai.rs:192` | - | #886 `qualia.vibe.migrate_deprecated_morphism_calls_and_verify_replay` |
| `impl AssetHost<'_>::v3_887_kalman_hungarian` | 2 | `crates/asset-production-vibe/src/vol3_pillar17_knowledge_ai_vibe/poet_vibe_vision_image_compute_ai.rs:210` | - | #887 `qualia.vision.track_3d_multi_object_kalman_hungarian_reid` |
| `impl AssetHost<'_>::v3_888_photometric_stereo` | 2 | `crates/asset-production-vibe/src/vol3_pillar17_knowledge_ai_vibe/poet_vibe_vision_image_compute_ai.rs:237` | - | #888 `qualia.vision.reconstruct_photometric_stereo_and_deflectometry_normals` |
| `impl AssetHost<'_>::v3_889_metric_depth` | 2 | `crates/asset-production-vibe/src/vol3_pillar17_knowledge_ai_vibe/poet_vibe_vision_image_compute_ai.rs:263` | - | #889 `qualia.vision.estimate_monocular_metric_depth_and_surface_normals` |
| `impl AssetHost<'_>::v3_890_charuco_calib` | 2 | `crates/asset-production-vibe/src/vol3_pillar17_knowledge_ai_vibe/poet_vibe_vision_image_compute_ai.rs:283` | 3d | #890 `qualia.vision.calibrate_multi_camera_charuco_and_extrinsic_rig` |
| `impl AssetHost<'_>::v3_891_multilingual_ocr` | 2 | `crates/asset-production-vibe/src/vol3_pillar17_knowledge_ai_vibe/poet_vibe_vision_image_compute_ai.rs:302` | - | #891 `hypermedia.image.recognize_multilingual_ocr_tables_and_math_formulas` |
| `impl AssetHost<'_>::v3_892_panoptic_segment` | 2 | `crates/asset-production-vibe/src/vol3_pillar17_knowledge_ai_vibe/poet_vibe_vision_image_compute_ai.rs:323` | - | #892 `hypermedia.image.segment_panoptic_instance_and_interactive_prompt_masks` |
| `impl AssetHost<'_>::v3_893_watershed_granulometry` | 2 | `crates/asset-production-vibe/src/vol3_pillar17_knowledge_ai_vibe/poet_vibe_vision_image_compute_ai.rs:343` | - | #893 `hypermedia.image.compute_morphological_watershed_granulometry_and_skeleton` |
| `impl AssetHost<'_>::v3_894_deformable_bspline` | 2 | `crates/asset-production-vibe/src/vol3_pillar17_knowledge_ai_vibe/poet_vibe_vision_image_compute_ai.rs:363` | - | #894 `hypermedia.image.register_multimodal_medical_satellite_deformable_bspline` |
| `impl AssetHost<'_>::v3_895_wgsl_fuse_tile` | 2 | `crates/asset-production-vibe/src/vol3_pillar17_knowledge_ai_vibe/poet_vibe_vision_image_compute_ai.rs:383` | - | #895 `qualia.compute.fuse_and_tile_wgsl_spirv_compute_dag` |
| `impl AssetHost<'_>::v3_896_deterministic_fp` | 2 | `crates/asset-production-vibe/src/vol3_pillar17_knowledge_ai_vibe/poet_vibe_vision_image_compute_ai.rs:405` | - | #896 `qualia.compute.emulate_bit_exact_cross_vendor_deterministic_fp` |
| `impl AssetHost<'_>::v3_897_diff_fuzz_ulp` | 2 | `crates/asset-production-vibe/src/vol3_pillar17_knowledge_ai_vibe/poet_vibe_vision_image_compute_ai.rs:439` | - | #897 `qualia.compute.fuzz_differential_cpu_gpu_npu_equivalence` |
| `impl AssetHost<'_>::v3_898_nvme_vram_stream` | 2 | `crates/asset-production-vibe/src/vol3_pillar17_knowledge_ai_vibe/poet_vibe_vision_image_compute_ai.rs:453` | - | #898 `qualia.compute.schedule_out_of_core_nvme_vram_tile_streaming` |
| `impl AssetHost<'_>::v3_899_sae_circuits` | 2 | `crates/asset-production-vibe/src/vol3_pillar17_knowledge_ai_vibe/poet_vibe_vision_image_compute_ai.rs:469` | - | #899 `qualia.ai.trace_mechanistic_sae_attribution_circuits_and_steer` |
| `impl AssetHost<'_>::v3_900_lora_renyi_dp` | 2 | `crates/asset-production-vibe/src/vol3_pillar17_knowledge_ai_vibe/poet_vibe_vision_image_compute_ai.rs:483` | - | #900 `qualia.ai.finetune_local_lora_dora_under_renyi_dp` |
| `impl AssetHost<'_>::v3_901_canary_ece_audit` | 2 | `crates/asset-production-vibe/src/vol3_pillar17_knowledge_ai_vibe/poet_vibe_vision_image_compute_ai.rs:503` | - | #901 `qualia.ai.audit_canary_memorization_and_subgroup_calibration` |
| `impl AssetHost<'_>::v3_902_minhash_shapley` | 2 | `crates/asset-production-vibe/src/vol3_pillar17_knowledge_ai_vibe/poet_vibe_vision_image_compute_ai.rs:520` | - | #902 `qualia.ai.curate_deduplicate_and_value_training_commons_shapley` |
| `vol3_pillar17_all_52_morphisms_deterministic_and_fail_closed` | 0 | `crates/asset-production-vibe/src/vol3_pillar17_knowledge_ai_vibe/tests.rs:66` | - |  |
| `impl AssetHost<'_>::try_invoke_p18_part1` | 3 | `crates/asset-production-vibe/src/vol3_pillar18_governance_privacy_storage/governance_rights_coop_econ_privacy.rs:14` | - |  |
| `impl AssetHost<'_>::v3_903_fiduciary_audit` | 2 | `crates/asset-production-vibe/src/vol3_pillar18_governance_privacy_storage/governance_rights_coop_econ_privacy.rs:49` | - | #903 `qualia.governance.audit_informatics_fiduciary_loyalty_care_confidentiality` |
| `impl AssetHost<'_>::v3_904_deliberative_tally` | 2 | `crates/asset-production-vibe/src/vol3_pillar18_governance_privacy_storage/governance_rights_coop_econ_privacy.rs:62` | - | #904 `qualia.governance.tally_deliberative_quadratic_ranked_and_conviction_votes` |
| `impl AssetHost<'_>::v3_905_care_tk_bc` | 2 | `crates/asset-production-vibe/src/vol3_pillar18_governance_privacy_storage/governance_rights_coop_econ_privacy.rs:79` | - | #905 `qualia.governance.enforce_indigenous_care_tk_bc_seasonal_and_kinship_protocols` |
| `impl AssetHost<'_>::v3_906_regulatory_gates` | 2 | `crates/asset-production-vibe/src/vol3_pillar18_governance_privacy_storage/governance_rights_coop_econ_privacy.rs:92` | - | #906 `qualia.governance.reconcile_multijurisdictional_regulatory_and_safety_gates` |
| `impl AssetHost<'_>::v3_907_udhr27_waterfall` | 2 | `crates/asset-production-vibe/src/vol3_pillar18_governance_privacy_storage/governance_rights_coop_econ_privacy.rs:106` | - | #907 `qualia.rights.compute_udhr27_derivative_lineage_royalty_waterfall` |
| `impl AssetHost<'_>::v3_908_odrl_usage_grants` | 2 | `crates/asset-production-vibe/src/vol3_pillar18_governance_privacy_storage/governance_rights_coop_econ_privacy.rs:123` | - | #908 `qualia.rights.evaluate_purpose_time_embodiment_scoped_usage_grants` |
| `impl AssetHost<'_>::v3_909_license_algebra` | 2 | `crates/asset-production-vibe/src/vol3_pillar18_governance_privacy_storage/governance_rights_coop_econ_privacy.rs:138` | numerics | #909 `qualia.rights.solve_transitive_license_algebra_compatibility` |
| `impl AssetHost<'_>::v3_910_prior_art_dossier` | 2 | `crates/asset-production-vibe/src/vol3_pillar18_governance_privacy_storage/governance_rights_coop_econ_privacy.rs:152` | - | #910 `qualia.rights.notarize_prior_art_and_counter_misappropriation_dossier` |
| `impl AssetHost<'_>::v3_911_rochdale_patronage` | 2 | `crates/asset-production-vibe/src/vol3_pillar18_governance_privacy_storage/governance_rights_coop_econ_privacy.rs:166` | - | #911 `qualia.cooperative.allocate_rochdale_patronage_dividends_and_capital_accounts` |
| `impl AssetHost<'_>::v3_912_escrow_bol` | 2 | `crates/asset-production-vibe/src/vol3_pillar18_governance_privacy_storage/governance_rights_coop_econ_privacy.rs:181` | - | #912 `qualia.cooperative.orchestrate_escrow_milestone_and_bill_of_lading_chain` |
| `impl AssetHost<'_>::v3_913_commons_peer_review` | 2 | `crates/asset-production-vibe/src/vol3_pillar18_governance_privacy_storage/governance_rights_coop_econ_privacy.rs:195` | - | #913 `qualia.cooperative.match_commons_stewardship_bounties_and_peer_review` |
| `impl AssetHost<'_>::v3_914_mutual_credit_clear` | 2 | `crates/asset-production-vibe/src/vol3_pillar18_governance_privacy_storage/governance_rights_coop_econ_privacy.rs:207` | - | #914 `qualia.cooperative.clear_multilateral_mutual_credit_cycles` |
| `impl AssetHost<'_>::v3_915_leontief_exergy` | 2 | `crates/asset-production-vibe/src/vol3_pillar18_governance_privacy_storage/governance_rights_coop_econ_privacy.rs:224` | numerics | #915 `qualia.economics.solve_multiregional_leontief_exergy_material_footprint` |
| `impl AssetHost<'_>::v3_916_vcg_auction` | 2 | `crates/asset-production-vibe/src/vol3_pillar18_governance_privacy_storage/governance_rights_coop_econ_privacy.rs:241` | - | #916 `qualia.economics.clear_vcg_combinatorial_and_double_auction_markets` |
| `impl AssetHost<'_>::v3_917_sfc_macro` | 2 | `crates/asset-production-vibe/src/vol3_pillar18_governance_privacy_storage/governance_rights_coop_econ_privacy.rs:258` | - | #917 `qualia.economics.step_stock_flow_consistent_ecological_macroeconomics` |
| `impl AssetHost<'_>::v3_918_actuarial_ruin` | 2 | `crates/asset-production-vibe/src/vol3_pillar18_governance_privacy_storage/governance_rights_coop_econ_privacy.rs:273` | - | #918 `qualia.economics.evaluate_mutual_aid_actuarial_ruin_and_reinsurance_pool` |
| `impl AssetHost<'_>::v3_919_biometric_deid` | 2 | `crates/asset-production-vibe/src/vol3_pillar18_governance_privacy_storage/governance_rights_coop_econ_privacy.rs:288` | - | #919 `qualia.privacy.anonymize_voice_timbre_gait_skeleton_and_3d_lidar` |
| `impl AssetHost<'_>::v3_920_k_anonymity_cloak` | 2 | `crates/asset-production-vibe/src/vol3_pillar18_governance_privacy_storage/governance_rights_coop_econ_privacy.rs:301` | - | #920 `qualia.privacy.cloak_spatiotemporal_trajectories_and_tabular_k_anonymity` |
| `impl AssetHost<'_>::v3_921_zk_selective_cred` | 2 | `crates/asset-production-vibe/src/vol3_pillar18_governance_privacy_storage/governance_rights_coop_econ_privacy.rs:314` | - | #921 `qualia.privacy.present_unlinkable_selective_disclosure_credential` |
| `impl AssetHost<'_>::v3_922_sanctuary_ifc_taint` | 2 | `crates/asset-production-vibe/src/vol3_pillar18_governance_privacy_storage/governance_rights_coop_econ_privacy.rs:327` | - | #922 `qualia.privacy.audit_sanctuary_information_flow_taint_and_exfiltration` |
| `impl AssetHost<'_>::v3_923_pq_mls_treekem` | 2 | `crates/asset-production-vibe/src/vol3_pillar18_governance_privacy_storage/governance_rights_coop_econ_privacy.rs:340` | - | #923 `qualia.crypto.ratchet_pq_mls_treekem_group_session` |
| `impl AssetHost<'_>::v3_924_frost_pq_multisig` | 2 | `crates/asset-production-vibe/src/vol3_pillar18_governance_privacy_storage/governance_rights_coop_econ_privacy.rs:355` | - | #924 `qualia.crypto.execute_threshold_frost_and_pq_multisig_ceremony` |
| `impl AssetHost<'_>::v3_925_ring_lwe_pir` | 2 | `crates/asset-production-vibe/src/vol3_pillar18_governance_privacy_storage/governance_rights_coop_econ_privacy.rs:369` | - | #925 `qualia.crypto.query_private_information_retrieval_pir_commons_index` |
| `impl AssetHost<'_>::v3_926_merkle_transparency` | 2 | `crates/asset-production-vibe/src/vol3_pillar18_governance_privacy_storage/governance_rights_coop_econ_privacy.rs:385` | - | #926 `qualia.crypto.verify_merkle_transparency_gossip_and_inclusion` |
| `impl AssetHost<'_>::try_invoke_vol3_pillar18` | 3 | `crates/asset-production-vibe/src/vol3_pillar18_governance_privacy_storage/mod.rs:17` | - |  |
| `check_fields` | 2 | `crates/asset-production-vibe/src/vol3_pillar18_governance_privacy_storage/mod.rs:29` | - |  |
| `opt_str` | 3 | `crates/asset-production-vibe/src/vol3_pillar18_governance_privacy_storage/mod.rs:34` | - |  |
| `opt_i64` | 5 | `crates/asset-production-vibe/src/vol3_pillar18_governance_privacy_storage/mod.rs:42` | - |  |
| `opt_f64` | 5 | `crates/asset-production-vibe/src/vol3_pillar18_governance_privacy_storage/mod.rs:56` | - |  |
| `opt_bool` | 3 | `crates/asset-production-vibe/src/vol3_pillar18_governance_privacy_storage/mod.rs:70` | - |  |
| `impl AssetHost<'_>::try_invoke_p18_part2` | 3 | `crates/asset-production-vibe/src/vol3_pillar18_governance_privacy_storage/provenance_a11y_container_net_anvil_storage.rs:15` | - |  |
| `impl AssetHost<'_>::v3_927_c2pa_birth_cert` | 2 | `crates/asset-production-vibe/src/vol3_pillar18_governance_privacy_storage/provenance_a11y_container_net_anvil_storage.rs:54` | - | #927 `qualia.provenance.seal_capture_sensor_c2pa_qecp_birth_certificate` |
| `impl AssetHost<'_>::v3_928_perceptual_hash` | 2 | `crates/asset-production-vibe/src/vol3_pillar18_governance_privacy_storage/provenance_a11y_container_net_anvil_storage.rs:66` | computational geometry | #928 `qualia.provenance.fingerprint_robust_3d_mesh_audio_video_perceptual_hash` |
| `impl AssetHost<'_>::v3_929_epcis_cold_chain` | 2 | `crates/asset-production-vibe/src/vol3_pillar18_governance_privacy_storage/provenance_a11y_container_net_anvil_storage.rs:79` | economics | #929 `qualia.provenance.verify_epcis_supply_chain_custody_and_cold_chain` |
| `impl AssetHost<'_>::v3_930_slsa_hermetic` | 2 | `crates/asset-production-vibe/src/vol3_pillar18_governance_privacy_storage/provenance_a11y_container_net_anvil_storage.rs:93` | - | #930 `qualia.provenance.attest_reproducible_hermetic_build_slsa` |
| `impl AssetHost<'_>::v3_931_a11y_echolocation` | 2 | `crates/asset-production-vibe/src/vol3_pillar18_governance_privacy_storage/provenance_a11y_container_net_anvil_storage.rs:106` | - | #931 `qualia.accessibility.sonify_3d_openworld_echolocation_and_nav_beacons` |
| `impl AssetHost<'_>::v3_932_sign_sigml` | 2 | `crates/asset-production-vibe/src/vol3_pillar18_governance_privacy_storage/provenance_a11y_container_net_anvil_storage.rs:122` | - | #932 `qualia.accessibility.translate_sign_language_pose_gloss_sigml_bidirectional` |
| `impl AssetHost<'_>::v3_933_gaze_switch_scan` | 2 | `crates/asset-production-vibe/src/vol3_pillar18_governance_privacy_storage/provenance_a11y_container_net_anvil_storage.rs:136` | - | #933 `qualia.accessibility.drive_gaze_dwell_switch_scan_and_sip_puff_input` |
| `impl AssetHost<'_>::v3_934_sensory_envelope` | 2 | `crates/asset-production-vibe/src/vol3_pillar18_governance_privacy_storage/provenance_a11y_container_net_anvil_storage.rs:155` | - | #934 `qualia.accessibility.modulate_neurodivergent_sensory_overload_envelope` |
| `impl AssetHost<'_>::v3_935_fastcdc_dedup` | 2 | `crates/asset-production-vibe/src/vol3_pillar18_governance_privacy_storage/provenance_a11y_container_net_anvil_storage.rs:171` | - | #935 `qualia.container.chunk_fastcdc_deduplicate_across_hmc_catalog` |
| `impl AssetHost<'_>::v3_936_foveated_hmc_mux` | 2 | `crates/asset-production-vibe/src/vol3_pillar18_governance_privacy_storage/provenance_a11y_container_net_anvil_storage.rs:186` | - | #936 `qualia.container.mux_progressive_salience_foveated_hmc_stream` |
| `impl AssetHost<'_>::v3_937_closure_gc` | 2 | `crates/asset-production-vibe/src/vol3_pillar18_governance_privacy_storage/provenance_a11y_container_net_anvil_storage.rs:201` | - | #937 `qualia.container.verify_referential_closure_and_gc_orphan_chunks` |
| `impl AssetHost<'_>::v3_938_oci_to_qap` | 2 | `crates/asset-production-vibe/src/vol3_pillar18_governance_privacy_storage/provenance_a11y_container_net_anvil_storage.rs:217` | - | #938 `qualia.container.transcode_oci_flatpak_appimage_to_sandboxed_qap` |
| `impl AssetHost<'_>::v3_939_quic_webtransport` | 2 | `crates/asset-production-vibe/src/vol3_pillar18_governance_privacy_storage/provenance_a11y_container_net_anvil_storage.rs:230` | - | #939 `qualia.network.multiplex_quic_webtransport_datagram_and_streams` |
| `impl AssetHost<'_>::v3_940_dtn_bushland_mesh` | 2 | `crates/asset-production-vibe/src/vol3_pillar18_governance_privacy_storage/provenance_a11y_container_net_anvil_storage.rs:245` | computational geometry | #940 `qualia.network.route_delay_tolerant_dtn_bushland_mesh_bundles` |
| `impl AssetHost<'_>::v3_941_sphinx_mixnet` | 2 | `crates/asset-production-vibe/src/vol3_pillar18_governance_privacy_storage/provenance_a11y_container_net_anvil_storage.rs:259` | - | #941 `qualia.network.route_sphinx_mixnet_anonymous_rendezvous_qdnf` |
| `impl AssetHost<'_>::v3_942_plumtree_gossip` | 2 | `crates/asset-production-vibe/src/vol3_pillar18_governance_privacy_storage/provenance_a11y_container_net_anvil_storage.rs:273` | - | #942 `qualia.network.disseminate_plumtree_geographic_pubsub_gossip` |
| `impl AssetHost<'_>::v3_943_anvil_tee_attest` | 2 | `crates/asset-production-vibe/src/vol3_pillar18_governance_privacy_storage/provenance_a11y_container_net_anvil_storage.rs:285` | - | #943 `qualia.anvil.attest_pkvm_sev_cca_hardware_root_and_seal_keys` |
| `impl AssetHost<'_>::v3_944_dvfs_thermal_sched` | 2 | `crates/asset-production-vibe/src/vol3_pillar18_governance_privacy_storage/provenance_a11y_container_net_anvil_storage.rs:297` | - | #944 `qualia.anvil.schedule_dvfs_thermal_battery_heterogeneous_compute` |
| `impl AssetHost<'_>::v3_945_ct_iommu_verify` | 2 | `crates/asset-production-vibe/src/vol3_pillar18_governance_privacy_storage/provenance_a11y_container_net_anvil_storage.rs:314` | - | #945 `qualia.anvil.verify_constant_time_sidechannel_and_dma_iommu_isolation` |
| `impl AssetHost<'_>::v3_946_cap_gated_bus` | 2 | `crates/asset-production-vibe/src/vol3_pillar18_governance_privacy_storage/provenance_a11y_container_net_anvil_storage.rs:327` | - | #946 `qualia.anvil.bridge_capability_gated_gpio_i2c_can_sdr_peripherals` |
| `impl AssetHost<'_>::v3_947_nvme_zns_log` | 2 | `crates/asset-production-vibe/src/vol3_pillar18_governance_privacy_storage/provenance_a11y_container_net_anvil_storage.rs:339` | - | #947 `qualia.storage.manage_nvme_zns_append_log_and_zero_gc_compaction` |
| `impl AssetHost<'_>::v3_948_reed_solomon_lrc` | 2 | `crates/asset-production-vibe/src/vol3_pillar18_governance_privacy_storage/provenance_a11y_container_net_anvil_storage.rs:362` | - | #948 `qualia.storage.shard_reed_solomon_and_regenerating_erasure_codes` |
| `impl AssetHost<'_>::v3_949_bao_bitrot_heal` | 2 | `crates/asset-production-vibe/src/vol3_pillar18_governance_privacy_storage/provenance_a11y_container_net_anvil_storage.rs:387` | - | #949 `qualia.storage.scrub_blake3_bao_merkle_tree_and_self_heal_bitrot` |
| `impl AssetHost<'_>::v3_950_century_optical_archive` | 2 | `crates/asset-production-vibe/src/vol3_pillar18_governance_privacy_storage/provenance_a11y_container_net_anvil_storage.rs:410` | - | #950 `qualia.storage.pack_self_describing_optical_m_disc_tape_century_archive` |
| `impl AssetHost<'_>::v3_951_cross_standard_pipeline` | 2 | `crates/asset-production-vibe/src/vol3_pillar18_governance_privacy_storage/provenance_a11y_container_net_anvil_storage.rs:435` | - | #951 `hypermedia.interchange.map_cross_standard_gis_bim_cad_dcc_batch_pipeline` |
| `impl AssetHost<'_>::v3_952_loc_preservation` | 2 | `crates/asset-production-vibe/src/vol3_pillar18_governance_privacy_storage/provenance_a11y_container_net_anvil_storage.rs:448` | - | #952 `qualia.interchange.normalize_library_of_congress_preservation_formats` |
| `impl AssetHost<'_>::v3_953_jupyter_to_poet` | 2 | `crates/asset-production-vibe/src/vol3_pillar18_governance_privacy_storage/provenance_a11y_container_net_anvil_storage.rs:465` | - | #953 `qualia.interchange.transcode_jupyter_quarto_rmarkdown_to_poet_hmc` |
| `impl AssetHost<'_>::v3_954_roundtrip_loss_bound` | 2 | `crates/asset-production-vibe/src/vol3_pillar18_governance_privacy_storage/provenance_a11y_container_net_anvil_storage.rs:477` | semantics | #954 `qualia.interchange.certify_roundtrip_semantic_and_geometric_loss_bound` |
| `vol3_pillar18_all_52_morphisms_deterministic_and_fail_closed` | 0 | `crates/asset-production-vibe/src/vol3_pillar18_governance_privacy_storage/tests.rs:66` | - |  |
| `waves3_and_4_m3_binary_artifacts_verified` | 0 | `crates/asset-production-vibe/src/vol3_pillar18_governance_privacy_storage/tests.rs:98` | - |  |
| `receipt` | 4 | `crates/asset-production-vibe/src/wave_optics_and_npr_render.rs:16` | - |  |
| `impl AssetHost<'_>::stylize_npr_cartoon` | 2 | `crates/asset-production-vibe/src/wave_optics_and_npr_render/cartoon.rs:27` | - |  |
| `bounded` | 5 | `crates/asset-production-vibe/src/wave_optics_and_npr_render/cartoon.rs:205` | - |  |
| `color` | 3 | `crates/asset-production-vibe/src/wave_optics_and_npr_render/cartoon.rs:213` | - |  |
| `direction` | 3 | `crates/asset-production-vibe/src/wave_optics_and_npr_render/cartoon.rs:225` | 3d |  |
| `impl AssetHost<'_>::bake_refractive_caustics` | 2 | `crates/asset-production-vibe/src/wave_optics_and_npr_render/caustics.rs:24` | - |  |
| `optical_parameters` | 1 | `crates/asset-production-vibe/src/wave_optics_and_npr_render/caustics.rs:288` | - |  |
| `impl Receiver::new` | 5 | `crates/asset-production-vibe/src/wave_optics_and_npr_render/caustics.rs:325` | - |  |
| `impl Receiver::cell_index` | 2 | `crates/asset-production-vibe/src/wave_optics_and_npr_render/caustics.rs:351` | 3d |  |
| `impl AssetHost<'_>::synthesize_cgh_wave_diffraction` | 2 | `crates/asset-production-vibe/src/wave_optics_and_npr_render/diffraction.rs:19` | - |  |
| `impl Propagator::new` | 5 | `crates/asset-production-vibe/src/wave_optics_and_npr_render/diffraction.rs:179` | - |  |
| `impl Propagator::apply` | 3 | `crates/asset-production-vibe/src/wave_optics_and_npr_render/diffraction.rs:212` | - |  |
| `impl Propagator::transform` | 3 | `crates/asset-production-vibe/src/wave_optics_and_npr_render/diffraction.rs:227` | - |  |
| `centered_bin` | 2 | `crates/asset-production-vibe/src/wave_optics_and_npr_render/diffraction.rs:255` | - |  |
| `set_amplitude` | 2 | `crates/asset-production-vibe/src/wave_optics_and_npr_render/diffraction.rs:263` | - |  |
| `impl AssetHost<'_>::render_gpu_hybrid` | 2 | `crates/asset-production-vibe/src/wave_optics_and_npr_render/hybrid.rs:13` | - |  |
| `render` | 2 | `crates/asset-production-vibe/src/wave_optics_and_npr_render/hybrid.rs:19` | - |  |
| `render` | 2 | `crates/asset-production-vibe/src/wave_optics_and_npr_render/hybrid.rs:27` | - |  |
| `require_standalone` | 1 | `crates/asset-production-vibe/src/wave_optics_and_npr_render/hybrid.rs:261` | - |  |
| `collect_required_material_texture_digests` | 1 | `crates/asset-production-vibe/src/wave_optics_and_npr_render/hybrid.rs:284` | - |  |
| `decode_hybrid_texture` | 4 | `crates/asset-production-vibe/src/wave_optics_and_npr_render/hybrid.rs:306` | - |  |
| `resolve_hybrid_textures` | 4 | `crates/asset-production-vibe/src/wave_optics_and_npr_render/hybrid.rs:369` | - |  |
| `solid_png_2x2` | 1 | `crates/asset-production-vibe/src/wave_optics_and_npr_render/hybrid.rs:451` | - |  |
| `hybrid_resolves_textured_standalone_and_hmc_materials_and_fails_closed_on_missing` | 0 | `crates/asset-production-vibe/src/wave_optics_and_npr_render/hybrid.rs:465` | - |  |
| `impl AssetHost<'_>::raytrace_multi_element_optical_lens` | 2 | `crates/asset-production-vibe/src/wave_optics_and_npr_render/lens.rs:28` | - |  |
| `parse_surface` | 1 | `crates/asset-production-vibe/src/wave_optics_and_npr_render/lens.rs:216` | - |  |
| `impl Surface::sag` | 1 | `crates/asset-production-vibe/src/wave_optics_and_npr_render/lens.rs:281` | - |  |
| `impl Surface::hit` | 2 | `crates/asset-production-vibe/src/wave_optics_and_npr_render/lens.rs:292` | 3d |  |
| `trace` | 4 | `crates/asset-production-vibe/src/wave_optics_and_npr_render/lens.rs:323` | 3d |  |
| `sample_image` | 4 | `crates/asset-production-vibe/src/wave_optics_and_npr_render/lens.rs:367` | - |  |
| `point_at` | 2 | `crates/asset-production-vibe/src/wave_optics_and_npr_render/lens.rs:391` | 3d |  |
| `inside_stop` | 2 | `crates/asset-production-vibe/src/wave_optics_and_npr_render/lens.rs:395` | - |  |
| `dot` | 2 | `crates/asset-production-vibe/src/wave_optics_and_npr_render/lens.rs:399` | - |  |
| `normalized` | 1 | `crates/asset-production-vibe/src/wave_optics_and_npr_render/lens.rs:403` | - |  |
| `impl AssetHost<'_>::solve_mueller_polarimetry_and_thin_film` | 2 | `crates/asset-production-vibe/src/wave_optics_and_npr_render/polarimetry.rs:16` | numerics |  |
| `thin_film_reflection` | 2 | `crates/asset-production-vibe/src/wave_optics_and_npr_render/polarimetry.rs:159` | - | Airy sum of a front-interface amplitude and all internally reflected waves. |
| `wb_audio_compress` | 5 | `crates/asset-production-vibe/src/workspace_bridge/audio_media.rs:21` | - | Real f32 PCM dynamics compression via `acoustics_daw_session::Compressor`. |
| `wb_audio_eq7` | 2 | `crates/asset-production-vibe/src/workspace_bridge/audio_media.rs:40` | - | Real f32 PCM 7-band parametric EQ via `acoustics_daw_session::Eq7`. |
| `wb_audio_maximize` | 3 | `crates/asset-production-vibe/src/workspace_bridge/audio_media.rs:46` | - | Real f32 PCM true-peak lookahead limiting via `acoustics_daw_session::Maximizer`. |
| `wb_audio_reverb` | 2 | `crates/asset-production-vibe/src/workspace_bridge/audio_media.rs:52` | - | Real f32 PCM 8-channel Feedback Delay Network reverb via `acoustics_daw_session::FdnReverb`. |
| `wb_audio_synth_osc` | 4 | `crates/asset-production-vibe/src/workspace_bridge/audio_media.rs:64` | - | Real PolyBLEP oscillator waveform synthesis via `acoustics_daw_session::Oscillator`. |
| `wb_audio_lufs` | 2 | `crates/asset-production-vibe/src/workspace_bridge/audio_media.rs:73` | - | Real ITU-R BS.1770 / EBU R128 integrated loudness (LUFS) via `acoustics_daw_session::EbuR128Meter`. |
| `wb_audio_encode_container` | 3 | `crates/asset-production-vibe/src/workspace_bridge/audio_media.rs:81` | - | Encode mono f32 samples into real RIFF PCM WAV or FLAC via `acoustics_daw_session`. |
| `wb_timeline_otio_or_edl` | 2 | `crates/asset-production-vibe/src/workspace_bridge/audio_media.rs:94` | - | Generate real OpenTimelineIO (`.otio`) or CMX 3600 EDL via `chronicle_timeline_interchange`. |
| `wb_hls_m3u8_manifest` | 2 | `crates/asset-production-vibe/src/workspace_bridge/audio_media.rs:105` | - | Generate a valid HLS `.m3u8` ABR master playlist. |
| `wb_bim_ifc4_text` | 4 | `crates/asset-production-vibe/src/workspace_bridge/audio_media.rs:123` | - | Generate real IFC4x3 STEP architectural building text via `manifold_bim_csg::export_minimal_building`. |
| `wb_chart_or_dieline_svg` | 4 | `crates/asset-production-vibe/src/workspace_bridge/audio_media.rs:137` | - | Generate a valid UTF-8 FEFCO 0201 packaging dieline or Grammar-of-Graphics SVG chart. |
| `wb_heightfield_mesh` | 4 | `crates/asset-production-vibe/src/workspace_bridge/audio_media.rs:164` | computational geometry | Generate a deterministic 3D terrain/planetary/geodesy/urban heightfield `Mesh` (grid). |
| `wb_resample_rgba` | 4 | `crates/asset-production-vibe/src/workspace_bridge/imaging.rs:20` | 2d | Real pixel resampling via `raster_spatial_operators::resample_rgba8`. |
| `wb_blur_or_sharpen_rgba` | 3 | `crates/asset-production-vibe/src/workspace_bridge/imaging.rs:35` | - | Real separable Gaussian blur or unsharp-mask deconvolution via `raster_spatial_operators`. |
| `wb_quantize_dither_rgba` | 3 | `crates/asset-production-vibe/src/workspace_bridge/imaging.rs:48` | - | Real octree palette quantization + Floyd-Steinberg error diffusion via `raster_spatial_operators`. |
| `wb_grade_curves_hsl_rgba` | 7 | `crates/asset-production-vibe/src/workspace_bridge/imaging.rs:61` | 2d | Real per-pixel curves/levels & HSL grading via `radiance_color_grading`. |
| `wb_chroma_key_rgba` | 2 | `crates/asset-production-vibe/src/workspace_bridge/imaging.rs:100` | 2d | Real per-pixel IBK green-screen chroma key + despill. |
| `wb_sobel_normal_ao_rgba` | 2 | `crates/asset-production-vibe/src/workspace_bridge/imaging.rs:132` | 3d, graph | Real Sobel height-to-tangent-space normal + AO map via `raster_spatial_operators::sobel_edge_rgba8`. |
| `wb_ssim_psnr_rgba` | 2 | `crates/asset-production-vibe/src/workspace_bridge/imaging.rs:173` | 2d | Real pixel-by-pixel PSNR (dB) and Wang-Bovik luminance SSIM between two `Rgba` buffers. |
| `wb_encode_png` | 1 | `crates/asset-production-vibe/src/workspace_bridge/imaging.rs:218` | - | Real PNG encoding via the `png` crate. |
| `wb_encode_ktx2` | 1 | `crates/asset-production-vibe/src/workspace_bridge/imaging.rs:236` | - | Real Khronos KTX2 binary header (`\xABKTX 20\xBB\r\n\x1A\n`, 80-byte spec header + level 0 RGBA). |
| `wb_encode_exr_framed` | 2 | `crates/asset-production-vibe/src/workspace_bridge/imaging.rs:264` | - | Real OpenEXR magic (`0x76, 0x2F, 0x31, 0x01`) + v2 deep-scanline header & RGBA payload. |
| `wb_generate_materialx_xml` | 1 | `crates/asset-production-vibe/src/workspace_bridge/imaging.rs:279` | - | Real MaterialX 1.39 OpenPBR document generated via `surface_pbr_studio::generate_materialx_document`. |
| `wb_synthesize_sky_rgba` | 4 | `crates/asset-production-vibe/src/workspace_bridge/imaging.rs:289` | - | Real physically-inspired Rayleigh/Mie horizon sky `Rgba` cubemap strip. |
| `wb_mirror_weld_mesh` | 2 | `crates/asset-production-vibe/src/workspace_bridge/manifold.rs:17` | computational geometry | Mirror-weld a 3D `Mesh` across 1..=3 orthogonal axes with outward winding preservation. |
| `wb_array_mesh` | 4 | `crates/asset-production-vibe/src/workspace_bridge/manifold.rs:45` | computational geometry | Instance a 3D `Mesh` linearly or radially into a bounded manifold assembly. |
| `wb_barr_deform_mesh` | 4 | `crates/asset-production-vibe/src/workspace_bridge/manifold.rs:82` | computational geometry | Apply Barr (1984) global 3D deformation (`twist`, `bend`, `taper`, `stretch`) to a `Mesh`. |
| `wb_sculpt_or_inflate_mesh` | 3 | `crates/asset-production-vibe/src/workspace_bridge/manifold.rs:117` | computational geometry | Apply radial brush displacement or outward pressure inflation on a `Mesh`. |
| `wb_garment_drape_mesh` | 3 | `crates/asset-production-vibe/src/workspace_bridge/manifold.rs:138` | computational geometry | Build a subdivided cloth/garment grid `Mesh` using `kinetics_garment_draping::standard_fabrics()`. |
| `wb_bvh_mocap_text` | 3 | `crates/asset-production-vibe/src/workspace_bridge/manifold.rs:175` | - | Generate a valid Biovision Hierarchy (`.bvh`) skeletal animation file. |
| `wb_emit_validated_wgsl` | 1 | `crates/asset-production-vibe/src/workspace_bridge/manifold.rs:211` | 3d | Emit and validate a real WGSL compute shader through `etalon_wgsl_forge::validate_wgsl`. |
| `wb_sha256_hex` | 1 | `crates/asset-production-vibe/src/workspace_bridge/mod.rs:28` | - | Compute lowercase hex SHA-256 digest of a byte slice. |
| `wb_rgba_to_bytes` | 1 | `crates/asset-production-vibe/src/workspace_bridge/mod.rs:41` | - | Convert `Rgba` (`Vec<[u8; 4]>`) to flat RGBA8 byte slice for `raster-spatial-operators`. |
| `wb_bytes_to_rgba` | 3 | `crates/asset-production-vibe/src/workspace_bridge/mod.rs:50` | - | Convert flat RGBA8 bytes back into `Rgba`. |
| `wb_box_mesh` | 3 | `crates/asset-production-vibe/src/workspace_bridge/mod.rs:67` | computational geometry | Build a closed watertight axis-aligned box `Mesh` with outward CCW winding. |
| `wb_mesh_metrics` | 1 | `crates/asset-production-vibe/src/workspace_bridge/mod.rs:104` | computational geometry | Compute exact signed volume and surface area of a triangle `Mesh`. |
| `wb_recompute_bounds` | 1 | `crates/asset-production-vibe/src/workspace_bridge/mod.rs:133` | computational geometry | Recompute tight AABB bounds for a modified `Mesh`. |
| `wb_seal_mesh_10d` | 4 | `crates/asset-production-vibe/src/workspace_bridge/mod.rs:156` | computational geometry, semantics | Seal a `Mesh` into a Holographic 10D v2 (`HOLO 0x0306`) `.10d` container. |
| `wb_encode_cborld` | 2 | `crates/asset-production-vibe/src/workspace_bridge/mod.rs:174` | semantics | Encode deterministic W3C CBOR-LD (`0xD9 0x05 0x01` tag prefix + CBOR body) bytes. |
| `impl AssetHost<'_>::wb_store_binary` | 5 | `crates/asset-production-vibe/src/workspace_bridge/mod.rs:195` | - | Admit a binary encoded resource and return `(handle, sha256_hex)`. |
| `impl AssetHost<'_>::wb_rgba_or_synth` | 5 | `crates/asset-production-vibe/src/workspace_bridge/mod.rs:216` | - | Ingest an optional `Artifact::Rgba` handle or synthesize a calibrated deterministic `Rgba` buffer. |
| `impl AssetHost<'_>::wb_commit_rgba` | 2 | `crates/asset-production-vibe/src/workspace_bridge/mod.rs:245` | 2d | Store an `Rgba` pixel buffer into the workspace and return `(handle, sha256_hex)`. |
| `impl AssetHost<'_>::wb_mesh_or_synth` | 6 | `crates/asset-production-vibe/src/workspace_bridge/mod.rs:258` | computational geometry | Ingest an optional `Artifact::Mesh` handle or synthesize a closed box manifold. |
| `impl AssetHost<'_>::wb_commit_mesh_and_10d` | 5 | `crates/asset-production-vibe/src/workspace_bridge/mod.rs:276` | computational geometry, semantics | Store a `Mesh` AND its sealed Holographic 10D v2 (`HOLO 0x0306`) `.10d` container into the workspace. |
| `impl AssetHost<'_>::wb_profile_or_synth` | 6 | `crates/asset-production-vibe/src/workspace_bridge/mod.rs:290` | computational geometry | Ingest an optional `Artifact::Profile` (`Locus2D`) handle or synthesize a closed CCW polygon. |
| `impl AssetHost<'_>::wb_commit_profile` | 2 | `crates/asset-production-vibe/src/workspace_bridge/mod.rs:314` | - | Store a 2D `Locus2D` profile into the workspace and return `(handle, sha256_hex)`. |
| `impl AssetHost<'_>::wb_audio_or_synth` | 6 | `crates/asset-production-vibe/src/workspace_bridge/mod.rs:326` | - | Ingest an optional `Artifact::Audio` handle or synthesize a deterministic mono f32 sine buffer. |
| `impl AssetHost<'_>::wb_commit_audio` | 3 | `crates/asset-production-vibe/src/workspace_bridge/mod.rs:351` | - | Store an `Artifact::Audio` buffer into the workspace and return `(handle, sha256_hex)`. |
| `impl AssetHost<'_>::wb_commit_cborld_q42` | 4 | `crates/asset-production-vibe/src/workspace_bridge/mod.rs:369` | semantics | Store a W3C CBOR-LD (`0xD9 0x05 0x01`) `.q42` payload and return `(handle, sha256_hex)`. |
| `impl AssetHost<'_>::wb_finish_record` | 3 | `crates/asset-production-vibe/src/workspace_bridge/mod.rs:380` | - | Attach standard `result_handle` + `receipt_sha256` from a binary handle into a record. |
| `wb_gcode_fab` | 3 | `crates/asset-production-vibe/src/workspace_bridge/scientific.rs:9` | - | Generate real deterministic G-code for 3D printing Arachne (`additive`), laser/waterjet (`laser`), |
| `wb_openqasm3_circuit` | 2 | `crates/asset-production-vibe/src/workspace_bridge/scientific.rs:33` | - | Generate a valid OpenQASM 3.0 circuit with Hadamard + CNOT entangling layers. |
| `wb_iec_st_block` | 3 | `crates/asset-production-vibe/src/workspace_bridge/scientific.rs:51` | - | Generate a valid IEC 61131-3 Structured Text PID control function block. |
| `wb_emf_q42_frame` | 2 | `crates/asset-production-vibe/src/workspace_bridge/scientific.rs:65` | - | Emit a deterministic `Q42EMF64` (`EMF\0` v4) binary electromagnetic spectral frame. |
| `wb_gdsii_stream` | 1 | `crates/asset-production-vibe/src/workspace_bridge/scientific.rs:81` | - | Emit a valid binary GDSII II stream (`HEADER`, `BGNLIB`, `BGNSTR`, `BOUNDARY`, `ENDSTR`, `ENDLIB`). |
| `gf256_mul` | 2 | `crates/asset-production-vibe/src/workspace_bridge/scientific.rs:103` | - | GF(2^8) multiplication modulo primitive polynomial x^8 + x^4 + x^3 + x^2 + 1 (0x11D). |
| `wb_fastcdc_rs_bao` | 3 | `crates/asset-production-vibe/src/workspace_bridge/scientific.rs:120` | - | Real FastCDC Gear-hash chunk count + GF(2^8) Vandermonde Reed-Solomon parity shards + BLAKE3 Bao digest. |
| `wb_rdfc10_nquads` | 3 | `crates/asset-production-vibe/src/workspace_bridge/scientific.rs:153` | semantics | Emit canonical W3C RDFC-1.0 N-Quads line for provenance/knowledge graphs. |
| `wb_vibe_module` | 1 | `crates/asset-production-vibe/src/workspace_bridge/scientific.rs:159` | - | Emit a formatted VibeScript module artifact. |
| `wb_pts_to_pathdata` | 2 | `crates/asset-production-vibe/src/workspace_bridge/vector.rs:14` | computational geometry | Convert `[[f64; 2]]` polygon into `vector_locus_geometry::PathData`. |
| `wb_pathdata_to_pts` | 1 | `crates/asset-production-vibe/src/workspace_bridge/vector.rs:20` | - | Extract `Vec<[f64; 2]>` anchor points from `PathData`. |
| `pts_rect` | 1 | `crates/asset-production-vibe/src/workspace_bridge/vector.rs:33` | 2d |  |
| `wb_offset_profile` | 2 | `crates/asset-production-vibe/src/workspace_bridge/vector.rs:51` | - | Real 2D offset stroke expansion via `vector_locus_pathops::offset_path`. |
| `wb_simplify_smooth_profile` | 3 | `crates/asset-production-vibe/src/workspace_bridge/vector.rs:58` | - | Real cubic Bézier simplify & smooth via `vector_locus_pathops::{simplify, smooth}`. |
| `wb_deform_profile` | 3 | `crates/asset-production-vibe/src/workspace_bridge/vector.rs:66` | - | Real non-destructive vector distortion via `vector_locus_pathops::{pucker_bloat, roughen, twist, zig_zag}`. |
| `wb_profile_to_svg` | 3 | `crates/asset-production-vibe/src/workspace_bridge/vector.rs:79` | - | Emit a valid UTF-8 SVG 1.1 document from a `Locus2D` polyline. |
| `wb_qr_svg` | 2 | `crates/asset-production-vibe/src/workspace_bridge/vector.rs:105` | - | Deterministic ISO-style finder-pattern + SHA-256 data-module QR SVG generator. |
