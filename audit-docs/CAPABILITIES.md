# hypermedia-production — capabilities

Functional overview generated from source on 2026-12-25T02:53:46.64844Z.
1442 source files, 14125 functions (3383 documented).

> **GENERATED — do not edit.** Regenerate with `audit docs`.
>
> **Agent verification protocol:** before implementing, renaming, or claiming
> a function/module does not exist, grep `FUNCTIONS.md` (and the relevant
> `modules/*.md`) for the name or related terms. If it appears here, it exists
> at the listed `path:line` — read the source before writing anything new.
> Absence from this index means absence from the codebase as of the
> generation timestamp, not a guess.


## Domain coverage

| domain | functions |
|---|---|
| 2d | 402 |
| 3d | 346 |
| computational geometry | 283 |
| economics | 17 |
| graph | 249 |
| numerics | 356 |
| physics | 137 |
| semantics | 170 |

## Modules

### `checks/consumer-smoke` — 1 function (0 documented)

_Standalone migration closure smoke; coordinator owns execution._

_1 undocumented function — see `modules/checks_consumer-smoke.md`._

### `crates/acoustics-daw-session` — 81 functions (27 documented)

_Native audio codecs: pure-Rust AIFF/AIFF-C, FLAC encoder, RF64/BWF WAV, and PeakFile waveform pyramids._

**general**

- `encode_wav` (function) — Encodes an AudioBuffer as a 16-bit PCM standard WAV file.
- `decode_wav` (function) — Decodes standard 16-bit PCM or 32-bit float WAV bytes into an AudioBuffer.
- `encode_aiff` (function) — Encodes an AudioBuffer as a standard 16-bit AIFF file.
- `encode_flac` (function) — Encodes an AudioBuffer as a valid lossless FLAC bitstream (subset: RFC 9639 uncompressed / verbatim subframes).
- `design` (method) — Designs an audio filter from frequency, Q factor, gain (dB), and sample rate.
- `k_weight_stage1_coeffs` (function) — BS.1770 K-weighting pre-filter stage 1 (high shelf: +4 dB high boost).
- `k_weight_stage2_coeffs` (function) — BS.1770 K-weighting pre-filter stage 2 (high pass: 100 Hz cutoff).
- `process_interleaved` (method) — Feeds interleaved multi-channel audio samples into the loudness meter.
- `integrated_lufs` (method) — Computes the gated integrated loudness in LUFS (-70 LUFS absolute gate, -10 LU relative gate).
- `process_samples` (method) — Feeds samples and updates the max inter-sample true-peak value.
- `next_sample` (method) — Generates the next output sample and advances phase.
- `fill_buffer` (method) — Fills a buffer with generated oscillator samples.
- `polyblep` (function) — PolyBLEP residual function for smoothing step discontinuities across [-dt, +dt].
- `stereo_pan_gains` (function) — Computes left and right channel gains for a given pan position (-1.0 hard left .. +1.0 hard right).
- `to_cartesian` (method) — Unit Cartesian direction vector (x: right, y: front, z: up).
- `pan` (method) — Computes speaker gains for a sound source at (azimuth_deg, elevation_deg).
- `detect_pitch_yin` (function) — Computes the fundamental frequency $f_0$ of an audio frame using the YIN algorithm with parabolic interpolation.
- `hz_to_midi` (function) — Converts a frequency in Hz to closest MIDI note number (A4 = 440 Hz = 69).
- `window_params` (method) — Window size in seconds and maximum search tolerance fraction for WSOLA.
- `process` (method) — Stretches input audio samples to output length using WSOLA.
- `render_block` (method) — Renders a block of audio (left, right) for the session at `start_sample` with exact latency alignment.
- `detect_camelot_key` (function) — Krumhansl-Schmuckler key detection from a 12-element chroma profile.
- `segment_musical_phrases` (function) — Detects 8-bar musical phrases from energy envelopes across bars.
- `parse_scratch_dsl` (function) — Parses a turntable scratch pattern string into beats of actions (e.g. "AEA.AEA.").
- `evaluate_scratch_position` (function) — Evaluates turntable needle position (in beats) and mute gain at beat time $t$.
- `encode_mtc_quarter_frame` (function) — Encodes an MTC quarter-frame MIDI message (0xF1, data_byte).

**numerics**

- `evaluate_warp_timeline` (function) — Evaluates source playback time $t_{\text{src}}$ corresponding to destination time $t_{\text{dst}}$ using piecewise linear interpolation.

_54 undocumented functions — see `modules/crates_acoustics-daw-session.md`._

### `crates/asset-production-vibe` — 5576 functions (1024 documented)

_Acoustics 32-Bus AudioServer mixing DAG & PGA spatializer,
Discourse telemetry inspection & fiduciary RID verification,
and Chronicle locked-delta-t deterministic movie capture & 60 Hz PGA motor spatial sync.

Grounded in UDHR Art. 12, 18, 19, 27 and ICCPR Art. 17, 19 for informatics fiduciary
provenance, deterministic multimedia synchronization, and spatial audio reproduction._

**2d**

- `preview_bounded_pcm_and_pixel_surface` (method) — #492 `hypermedia.acoustics.preview_bounded_pcm_and_pixel_surface`
- `copy_autotile_gutter` (function) — Copy 1px wrap gutter after an opaque tile blit: right from the tile's left
- `rasterize_uv_chart` (function) — Rasterize UV triangles into a still map so a non-trivial island pixel is observable.
- `invoke_key_chroma_spill_and_deep_exr_merge` (method) — #560 `hypermedia.radiance.key_chroma_spill_and_deep_exr_merge`
- `wb_resample_rgba` (function) — Real pixel resampling via `raster_spatial_operators::resample_rgba8`.
- `wb_grade_curves_hsl_rgba` (function) — Real per-pixel curves/levels & HSL grading via `radiance_color_grading`.
- `wb_chroma_key_rgba` (function) — Real per-pixel IBK green-screen chroma key + despill.
- `wb_ssim_psnr_rgba` (function) — Real pixel-by-pixel PSNR (dB) and Wang-Bovik luminance SSIM between two `Rgba` buffers.
- `wb_commit_rgba` (method) — Store an `Rgba` pixel buffer into the workspace and return `(handle, sha256_hex)`.

**3d**

- `query_three_neighbors` (method) — Gathers up to `GEODESIC_K = 3` nearest chart-connected guides in the geodesic
- `collect_10d_material_texture_semantics` (function) — Inspect `.10d` `MAT4`/`MAT5` material records to map referenced texture SHA-256 digests to their [`Ktx2CookSemantic`].
- `validate_impostor_rayquery_wgsl` (function) — Parse and validate [`IMPOSTOR_ORTHO_RAYQUERY_WGSL`] with Etalon's Prism
- `bake_two_level_emf_impostor_v2` (function) — Core 6-plane (`G0`, `G1`, `G2`, `E0`, `E1`, `E2`) orthographic BVH ray-traced baker
- `render_raymarch` (function) — DDA alpha-composites a magnitude PALETTE. It is not absorption, radiative
- `advect_m64_grid` (method) — Solves divergence-free pressure projection via Jacobi Poisson iterations,
- `produce_wifi_csi_vitals_aoa` (method) — 802.11 CSI → sanitized phase, contactless vitals, MUSIC AoA, camera-free receipt.
- `require_legacy_visible_projection` (function) — Explicit slice/raymarch operations are a derived human-visible preview only.
- `verify_multi_backend_shader_bundle` (method) — 18. `hypermedia.radiance.verify_multi_backend_shader_bundle`
- `encode_polarimetric_ray_record` (function) — Encode one 128-byte Mode `0x0101` (`polarimetric_ray_v1`) record.
- `preserve_flora_lod_textures_10d` (function) — Re-bind `bark-{albedo,normal,orm}` (`Submesh 0`) and `foliage-{albedo,normal,orm}` (`Submesh 1`)
- `build_mat5_and_mm64_binding` (function) — Convert a [`HeroMaterialEntry`] into a canonical `MAT5` [`MaterialRecord`] + validated
- `classify_quaternion` (method) — Classifies quaternion `q` (`[w, x, y, z]`) into `Healthy`, `Strain`, or `Injury`.
- `project_quaternion` (method) — Projects quaternion `q` (`[w, x, y, z]`) into the active Swing-Twist reach cone.
- `validate_pose_swing_twist` (function) — Validates every joint quaternion (`[w, x, y, z]`) in `pose` against `specs` with `laxity_scale`.
- `project_pose_to_swing_twist_rom` (function) — Projects every joint quaternion (`[w, x, y, z]`) in `pose` into its active Swing-Twist reach cone
- `query_anatomical_ontology_pin` (method) — Queries the closest canonical anatomical ontology pin (`CANONICAL_ANATOMICAL_PINS`, `32` pins)
- `synchronize_companion_frustum` (method) — Generates a multi-projector conical dome frustum cluster (`rows * cols` `ConicalDomeWedge`s)
- `render_animated_cinema_frames` (function) — Renders an N-frame animated 3D cinema sequence (`160x112` H.264 macroblock-aligned) combining
- `finalize_height_source_flag` (function) — Set `normal_alpha_height` when `height_scale > 0`, a normal map is bound, and no explicit
- `splice_hole_into_outer` (function) — Bridge one CW hole loop into a CCW outer loop using the rightmost hole vertex (`Eberly` mutually-visible rule).
- `compute_angle_weighted_normals` (function) — Angle-weighted smooth vertex normals + per-vertex incident face unit normals for miter scaling.
- `check_grant_credential_gate` (function) — Give the native SHACL gate the exact claim authenticated by the grant.
- `radiance_build_light_tree` (method) — 5. Hierarchical light tree bounding-cone clustering and direct lighting preview
- `develop_camera_raw_hdr` (method) — 128: `hypermedia.radiance.develop_camera_raw_hdr`
- `unwrap_box_parameterize` (method) — World-scale 6-plane box-planar UV projection (`mode = "box"`).
- `height_to_normal` (method) — #290: `hypermedia.surface.height_to_normal`
- `from_vibe_graph` (method) — Construct a canonical recipe from VibeScript `cook_material_graph` parameters.
- `invoke_solve_full_prb_svbrdf_and_sdf_inverse` (method) — #524 `hypermedia.radiance.solve_full_prb_svbrdf_and_sdf_inverse`
- `invoke_solve_3d_avm_fdtd_topology_inverse` (method) — #525 `hypermedia.electromagnetics.solve_3d_avm_fdtd_topology_inverse`
- `invoke_separate_convolutive_ilrma_and_3d_rir_inverse` (method) — #526 `hypermedia.acoustics.separate_convolutive_ilrma_and_3d_rir_inverse`
- `invoke_solve_dual_quaternion_cage_and_jiggle_secondary` (method) — #567 `hypermedia.kinetics.solve_dual_quaternion_cage_and_jiggle_secondary`
- `invoke_solve_sfm_slam_camera_matchmove` (method) — #559 `hypermedia.chronicle.solve_sfm_slam_camera_matchmove`
- `invoke_denoise_oidn_svgf_aov_guided` (method) — #565 `hypermedia.radiance.denoise_oidn_svgf_aov_guided`
- `v3_790_factor_graph_fusion` (method) — #790 `qualia.sensing.calibrate_and_fuse_imu_gnss_lidar_camera_factor_graph`
- `v3_791_sonar_ndt_beamform` (method) — #791 `qualia.sensing.beamform_phased_array_sonar_ndt_and_acoustic_camera`
- `v3_793_event_camera_hdr` (method) — #793 `qualia.sensing.reconstruct_neuromorphic_event_camera_hdr_and_flow`
- `v3_890_charuco_calib` (method) — #890 `qualia.vision.calibrate_multi_camera_charuco_and_extrinsic_rig`
- `wb_sobel_normal_ao_rgba` (function) — Real Sobel height-to-tangent-space normal + AO map via `raster_spatial_operators::sobel_edge_rgba8`.
- `wb_emit_validated_wgsl` (function) — Emit and validate a real WGSL compute shader through `etalon_wgsl_forge::validate_wgsl`.

**computational geometry**

- `upgrade_materials_section_to_mat5` (function) — Upgrade a legacy `MAT1`–`MAT4` section inside a validated `.10d` to canonical `MAT5`
- `conforming_union` (function) — Caller must supply the existing mesh/work/byte budgets; no provider cap is raised.
- `build` (method) — Build a compact Level-1 BVH over `mesh` triangles and material slots.
- `bake` (function) — Backward-compatible `IMPO` v1 baker invoked by `cluster.rs`, powered by
- `build_bvh_from_10d_container` (function) — Extract a [`TwoLevelOrganBvh`] from either a monolithic `.10d` mesh OR an `AREF`/`INST`/`IOVR` assembly.
- `validate_convex_shell` (function) — Preserved convex single-shell gate for compatibility with existing callers (`voronoi.rs`).
- `generate_cotter_river_spline_ribbon` (function) — Deterministically generate the `610 m` (`z = -305..+305 m`) channel-conforming Cotter River
- `intersect_aabb` (function) — Ray-AABB intersection test returning entry and exit parameters `(t_min, t_max)`.
- `triangulate_usda_ngon_ear_clip` (function) — Newell-plane ear-clipping triangulation handling arbitrary simple concave N-gons.
- `render_macro_behavior_cinema_frames` (function) — Renders an N-frame animated 3D cinema sequence driven by a `BehaviorMacro` and `SubElementHooks`.
- `compile_botanical_organ_10d` (method) — Compiles a 4-scale botanical `.10d` organ container (`Scale 1` whole organism, `Scale 2`
- `compile_vertebrate_anatomy_10d` (method) — Compiles a Scale-5 comparative vertebrate 3-layer `.10d` anatomy container (`Osteology`,
- `build_authored_part` (function) — One Synth-authored part. The mesh is generated here. No external model is fetched.
- `compile_vertebrate_anatomy_10d_is_stacked_ellipsoids_not_a_clinic_heart` (function) — `compile_vertebrate_anatomy_10d` is a stacked-ellipsoid / primitive scaffold
- `render_anatomical_blueprint_svg` (function) — Renders a vector orthographic & anatomical callout blueprint SVG from a 3D mesh.
- `project_hlr_blueprint_svg` (method) — Projects a 3D mesh or `.10d` asset onto a multi-view orthographic Hidden-Line-Removed (HLR)
- `locus_fillet` (method) — Corner filleting on a 2D polyline or closed polygon.
- `for_species` (method) — Derive realistic Australian and global biosphere parameters from species slug & bounding dimensions.
- `regenerate_domain_m64_bytes` (function) — Deterministically regenerate a domain-authentic `.m64` container for `(domain, slug, org_hint)`
- `store_mesh_positions` (method) — Stores a 3D Mesh artifact validating budgets and finite bounds.
- `audit_deadload_structural_equilibrium` (method) — Deterministic 3D dead-load structural equilibrium audit evaluating multi-part rigid /
- `maybe_attach_mshl_v2_dag` (function) — Builds and attaches a watertight 64–128 tri `MSHL` v2 `SectionType::ClusterDag` into a sealed
- `export_gltf_glb_10d` (method) — Exports a `.10d` container (Mode-A leaf or Mode-B `AREF`/`INST`/`IOVR` assembly) or
- `compute_smooth_normals` (function) — Compute area-weighted smooth unit vertex normals for a triangle mesh.
- `mesh` (method) — Retrieve a reference to a `Mesh` artifact from a production handle.
- `store_mesh_artifact` (method) — Store a new `Mesh` artifact after bounding coordinates and computing bounding box.
- `ear_clip_polygon_with_holes` (function) — Triangulate a 3D planar polygon (potentially concave and with interior hole loops)
- `compute_smooth_vertex_normals` (function) — Compute smooth area-weighted per-vertex unit normals for a 3D mesh.
- `parse_vertex_uvs` (function) — Vertex-aligned UVs from a list, unwrap record, or named profile (island outline
- `seal_mesh_10d_with_slim_uvs` (function) — Seal SLIM TEXCOORD_0 into a QualiaDB `.10d` so unwrap feeds `compile_10d_pbr`.
- `auto_segment_chart_seams` (function) — Automatically partitions an orientable manifold mesh into dihedral/visibility disk charts
- `bake_mesh_maps_cage` (method) — #286: `hypermedia.surface.bake_mesh_maps_cage`
- `generate_mesh_mask` (method) — #288: `hypermedia.surface.generate_mesh_mask`
- `periodic_voronoi_2d` (function) — Seamless toroidal Worley/Voronoi F1 distance in `[0, 1]`.
- `synthesize_gradient_mesh` (method) — #305: `hypermedia.radiance.synthesize_gradient_mesh`
- `invoke_plan_fiber_5g_lora_mesh_coverage` (method) — #673 `qualia.infrastructure.plan_fiber_5g_lora_mesh_coverage`
- `v3_821_tet_hex_mesh` (method) — #821 `qualia.geometry.generate_quality_tetrahedral_and_hex_dominant_mesh`
- `v3_822_polyhedral_geodesics` (method) — #822 `qualia.geometry.compute_exact_polyhedral_geodesics_and_voronoi`
- `v3_928_perceptual_hash` (method) — #928 `qualia.provenance.fingerprint_robust_3d_mesh_audio_video_perceptual_hash`
- `v3_940_dtn_bushland_mesh` (method) — #940 `qualia.network.route_delay_tolerant_dtn_bushland_mesh_bundles`
- `wb_heightfield_mesh` (function) — Generate a deterministic 3D terrain/planetary/geodesy/urban heightfield `Mesh` (grid).
- `wb_mirror_weld_mesh` (function) — Mirror-weld a 3D `Mesh` across 1..=3 orthogonal axes with outward winding preservation.
- `wb_array_mesh` (function) — Instance a 3D `Mesh` linearly or radially into a bounded manifold assembly.
- `wb_barr_deform_mesh` (function) — Apply Barr (1984) global 3D deformation (`twist`, `bend`, `taper`, `stretch`) to a `Mesh`.
- `wb_sculpt_or_inflate_mesh` (function) — Apply radial brush displacement or outward pressure inflation on a `Mesh`.
- `wb_garment_drape_mesh` (function) — Build a subdivided cloth/garment grid `Mesh` using `kinetics_garment_draping::standard_fabrics()`.
- `wb_box_mesh` (function) — Build a closed watertight axis-aligned box `Mesh` with outward CCW winding.
- `wb_mesh_metrics` (function) — Compute exact signed volume and surface area of a triangle `Mesh`.
- `wb_recompute_bounds` (function) — Recompute tight AABB bounds for a modified `Mesh`.
- `wb_seal_mesh_10d` (function) — Seal a `Mesh` into a Holographic 10D v2 (`HOLO 0x0306`) `.10d` container.
- `wb_mesh_or_synth` (method) — Ingest an optional `Artifact::Mesh` handle or synthesize a closed box manifold.
- `wb_commit_mesh_and_10d` (method) — Store a `Mesh` AND its sealed Holographic 10D v2 (`HOLO 0x0306`) `.10d` container into the workspace.
- `wb_profile_or_synth` (method) — Ingest an optional `Artifact::Profile` (`Locus2D`) handle or synthesize a closed CCW polygon.
- `wb_pts_to_pathdata` (function) — Convert `[[f64; 2]]` polygon into `vector_locus_geometry::PathData`.

**economics**

- `invoke_compile_transitive_sbom_hbom_and_supply_custody_tree` (method) — #617 `qualia.provenance.compile_transitive_sbom_hbom_and_supply_custody_tree`
- `invoke_solve_3d3v_relativistic_pic_and_mhd` (method) — #545 `hypermedia.electromagnetics.solve_3d3v_relativistic_pic_and_mhd`
- `invoke_assign_multimodal_equilibrium_transit_network` (method) — #670 `hypermedia.infrastructure.assign_multimodal_equilibrium_transit_network`
- `v3_929_epcis_cold_chain` (method) — #929 `qualia.provenance.verify_epcis_supply_chain_custody_and_cold_chain`

**general**

- `quantize_pga_motor` (function) — Quantizes an 8-float PGA motor state (position [x,y,z], rotation [qx,qy,qz,qw], sequence, entity_id)
- `schroeder_reverb` (function) — Deterministic 4-comb, 2-allpass Schroeder reverberator tail generator.
- `apply_antipop_ramp_down` (function) — Applies a 64-sample anti-pop lookahead cosine ramp down to zero.
- `apply_dsp_compressor` (function) — Soft-knee compressor / limiter insert.
- `acoustics_discourse_chronicle_ext_op` (method) — Categorical operations dispatch for acoustics, discourse, and chronicle extensions.
- `acoustics_ext` (method) — Categorical operations dispatch for the `acoustics` category extensions.
- `filter_biquad` (method) — Audio EQ Cookbook biquad IIR filter (lowpass, highpass, bandpass, notch, peaking).
- `encode_aac` (method) — AAC-LC CBR audio encoding with ADTS framing, or canonical QAC v1 (`qac\0\0\0\0\0` v1)
- `integrated_lufs_bs1770` (function) — ITU-R BS.1770-4 / EBU R128 gated integrated LUFS.
- `schedule_cpm_evm_montecarlo` (method) — 138: `hypermedia.kinetics.schedule_cpm_evm_montecarlo`
- `analyze_ebu_r128_camelot_daw` (method) — 139: `hypermedia.acoustics.analyze_ebu_r128_camelot_daw`
- `kriging_variogram_morphometry` (method) — 141: `hypermedia.geodesy.kriging_variogram_morphometry`
- `synthesize_invertebrate_and_ergonomic_10d` (method) — Shell prototypes place their origin at the hinge midpoint, with local X along
- `cooked_ktx2_hmc_key` (function) — Canonical HMC entry key for a cooked KTX2 mip pyramid grouped by logical texture SHA-256
- `is_canonical_hmc_ktx2_key` (function) — Return `true` if `key` is a canonical `.hmc` KTX2 texture entry key (`textures/svt/...` or `textures/ktx2/...`).
- `is_cookable_raster_entry` (function) — Return `true` if `key` / `kind` is an embedded raster PNG/JPEG candidate (excluding unreferenced showcase screenshots).
- `validate` (method) — Fail-closed check forbidding fabrication of `M2`/`M3` without verified citations & stewardship.
- `is_safe_relative_entry_key` (function) — Fail-closed path-traversal guard for embedded archive/bundle entry keys.
- `write_atomic_distinct` (function) — Write `bytes` atomically via PID + monotonic `.upgrade.tmp` + rename while protecting `protected` paths.
- `write_qar_cold_archive_backup` (function) — Preserve exact pre-upgrade original bytes inside a `.qar`-compatible cold-archive envelope.
- `build_store_zip` (function) — Build a minimal valid Store-method ZIP (`PK\x03\x04`) in memory for test fixtures.
- `upgrade_10d_bytes` (function) — Upgrade legacy `.10d` bytes deterministically and fail-closed.
- `upgrade_10d_file` (function) — Upgrade a `.10d` file on disk atomically with optional `.qar`-compatible cold-archive backup.
- `upgrade_manifest_text` (function) — Deterministically upgrade a `.q42.yaml` or `.n3` manifest string fail-closed.
- `upgrade_manifest_file` (function) — Upgrade a `.q42.yaml` or `.n3` manifest file on disk atomically with optional `.qar` cold-archive backup.
- `step_arthropod_gait_and_cuticle_emf` (method) — #461 `qualia.biosphere.step_arthropod_gait_and_cuticle_emf`
- `admit_skl2_enthesis_and_lineage_weights` (method) — #462 `qualia.anatomy.admit_skl2_enthesis_and_lineage_weights`
- `weld_multibranch_sdf_collar_junction` (method) — #463 `hypermedia.manifold.weld_multibranch_sdf_collar_junction`
- `grow_mycelium_anastomosis_and_bioluminescence` (method) — #464 `qualia.biosphere.grow_mycelium_anastomosis_and_bioluminescence`
- `step_slime_mold_splash_cup_and_lichen` (method) — #465 `qualia.biosphere.step_slime_mold_splash_cup_and_lichen`
- `evaluate_hydrometeor_icing_and_nakaya_snow` (method) — #466 `qualia.environment.evaluate_hydrometeor_icing_and_nakaya_snow`
- `evaluate_orographic_wind_and_canopy_fsi` (method) — #467 `qualia.environment.evaluate_orographic_wind_and_canopy_fsi`
- `couple_hydro_capillary_intertidal_and_wakes` (method) — #468 `qualia.environment.couple_hydro_capillary_intertidal_and_wakes`
- `evaluate_atmo_electricity_aeolian_and_halos` (method) — #469 `qualia.environment.evaluate_atmo_electricity_aeolian_and_halos`
- `step_pyro_botany_serotiny_and_pyrocumulus` (method) — #470 `qualia.biosphere.step_pyro_botany_serotiny_and_pyrocumulus`
- `step_pedology_thixotropy_cracks_and_bioturbation` (method) — #471 `qualia.biosphere.step_pedology_thixotropy_cracks_and_bioturbation`
- `step_fauna_cpg_respiration_lwir_and_magnetoreception` (method) — #472 `qualia.biosphere.step_fauna_cpg_respiration_lwir_and_magnetoreception`
- `step_ecological_trampling_epizoochory_and_horizons` (method) — #473 `qualia.biosphere.step_ecological_trampling_epizoochory_and_horizons`
- `compile_taxa_catalog_and_holosonic_sector` (method) — #474 `qualia.biosphere.compile_taxa_catalog_and_holosonic_sector`
- `compile_my_agents_10d_cbld_lineage` (method) — #475 `qualia.provenance.compile_my_agents_10d_cbld_lineage`
- `from_biophysics` (method) — Construct a constitutive biophysical leaf material directly from [`LeafOpticalBiophysicsParams`].
- `from_material_record` (method) — Construct a visible-only EMF uplift from a `.10d` `MaterialRecord`.
- `build` (method) — Construct the Level-2 TLAS over `instances` referencing `archetypes`.
- `estimated_memory_bytes` (method) — Total host RAM footprint across Level-1 BLAS + Level-2 TLAS + instance & material tables.
- `effective_triangle_count` (method) — Effective total triangle count represented across all TLAS organ instances.
- `textured` (function) — Legacy compatibility check for static `cluster.rs` leaf inputs.
- `evaluate_holdout_silhouette_and_psnr` (function) — Evaluate off-grid holdout angles from a sealed `IMPO` v2 `.10d` against ground-truth `bvh`.
- `bake_raytraced_emf_impostor_10d` (method) — Bake a Two-Level BLAS/TLAS multi-band EMF orthographic `IMPO` v2 section,
- `verify_impostor_silhouette_psnr` (method) — Verify off-grid holdout silhouette IoU and decoded `G0` depth/coverage PSNR on a baked `.10d`.
- `bake_and_inject_impostor_on_bytes` (method) — Helper invoked directly by `leaf_assembly_sealer.rs` and `bake_raytraced_emf_impostor_10d`.
- `bake_and_attach_emf_impostor_for_assembly` (method) — Private-module-safe wrapper invoked by `leaf_assembly_sealer.rs` when `bake_emf_impostor` is enabled.
- `decompose_pga_motor` (function) — Convert `[s, e23, e31, e12, e01, e02, e03, e0123]` into normalized `[qx, qy, qz, qw]` and `[tx, ty, tz]`.
- `validate_manifold_shells` (function) — Validates closed, consistently oriented 2-manifold triangle shells (concave, genus >= 0,
- `extract_shell_planar_brep_faces` (function) — Groups adjacent coplanar triangles within one shell into N-gon `ADVANCED_FACE` patches
- `produce_locked_dt_maps` (method) — Locked-dt ProRes + OTIO + Matroska + fiduciary hash-chain maps.
- `frame_rate` (function) — The shared timeline owner normalizes rational rates; reject invalid values
- `analytical_reference` (function) — The reversible pair has eigenvalues `-1 ± sqrt(1/2)`. Account for the
- `mobile_lod1` (method) — Compact `1,200`-triangle `LOD1` ribbon configuration for `TierC`/`TierD` mobile devices.
- `find_wet_bank_x` (function) — Locate the exact left (`side = -1.0`) or right (`side = +1.0`) wet/dry shoreline X coordinate
- `audit_tex_pdf_ua_matlang` (method) — 142: `hypermedia.discourse.audit_tex_pdf_ua_matlang`
- `recalculate_tabular_fiduciary_archive` (method) — 143: `hypermedia.chronicle.recalculate_tabular_fiduciary_archive`
- `crc32_ieee` (function) — Branchless IEEE 802.3 CRC-32 checksum (polynomial 0xEDB88320).
- `escape_xml` (function) — Escape XML entities for OpenXML and SVG documents.
- `escape_pdf_str` (function) — Escape ASCII characters in PDF string literals `(...)`.
- `container_family` (function) — Produce-safe family for gallery presentation of sealed Q42 containers.
- `produce_safe_container_svg` (function) — Display-referred sRGB SVG card. Binary containers are never inlined as executable payloads.
- `discourse_op` (method) — Categorical operations dispatch for the `discourse` category morphisms.
- `review_gallery` (method) — CSP-locked gallery. Origin image/audio path is preserved; 10d/m64/emf/q42
- `process_pdf_acroform_xfdf_and_pades_sign` (method) — #484 `hypermedia.discourse.process_pdf_acroform_xfdf_and_pades_sign`
- `audit_bibliography_and_tex_review_proposals` (method) — #485 `hypermedia.discourse.audit_bibliography_and_tex_review_proposals`
- `animate_deck_morph_and_show_timeline` (method) — #486 `hypermedia.layout.animate_deck_morph_and_show_timeline`
- `render_pdc_daw_session_vbap_and_aiff` (method) — #487 `hypermedia.acoustics.render_pdc_daw_session_vbap_and_aiff`
- `reconstruct_rf_csi_densepose_and_fall` (method) — #488 `hypermedia.electromagnetics.reconstruct_rf_csi_densepose_and_fall`
- `consolidate_fiduciary_revrec_and_depreciation` (method) — #480 `qualia.cooperative.consolidate_fiduciary_revrec_and_depreciation`
- `transcode_office_html_markdown_rtf_xlsx` (method) — #481 `hypermedia.discourse.transcode_office_html_markdown_rtf_xlsx`
- `import_xcf_openraster_and_affinity` (method) — #482 `hypermedia.surface.import_xcf_openraster_and_affinity`
- `ingest_adsb_ais_filegdb_mif_and_mvt` (method) — #483 `hypermedia.locus.ingest_adsb_ais_filegdb_mif_and_mvt`
- `decode_ogg_opus_and_aac` (method) — #476 `hypermedia.acoustics.decode_ogg_opus_and_aac`
- `decode_h264_avc_and_dnxhr` (method) — #477 `hypermedia.chronicle.decode_h264_avc_and_dnxhr`
- `mux_demux_mpegts_and_matroska_webm` (method) — #478 `hypermedia.chronicle.mux_demux_mpegts_and_matroska_webm`
- `transcode_edl_fcpxml_otio_and_cea_captions` (method) — #479 `hypermedia.chronicle.transcode_edl_fcpxml_otio_and_cea_captions`
- `distort_resample_and_quantize_32f` (method) — #489 `hypermedia.radiance.distort_resample_and_quantize_32f`
- `recognize_gestures_and_shape_builder_planar` (method) — #490 `hypermedia.locus.recognize_gestures_and_shape_builder_planar`
- `render_vector_gpu_hybrid_and_profile` (method) — #491 `hypermedia.radiance.render_vector_gpu_hybrid_and_profile`
- `domain_extension_op` (method) — Dispatches Wave 13 domain extension morphisms (`120..=143`).
- `emf_peak_admit` (method) — Conservative logical live-payload admission, including immutable sources.
- `host_work_bound` (function) — Upper bound for the host charge before admission: selected payload work is
- `magnitude_brightness` (function) — exponential colormap of |E| V/m; exposure has units m/V. Overflow in
- `couple_continuum_xpbd` (method) — Evaluates Bekker / Mohr-Coulomb terramechanics pressure-sinkage, tractive shear stress,
- `electromagnetics_geodesy_ext_op` (method) — Categorical operations dispatch for electromagnetics and geodesy extensions.
- `spectral_wavelength_to_rgb` (function) — CIE 1931 / Bruton piecewise spectral-to-sRGB mapping for wavelength in nanometers.
- `sample_bilinear_2d` (function) — Bilinear interpolation sampler over a 2D periodic field.
- `neighborhood_min_max` (function) — Determines the local min and max over a 2x2 neighborhood for BPS advection limiting.
- `raymarch_vox0_dda` (method) — Raymarches a 3D `.10d` `Vox0DagNode` / `.emf` volumetric brick lattice using exact
- `project_metamer_nullspace` (method) — Exposes Etalon's 41-band spectral metamer fiber decomposition:
- `electromagnetics_op` (method) — Categorical operations dispatch for the `electromagnetics` category.
- `emf_source_bytes` (method) — Resolves container bytes from retained inputs or workspace encoded resources.
- `resolve_emf_bytes_for` (method) — Fixed backing is already included by peak admission; add exactly one
- `metadata_output_bound` (function) — Serializing to a counter allocates no JSON buffer. Maximal three-digit digest
- `emf_peak_admit` (method) — This local admission includes fixed retained inputs and workspace payloads,
- `emf_read_required` (method) — Borrowed envelope sizing only; the core reader remains the integrity owner.
- `selected_time_slice` (function) — Time slice zero is valid; the generic positive count parser cannot be used.
- `synthesize_prospect_leaf_emf` (method) — 1. `hypermedia.electromagnetics.synthesize_prospect_leaf_emf`
- `fit_spectral_basis_jakob` (method) — 2. `hypermedia.electromagnetics.fit_spectral_basis_jakob`
- `verify_mueller_surface_sheaf` (method) — 3. `hypermedia.electromagnetics.verify_mueller_surface_sheaf`
- `project_observer_standpoint` (method) — 4. `hypermedia.electromagnetics.project_observer_standpoint`
- `evaluate_rf_vegetation_attenuation` (method) — 6. `hypermedia.electromagnetics.evaluate_rf_vegetation_attenuation`
- `bind_emf_material_10d` (method) — 7. `hypermedia.surface.bind_emf_material_10d`
- `synthesize_sggx_microflake_field` (method) — 8. `hypermedia.surface.synthesize_sggx_microflake_field`
- `transcode_standpoint_compressed_atlas` (method) — 9. `hypermedia.surface.transcode_standpoint_compressed_atlas`
- `pack_plane_split_blocks` (method) — 10. `hypermedia.surface.pack_plane_split_blocks`
- `compile_two_tier_forest_assembly` (method) — 11. `hypermedia.manifold.compile_two_tier_forest_assembly`
- `upgrade_legacy_rgba_10d_to_emf` (method) — 12. `hypermedia.manifold.upgrade_legacy_rgba_10d_to_emf`
- `pack_bayer_horizon_tiles` (method) — 13. `hypermedia.geodesy.pack_bayer_horizon_tiles`
- `build_canopy_shadow_pyramid` (method) — 14. `hypermedia.geodesy.build_canopy_shadow_pyramid`
- `couple_ecophysiology_to_emf_override` (method) — 15. `qualia.biosphere.couple_ecophysiology_to_emf_override`
- `audit_stand_biodiversity_allometry` (method) — 17. `qualia.biosphere.audit_stand_biodiversity_allometry`
- `seal_multi_tier_hmc_embodiment` (method) — 19. `qualia.container.seal_multi_tier_hmc_embodiment`
- `render_multimodal_standpoint_sheet` (method) — 20. `hypermedia.radiance.render_multimodal_standpoint_sheet`
- `audit_zero_heap_sentinel_budget` (method) — 21. `qualia.container.audit_zero_heap_sentinel_budget`
- `produce_vertebrate_emf_qac_vibe_bundle` (function) — Produce, round-trip verify, and admit a vertebrate EMF v4 + QAC v1 bundle into `AssetHost`,
- `produce_botanical_emf_qac_vibe_bundle` (function) — Produce, round-trip verify, and admit a botanical FSPM metamer EMF v4 + QAC v1 bundle into
- `encode_instantaneous_e_b_record` (function) — Encode one 128-byte Mode `0x0100` (`instantaneous_E_B_v1`) record.
- `sampled_spectrum_stride` (function) — Compute the 64-byte aligned stride for Mode `0x0103` (`sampled_spectrum_v1`) with `bin_count` f64 bins.
- `encode_sampled_spectrum_record` (function) — Encode one Mode `0x0103` (`sampled_spectrum_v1`) record with explicit trailing zero padding.
- `encode_bioelectric_dipole_record` (function) — Encode one 128-byte Mode `0x0107` (`bioelectric_dipole_v1`) record with sealed CRC-32C at `124..128`.
- `produce_vertebrate_emf_v4` (function) — Produce deterministic canonical EMF v4 (`0x0100, 0x0101, 0x0103, 0x0107`) and companion
- `produce_botanical_emf_v4` (function) — Produce deterministic canonical EMF v4 (`0x0100, 0x0101, 0x0103, 0x0107`) and companion
- `inspect_and_verify_emf_v4_bundle` (function) — Inspect and verify both the canonical 4-mode EMF v4 container (`0x0100, 0x0101, 0x0103, 0x0107`)
- `inspect_and_verify_qac_v1_bundle` (function) — Inspect and verify both the canonical 4-mode QAC v1 container (`0x0100, 0x0101, 0x0102, 0x0104`)
- `emf_inspection_to_vibe_value` (function) — Convert an `EmfV4InspectionReport` into a deterministic `vibe::Value::Record`.
- `qac_inspection_to_vibe_value` (function) — Convert a `QacV1InspectionReport` into a deterministic `vibe::Value::Record`.
- `encode_hoa_order1_sn3d_frame` (function) — Encode one 16-byte Mode `0x0102` (`hoa_spatial_audio`, 1st-order ACN/SN3D `[W, Y, Z, X]`) frame.
- `encode_modal_resonance_record` (function) — Encode one 32-byte Mode `0x0104` (`modal_resonance`) record per wire-freeze §5.5:
- `produce_vertebrate_qac_v1` (function) — Produce deterministic QAC v1 containers (`0x0100, 0x0101, 0x0102, 0x0104`) from an
- `produce_botanical_qac_v1` (function) — Produce deterministic QAC v1 containers (`0x0100, 0x0101, 0x0102, 0x0104`) from a
- `canonical_wallaby_rig_and_corpus` (function) — Builds a canonical evidenced `SpeciesCorpus` and articulated `VertebrateAnatomicalRig`
- `canonical_ghost_gum_metamer_rig_and_corpus` (function) — Builds a canonical evidenced `SpeciesCorpus` and Murray-law `BotanicalMetamerRig`
- `midpoint_m` (method) — Segment midpoint in local frame metres.
- `length_m` (method) — Segment length in metres.
- `unit_axis` (method) — Unit axis from proximal to distal joint.
- `planck_spectral_radiance_w_sr_m3` (function) — Evaluates Planck spectral radiance $B_\lambda(\lambda, T)$ in $\text{W}\cdot\text{sr}^{-1}\cdot\text{m}^{-2}\cdot\text{m}^{-1}$.
- `validate` (method) — Validates the articulated vertebrate rig against its backing `SpeciesCorpus`.
- `merge_missing_from` (method) — Merge non-zero slots from `fallback` into `self` wherever `self` has `[0; 32]`.
- `extract_flora_textures_from_10d` (function) — Extract bark and foliage texture SHA-256 digests from a reference `<species>.10d` or `<species>-pbr.10d`.
- `container_10d_missing_material_textures` (function) — Return `true` if `bytes_10d` lacks a `Materials` section or every `MaterialRecord` has
- `heightfield_record` (function) — A square, metre-based heightfield record shared by sculpt, erosion and M64.
- `compile_heightfield_m64` (method) — Seal the retained field via QualiaDB's checked georaster profile. Samples
- `glyph_advance` (function) — Proportional advance width in normalized em units (1.0 = em height).
- `pair_kerning` (function) — Pair kerning adjustment in normalized em units.
- `char_to_svg_subpath` (function) — Emits the clean vector strokes for `ch` into `out` as SVG path instructions `M ... L ...`.
- `append_breaking_word` (function) — Append `word` with per-character breaks so wrap width includes pair kerning.
- `wrap_paragraph` (function) — Greedy word-wrapping supporting manual newlines and bounded per-character breaking.
- `shape_glyph_run` (function) — Shapes, measures, and positions vector glyph runs into SVG path instructions.
- `visual_reorder_line` (function) — UAX #9 L2 visual order for a laid-out line.
- `split_paragraphs` (function) — `\r\n` is one paragraph break; `\n` and `\r` each start a new paragraph.
- `paragraph_glyphs` (function) — Shape `text` into composer glyphs, word/hyphen breakpoints, and hyphen-point count.
- `compose_knuth_plass_paragraph` (method) — 131: `hypermedia.glyph.compose_knuth_plass_paragraph`
- `admits_16bit` (method) — Named origin profiles stay 8-bit; default/2k/16-bit admit 16-bit codecs.
- `lattice_profile` (function) — Parse an optional named lattice profile. Default admits 2k / 8-bit.
- `scan_prohibited_vocabulary` (function) — Scan UTF-8 text against v1.9 anti-dissociative, human-rights & non-weaponized vocabulary rules.
- `validate_mat5` (function) — Fail-closed physical validation of [`Mat5LayerParams`] surface optical layer fields.
- `validate_hero_material` (function) — Fail-closed validation of a single [`HeroMaterialEntry`].
- `validate_vertical_slice` (function) — Fail-closed validation of the Phase 3 Reference Vertical Slice against the hero catalog.
- `validate_catalog` (function) — Fail-closed validation of the entire [`HeroMaterialCatalog`].
- `load_ecopunk_hero_catalog` (function) — Load and fail-closed validate the full 32-material Ecopunk Hero Library & Phase 3 Vertical Slice.
- `fast_for_tier` (method) — Fast bounded-tile preset for unit/CI tests while preserving target virtual dimensions.
- `production_for_tier` (method) — Production tile-pyramid preset (`256`-px tiles) capped cleanly to resident KTX2 bounds.
- `compile_hero_material_to_hmc` (function) — Compile a single validated [`HeroMaterialEntry`] into tiled KTX2 SVT pyramids, optional
- `compile_hero_material_batch` (function) — Batch-compile selected material IDs (or all 32 when `material_ids` is `None`) and emit
- `compile_phase3_vertical_slice_hmc` (function) — Compile the Phase 3 Reference Vertical Slice into a 4 KB-aligned `QBDL` v1 `.hmc` Chronicle
- `strip_comment` (function) — Strip unquoted `# ...` trailing comments cleanly.
- `find_colon` (function) — Find the key/value separator `:` outside quotes and brackets.
- `parse_q42_yaml` (function) — Parse a single-document `.q42.yaml` UTF-8 text into a canonical `serde_json::Value`.
- `compute_ktx2_mip_prefixes` (function) — Inspect a KTX2 container (`80 B` header + `24 B * L` level index) and compute exact contiguous
- `estimate_10d_uv_texels_per_meter` (function) — Compute 90th-percentile world-space UV texel density (`px / metre` at `base_tex_dim`)
- `build_txvr_records_for_materials` (function) — Build `TXVR` (`0x0412`) 32-byte slot hint records for all bound textures across `materials`.
- `encode_texture_variant_hints` (function) — Serialize `TextureVariantHintRecord` slice into compact `32 * N` little-endian `TXVR` bytes.
- `decode_texture_variant_hints` (function) — Decode `TXVR` bytes into `TextureVariantHintRecord` entries.
- `read_10d_txvr_records` (function) — Read sealed `TXVR` (`0x0412`) `TextureVariantHintRecord` entries from a `.10d` container.
- `has_10d_txvr_hints` (function) — Return `true` when `bytes_10d` carries at least one verified `TXVR` (`0x0412`) record.
- `seal_10d_txvr_hints` (function) — Deterministically compute and seal `TXVR` (`0x0412`, `32 B/slot`) UV texel density and
- `extract_or_default_emf_inline_envelope` (function) — Build the inline `.emf` scalar optical envelope for an `.hmc` TOC entry (`WP-06`, `WP-13`).
- `decode_hmc_entry_meta` (function) — Decode typed [`HmcTocEntryMeta`] from a `BundleEntry.meta` CBOR (or JSON) slice.
- `group_coplanar_usda_faces` (function) — Groups adjacent coplanar triangles without internal holes into clean N-gons for `.usda`.
- `validate_manifold_shell` (function) — Validates a closed consistently oriented 2-manifold triangle shell (supports concave/genus >= 0 parts).
- `drape_orthotropic_garment` (method) — 136: `hypermedia.kinetics.drape_orthotropic_garment` (`kinetics-garment-draping`)
- `build_navmesh_voxel_3d` (method) — Multi-story 3D compact-heightfield voxel navmesh builder supporting overlapping floors,
- `compile_halfspace_convex_10d` (method) — Compiles half-space convex planes, brush lists, `.map` text, or architectural presets
- `seal_ik_pose_skl1_10d` (function) — Bind-pose triangle + 3-joint SKL1 attached into a sealed `.10d`.
- `navigate_funnel_orca` (method) — 3D NavMesh Portal Pathfinding + Simple Stupid Funnel + 3D ORCA Avoidance.
- `evaluate_nla_channelbag` (method) — ActionChannelbag NLA strip blending + Qualia LensTweenTable evaluation.
- `step_simulation_zone` (method) — Double-buffered Simulation / Repeat Zone iterative divergence-free curl flow.
- `typeset_paged_foliation` (method) — 133: `hypermedia.layout.typeset_paged_foliation` (`layout-paged-typesetter`)
- `compile_dataflow_nodegraph` (method) — 134: `hypermedia.layout.compile_dataflow_nodegraph` (`layout-nodegraph-compiler` + `layout-presentation-deck`)
- `distribute_flex_sizes` (function) — Freeze-and-redistribute free main-axis space so min/max clamps stay exact.
- `bind_theme_scope` (method) — Binds structured Webizen scoped design tokens and CSS variables.
- `render_ui_sheet` (method) — Renders the resolved layout into a straight-alpha RGBA8 raster artifact.
- `project_ui_svg` (method) — Projects the resolved layout into a standalone SVG vector resource with scoped CSS tokens.
- `admit_artifact` (method) — Admit a typed payload using the same handle and workspace limits as encoded resources.
- `admit_encoded` (method) — Admit bytes the production host already holds. The files producer accepts the handle.
- `consume_unwrap_uv01` (method) — When unwrap sealed UV01 into `.10d`, public compile_10d_pbr consumes it.
- `default_hooks` (method) — Returns the baseline `SubElementHooks` preset for this whole-model macro before any
- `with_overrides` (method) — Parses optional sub-element hook overrides from Vibe `Args` on top of `self`.
- `apply_to_rig_pose` (method) — Applies the macro + sub-element hooks onto a `FaunaSkeletalRig10d` PGA motor pose.
- `to_small_llm_json` (method) — Formats the compact ~22-token JSON command packet that a small (0.5B–4B) LLM emits.
- `build_fauna_production_plan_json` (function) — Builds the complete **Model Production Plan** (`qualia.model-production-plan/v1`) for a Fauna
- `build_flora_mycelium_production_plan_json` (function) — Builds the complete **Flora & Mycelial Neural Network Production Plan**
- `fnv1a_60` (function) — Deterministic FNV-1a 60-bit hash (`lexicon.rs` mask `0x0FFF_FFFF_FFFF_FFFF`).
- `compile_model_logic_q42_bytes` (function) — Compiles a deterministic `.q42` (`Q42LOGIC` 64-byte header + 16 parity-verified 48-byte `NQuin`
- `joint_rom_from_corpus` (function) — Joint ranges taken from active corpus assertions. Each range cites its assertion.
- `assemble_species_corpus` (method) — `qualia.species.assemble_corpus`: validate a species document and seal it as `.q42`.
- `build_human_welfare_anatomy_10d` (function) — Builds a complete 3-layer / 17-system Human Welfare & Maternal-Fetal `.10d` container
- `compile_human_welfare_q42_bytes` (function) — Compiles a deterministic 832-byte `.q42` (`Q42LOGIC`) welfare & maternal-fetal rule container
- `apply_age_morphism` (function) — Years lived and how old the person looks are separate.
- `compile_human_welfare_anatomy_10d` (method) — Morphism `hypermedia.manifold.compile_human_welfare_anatomy_10d`:
- `active_range` (method) — The range a pose may use: the narrowed range when injured, otherwise the healthy range.
- `parse_joint_rom` (function) — Parses the spec's optional `joints` list. Returns an empty list when absent.
- `joint_rom_rules` (function) — Compiles joint ranges into rules. Property IRIs are `q42:rom:<joint>:<axis>:<zone>{Neg,Pos}`,
- `from_joint_rom` (method) — Upgrades a legacy axis-based [`JointRom`] into a coupled [`SwingTwistConeSpec`].
- `to_healthy_constraint` (method) — Converts the active healthy (or narrowed injured) bounds into [`SwingTwistConeConstraint`].
- `to_injury_constraint` (method) — Converts the injury limit bounds into [`SwingTwistConeConstraint`].
- `compile_rules` (method) — Compiles this Swing-Twist cone into `Q42LOGIC` `Permit` / `Forbid` / `Obligate` rules.
- `joint_rom_to_swing_twist_specs` (function) — Converts a slice of legacy [`JointRom`] definitions into coupled [`SwingTwistConeSpec`]s.
- `swing_twist_cone_rules` (function) — Compiles coupled [`SwingTwistConeSpec`] definitions into `Q42LOGIC` rules.
- `parse_swing_twist_specs` (function) — Parses `joints` declarations as coupled [`SwingTwistConeSpec`] entries (supporting both
- `compose_assembly_10d` (method) — Compose referenced archetypes from bytes admitted by the host.
- `seal_leaf_assembly_10d` (method) — Seal an assembly around an authored HOLO/MSTR/CBLD root frame. The HMC
- `build_anatomy_from_portable_scaffold` (function) — Compiles a 3-layer `.10d` vertebrate anatomical twin from a species spec (VibeScript record
- `rig_biomechanical_archetype` (method) — Constructs and steps the 18-joint PGA `Motor` fauna skeletal rig (`FaunaSkeletalRig10d`),
- `step_sector_continuum_3d` (method) — Runs the 3D XPBD + analytical SDF + 2-way continuum bridge + 4-wheel rover suspension
- `parse_rules_value` (function) — Parses a VibeScript list of rule records.
- `archetype_default_rules` (function) — The archetype-class default rules, identical to the legacy
- `compile_rule_pack_q42` (function) — Compiles rules into a `Q42LOGIC` container. Lamport clocks follow rule order, starting at 1.
- `validate_q42_logic` (function) — Validates a `Q42LOGIC` container: magic, version, length, per-kind counts, payload digest and
- `resolve_species_spec` (function) — Returns the species spec from `spec` (or its legacy alias `scaffold`) and where it came from.
- `species_model_id` (function) — The model id for rule packs: the spec's `species_id`, otherwise `fallback`.
- `resolve_rules` (function) — Resolves the `rules` argument into a validated `Q42LOGIC` container, appending `derived`
- `render_hero_rgba_frame` (function) — Renders a 256x256 RGBA studio hero frame suitable for downstream Radiance / CDL / MaterialX morphisms.
- `render_turnaround_sheet_png` (function) — Renders a 3-panel (`900x420`) RGBA8 turnaround sheet PNG (`Side Profile`, `3/4 Hero`, `Front`).
- `render_turnaround_4view_cutaway_png` (function) — Renders a 5-panel (`1500x420`) 4-View + Mid-Plane Cutaway engineering studio sheet PNG
- `add_curved_tube` (method) — Add a continuous, welded multi-station curved tube with parallel-transported ring frames.
- `cubic_bezier` (function) — Evaluates a 4-point cubic Bezier curve at parameter `t` in `[0, 1]`.
- `build_whitegum_whole_organism_10d` (function) — Builds a high-craft Scale-1 Whole-Organism Whitegum / Ghost Gum (`Corymbia aparrerinja`)
- `print_arc_segments` (function) — Print-density sample count for a circular sweep; `min_seg` is the origin floor.
- `locus_resample` (method) — Resample a 2D locus by uniform arc length count, fixed step length, or curvature weighting.
- `locus_generative_op` (method) — Dispatch morphism operations for generative curve and geodesic path workflows.
- `locus_bishop_rmf_cyclic` (method) — Cyclic double-reflection Bishop rotation-minimizing frame (RMF) generator along a 3D path.
- `svg_num` (function) — Fixed-point SVG number; kills signed zero so stills are bit-stable.
- `pathfinder_warp_envelope` (method) — 121: `hypermedia.locus.pathfinder_warp_envelope` (`vector-locus-pathops` + `vector-locus-geometry`)
- `transcode_geospatial_vector` (method) — 122: `hypermedia.locus.transcode_geospatial_vector` (`locus-geospatial-codecs`)
- `cotter_river_x` (function) — Authoritative S-meandering Cotter River thalweg X-centreline `river_x(z)` for `z in [-310, +310] m`.
- `cotter_channel_tangent_xz` (function) — Analytical derivative `d(river_x)/dz` and normalized downstream 2D channel-tangent vector `(tx, tz)`.
- `cotter_channel_half_width` (function) — Local half-width of the active Cotter River wet channel at longitudinal station `z`.
- `cotter_terrain_height` (function) — Exact scene-local elevation `y` (metres relative to `531.40 m AHD`) matching `site/world/terrain.js`.
- `cotter_water_surface_y` (function) — Monotonically non-increasing downstream hydraulic grade `y_water(z)` (metres in scene-local frame)
- `classify_road_and_community_grounds` (function) — Classify whether `(x, z)` lies on the sealed Cotter Road corridor or Community Grounds
- `for_terrain_slug` (method) — Resolve region-accurate GDA2020 `[lat_deg, lon_deg]` and positive AHD vertical datum (metres)
- `build_cotter_bend_catchment_m64` (function) — Compile the authoritative Cotter Bend `catchment-600m.m64` (`Mode 0x02`) container.
- `build_fauna_or_anatomy_bio_tissue_m64` (function) — Build a `16×16×16` `LRM3` Hilbert brick of `Mode 0x05` (`M64BioTissueRecord`) parameterized by
- `pack_shell_structural_flags` (function) — Pack structural physical traits into `M64ShellRecord.flags`:
- `build_made_world_shell_m64` (function) — Build a `Mode 0x04` (`M64ShellRecord`) B-Rep structural shell container verified with per-record `CRC-32C`.
- `build_celestial_point_m64` (function) — Build a spherical Fibonacci-lattice geodetic `Mode 0x00` (`M64PointRecord`) container (`64` anchor points).
- `expected_record_mode` (method) — Canonical `.m64` `chunk_record_mode` byte for this entity domain.
- `mode_tag` (method) — Canonical VibeScript `record_mode` token.
- `canonical_filename` (method) — Canonical output filename `<slug>-<suffix>.m64` per `04-M64-CORPUS-AND-WORLD-CONTINUITY-PLAN.md` §3.1.
- `classify_m64_entity_domain` (function) — Deterministically classify any Webizen asset repository or authoring request into its
- `validate_domain_m64_bytes` (function) — Fail-closed structural, cryptographic, and domain-authenticity validator for `.m64` files.
- `sweep_assembly_profile` (method) — 123: `hypermedia.manifold.sweep_assembly_profile`
- `compile_bim_ifc4` (method) — 124: `hypermedia.manifold.compile_bim_ifc4`
- `erode_geomorphic_heightfield` (method) — 125: `hypermedia.manifold.erode_geomorphic_heightfield`
- `manifold_fields_sdf_op` (method) — Dispatch entrypoint for Wave 7 Manifold Lazy Fields, SDF Bricks, Instancing & Botany.
- `consolidate_anisotropic_surfels_10d` (method) — Consolidate anisotropic 2DGS surfels (`SURF1`) via 2x2 tangent-plane covariance,
- `apply_material_entry_mat5_fields` (function) — Apply optional direct `MAT5` optical parameters from an explicit `materials` record onto `mat`.
- `copy_mat5_fields` (function) — Copy all `MAT5` optical parameters from `src` onto `dst`.
- `densify_loft_rings_nurbs` (function) — NURBS densify of loft stations via `parametric_cad::nurbs_eval` (unit weights).
- `manifold_topology_op` (method) — Dispatch manifold topology morphisms.
- `cycle_interior` (function) — Vertices strictly between `from` and `to` walking the cycle forward.
- `group_coplanar_ngons` (function) — Group coplanar manifold-adjacent triangles into polygonal N-gon faces (`outer` + optional `holes`).
- `digest` (method) — Exact 32-byte Ed25519 message. Numeric identifiers are little-endian.
- `resolve_morphism` (function) — Resolves any canonical categorical ID or historical `hypermedia.*`/`synth.*` alias
- `canonical_morphism_id` (function) — Resolves any operation identifier to its canonical categorical ID (`hypermedia.<category>.<morphism>`).
- `morphism_param_qudt_bounds` (function) — Physical units and bounds for named morphism arguments, including fields of
- `morphism_to_json` (function) — Serializes a single `AgenticMorphismSpec` including its `OntologicalContract` and `NQuin48` parity hashes.
- `plan_cell_grid` (method) — #293: `hypermedia.locus.plan_cell_grid`
- `synthesize_shaft_spline` (method) — #294: `hypermedia.manifold.synthesize_shaft_spline`
- `reconstruct_parametric_brep` (method) — #295: `hypermedia.manifold.reconstruct_parametric_brep`
- `compile_structural_frame` (method) — #296: `hypermedia.manifold.compile_structural_frame`
- `plan_joinery_and_dogbones` (method) — #297: `hypermedia.fabrication.plan_joinery_and_dogbones`
- `drill_hole_stack_and_thread` (method) — #298: `hypermedia.fabrication.drill_hole_stack_and_thread`
- `synthesize_enclosure_features` (method) — #299: `hypermedia.fabrication.synthesize_enclosure_features`
- `extrude_ring_mm` (function) — Extrude a closed 2D CCW ring `(x, y)` in mm into a capped 3D prism in metres along `+Z`.
- `export_urdf_and_iges` (method) — #301: `hypermedia.interchange.export_urdf_and_iges`
- `compile_weld_and_gdt_drawing` (method) — #302: `hypermedia.discourse.compile_weld_and_gdt_drawing`
- `crc16_ccitt` (function) — CRC-16-CCITT (0x1021) for CCSDS BP7 / CA-Polar integrity.
- `polar_transform_gf2` (function) — Arikan polar transform u * F^{\otimes n} over GF(2) (self-inverse involutory transform!).
- `triangle_solid_angle` (function) — Solid angle subtended by triangle (v0, v1, v2) relative to field point p (Van Oosterom & Strackee).
- `invoke_transform_relativistic_barycentric_proper_time_frames` (method) — #581 `hypermedia.cosmos.transform_relativistic_barycentric_proper_time_frames`
- `invoke_reconcile_minkowski_lightcone_causal_nquin_forks` (method) — #583 `qualia.relativity.reconcile_minkowski_lightcone_causal_nquin_forks`
- `invoke_transform_observer_worldline_aberration_and_doppler_emf` (method) — #584 `qualia.relativity.transform_observer_worldline_aberration_and_doppler_emf`
- `invoke_encode_ccsds_bp7_custody_and_ca_polar_deep_space_link` (method) — #585 `qualia.network.encode_ccsds_bp7_custody_and_ca_polar_deep_space_link`
- `invoke_transform_iau_selenographic_areographic_and_polyhedral_gravity` (method) — #586 `hypermedia.geodesy.transform_iau_selenographic_areographic_and_polyhedral_gravity`
- `invoke_invert_planetary_subsurface_gpr_and_polar_volatiles` (method) — #587 `hypermedia.geodesy.invert_planetary_subsurface_gpr_and_polar_volatiles`
- `dft_1d` (function) — Pure-Rust 1D DFT / inverse DFT for Gerchberg-Saxton SLM CGH phase retrieval.
- `invoke_pack_8component_em_tensor_and_antenna_link_pattern` (method) — #589 `hypermedia.electromagnetics.pack_8component_em_tensor_and_antenna_link_pattern`
- `invoke_compute_4d_5d_plenoptic_lightfield_and_slm_cgh_hologram` (method) — #590 `hypermedia.electromagnetics.compute_4d_5d_plenoptic_lightfield_and_slm_cgh_hologram`
- `invoke_fit_and_tabulate_measured_bsdf_bssrdf_and_spd` (method) — #591 `hypermedia.radiance.fit_and_tabulate_measured_bsdf_bssrdf_and_spd`
- `invoke_focus_ultrasonic_phased_array_midair_haptics_qac` (method) — #592 `hypermedia.acoustics.focus_ultrasonic_phased_array_midair_haptics_qac`
- `invoke_synthesize_vibrotactile_tribology_and_seismic_infrasound_qac` (method) — #593 `hypermedia.acoustics.synthesize_vibrotactile_tribology_and_seismic_infrasound_qac`
- `invoke_identify_gcms_lcms_fragmentation_and_retention_spectra` (method) — #594 `qualia.chemosensory.identify_gcms_lcms_fragmentation_and_retention_spectra`
- `invoke_advect_turbulent_voc_odor_plume_and_hazard_dispersion` (method) — #595 `qualia.chemosensory.advect_turbulent_voc_odor_plume_and_hazard_dispersion`
- `push_gds_record` (function) — Write a single GDSII big-endian record: [2-byte total length][2-byte header][payload].
- `invoke_compute_electronic_band_structure_and_phonon_dispersion` (method) — #597 `qualia.quantum.compute_electronic_band_structure_and_phonon_dispersion`
- `invoke_compile_endf6_nuclear_cross_sections_and_constitutive_m64` (method) — #598 `qualia.matter.compile_endf6_nuclear_cross_sections_and_constitutive_m64`
- `invoke_slice_functionally_graded_voxel_alloy_and_isru_regolith` (method) — #599 `hypermedia.fabrication.slice_functionally_graded_voxel_alloy_and_isru_regolith`
- `invoke_author_and_verify_gdsii_oasis_lithography_drc_lvs_opc` (method) — #600 `hypermedia.fabrication.author_and_verify_gdsii_oasis_lithography_drc_lvs_opc`
- `invoke_estimate_battery_soh_eis_and_kalman_remaining_useful_life` (method) — #602 `qualia.matter.estimate_battery_soh_eis_and_kalman_remaining_useful_life`
- `invoke_synthesize_pinch_heat_exchanger_network_and_thermal_bus` (method) — #603 `qualia.matter.synthesize_pinch_heat_exchanger_network_and_thermal_bus`
- `invoke_certify_nondestructive_weld_casting_porosity_and_residual_stress` (method) — #604 `qualia.materials.certify_nondestructive_weld_casting_porosity_and_residual_stress`
- `invoke_profile_bisulfite_methylation_atac_chromatin_and_epigenetic_age` (method) — #605 `qualia.genomics.profile_bisulfite_methylation_atac_chromatin_and_epigenetic_age`
- `invoke_decompose_multilead_hd_emg_eeg_ecg_motor_units` (method) — #606 `qualia.medical.decompose_multilead_hd_emg_eeg_ecg_motor_units`
- `invoke_calibrate_personalized_musculoskeletal_twin_from_emg_and_kinematics` (method) — #607 `qualia.anatomy.calibrate_personalized_musculoskeletal_twin_from_emg_and_kinematics`
- `invoke_couple_watershed_ecohydrology_l_system_phenology_and_edna` (method) — #608 `qualia.biosphere.couple_watershed_ecohydrology_l_system_phenology_and_edna`
- `invoke_seal_revocable_zk_biometric_fuzzy_extractor_anchor` (method) — #609 `qualia.privacy.seal_revocable_zk_biometric_fuzzy_extractor_anchor`
- `invoke_audit_biometric_shacl_anti_surveillance_invariants` (method) — #610 `qualia.privacy.audit_biometric_shacl_anti_surveillance_invariants`
- `invoke_curate_indigenous_biocultural_genomic_data_custody` (method) — #611 `qualia.genomics.curate_indigenous_biocultural_genomic_data_custody`
- `invoke_model_spaceflight_microgravity_bone_fluid_and_radiation_physiology` (method) — #612 `qualia.bio.model_spaceflight_microgravity_bone_fluid_and_radiation_physiology`
- `invoke_enforce_contextual_discoverability_adversary_block_and_guardianship` (method) — #614 `qualia.governance.enforce_contextual_discoverability_adversary_block_and_guardianship`
- `invoke_issue_and_verify_pq_enumerated_identifier_and_title_proofs` (method) — #615 `qualia.rights.issue_and_verify_pq_enumerated_identifier_and_title_proofs`
- `invoke_step_commercial_recoupment_to_permissive_commons_state_machine` (method) — #616 `qualia.rights.step_commercial_recoupment_to_permissive_commons_state_machine`
- `invoke_curate_oral_history_prosodic_archive_with_tk_bc_boundaries` (method) — #619 `qualia.linguistics.curate_oral_history_prosodic_archive_with_tk_bc_boundaries`
- `encode_balanced_dna` (function) — Self-synchronizing rotating quaternary DNA encoder guaranteeing max homopolymer run <= 1
- `invoke_step_deterministic_pulse_comm_and_aura_state_automaton` (method) — #621 `qualia.vibe.step_deterministic_pulse_comm_and_aura_state_automaton`
- `invoke_bridge_neurosymbolic_latent_to_verified_q42_nquin_grounding` (method) — #623 `qualia.ai.bridge_neurosymbolic_latent_to_verified_q42_nquin_grounding`
- `invoke_synthesize_and_verify_fpga_rtl_bitstream_and_wcet` (method) — #624 `qualia.anvil.synthesize_and_verify_fpga_rtl_bitstream_and_wcet`
- `invoke_compile_openqasm3_pulse_and_route_heterogeneous_npu_dsp_qpu` (method) — #625 `qualia.anvil.compile_openqasm3_pulse_and_route_heterogeneous_npu_dsp_qpu`
- `invoke_encode_decode_synthetic_dna_quaternary_fountain_archive` (method) — #626 `qualia.storage.encode_decode_synthetic_dna_quaternary_fountain_archive`
- `invoke_layout_5d_femtosecond_fused_silica_quartz_and_rosetta_microetch` (method) — #627 `qualia.storage.layout_5d_femtosecond_fused_silica_quartz_and_rosetta_microetch`
- `invoke_verify_zero_dependency_millennial_bootstrap_decoder_chain` (method) — #628 `qualia.storage.verify_zero_dependency_millennial_bootstrap_decoder_chain`
- `counter_uniform` (function) — An open-interval uniform draw addressed by one seed, stream and counter.
- `checked_expression` (function) — Validate an exact post-order tree before entering the recursive core decoder.
- `committed_prefix` (function) — Check all lengths and transaction boundaries before native recovery reads payloads.
- `radiance_decode_cryptomatte_q42` (method) — 2. Cryptomatte Q42 ID coverage matte extraction and isolated compositing
- `radiance_vector_motion_blur` (method) — 3. Vector motion blur line-integral convolution with Hann shutter window
- `dispatch_gpu_sdfgi` (function) — Dispatch cascaded irradiance probes and GGX/HG froxel shading on GPU.
- `grade_cdl_scopes` (method) — 129: `hypermedia.radiance.grade_cdl_scopes`
- `trace_vector_contours` (method) — 130: `hypermedia.radiance.trace_vector_contours`
- `audit_affordance_equivalence` (method) — #245 `qualia.accessibility.audit_affordance_equivalence`
- `bind_evidence_fragments` (method) — #248 `hypermedia.discourse.bind_evidence_fragments`
- `rebase_hmc_review_anchors` (method) — #244 `qualia.provenance.rebase_hmc_review_anchors`
- `generalized_modes` (function) — Dense generalized modes for SPD pencils by Cholesky congruence and native
- `uv_island_hull` (function) — Monotone-chain hull of a SLIM UV island. Sorted, so iteration is produce-safe.
- `surface_bsdf_uv_op` (method) — Categorical operations dispatch for surface BSDF, UV, and procedural field synthesis.
- `refine_chart_lscm_slim` (function) — Refines a single packed atlas chart in-place with conformal LSCM alignment +
- `bake_pbr_materialx` (method) — 126: `hypermedia.surface.bake_pbr_materialx`
- `expand_procedural_brush` (method) — 127: `hypermedia.surface.expand_procedural_brush`
- `pad_uv_seams` (method) — #287: `hypermedia.surface.pad_uv_seams`
- `package_canonical_chronicle_hmc` (function) — Package a canonical 4 KB-aligned `QBDL` v1 `.hmc` Chronicle whose
- `build_reference_multiscale_chronicle_request` (function) — Build a canonical multi-scale (`10^2 m -> 10^-3 m -> 10^-6 m`), 5-tier (`Tier-0..4`),
- `project_3d_pattern` (method) — #289: `hypermedia.surface.project_3d_pattern`
- `eval_fx_pattern` (method) — #284: `hypermedia.surface.eval_fx_pattern`
- `transcode_sbs_mcmat` (method) — #285: `hypermedia.surface.transcode_sbs_mcmat`
- `periodic_value_noise_2d` (function) — Seamless periodic 2D value noise on a toroidal `[0, period)^2` integer lattice.
- `periodic_fbm_2d` (function) — Seamless multi-octave toroidal fBm in `[0, 1]`.
- `value_noise_3d` (function) — 3D value noise for seamless world-space procedural projections and smart masks.
- `eval_jakob_reflectance` (function) — Evaluate uplifted spectral reflectance `R(lambda)` at wavelength `lambda_nm` in `[380, 780]`.
- `cook_dag_tile` (function) — Evaluate a single bounded SVT tile `(mip, tile_x, tile_y, tile_size)` from a canonical
- `svt_value_noise_2d` (function) — Seamless toroidal value noise across `[0, udim_cols) x [0, udim_rows)` with zero seam errors.
- `svt_fbm_2d` (function) — Nyquist-aware multi-octave seamless fBm supporting up to `16384^2` micro-detail without aliasing.
- `vibe_value_to_json` (function) — Convert a VibeScript `Value` into a deterministic canonical `serde_json::Value`.
- `to_canonical_json_bytes` (method) — Deterministically serialize this recipe into canonical UTF-8 JSON bytes.
- `sha256_hex` (method) — Compute the deterministic lowercase 64-hex SHA-256 content address of this Master recipe.
- `hmc_entry_key` (method) — Canonical `.hmc` bundle entry path: `materials/dag/<sha256>.json`.
- `from_canonical_json_bytes` (method) — Fail-closed parser and validator for `materials/dag/<sha256>.json`.
- `f32_to_f16_bits` (function) — Pure-Rust IEEE 754 single-precision (`f32`) to half-precision (`f16` / `u16`) conversion
- `f16_bits_to_f32` (function) — Pure-Rust IEEE 754 half-precision (`f16` / `u16`) to single-precision (`f32`) conversion.
- `encode_openexr2_rgba16f` (function) — Encode a lossless 16-bit half-float (`HALF` / `RGBA16F`) scanline OpenEXR 2.0 image.
- `decode_openexr2_rgba16f` (function) — Fail-closed decoder and validator for lossless 16-bit half-float (`RGBA16F`) scanline OpenEXR 2.0.
- `is_valid_svt_tile_size` (function) — Strict tile size invariant matching `etalon-render::texture_codec::svt_pyramid`.
- `mip_chain_dimensions` (function) — Compute expected mip chain dimensions from `(width, height)` down to `1x1`.
- `encode_svt_ktx2` (function) — Encode a standard Khronos KTX2 v2.0 mip pyramid (`level 0` base down to `1x1`)
- `decode_and_validate_svt_ktx2` (function) — Fail-closed validator and header parser for Qualia SVT KTX2 v2.0 pyramids.
- `cook_svt_ktx2_pyramid` (function) — Cook a resident KTX2 v2.0 SVT mip pyramid (`base_res` down to `1x1`) in bounded tiles.
- `validate_pbr_albedo` (method) — #291: `hypermedia.surface.validate_pbr_albedo`
- `export_packed_texture_set` (method) — #292: `hypermedia.surface.export_packed_texture_set`
- `gf_mul` (function) — GF(2^8) multiplication modulo AES irreducible polynomial x^8 + x^4 + x^3 + x + 1 (0x11b).
- `gf_inv` (function) — GF(2^8) multiplicative inverse via Fermat's Little Theorem: a^254 = a^-1.
- `xor_keystream` (function) — Deterministic BLAKE3 keystream XOR cipher for offline .q42j backup shard sealing.
- `backup_and_restore_shamir_q42j` (method) — #496 `qualia.container.backup_and_restore_shamir_q42j`
- `compile_hcf_and_yaml_ld_q42` (method) — #497 `qualia.interchange.compile_hcf_and_yaml_ld_q42`
- `validate_qudt_bounds_and_reversibility_sidecar` (method) — #511 `qualia.vibe.validate_qudt_bounds_and_reversibility_sidecar`
- `pack_and_verify_qap_package` (method) — #493 `qualia.container.pack_and_verify_qap_package`
- `archive_and_prune_bitemporal_qar` (method) — #494 `qualia.container.archive_and_prune_bitemporal_qar`
- `seal_and_verify_qnf_evidence_bundle` (method) — #495 `qualia.network.seal_and_verify_qnf_evidence_bundle`
- `invoke_compile_p64_moe_and_deltanet_cartridge` (method) — #509 `qualia.compute.compile_p64_moe_and_deltanet_cartridge`
- `invoke_compile_aether_holo_glyph_and_hud_256` (method) — #510 `hypermedia.layout.compile_aether_holo_glyph_and_hud_256`
- `invoke_orchestrate_colab_burst_quarantine_wave` (method) — #512 `qualia.compute.orchestrate_colab_burst_quarantine_wave`
- `slh_dsa_stateless_archival_proof` (function) — Compute a deterministic FIPS 205-style stateless hash-based Merkle-WOTS+ archival commitment
- `poly_mul_negacyclic` (function) — Negacyclic polynomial multiplication in Z_q[X]/(X^N + 1) using twisted NTT (O(N log N)).
- `bfv_scale_tensor_mul` (function) — Exact integer polynomial multiplication mod (X^N + 1) in Z[X]/(X^N + 1) via double-width CRT / i128
- `invoke_encapsulate_xwing_mlkem768_and_sign_mldsa87` (method) — #498 `qualia.crypto.encapsulate_xwing_mlkem768_and_sign_mldsa87`
- `invoke_seal_anti_coercion_vault_v2` (method) — #499 `qualia.crypto.seal_anti_coercion_vault_v2`
- `invoke_evaluate_bfv_homomorphic_circuit` (method) — #500 `qualia.crypto.evaluate_bfv_homomorphic_circuit`
- `invoke_validate_triad_and_relational_directory` (method) — #501 `qualia.governance.validate_triad_and_relational_directory`
- `invoke_meter_five_orthogonal_usage_and_six_currencies` (method) — #502 `qualia.economics.meter_five_orthogonal_usage_and_six_currencies`
- `invoke_settle_five_rail_wallet_and_iso20022` (method) — #503 `qualia.cooperative.settle_five_rail_wallet_and_iso20022`
- `invoke_enforce_dom_ax1_intenteco_poiesis_dossier` (method) — #508 `qualia.governance.enforce_dom_ax1_intenteco_poiesis_dossier`
- `invoke_project_thoughtware_galaxy_and_utf_lexicon` (method) — #504 `qualia.poet.project_thoughtware_galaxy_and_utf_lexicon`
- `invoke_model_maternal_fetal_dyad_and_birth_record` (method) — #505 `qualia.wellfair.model_maternal_fetal_dyad_and_birth_record`
- `invoke_compile_visible_human_17system_atlas_10d` (method) — #506 `qualia.wellfair.compile_visible_human_17system_atlas_10d`
- `invoke_extract_consent_gated_rppg_evm_and_pad` (method) — #507 `qualia.vision.extract_consent_gated_rppg_evm_and_pad`
- `invoke_invert_procedural_grammar_and_allometry` (method) — #531 `hypermedia.manifold.invert_procedural_grammar_and_allometry`
- `invoke_reconstruct_5axis_cnc_and_dexel_swept_volume` (method) — #533 `hypermedia.fabrication.reconstruct_5axis_cnc_and_dexel_swept_volume`
- `invoke_optimize_structural_simp_and_eigenmode_adjoint` (method) — #529 `hypermedia.kinetics.optimize_structural_simp_and_eigenmode_adjoint`
- `invoke_invert_synthesizer_patch_and_articulatory_tract` (method) — #530 `hypermedia.acoustics.invert_synthesizer_patch_and_articulatory_tract`
- `invoke_import_urdf_sdf_and_3mf` (method) — #521 `hypermedia.interchange.import_urdf_sdf_and_3mf`
- `invoke_import_ifc4x3_bim_to_10d` (method) — #522 `hypermedia.manifold.import_ifc4x3_bim_to_10d`
- `invoke_decompile_docx_pptx_and_pdf_tables` (method) — #532 `hypermedia.discourse.decompile_docx_pptx_and_pdf_tables`
- `invoke_decompile_10d_to_workspace_handles` (method) — #514 `hypermedia.manifold.decompile_10d_to_workspace_handles`
- `invoke_decompile_m64_to_heightfield_and_strata` (method) — #515 `hypermedia.geodesy.decompile_m64_to_heightfield_and_strata`
- `invoke_decompile_emf_to_field_and_dipoles` (method) — #516 `hypermedia.electromagnetics.decompile_emf_to_field_and_dipoles`
- `invoke_decode_qac_and_flac_to_multichannel` (method) — #517 `hypermedia.acoustics.decode_qac_and_flac_to_multichannel`
- `invoke_unpack_hmc_and_apply_delta` (method) — #518 `qualia.container.unpack_hmc_and_apply_delta`
- `invoke_import_svg_to_locus_and_gradient_tree` (method) — #513 `hypermedia.locus.import_svg_to_locus_and_gradient_tree`
- `invoke_import_lottie_and_retarget_vector` (method) — #519 `hypermedia.kinetics.import_lottie_and_retarget_vector`
- `invoke_decompile_materialx_and_openpbr` (method) — #520 `hypermedia.surface.decompile_materialx_and_openpbr`
- `invoke_invert_lut_and_fit_color_profile` (method) — #523 `hypermedia.radiance.invert_lut_and_fit_color_profile`
- `invoke_compute_10d_gtop_pushout_and_multiscale_kan` (method) — #537 `qualia.category.compute_10d_gtop_pushout_and_multiscale_kan`
- `invoke_saturate_relational_egraph_and_smt_theories` (method) — #538 `qualia.logic.saturate_relational_egraph_and_smt_theories`
- `bspline_basis` (function) — Cox-de Boor B-spline basis function N_{i,p}(u)
- `eval_nurbs_surface` (function) — Evaluate rational tensor-product NURBS surface S(u, v) = (Sum w_ij N_i(u) N_j(v) P_ij) / (Sum w_ij N_i(u) N_j(v))
- `invoke_roundtrip_polyphonic_musicxml_mei_and_smufl` (method) — #542 `hypermedia.interchange.roundtrip_polyphonic_musicxml_mei_and_smufl`
- `invoke_roundtrip_nurbs_step_ap242_pmi_brep` (method) — #543 `hypermedia.manifold.roundtrip_nurbs_step_ap242_pmi_brep`
- `invoke_roundtrip_openusd_livrps_and_alembic` (method) — #539 `hypermedia.interchange.roundtrip_openusd_livrps_and_alembic`
- `invoke_roundtrip_cgns_exodus_vtkhdf_sbml_and_edf` (method) — #540 `qualia.interchange.roundtrip_cgns_exodus_vtkhdf_sbml_and_edf`
- `invoke_roundtrip_gerber_x3_odb_ipc2581_and_ac_spice` (method) — #541 `hypermedia.interchange.roundtrip_gerber_x3_odb_ipc2581_and_ac_spice`
- `invoke_transcode_arrow_parquet_and_duckdb_cube` (method) — #574 `hypermedia.interchange.transcode_arrow_parquet_and_duckdb_cube`
- `invoke_reconstruct_clinical_dicom_mri_pet_ultrasound` (method) — #548 `qualia.medical.reconstruct_clinical_dicom_mri_pet_ultrasound`
- `invoke_fold_coarse_grained_biopolymer_and_morphoelastic_tissue` (method) — #551 `qualia.biology.fold_coarse_grained_biopolymer_and_morphoelastic_tissue`
- `invoke_plan_5axis_cnc_trochoidal_and_collision_cam` (method) — #555 `hypermedia.fabrication.plan_5axis_cnc_trochoidal_and_collision_cam`
- `invoke_transcribe_ueb_nemeth_braille_and_bt1702_hdr` (method) — #558 `qualia.accessibility.transcribe_ueb_nemeth_braille_and_bt1702_hdr`
- `invoke_align_phonological_ipa_prosody_and_first_nations_lexicon` (method) — #580 `qualia.linguistics.align_phonological_ipa_prosody_and_first_nations_lexicon`
- `build_stored_zip` (function) — Minimal deterministic Store (method 0) ZIP writer for W3C EPUB 3.3 OCF archives.
- `invoke_compile_variable_opentype_and_colrv1_font` (method) — #572 `hypermedia.glyph.compile_variable_opentype_and_colrv1_font`
- `invoke_compile_epub3_accessible_media_overlay` (method) — #573 `hypermedia.discourse.compile_epub3_accessible_media_overlay`
- `invoke_compile_openxr_hand_eye_foveated_session` (method) — #575 `hypermedia.live.compile_openxr_hand_eye_foveated_session`
- `invoke_remesh_intrinsic_quad_field_and_boolean_sdf_csg` (method) — #566 `hypermedia.manifold.remesh_intrinsic_quad_field_and_boolean_sdf_csg`
- `invoke_retarget_viseme_lip_sync_and_facial_facs` (method) — #568 `hypermedia.kinetics.retarget_viseme_lip_sync_and_facial_facs`
- `invoke_synthesize_physical_modal_waveguide_and_granular` (method) — #570 `hypermedia.acoustics.synthesize_physical_modal_waveguide_and_granular`
- `invoke_binauralize_personalized_sofa_hrtf_and_dolby_adm` (method) — #571 `hypermedia.acoustics.binauralize_personalized_sofa_hrtf_and_dolby_adm`
- `invoke_inpaint_patchmatch_and_poisson_seamless_clone` (method) — #561 `hypermedia.radiance.inpaint_patchmatch_and_poisson_seamless_clone`
- `invoke_interpolate_optical_flow_frames_and_deflicker` (method) — #563 `hypermedia.chronicle.interpolate_optical_flow_frames_and_deflicker`
- `invoke_train_and_prune_3dgs_2dgs_radiance_splats` (method) — #564 `hypermedia.manifold.train_and_prune_3dgs_2dgs_radiance_splats`
- `preflight_and_tile_print` (method) — #306: `hypermedia.discourse.preflight_and_tile_print`
- `deduplicate_overkill_and_hatch` (method) — #308: `hypermedia.locus.deduplicate_overkill_and_hatch`
- `transcode_dxf_dwg_eps` (method) — #309: `hypermedia.interchange.transcode_dxf_dwg_eps`
- `plot_paper_space_sheet` (method) — #310: `hypermedia.discourse.plot_paper_space_sheet`
- `interpolate_vector_blend` (method) — #303: `hypermedia.locus.interpolate_vector_blend`
- `project_perspective_grid` (method) — #304: `hypermedia.locus.project_perspective_grid`
- `shape_kashida_and_type_on_path` (method) — #307: `hypermedia.glyph.shape_kashida_and_type_on_path`
- `v2_1064_inventory_recipes` (method) — #1064 `hypermedia.live.evaluate_inventory_recipes_and_loot_tables`
- `invoke_transform_crs_datum_and_geoid_undulation` (method) — #645 `hypermedia.geodesy.transform_crs_datum_and_geoid_undulation`
- `invoke_fuse_multires_lidar_dem_and_bathymetry` (method) — #646 `hypermedia.geodesy.fuse_multires_lidar_dem_and_bathymetry`
- `invoke_compute_multiscale_geomorphometry_landforms` (method) — #647 `hypermedia.geodesy.compute_multiscale_geomorphometry_landforms`
- `invoke_evolve_alluvial_meander_and_coastal_cliff` (method) — #649 `hypermedia.geodesy.evolve_alluvial_meander_and_coastal_cliff`
- `invoke_synthesize_procedural_tectonic_continent` (method) — #650 `hypermedia.geodesy.synthesize_procedural_tectonic_continent`
- `invoke_ingest_stac_cog_netcdf_zarr_datacube` (method) — #651 `qualia.geospatial.ingest_stac_cog_netcdf_zarr_datacube`
- `invoke_build_pmtiles_mvt_vector_pyramid` (method) — #652 `qualia.geospatial.build_pmtiles_mvt_vector_pyramid`
- `invoke_compute_viewshed_solar_horizon_and_fresnel` (method) — #653 `qualia.geospatial.compute_viewshed_solar_horizon_and_fresnel`
- `invoke_delineate_watershed_strahler_and_flood_inundation` (method) — #654 `qualia.geospatial.delineate_watershed_strahler_and_flood_inundation`
- `invoke_map_match_gps_trajectories_and_spacetime_prism` (method) — #656 `qualia.geospatial.map_match_gps_trajectories_and_spacetime_prism`
- `invoke_rebase_floating_origin_ecef_enu` (method) — #629 `qualia.openworld.rebase_floating_origin_ecef_enu`
- `invoke_build_spherical_clipmap_lod_rings` (method) — #630 `qualia.openworld.build_spherical_clipmap_lod_rings`
- `invoke_stream_predictive_world_cells_hmc` (method) — #631 `qualia.openworld.stream_predictive_world_cells_hmc`
- `invoke_partition_aoi_interest_and_priority_sync` (method) — #632 `qualia.openworld.partition_aoi_interest_and_priority_sync`
- `invoke_handoff_seamless_zone_authority_lease` (method) — #633 `qualia.openworld.handoff_seamless_zone_authority_lease`
- `invoke_reconcile_client_prediction_pga_dead_reckoning` (method) — #634 `qualia.openworld.reconcile_client_prediction_pga_dead_reckoning`
- `invoke_merge_persistent_world_crdt_deltas` (method) — #635 `qualia.openworld.merge_persistent_world_crdt_deltas`
- `invoke_route_diegetic_spatial_voice_hoa_opus` (method) — #637 `qualia.openworld.route_diegetic_spatial_voice_hoa_opus`
- `invoke_enforce_parcel_sanctuary_commons_boundary` (method) — #638 `qualia.openworld.enforce_parcel_sanctuary_commons_boundary`
- `invoke_hydrate_dehydrate_offscreen_aliveness` (method) — #639 `qualia.openworld.hydrate_dehydrate_offscreen_aliveness`
- `invoke_carve_spline_roads_rivers_bridges_tunnels` (method) — #640 `qualia.openworld.carve_spline_roads_rivers_bridges_tunnels`
- `invoke_compose_enterable_interior_exterior_portals` (method) — #641 `qualia.openworld.compose_enterable_interior_exterior_portals`
- `invoke_accumulate_dynamic_weather_surface_states` (method) — #642 `qualia.openworld.accumulate_dynamic_weather_surface_states`
- `invoke_orchestrate_emergent_world_event_director` (method) — #643 `qualia.openworld.orchestrate_emergent_world_event_director`
- `invoke_project_diegetic_wayfinding_and_cartography` (method) — #644 `qualia.openworld.project_diegetic_wayfinding_and_cartography`
- `invoke_integrate_symplectic_nbody_and_spice_ephemeris` (method) — #657 `hypermedia.cosmos.integrate_symplectic_nbody_and_spice_ephemeris`
- `invoke_synthesize_cratered_airless_regolith_and_exosphere` (method) — #658 `hypermedia.cosmos.synthesize_cratered_airless_regolith_and_exosphere`
- `invoke_step_magnetosphere_bowshock_and_aurora_oval` (method) — #659 `hypermedia.cosmos.step_magnetosphere_bowshock_and_aurora_oval`
- `invoke_model_exoplanet_transit_rv_and_transmission_spectrum` (method) — #660 `hypermedia.cosmos.model_exoplanet_transit_rv_and_transmission_spectrum`
- `invoke_project_gaia_hipparcos_starfield_and_constellations` (method) — #661 `hypermedia.cosmos.project_gaia_hipparcos_starfield_and_constellations`
- `invoke_evaluate_urban_canyon_mrt_and_utci_comfort` (method) — #666 `qualia.environment.evaluate_urban_canyon_mrt_and_utci_comfort`
- `invoke_step_century_soil_carbon_nitrogen_phosphorus` (method) — #667 `qualia.environment.step_century_soil_carbon_nitrogen_phosphorus`
- `invoke_model_light_skyglow_and_noise_pollution_sheds` (method) — #668 `qualia.environment.model_light_skyglow_and_noise_pollution_sheds`
- `invoke_monitor_bridge_dam_structural_health_twin` (method) — #672 `qualia.infrastructure.monitor_bridge_dam_structural_health_twin`
- `invoke_optimize_circular_material_waste_and_fleet_vrp` (method) — #674 `qualia.infrastructure.optimize_circular_material_waste_and_fleet_vrp`
- `invoke_step_baroclinic_ocean_circulation_and_upwelling` (method) — #675 `qualia.oceanography.step_baroclinic_ocean_circulation_and_upwelling`
- `invoke_synthesize_directional_jonswap_swell_and_rogue_waves` (method) — #676 `qualia.oceanography.synthesize_directional_jonswap_swell_and_rogue_waves`
- `invoke_propagate_acoustic_sofar_and_tsunami_shallow_water` (method) — #678 `qualia.oceanography.propagate_acoustic_sofar_and_tsunami_shallow_water`
- `invoke_step_mesoscale_compressible_weather_fronts` (method) — #679 `qualia.meteorology.step_mesoscale_compressible_weather_fronts`
- `invoke_step_two_moment_cloud_microphysics_and_lightning` (method) — #680 `qualia.meteorology.step_two_moment_cloud_microphysics_and_lightning`
- `invoke_render_volumetric_cloudscape_and_weather_radar` (method) — #681 `qualia.meteorology.render_volumetric_cloudscape_and_weather_radar`
- `invoke_generate_stochastic_weather_year_epw` (method) — #682 `qualia.meteorology.generate_stochastic_weather_year_epw`
- `invoke_build_implicit_3d_stratigraphic_fault_fold_model` (method) — #683 `qualia.geology.build_implicit_3d_stratigraphic_fault_fold_model`
- `invoke_grow_karst_cave_conduits_and_speleothems` (method) — #684 `qualia.geology.grow_karst_cave_conduits_and_speleothems`
- `invoke_classify_petrology_mineral_assemblage_and_ore_grade` (method) — #686 `qualia.geology.classify_petrology_mineral_assemblage_and_ore_grade`
- `invoke_subdivide_cadastral_parcels_and_street_blocks` (method) — #687 `qualia.urbanism.subdivide_cadastral_parcels_and_street_blocks`
- `invoke_analyze_space_syntax_isovist_and_walkability` (method) — #689 `qualia.urbanism.analyze_space_syntax_isovist_and_walkability`
- `v3_739_trophic_web` (method) — #739 `qualia.biosphere.step_allometric_trophic_web_and_keystone_cascades`
- `v3_741_pva_genetic_rescue` (method) — #741 `qualia.biosphere.analyze_metacommunity_pva_and_genetic_rescue`
- `v3_742_forest_gap` (method) — #742 `qualia.biosphere.step_forest_gap_succession_and_biome_biogeography`
- `v3_743_ecoacoustics` (method) — #743 `qualia.biosphere.compute_ecoacoustic_soundscape_indices_and_guild_occupancy`
- `v3_744_gibsonian_affordance` (method) — #744 `qualia.twin.map_gibsonian_affordance_surface_for_morphology`
- `v3_745_ethogram_needs` (method) — #745 `qualia.twin.step_autonomous_ethogram_needs_memory_and_social_bonds`
- `v3_747_standpoint_views` (method) — #747 `qualia.twin.project_multi_standpoint_epistemic_twin_views`
- `v3_749_doppler_elastography` (method) — #749 `qualia.medical.analyze_pulsatile_doppler_and_shearwave_elastography`
- `v3_750_pgx_dosing` (method) — #750 `qualia.medical.optimize_pharmacogenomic_bayesian_therapeutic_dosing`
- `v3_751_prosthetic_socket` (method) — #751 `qualia.medical.design_custom_prosthetic_socket_and_orthotic_lattice`
- `v3_752_imrt_proton` (method) — #752 `qualia.medical.optimize_imrt_proton_fluence_and_ntcp_tcp_plan`
- `v3_753_wellfair_baseline` (method) — #753 `qualia.wellfair.evaluate_longitudinal_personal_health_baseline_sanctuary`
- `v3_754_care_circle` (method) — #754 `qualia.wellfair.orchestrate_fiduciary_care_circle_and_supported_decision`
- `v3_755_pediatric_growth` (method) — #755 `qualia.wellfair.track_pediatric_developmental_growth_and_immunization`
- `v3_756_polypharmacy` (method) — #756 `qualia.wellfare.reconcile_polypharmacy_anticholinergic_and_treatment_burden`
- `v3_757_icf_rehab` (method) — #757 `qualia.wellfare.plan_icf_functional_rehabilitation_and_home_adaptation`
- `v3_758_zk_entitlements` (method) — #758 `qualia.wellfare.match_zero_knowledge_community_support_entitlements`
- `v3_760_ipm_predator` (method) — #760 `qualia.agronomy.model_integrated_pest_beneficial_predator_dynamics`
- `v3_761_dated_phylogeny` (method) — #761 `qualia.evolution.infer_dated_phylogeny_and_ancestral_character_states`
- `v3_762_procrustes_fossil` (method) — #762 `qualia.evolution.reconstruct_procrustes_morphospace_and_fossil_retrodeformation`
- `v3_763_rula_niosh` (method) — #763 `qualia.ergonomics.audit_rula_reba_niosh_cumulative_biomechanical_load`
- `v3_764_reach_fit` (method) — #764 `qualia.ergonomics.compute_reach_visibility_clearance_and_wearable_fit`
- `v3_691_multimer_idr` (method) — #691 `qualia.biology.predict_multimer_backbone_and_idr_ensemble`
- `v3_692_ligand_fep` (method) — #692 `qualia.biology.dock_flexible_ligand_pocket_and_alchemical_fep`
- `v3_695_cell_cycle` (method) — #695 `qualia.biology.step_mitotic_meiotic_cell_cycle_and_spindle_mechanics`
- `v3_696_cell_fate` (method) — #696 `qualia.biology.evaluate_autophagy_senescence_and_apoptosis_fate`
- `v3_698_phased_variants` (method) — #698 `qualia.genomics.call_phased_variants_and_structural_rearrangements`
- `v3_700_chromatin_hic` (method) — #700 `qualia.genomics.reconstruct_3d_chromatin_hic_tad_and_epigenome`
- `v3_702_crispr_audit` (method) — #702 `qualia.genomics.design_and_audit_crispr_prime_guide_specificity`
- `v3_703_yap_taz_ecm` (method) — #703 `qualia.bio.couple_mechanotransduction_yap_taz_and_ecm_remodeling`
- `v3_704_angiogenesis` (method) — #704 `qualia.bio.grow_sprouting_angiogenesis_and_microvascular_perfusion`
- `v3_706_germinal_center` (method) — #706 `qualia.bio.evolve_germinal_center_affinity_maturation_and_repertoire`
- `v3_707_within_host_pkpd` (method) — #707 `qualia.bio.step_within_host_viral_bacterial_pkpd_dynamics`
- `v3_708_circadian` (method) — #708 `qualia.bio.entrain_multioscillator_circadian_and_endocrine_clocks`
- `v3_712_gi_digestion` (method) — #712 `qualia.anatomy.step_gastrointestinal_motility_digestion_and_enterohepatic`
- `v3_714_endocrine_hpa` (method) — #714 `qualia.anatomy.couple_endocrine_hpa_hpt_pancreatic_homeostasis`
- `v3_716_thalamocortical` (method) — #716 `qualia.neuro.step_thalamocortical_basal_ganglia_cerebellar_loops`
- `v3_717_retinal_vision` (method) — #717 `qualia.neuro.transduce_retinal_photoreceptor_and_early_vision`
- `v3_718_cochlear_ohc` (method) — #718 `qualia.neuro.transduce_cochlear_outer_hair_cell_and_auditory_nerve`
- `v3_719_vestibular_spindle` (method) — #719 `qualia.neuro.transduce_vestibular_otolith_and_proprioceptive_spindles`
- `v3_720_astrocyte_glymphatic` (method) — #720 `qualia.neuro.couple_astrocyte_tripartite_neurovascular_and_glymphatic`
- `v3_721_neuromodulators` (method) — #721 `qualia.neuro.modulate_dopamine_serotonin_ach_ne_plasticity`
- `v3_723_xylem_phloem` (method) — #723 `qualia.botany.couple_cohesion_tension_xylem_and_munch_phloem_flow`
- `v3_724_root_architecture` (method) — #724 `qualia.botany.grow_3d_root_architecture_hydrotropism_and_exudates`
- `v3_725_photoperiod_florigen` (method) — #725 `qualia.botany.step_photoperiod_vernalization_florigen_and_fruiting`
- `v3_726_wood_rings` (method) — #726 `qualia.botany.grow_vascular_cambium_wood_rings_and_reaction_wood`
- `v3_728_bauplan_allometry` (method) — #728 `qualia.zoology.compile_comparative_bauplan_and_ontogenetic_allometry`
- `v3_729_kooijman_deb` (method) — #729 `qualia.zoology.step_kooijman_dynamic_energy_budget_life_history`
- `v3_731_sensory_umwelt` (method) — #731 `qualia.zoology.project_species_sensory_umwelt_and_perceptual_world`
- `v3_733_syrinx_biolum` (method) — #733 `qualia.zoology.synthesize_syrinx_larynx_stridulation_and_bioluminescence`
- `v3_734_biofilm_quorum` (method) — #734 `qualia.microbiology.grow_multispecies_biofilm_eps_and_quorum_sensing`
- `v3_736_phage_crispr` (method) — #736 `qualia.microbiology.step_bacteriophage_lytic_lysogenic_crispr_dynamics`
- `v3_737_mycorrhizal_trade` (method) — #737 `qualia.microbiology.couple_mycorrhizal_rhizobial_nutrient_carbon_trade`
- `v3_738_redox_tower` (method) — #738 `qualia.microbiology.evaluate_chemolithoautotrophic_redox_tower_energetics`
- `v3_766_optical_lens` (method) — #766 `hypermedia.electromagnetics.trace_sequential_nonsequential_optical_lens_system`
- `v3_767_bioem_sar_tms` (method) — #767 `hypermedia.electromagnetics.compute_bioelectromagnetic_sar_and_tms_dosimetry`
- `v3_768_sar_insar_rcs` (method) — #768 `hypermedia.electromagnetics.synthesize_sar_insar_radar_and_rcs`
- `v3_769_emi_emc_surge` (method) — #769 `hypermedia.electromagnetics.couple_emi_emc_transmission_line_and_lightning_surge`
- `v3_775_calphad_phase` (method) — #775 `qualia.matter.minimize_calphad_multicomponent_phase_diagram`
- `v3_776_grain_growth` (method) — #776 `qualia.matter.evolve_polycrystal_sintering_and_grain_growth`
- `v3_780_catalytic_tof` (method) — #780 `qualia.chemistry.generate_microkinetic_mechanism_and_catalytic_turnover`
- `v3_784_pxrd_bragg` (method) — #784 `qualia.chemistry.analyze_crystallographic_spacegroup_cif_and_pxrd`
- `v3_786_vqe_qaoa` (method) — #786 `qualia.quantum.compile_and_optimize_vqe_qaoa_hardware_ansatz`
- `v3_792_hyperspectral_unmix` (method) — #792 `qualia.sensing.unmix_hyperspectral_endmembers_and_gas_plume_imaging`
- `v3_794_nv_magnetometry` (method) — #794 `qualia.sensing.invert_quantum_nv_magnetometry_and_gravimetry_tensors`
- `v3_796_lqr_hinfinity` (method) — #796 `hypermedia.control.synthesize_hinfinity_lqr_and_mu_robust_controller`
- `v3_797_stl_reachability` (method) — #797 `hypermedia.control.verify_hybrid_automata_and_stl_reachability`
- `v3_798_fault_reconfig` (method) — #798 `hypermedia.control.diagnose_fault_isolation_and_reconfigure_allocation`
- `v3_799_iec61131_tsn` (method) — #799 `hypermedia.control.compile_iec61131_st_sfc_and_opcua_tsn_twin`
- `v3_804_paris_fatigue_xfem` (method) — #804 `qualia.materials.propagate_xfem_cohesive_fracture_and_paris_fatigue`
- `v3_805_archard_ehl_creep` (method) — #805 `qualia.materials.evaluate_archard_tribology_elastohydrodynamic_and_creep`
- `v3_807_clifford_ga` (method) — #807 `qualia.math.evaluate_clifford_geometric_algebra_and_exterior_calculus`
- `v3_808_interval_taylor` (method) — #808 `qualia.math.certify_interval_affine_and_taylor_model_enclosures`
- `v3_809_laplace_fourier_z` (method) — #809 `qualia.math.transform_symbolic_laplace_fourier_z_and_asymptotics`
- `v3_810_matroids_polya` (method) — #810 `qualia.math.analyze_matroids_polya_symmetry_and_generating_functions`
- `v3_811_hmc_nuts_smc` (method) — #811 `qualia.statistics.sample_bayesian_hmc_nuts_and_smc_tempering`
- `v3_812_causal_do_calc` (method) — #812 `qualia.statistics.discover_causal_dag_and_estimate_do_calculus_effects`
- `v3_813_gp_kriging` (method) — #813 `qualia.statistics.interpolate_gaussian_process_spatiotemporal_kriging`
- `v3_814_gev_gpd_copula` (method) — #814 `qualia.statistics.fit_extreme_value_gev_gpd_and_vine_copulas`
- `v3_815_conformal_pred` (method) — #815 `qualia.statistics.calibrate_split_adaptive_conformal_prediction_sets`
- `v3_816_morse_persistence` (method) — #816 `qualia.topology.extract_discrete_morse_smale_complex_and_persistence_pairs`
- `v3_817_reeb_mapper` (method) — #817 `qualia.topology.compute_reeb_contour_tree_and_multiscale_mapper`
- `v3_818_hodge_helmholtz` (method) — #818 `qualia.topology.decompose_hodge_helmholtz_harmonic_kforms`
- `v3_819_knot_writhe` (method) — #819 `qualia.topology.classify_knot_braid_invariants_and_polymer_writhe`
- `v3_823_minkowski_sum` (method) — #823 `qualia.geometry.compute_minkowski_sum_swept_volume_and_visibility`
- `v3_825_developable_origami` (method) — #825 `qualia.geometry.design_developable_surfaces_and_rigid_origami_kinematics`
- `v3_826_buckingham_pi` (method) — #826 `qualia.science.derive_buckingham_pi_dimensionless_groups_and_scaling`
- `v3_827_noether_audit` (method) — #827 `qualia.science.audit_noether_conservation_symplecticity_and_entropy`
- `v3_828_sobol_pce_uq` (method) — #828 `qualia.science.compute_sobol_indices_and_polynomial_chaos_uq`
- `v3_829_mms_richardson` (method) — #829 `qualia.science.certify_method_of_manufactured_solutions_order`
- `v3_831_stiff_imex_bdf` (method) — #831 `qualia.solvers.integrate_stiff_imex_bdf_and_symplectic_dae`
- `v3_833_pareto_nsga3` (method) — #833 `qualia.solvers.optimize_multiobjective_pareto_nsga3_and_mobo`
- `v3_834_hmatrix_tt` (method) — #834 `qualia.solvers.compress_hierarchical_hmatrix_fmm_and_tensor_train`
- `v3_835_operad_wiring` (method) — #835 `qualia.category.compose_wiring_diagram_operad_and_open_systems`
- `v3_836_cset_dpo` (method) — #836 `qualia.category.rewrite_attributed_cset_double_pushout_dpo`
- `v3_837_lens_prism` (method) — #837 `qualia.category.evaluate_bidirectional_lens_prism_and_polynomial_coalgebra`
- `v3_838_monoidal_zx` (method) — #838 `qualia.category.normalize_monoidal_string_diagram_and_frobenius_zx`
- `v3_839_grothendieck_schema` (method) — #839 `qualia.category.synchronize_grothendieck_indexed_multimodel_schema`
- `v3_840_ltl_ctl_mc` (method) — #840 `qualia.logic.model_check_ltl_ctl_and_timed_automata`
- `v3_841_deontic_logic` (method) — #841 `qualia.logic.resolve_defeasible_deontic_obligation_permission_norms`
- `v3_843_datalog_asp` (method) — #843 `qualia.logic.evaluate_stratified_datalog_and_answer_set_programming`
- `v3_844_drat_proof_check` (method) — #844 `qualia.logic.check_drat_frat_lfsc_and_inductive_proof_certificates`
- `v3_847_winding_green` (method) — #847 `hypermedia.vector.compute_generalized_winding_number_and_green_moments`
- `v3_848_fff_sla_tree` (method) — #848 `hypermedia.fabrication.slice_multimaterial_fff_sla_and_organic_tree_supports`
- `v3_849_laser_waterjet_cam` (method) — #849 `hypermedia.fabrication.plan_laser_plasma_waterjet_kerf_and_pierce_cam`
- `v3_850_wire_edm_waam` (method) — #850 `hypermedia.fabrication.plan_4axis_wire_edm_and_6axis_robotic_waam`
- `v3_851_sparql12` (method) — #851 `qualia.knowledge.evaluate_sparql12_property_paths_and_aggregates`
- `v3_853_aspic_dung` (method) — #853 `qualia.knowledge.resolve_aspic_dung_argumentation_and_agm_revision`
- `v3_855_cfg_constrained_p64` (method) — #855 `qualia.inference.decode_cfg_shacl_qudt_constrained_p64_stream`
- `v3_856_speculative_tree` (method) — #856 `qualia.inference.execute_medusa_eagle_speculative_tree_verification`
- `v3_857_active_inference_efe` (method) — #857 `qualia.inference.plan_active_inference_expected_free_energy_pomdp`
- `v3_859_verbatim_citation` (method) — #859 `qualia.epistemics.verify_verbatim_span_and_context_entailment`
- `v3_860_josang_fusion` (method) — #860 `qualia.epistemics.fuse_josang_subjective_logic_dependent_sources`
- `v3_861_gum_uncertainty` (method) — #861 `qualia.epistemics.trace_vim_gum_metrological_calibration_uncertainty`
- `v3_862_premise_fragility` (method) — #862 `qualia.epistemics.stress_test_premise_fragility_and_abductive_hypotheses`
- `v3_863_bitemporal_slice` (method) — #863 `qualia.q42.query_bitemporal_valid_and_transaction_time_slice`
- `v3_864_hilbert_4d_rtree` (method) — #864 `qualia.q42.index_4d_hilbert_rtree_spatiotemporal_nquins`
- `v3_865_q42lex_compact` (method) — #865 `qualia.q42.compact_and_rekey_q42lex_v4_dictionary`
- `v3_871_fst_morphology` (method) — #871 `qualia.linguistics.transduce_finite_state_morphology_and_polysynthetic_gloss`
- `v3_873_diachronic_sound` (method) — #873 `qualia.linguistics.reconstruct_diachronic_sound_laws_and_cognate_phylogeny`
- `v3_874_coref_rst` (method) — #874 `qualia.linguistics.resolve_coreference_chains_and_rhetorical_structure_rst`
- `v3_876_npc_epistemic` (method) — #876 `qualia.narrative.maintain_epistemic_npc_belief_and_rumor_propagation`
- `v3_877_quest_solvability` (method) — #877 `qualia.narrative.verify_procedural_quest_and_mystery_clue_solvability`
- `v3_878_folklore_motifs` (method) — #878 `qualia.narrative.index_comparative_folklore_narratological_motifs`
- `v3_879_poet_outline` (method) — #879 `qualia.poet.refactor_rhetorical_outline_and_weave_live_evidence`
- `v3_880_literate_paper` (method) — #880 `qualia.poet.compile_literate_vibe_notebook_to_reproducible_paper`
- `v3_881_cognitive_density` (method) — #881 `qualia.poet.adapt_workspace_density_to_sanctuary_cognitive_load`
- `v3_884_vbc_superopt` (method) — #884 `qualia.vibe.superoptimize_vbc_pipeline_and_bound_wcet_memory`
- `v3_885_nodegraph_roundtrip` (method) — #885 `qualia.vibe.roundtrip_visual_nodegraph_and_formatted_vibescript`
- `v3_886_vibe_migrate` (method) — #886 `qualia.vibe.migrate_deprecated_morphism_calls_and_verify_replay`
- `v3_887_kalman_hungarian` (method) — #887 `qualia.vision.track_3d_multi_object_kalman_hungarian_reid`
- `v3_888_photometric_stereo` (method) — #888 `qualia.vision.reconstruct_photometric_stereo_and_deflectometry_normals`
- `v3_889_metric_depth` (method) — #889 `qualia.vision.estimate_monocular_metric_depth_and_surface_normals`
- `v3_891_multilingual_ocr` (method) — #891 `hypermedia.image.recognize_multilingual_ocr_tables_and_math_formulas`
- `v3_892_panoptic_segment` (method) — #892 `hypermedia.image.segment_panoptic_instance_and_interactive_prompt_masks`
- `v3_893_watershed_granulometry` (method) — #893 `hypermedia.image.compute_morphological_watershed_granulometry_and_skeleton`
- `v3_894_deformable_bspline` (method) — #894 `hypermedia.image.register_multimodal_medical_satellite_deformable_bspline`
- `v3_895_wgsl_fuse_tile` (method) — #895 `qualia.compute.fuse_and_tile_wgsl_spirv_compute_dag`
- `v3_896_deterministic_fp` (method) — #896 `qualia.compute.emulate_bit_exact_cross_vendor_deterministic_fp`
- `v3_897_diff_fuzz_ulp` (method) — #897 `qualia.compute.fuzz_differential_cpu_gpu_npu_equivalence`
- `v3_898_nvme_vram_stream` (method) — #898 `qualia.compute.schedule_out_of_core_nvme_vram_tile_streaming`
- `v3_899_sae_circuits` (method) — #899 `qualia.ai.trace_mechanistic_sae_attribution_circuits_and_steer`
- `v3_900_lora_renyi_dp` (method) — #900 `qualia.ai.finetune_local_lora_dora_under_renyi_dp`
- `v3_901_canary_ece_audit` (method) — #901 `qualia.ai.audit_canary_memorization_and_subgroup_calibration`
- `v3_902_minhash_shapley` (method) — #902 `qualia.ai.curate_deduplicate_and_value_training_commons_shapley`
- `v3_903_fiduciary_audit` (method) — #903 `qualia.governance.audit_informatics_fiduciary_loyalty_care_confidentiality`
- `v3_904_deliberative_tally` (method) — #904 `qualia.governance.tally_deliberative_quadratic_ranked_and_conviction_votes`
- `v3_905_care_tk_bc` (method) — #905 `qualia.governance.enforce_indigenous_care_tk_bc_seasonal_and_kinship_protocols`
- `v3_906_regulatory_gates` (method) — #906 `qualia.governance.reconcile_multijurisdictional_regulatory_and_safety_gates`
- `v3_907_udhr27_waterfall` (method) — #907 `qualia.rights.compute_udhr27_derivative_lineage_royalty_waterfall`
- `v3_908_odrl_usage_grants` (method) — #908 `qualia.rights.evaluate_purpose_time_embodiment_scoped_usage_grants`
- `v3_910_prior_art_dossier` (method) — #910 `qualia.rights.notarize_prior_art_and_counter_misappropriation_dossier`
- `v3_911_rochdale_patronage` (method) — #911 `qualia.cooperative.allocate_rochdale_patronage_dividends_and_capital_accounts`
- `v3_912_escrow_bol` (method) — #912 `qualia.cooperative.orchestrate_escrow_milestone_and_bill_of_lading_chain`
- `v3_913_commons_peer_review` (method) — #913 `qualia.cooperative.match_commons_stewardship_bounties_and_peer_review`
- `v3_914_mutual_credit_clear` (method) — #914 `qualia.cooperative.clear_multilateral_mutual_credit_cycles`
- `v3_916_vcg_auction` (method) — #916 `qualia.economics.clear_vcg_combinatorial_and_double_auction_markets`
- `v3_917_sfc_macro` (method) — #917 `qualia.economics.step_stock_flow_consistent_ecological_macroeconomics`
- `v3_918_actuarial_ruin` (method) — #918 `qualia.economics.evaluate_mutual_aid_actuarial_ruin_and_reinsurance_pool`
- `v3_919_biometric_deid` (method) — #919 `qualia.privacy.anonymize_voice_timbre_gait_skeleton_and_3d_lidar`
- `v3_920_k_anonymity_cloak` (method) — #920 `qualia.privacy.cloak_spatiotemporal_trajectories_and_tabular_k_anonymity`
- `v3_921_zk_selective_cred` (method) — #921 `qualia.privacy.present_unlinkable_selective_disclosure_credential`
- `v3_922_sanctuary_ifc_taint` (method) — #922 `qualia.privacy.audit_sanctuary_information_flow_taint_and_exfiltration`
- `v3_923_pq_mls_treekem` (method) — #923 `qualia.crypto.ratchet_pq_mls_treekem_group_session`
- `v3_924_frost_pq_multisig` (method) — #924 `qualia.crypto.execute_threshold_frost_and_pq_multisig_ceremony`
- `v3_925_ring_lwe_pir` (method) — #925 `qualia.crypto.query_private_information_retrieval_pir_commons_index`
- `v3_926_merkle_transparency` (method) — #926 `qualia.crypto.verify_merkle_transparency_gossip_and_inclusion`
- `v3_927_c2pa_birth_cert` (method) — #927 `qualia.provenance.seal_capture_sensor_c2pa_qecp_birth_certificate`
- `v3_930_slsa_hermetic` (method) — #930 `qualia.provenance.attest_reproducible_hermetic_build_slsa`
- `v3_931_a11y_echolocation` (method) — #931 `qualia.accessibility.sonify_3d_openworld_echolocation_and_nav_beacons`
- `v3_932_sign_sigml` (method) — #932 `qualia.accessibility.translate_sign_language_pose_gloss_sigml_bidirectional`
- `v3_933_gaze_switch_scan` (method) — #933 `qualia.accessibility.drive_gaze_dwell_switch_scan_and_sip_puff_input`
- `v3_934_sensory_envelope` (method) — #934 `qualia.accessibility.modulate_neurodivergent_sensory_overload_envelope`
- `v3_935_fastcdc_dedup` (method) — #935 `qualia.container.chunk_fastcdc_deduplicate_across_hmc_catalog`
- `v3_936_foveated_hmc_mux` (method) — #936 `qualia.container.mux_progressive_salience_foveated_hmc_stream`
- `v3_937_closure_gc` (method) — #937 `qualia.container.verify_referential_closure_and_gc_orphan_chunks`
- `v3_938_oci_to_qap` (method) — #938 `qualia.container.transcode_oci_flatpak_appimage_to_sandboxed_qap`
- `v3_939_quic_webtransport` (method) — #939 `qualia.network.multiplex_quic_webtransport_datagram_and_streams`
- `v3_941_sphinx_mixnet` (method) — #941 `qualia.network.route_sphinx_mixnet_anonymous_rendezvous_qdnf`
- `v3_942_plumtree_gossip` (method) — #942 `qualia.network.disseminate_plumtree_geographic_pubsub_gossip`
- `v3_943_anvil_tee_attest` (method) — #943 `qualia.anvil.attest_pkvm_sev_cca_hardware_root_and_seal_keys`
- `v3_944_dvfs_thermal_sched` (method) — #944 `qualia.anvil.schedule_dvfs_thermal_battery_heterogeneous_compute`
- `v3_945_ct_iommu_verify` (method) — #945 `qualia.anvil.verify_constant_time_sidechannel_and_dma_iommu_isolation`
- `v3_946_cap_gated_bus` (method) — #946 `qualia.anvil.bridge_capability_gated_gpio_i2c_can_sdr_peripherals`
- `v3_947_nvme_zns_log` (method) — #947 `qualia.storage.manage_nvme_zns_append_log_and_zero_gc_compaction`
- `v3_948_reed_solomon_lrc` (method) — #948 `qualia.storage.shard_reed_solomon_and_regenerating_erasure_codes`
- `v3_949_bao_bitrot_heal` (method) — #949 `qualia.storage.scrub_blake3_bao_merkle_tree_and_self_heal_bitrot`
- `v3_950_century_optical_archive` (method) — #950 `qualia.storage.pack_self_describing_optical_m_disc_tape_century_archive`
- `v3_951_cross_standard_pipeline` (method) — #951 `hypermedia.interchange.map_cross_standard_gis_bim_cad_dcc_batch_pipeline`
- `v3_952_loc_preservation` (method) — #952 `qualia.interchange.normalize_library_of_congress_preservation_formats`
- `v3_953_jupyter_to_poet` (method) — #953 `qualia.interchange.transcode_jupyter_quarto_rmarkdown_to_poet_hmc`
- `thin_film_reflection` (function) — Airy sum of a front-interface amplitude and all internally reflected waves.
- `wb_audio_compress` (function) — Real f32 PCM dynamics compression via `acoustics_daw_session::Compressor`.
- `wb_audio_eq7` (function) — Real f32 PCM 7-band parametric EQ via `acoustics_daw_session::Eq7`.
- `wb_audio_maximize` (function) — Real f32 PCM true-peak lookahead limiting via `acoustics_daw_session::Maximizer`.
- `wb_audio_reverb` (function) — Real f32 PCM 8-channel Feedback Delay Network reverb via `acoustics_daw_session::FdnReverb`.
- `wb_audio_synth_osc` (function) — Real PolyBLEP oscillator waveform synthesis via `acoustics_daw_session::Oscillator`.
- `wb_audio_lufs` (function) — Real ITU-R BS.1770 / EBU R128 integrated loudness (LUFS) via `acoustics_daw_session::EbuR128Meter`.
- `wb_audio_encode_container` (function) — Encode mono f32 samples into real RIFF PCM WAV or FLAC via `acoustics_daw_session`.
- `wb_timeline_otio_or_edl` (function) — Generate real OpenTimelineIO (`.otio`) or CMX 3600 EDL via `chronicle_timeline_interchange`.
- `wb_hls_m3u8_manifest` (function) — Generate a valid HLS `.m3u8` ABR master playlist.
- `wb_bim_ifc4_text` (function) — Generate real IFC4x3 STEP architectural building text via `manifold_bim_csg::export_minimal_building`.
- `wb_chart_or_dieline_svg` (function) — Generate a valid UTF-8 FEFCO 0201 packaging dieline or Grammar-of-Graphics SVG chart.
- `wb_blur_or_sharpen_rgba` (function) — Real separable Gaussian blur or unsharp-mask deconvolution via `raster_spatial_operators`.
- `wb_quantize_dither_rgba` (function) — Real octree palette quantization + Floyd-Steinberg error diffusion via `raster_spatial_operators`.
- `wb_encode_png` (function) — Real PNG encoding via the `png` crate.
- `wb_encode_ktx2` (function) — Real Khronos KTX2 binary header (`\xABKTX 20\xBB\r\n\x1A\n`, 80-byte spec header + level 0 RGBA).
- `wb_encode_exr_framed` (function) — Real OpenEXR magic (`0x76, 0x2F, 0x31, 0x01`) + v2 deep-scanline header & RGBA payload.
- `wb_generate_materialx_xml` (function) — Real MaterialX 1.39 OpenPBR document generated via `surface_pbr_studio::generate_materialx_document`.
- `wb_synthesize_sky_rgba` (function) — Real physically-inspired Rayleigh/Mie horizon sky `Rgba` cubemap strip.
- `wb_bvh_mocap_text` (function) — Generate a valid Biovision Hierarchy (`.bvh`) skeletal animation file.
- `wb_sha256_hex` (function) — Compute lowercase hex SHA-256 digest of a byte slice.
- `wb_rgba_to_bytes` (function) — Convert `Rgba` (`Vec<[u8; 4]>`) to flat RGBA8 byte slice for `raster-spatial-operators`.
- `wb_bytes_to_rgba` (function) — Convert flat RGBA8 bytes back into `Rgba`.
- `wb_store_binary` (method) — Admit a binary encoded resource and return `(handle, sha256_hex)`.
- `wb_rgba_or_synth` (method) — Ingest an optional `Artifact::Rgba` handle or synthesize a calibrated deterministic `Rgba` buffer.
- `wb_commit_profile` (method) — Store a 2D `Locus2D` profile into the workspace and return `(handle, sha256_hex)`.
- `wb_audio_or_synth` (method) — Ingest an optional `Artifact::Audio` handle or synthesize a deterministic mono f32 sine buffer.
- `wb_commit_audio` (method) — Store an `Artifact::Audio` buffer into the workspace and return `(handle, sha256_hex)`.
- `wb_finish_record` (method) — Attach standard `result_handle` + `receipt_sha256` from a binary handle into a record.
- `wb_gcode_fab` (function) — Generate real deterministic G-code for 3D printing Arachne (`additive`), laser/waterjet (`laser`),
- `wb_openqasm3_circuit` (function) — Generate a valid OpenQASM 3.0 circuit with Hadamard + CNOT entangling layers.
- `wb_iec_st_block` (function) — Generate a valid IEC 61131-3 Structured Text PID control function block.
- `wb_emf_q42_frame` (function) — Emit a deterministic `Q42EMF64` (`EMF\0` v4) binary electromagnetic spectral frame.
- `wb_gdsii_stream` (function) — Emit a valid binary GDSII II stream (`HEADER`, `BGNLIB`, `BGNSTR`, `BOUNDARY`, `ENDSTR`, `ENDLIB`).
- `gf256_mul` (function) — GF(2^8) multiplication modulo primitive polynomial x^8 + x^4 + x^3 + x^2 + 1 (0x11D).
- `wb_fastcdc_rs_bao` (function) — Real FastCDC Gear-hash chunk count + GF(2^8) Vandermonde Reed-Solomon parity shards + BLAKE3 Bao digest.
- `wb_vibe_module` (function) — Emit a formatted VibeScript module artifact.
- `wb_pathdata_to_pts` (function) — Extract `Vec<[f64; 2]>` anchor points from `PathData`.
- `wb_offset_profile` (function) — Real 2D offset stroke expansion via `vector_locus_pathops::offset_path`.
- `wb_simplify_smooth_profile` (function) — Real cubic Bézier simplify & smooth via `vector_locus_pathops::{simplify, smooth}`.
- `wb_deform_profile` (function) — Real non-destructive vector distortion via `vector_locus_pathops::{pucker_bloat, roughen, twist, zig_zag}`.
- `wb_profile_to_svg` (function) — Emit a valid UTF-8 SVG 1.1 document from a `Locus2D` polyline.
- `wb_qr_svg` (function) — Deterministic ISO-style finder-pattern + SHA-256 data-module QR SVG generator.

**graph**

- `table_receipt` (function) — Caller precharges scenario work and scratch before forming the table. A stable
- `read_work_bound` (function) — Conservative logical cold budget, not a measured cycle or monetary estimate.
- `metadata_cost` (function) — Walk borrowed input first. Account strings/keys at worst-case JSON escaping,
- `validate` (method) — Validates the botanical FSPM metamer rig against its `SpeciesCorpus`,
- `verify_cavity_enclosure_witness` (method) — Runs bounded 3D flood-fill topological enclosure verification from interior seeds
- `step_island_xpbd` (method) — ID-sorted deterministic Island-Parallel XPBD rigid-body simulation.
- `query_direct_space` (method) — Synchronous DirectSpaceState spatial queries backed by `QuadBvh64` (SAH) and
- `locus_shortest_edge_path` (method) — Shortest edge path across a 3D triangle manifold using deterministic Dijkstra search.
- `build_flora_holo_m64` (function) — Build a compact hierarchical `Mode 0x01` (`M64HoloRecord`) botanical container (`<= 4 KB`, 32 segments)
- `distance` (method) — Query work is charged on every visited node and evaluated primitive.
- `apply_bsdf_graph_mat5_fields` (function) — Apply all optional `MAT5` optical parameters from a `cycles.bsdf.closure/v2` JSON graph onto `mat`.
- `splice_face_cycles` (function) — Join two face cycles at the shared oriented edge (v0, v1).
- `edge_signed_dihedral_rad` (function) — Signed dihedral angle in `[-PI, PI]`: positive = convex outward fold, negative = concave groove.
- `fuse_sparse_colored_tsdf_10d` (method) — Sparse $8^3$ block-hashed Colored TSDF fusion with graph-colored multi-instance channels,
- `invoke_solve_dc48v_solar_mppt_microgrid_and_droop_bus` (method) — #601 `hypermedia.infrastructure.solve_dc48v_solar_mppt_microgrid_and_droop_bus`
- `invoke_compile_rdfs_shacl_shex_and_n3logic_statute_graph` (method) — #613 `qualia.governance.compile_rdfs_shacl_shex_and_n3logic_statute_graph`
- `invoke_align_non_anglocentric_cross_mother_tongue_concept_graph` (method) — #618 `qualia.linguistics.align_non_anglocentric_cross_mother_tongue_concept_graph`
- `radiance_filter_kuwahara_anisotropic` (method) — 1. Anisotropic Kuwahara structure-tensor edge-preserving filter
- `compile_scene_focus_graph` (method) — #242 `qualia.accessibility.compile_scene_focus_graph`
- `is_subset_simple_disk` (function) — Checks whether a subset of triangle indices forms a single valid topological disk
- `cook_material_graph` (method) — #283: `hypermedia.surface.cook_material_graph`
- `validate` (method) — Fail-closed validation: schema, graph bounds, unique node IDs, supported ops,
- `invoke_inverse_cook_material_graph_params` (method) — #536 `hypermedia.surface.inverse_cook_material_graph_params`
- `invoke_fracture_clustered_rbd_and_constraint_glue` (method) — #569 `hypermedia.kinetics.fracture_clustered_rbd_and_constraint_glue`
- `v3_697_pangenome_align` (method) — #697 `qualia.genomics.align_reads_to_variation_pangenome_graph`
- `v3_867_vf3_motifs` (method) — #867 `qualia.graph.mine_vf3_subgraph_isomorphism_and_frequent_motifs`
- `v3_868_temporal_leiden` (method) — #868 `qualia.graph.analyze_link_streams_and_temporal_community_evolution`
- `v3_869_rdfc10_merkle` (method) — #869 `qualia.graph.canonicalize_rdfc10_and_selective_merkle_proof`
- `v3_870_spectral_ged` (method) — #870 `qualia.graph.compute_spectral_laplacian_alignment_and_ged`

**numerics**

- `mix_tracks` (method) — Multi-track audio mixer with linear fade envelopes and master gain.
- `biophysical_bark` (method) — Construct a constitutive biophysical woody bark/stem material (low transmittance, lignified).
- `solve_boltzmann_radiation_and_bateman` (method) — Classroom model for abstract populations A → B → C. No physical species,
- `solve_atmospheric_photochemistry_dispersion` (method) — Evaluates an observed ambient NO/NO₂/O₃ snapshot against the Leighton
- `solve_pbpk_pd_adme_clearance` (method) — Benchmark a fixed two-reservoir exchange with one irreversible capture sink.
- `solve_canopy_geometric_optical_emf` (method) — 5. `hypermedia.electromagnetics.solve_canopy_geometric_optical_emf`
- `parse_adapted_dag_recipe` (function) — Convert an Ecopunk `procedural_dag_recipe` JSON object into a validated canonical
- `solve_continuum_fem_lbm` (method) — 135: `hypermedia.kinetics.solve_continuum_fem_lbm` (`kinetics-continuum-multiphysics`)
- `solve_flexbox_grid_constraints` (method) — 132: `hypermedia.layout.solve_flexbox_grid_constraints` (`layout-box-autolayout`)
- `solve_box_tree` (method) — Solves deterministic 2D spatial flex or CSS-grid-like layouts across viewports.
- `locus_trim` (method) — Extract a sub-curve from normalized arc length [start, end] with exact linear interpolation.
- `segment_is_ruled` (function) — Ruled/linear cubics stay named two-point spans (no print-density tessellation).
- `collapse_collinear` (function) — Drop interior samples on ruled/linear spans so they stay named two-point profiles.
- `solve_parametric_sketch` (method) — 120: `hypermedia.locus.solve_parametric_sketch` (`locus-parametric-solver` + `drafting-geometry`)
- `bind_wave_matter_preset_to_mat5` (function) — Bind a calibrated `.m64` + `.emf` [`qualia_core_db::container_10d::WaveMatterPreset`] onto a
- `densify_loft_rings_cubic` (function) — Cubic Catmull-Rom densify of loft stations. Linear/ruled skinning is applied after.
- `solve_adjoint_prb_inverse_rendering` (method) — Fit one nonnegative environment-radiance scale on the fixed Lambertian sampler.
- `solve_multibody_joints` (method) — #300: `hypermedia.kinetics.solve_multibody_joints`
- `solve_collinear_lagrange_x` (function) — Solves CR3BP collinear Lagrange point x-coordinate via Newton-Raphson.
- `invoke_predict_olfactory_gustatory_gpcr_receptor_affinity_matrix` (method) — #596 `qualia.chemosensory.predict_olfactory_gustatory_gpcr_receptor_affinity_matrix`
- `radiance_solve_sdfgi_froxel` (method) — 4. Cascaded SDFGI irradiance probes and 3D froxel atmospheric scattering
- `uplift_rgb_to_jakob_spectral` (function) — Smooth Jakob-Hanika (2019) style visible-spectrum quadratic sigmoid uplift `[c0, c1, c2]`
- `build_emf_surface_binding` (function) — Validate EMF Schema 134 `epistemic_class` and `emf_standpoint` fail-closed.
- `cook_exr_16bit_layer` (function) — Cook a lossless 16-bit half-float (`RGBA16F`) OpenEXR 2.0 master layer (`RGB = linear albedo`,
- `invoke_solve_3d_navier_stokes_and_contact_adjoint` (method) — #527 `hypermedia.kinetics.solve_3d_navier_stokes_and_contact_adjoint`
- `invoke_solve_3d_viscoelastic_fwi_tomography` (method) — #528 `hypermedia.geodesy.solve_3d_viscoelastic_fwi_tomography`
- `invoke_solve_branched_hines_connectome_and_ephaptics` (method) — #549 `qualia.neuro.solve_branched_hines_connectome_and_ephaptics`
- `invoke_solve_whole_body_pbpk_ddi_and_organ_perfusion` (method) — #550 `qualia.bio.solve_whole_body_pbpk_ddi_and_organ_perfusion`
- `invoke_solve_3d_full_stokes_glaciology_and_seismogenic_rupture` (method) — #556 `hypermedia.geodesy.solve_3d_full_stokes_glaciology_and_seismogenic_rupture`
- `invoke_solve_network_traffic_epanet_gga_and_moc_surge` (method) — #557 `hypermedia.infrastructure.solve_network_traffic_epanet_gga_and_moc_surge`
- `invoke_solve_3d_ab_initio_molecular_and_periodic_dft` (method) — #546 `qualia.quantum.solve_3d_ab_initio_molecular_and_periodic_dft`
- `invoke_solve_stellar_radiative_transfer_and_kerr_geodesics` (method) — #578 `qualia.cosmos.solve_stellar_radiative_transfer_and_kerr_geodesics`
- `invoke_solve_open_quantum_lindblad_and_tensor_network_mps` (method) — #579 `qualia.quantum.solve_open_quantum_lindblad_and_tensor_network_mps`
- `invoke_retouch_frequency_separation_and_liquify_cage` (method) — #562 `hypermedia.radiance.retouch_frequency_separation_and_liquify_cage`
- `invoke_solve_gravity_anomaly_and_magnetic_igrf` (method) — #648 `hypermedia.geodesy.solve_gravity_anomaly_and_magnetic_igrf`
- `invoke_solve_circuitscape_habitat_and_least_cost_corridor` (method) — #655 `qualia.geospatial.solve_circuitscape_habitat_and_least_cost_corridor`
- `invoke_solve_orbital_attitude_reaction_wheels_and_thermal` (method) — #662 `hypermedia.cosmos.solve_orbital_attitude_reaction_wheels_and_thermal`
- `invoke_solve_catchment_richards_vadose_and_groundwater` (method) — #663 `qualia.environment.solve_catchment_richards_vadose_and_groundwater`
- `invoke_solve_coastal_swan_waves_rip_currents_and_sediment` (method) — #665 `qualia.environment.solve_coastal_swan_waves_rip_currents_and_sediment`
- `invoke_solve_ac_dc_optimal_power_flow_and_grid_stability` (method) — #669 `qualia.infrastructure.solve_ac_dc_optimal_power_flow_and_grid_stability`
- `invoke_solve_district_heating_cooling_and_sewer_swmm` (method) — #671 `hypermedia.infrastructure.solve_district_heating_cooling_and_sewer_swmm`
- `invoke_solve_marine_carbonate_aragonite_and_npzd` (method) — #677 `qualia.oceanography.solve_marine_carbonate_aragonite_and_npzd`
- `invoke_solve_solar_setback_envelope_and_form_code` (method) — #688 `qualia.urbanism.solve_solar_setback_envelope_and_form_code`
- `v3_740_pollination` (method) — #740 `qualia.biosphere.solve_pollination_dispersal_mutualistic_phenology`
- `v3_746_enkf_twin` (method) — #746 `qualia.twin.ground_twin_state_from_sparse_field_telemetry`
- `v3_748_ecg_ecgi` (method) — #748 `qualia.medical.solve_12lead_ecg_and_noninvasive_ecgi_inverse`
- `v3_693_allosteric_enzyme` (method) — #693 `qualia.biology.solve_allosteric_enzyme_kinetics_and_transporters`
- `v3_701_metabolic_dfba` (method) — #701 `qualia.genomics.solve_genome_scale_metabolic_dfba_and_isotope_mfa`
- `v3_709_cardiovascular` (method) — #709 `qualia.anatomy.solve_1d_3d_cardiovascular_hemodynamics_and_valves`
- `v3_710_respiratory_vq` (method) — #710 `qualia.anatomy.solve_weibel_bronchial_airflow_and_vq_gas_exchange`
- `v3_711_pennate_hill` (method) — #711 `qualia.anatomy.solve_pennate_hill_muscle_fascia_and_joint_contact`
- `v3_713_nephron_renal` (method) — #713 `qualia.anatomy.solve_nephron_glomerular_tubular_and_acid_base_balance`
- `v3_715_thermoregulation` (method) — #715 `qualia.anatomy.solve_stolwijk_fiala_multinode_thermoregulation`
- `v3_722_farquhar_photosynthesis` (method) — #722 `qualia.botany.solve_farquhar_c3_c4_cam_and_stomatal_optimality`
- `v3_730_comparative_locomotion` (method) — #730 `qualia.zoology.solve_comparative_aquatic_aerial_arboreal_fossorial_locomotion`
- `v3_735_microbiome_syntrophy` (method) — #735 `qualia.microbiology.solve_microbiome_community_dfba_and_syntrophy`
- `v3_765_mie_scattering` (method) — #765 `hypermedia.electromagnetics.solve_mie_tmatrix_aerosol_and_pigment_scattering`
- `v3_777_newman_battery` (method) — #777 `qualia.matter.solve_newman_porous_electrode_battery_and_corrosion`
- `v3_778_nucleate_boiling` (method) — #778 `qualia.matter.solve_nucleate_boiling_condensation_and_heat_pipe`
- `v3_779_membrane_sorption` (method) — #779 `qualia.matter.solve_polymer_membrane_sorption_and_pervaporation`
- `v3_781_aqueous_pourbaix` (method) — #781 `qualia.chemistry.solve_aqueous_speciation_redox_ph_and_mineral_saturation`
- `v3_783_jablonski_fret` (method) — #783 `qualia.chemistry.solve_photochemical_jablonski_fret_and_actinometry`
- `v3_787_jaynes_cummings` (method) — #787 `qualia.quantum.solve_cavity_qed_jaynes_cummings_and_bosonic_fock`
- `v3_788_negf_transport` (method) — #788 `qualia.quantum.solve_negf_keldysh_nanoscale_quantum_transport`
- `v3_795_nmpc_cbf_qp` (method) — #795 `hypermedia.control.solve_realtime_nmpc_and_cbf_qp_safety_filter`
- `v3_800_legged_mpc` (method) — #800 `hypermedia.robotics.solve_centroidal_whole_body_legged_locomotion_mpc`
- `v3_802_soft_robot_cosserat` (method) — #802 `hypermedia.robotics.solve_cosserat_pneumatic_tendon_soft_robot_inverse`
- `v3_803_crystal_plasticity` (method) — #803 `qualia.materials.solve_crystal_plasticity_fft_and_anisotropic_yield`
- `v3_806_groebner_cad` (method) — #806 `qualia.math.solve_groebner_basis_and_cylindrical_algebraic_decomposition`
- `v3_820_sheaf_laplacian` (method) — #820 `qualia.topology.solve_nonlinear_cellular_sheaf_laplacian_and_obstructions`
- `v3_824_wasserstein_ot` (method) — #824 `qualia.geometry.solve_wasserstein_optimal_transport_and_power_diagrams`
- `v3_830_sparse_amg_krylov` (method) — #830 `qualia.solvers.solve_sparse_amg_krylov_and_shift_invert_eigen`
- `v3_832_conic_milp` (method) — #832 `qualia.solvers.solve_conic_socp_sdp_and_mixed_integer_branch_cut`
- `v3_842_separation_logic` (method) — #842 `qualia.logic.verify_separation_logic_capabilities_and_linear_ownership`
- `v3_846_bezier_intersect` (method) — #846 `hypermedia.vector.solve_exact_bezier_intersections_and_bitangents`
- `v3_883_vibe_qudt_typecheck` (method) — #883 `qualia.vibe.typecheck_qudt_dimensions_linear_handles_and_effects`
- `v3_909_license_algebra` (method) — #909 `qualia.rights.solve_transitive_license_algebra_compatibility`
- `v3_915_leontief_exergy` (method) — #915 `qualia.economics.solve_multiregional_leontief_exergy_material_footprint`

**physics**

- `simulate_pelage_xpbd_eulerian` (function) — Steps all strands unconditionally with XPBD stretch + 2-hop bend-twist + scalp LRA tethers
- `simulate_lidar_waveform_from_emf` (method) — 16. `qualia.biosphere.simulate_lidar_waveform_from_emf`
- `first_class_strata_column` (function) — First-class 6-layer STRATA column: sculpted elevation plus slope hydrology
- `simulate_causal_block_diagram` (method) — 137: `hypermedia.kinetics.simulate_causal_block_diagram` (`kinetics-block-simulation` + `kinetics-motion-compositor`)
- `interpolate_motor_fti` (method) — PGA MotorFTI Screw-Linear Interpolation (ScLERP) between physics ticks and render frames.
- `evaluate_skl2_ragdoll_and_pulleys` (function) — Evaluates an articulated `SKL2` rig under mass-normalized `SwingTwistConeLimits` PD ragdoll
- `run_sector_physics_verification_step` (function) — Runs a deterministic 3D XPBD + analytical SDF + 2-way continuum bridge + 4-wheel rover suspension
- `living_world_anatomy_op` (method) — Categorical operations dispatch for Wave 12 Living-World anatomy, fauna rigging,
- `invoke_compute_cr3bp_lagrange_halo_and_invariant_manifolds` (method) — #582 `hypermedia.cosmos.compute_cr3bp_lagrange_halo_and_invariant_manifolds`
- `invoke_solve_closed_loop_eclss_mass_thermal_and_shielding_twin` (method) — #588 `qualia.environment.solve_closed_loop_eclss_mass_thermal_and_shielding_twin`
- `invoke_simulate_treaty_commons_resource_quota_and_dispute_escrow` (method) — #620 `qualia.governance.simulate_treaty_commons_resource_quota_and_dispute_escrow`
- `invoke_step_neuromorphic_snn_lif_izhikevich_p64_topology` (method) — #622 `qualia.ai.step_neuromorphic_snn_lif_izhikevich_p64_topology`
- `invoke_fit_ab_initio_forcefield_and_reaction_kinetics` (method) — #534 `qualia.chemistry.fit_ab_initio_forcefield_and_reaction_kinetics`
- `invoke_invert_motion_capture_to_pga_dynamics` (method) — #535 `hypermedia.kinetics.invert_motion_capture_to_pga_dynamics`
- `invoke_simulate_chemotactic_wound_repair_and_metapopulation_seir` (method) — #552 `qualia.bio.simulate_chemotactic_wound_repair_and_metapopulation_seir`
- `invoke_simulate_anatomical_resection_and_cosserat_suture` (method) — #553 `qualia.anatomy.simulate_anatomical_resection_and_cosserat_suture`
- `invoke_simulate_3d_moldflow_cross_wlf_and_composite_drape` (method) — #554 `hypermedia.fabrication.simulate_3d_moldflow_cross_wlf_and_composite_drape`
- `invoke_solve_3d_boltzmann_sn_mc_and_cram_bateman` (method) — #544 `qualia.physics.solve_3d_boltzmann_sn_mc_and_cram_bateman`
- `invoke_step_all_atom_reactive_md_and_pme` (method) — #547 `qualia.chemistry.step_all_atom_reactive_md_and_pme`
- `invoke_solve_combustion_reacting_navier_stokes_soot` (method) — #576 `qualia.physics.solve_combustion_reacting_navier_stokes_soot`
- `invoke_solve_non_newtonian_viscoelastic_foam_and_phase_field` (method) — #577 `qualia.physics.solve_non_newtonian_viscoelastic_foam_and_phase_field`
- `invoke_witness_deterministic_physics_anticheat` (method) — #636 `qualia.openworld.witness_deterministic_physics_anticheat`
- `invoke_simulate_wildland_urban_ember_spotfire_and_smoke` (method) — #664 `qualia.environment.simulate_wildland_urban_ember_spotfire_and_smoke`
- `invoke_simulate_lahar_debris_flow_and_ash_tephra` (method) — #685 `qualia.geology.simulate_lahar_debris_flow_and_ash_tephra`
- `invoke_simulate_disaster_evacuation_and_shelter_siting` (method) — #690 `qualia.urbanism.simulate_disaster_evacuation_and_shelter_siting`
- `v3_759_syntropic_agro` (method) — #759 `qualia.agronomy.simulate_syntropic_agroforestry_and_crop_rotation`
- `v3_694_organelle_traffic` (method) — #694 `qualia.biology.simulate_subcellular_organelle_trafficking_and_cytoskeleton`
- `v3_699_scrna_velocity` (method) — #699 `qualia.genomics.infer_single_cell_spatial_transcriptomics_velocity`
- `v3_705_organoid` (method) — #705 `qualia.bio.simulate_stem_cell_niche_and_organoid_lumenogenesis`
- `v3_727_seed_dispersal` (method) — #727 `qualia.botany.simulate_seed_aerodynamics_hydrochory_and_dormancy_bank`
- `v3_732_foraging_homerange` (method) — #732 `qualia.zoology.simulate_foraging_territoriality_home_range_and_migration`
- `v3_770_compressible_shock` (method) — #770 `qualia.physics.solve_compressible_euler_navier_stokes_shock_waves`
- `v3_771_granular_dem` (method) — #771 `qualia.physics.step_discrete_element_granular_and_avalanche`
- `v3_772_microfluidics` (method) — #772 `qualia.physics.solve_microfluidic_electrokinetic_and_capillary_lab_on_chip`
- `v3_773_biot_poromech` (method) — #773 `qualia.physics.solve_coupled_biot_thermo_hydro_mechanical_poromechanics`
- `v3_774_bond_graph_ph` (method) — #774 `qualia.physics.compose_multiphysics_bond_graph_port_hamiltonian_system`
- `v3_782_distillation_fenske` (method) — #782 `qualia.chemistry.simulate_multistage_distillation_absorption_and_chromatography`
- `v3_785_surface_code_qec` (method) — #785 `qualia.quantum.simulate_stabilizer_clifford_and_surface_code_qec`
- `v3_789_nmr_spin` (method) — #789 `qualia.quantum.simulate_spin_hamiltonian_nmr_epr_pulse_sequences`
- `v3_801_force_closure_grasp` (method) — #801 `hypermedia.robotics.plan_dexterous_force_closure_grasp_and_tactile_manipulation`
- `v3_845_clothoid_spiral` (method) — #845 `hypermedia.vector.fit_clothoid_euler_spiral_and_log_aesthetic_curves`
- `v3_875_drama_tension` (method) — #875 `qualia.narrative.direct_dramatic_tension_arc_and_social_physics`

**semantics**

- `infer_cook_semantic` (function) — Infer [`Ktx2CookSemantic`] from entry key and decoded RGBA8 alpha statistics when unreferenced.
- `cook_png_or_jpeg_to_ktx2_pyramid` (function) — Decode a PNG or JPEG byte buffer, generate its full RGBA8 mip chain (preserving alpha-cutoff
- `build_cotter_river_water_hmc` (function) — Package a canonical 4 KB-aligned `QBDL` `.hmc` water bundle (`lush-woodland-water.hmc`)
- `glyph_op` (method) — Dispatches glyph operations admitted by the category-theoretic ontology.
- `encode_enriched_hmc_entry_meta` (function) — Enrich an existing (or empty) `BundleEntry.meta` CBOR map with adaptive KTX2 mip-prefix metadata,
- `push_nquin_48` (function) — Packs a single 48-byte Super-Quin (`NQuin`: `subject`, `predicate`, `object`, `context`,
- `manifold_simplify_optimize_tessellation` (method) — Runtime tessellation for `mode=optimize` after admitted search finds no
- `categories_json` (function) — Serializes the category-theoretic ontology taxonomy for agentic discovery (`synth.ontology.categories`).
- `morphisms_json` (function) — Serializes morphisms filtered by optional `category` (`synth.ontology.morphisms`).
- `is_admitted_tessellation_dead_end` (function) — Admitted search finished without a legal collapse. `mode=optimize` may then
- `bind_timed_semantic_cues` (method) — #247 `hypermedia.chronicle.bind_timed_semantic_cues`
- `plan_hmc_semantic_working_set` (method) — #243 `qualia.container.plan_hmc_semantic_working_set`
- `measure_semantic_sections` (method) — #241 `hypermedia.manifold.measure_semantic_sections`
- `verify_semantic_lod_transition` (method) — #246 `hypermedia.manifold.verify_semantic_lod_transition`
- `plan_semantic_viewpoints` (method) — #249 `hypermedia.radiance.plan_semantic_viewpoints`
- `retarget_semantic_clip` (method) — #250 `hypermedia.kinetics.retarget_semantic_clip`
- `v3_852_owl2_el_rl` (method) — #852 `qualia.knowledge.classify_owl2_el_rl_description_logic_ontology`
- `v3_854_ontology_align` (method) — #854 `qualia.knowledge.align_ontologies_and_map_structural_analogies`
- `v3_858_episodic_consolidate` (method) — #858 `qualia.inference.consolidate_episodic_journal_to_semantic_q42`
- `v3_866_q42_three_way_merge` (method) — #866 `qualia.q42.three_way_merge_named_graphs_with_semantic_conflict_ast`
- `v3_872_ud_srl_parse` (method) — #872 `qualia.linguistics.parse_universal_dependencies_and_semantic_role_frames`
- `v3_882_semantic_undo_dag` (method) — #882 `qualia.poet.branch_and_navigate_semantic_undo_provenance_dag`
- `v3_954_roundtrip_loss_bound` (method) — #954 `qualia.interchange.certify_roundtrip_semantic_and_geometric_loss_bound`
- `wb_encode_cborld` (function) — Encode deterministic W3C CBOR-LD (`0xD9 0x05 0x01` tag prefix + CBOR body) bytes.
- `wb_commit_cborld_q42` (method) — Store a W3C CBOR-LD (`0xD9 0x05 0x01`) `.q42` payload and return `(handle, sha256_hex)`.
- `wb_rdfc10_nquads` (function) — Emit canonical W3C RDFC-1.0 N-Quads line for provenance/knowledge graphs.

_4552 undocumented functions — see `modules/crates_asset-production-vibe.md`._

### `crates/audio-aac-codec` — 190 functions (82 documented)

_AAC-LC encoder.

Pipeline per 1024-sample frame and channel element:
1. transient detection on high-passed 128-sample sub-blocks (one frame of look-ahead) →
window sequence (`ONLY_LONG` / `LONG_START` / `EIGHT_SHORT` / `LONG_STOP`) and short-window grouping;
2. windowed MDCT (sine or KBD);
3. psychoacoustic model → per-band masking thresholds and perceptual entropy;
4. TNS analysis (long windows; Levinson–Durbin, applied when the prediction gain is high);
5. per-band M/S decision for channel pairs (common window);
6. rate–distortion loop: a single multiplier λ scales every band's allowed noise; each band gets the
coarsest scalefactor meeting its noise target, sections/codebooks are chosen by dynamic
programming, and λ is bisected until the frame fits its bit budget (CBR) or fixed (VBR);
7. bit reservoir (CBR): budget follows the frame's PE, bounded by the decoder buffer
(6144 bits/channel); overflow is padded with fill elements so the rate stays constant._

**general**

- `layout` (method) — Elements in output channel order (front, side, back, LFE).
- `config_layout` (function) — Element layout of `channelConfiguration` 1..=7 (tags as conventionally assigned).
- `lc` (method) — A plain AAC-LC configuration.
- `to_bytes` (method) — Serialise (AAC-LC, no SBR signalling).
- `layout` (method) — Elements in output channel order.
- `to_asc` (method) — The equivalent `AudioSpecificConfig`. Channel configuration 0 (PCE in-band) is resolved by the
- `write` (method) — Write a 7-byte header (no CRC) for a frame whose raw payload is `payload_len` bytes.
- `split_adts` (function) — Split an ADTS stream into `(header, raw payload)` frames. Stops at the first malformed or
- `new` (method) — Create a decoder from an `AudioSpecificConfig`.
- `from_adts` (method) — Create a decoder for an ADTS stream from its first header. With channel configuration 0 the
- `sbr` (method) — Whether the stream is HE-AAC: SBR signalled in the `AudioSpecificConfig` (explicit) or SBR
- `layout` (method) — Element layout in output channel order (C, L/R, surround pairs, LFE for configurations 1–7).
- `reset` (method) — Clear the overlap state (e.g. after a seek).
- `decode` (method) — Decode one access unit (one `raw_data_block`) into 1024 samples per channel.
- `fill_noise` (method) — Perceptual noise substitution. `pair` = (left channel, ms mask) for the right channel of a CPE:
- `finish_channel` (method) — TNS + filterbank for a single channel element; returns output samples.
- `synth` (function) — Inverse MDCT, windowing and overlap-add (§4.6.18), output scaled to ±1.0 full scale.
- `sbr_fill_element_marks_implicit_he_aac` (function) — Implicitly signalled HE-AAC (an AAC-LC config) is recognised from the SBR fill element.
- `bitrate` (method) — Average bitrate of the raw access units.
- `audio_specific_config` (method) — `AudioSpecificConfig` bytes for the MP4 `esds` decoder-specific info.
- `priming_samples` (method) — Encoder delay: the first 1024 decoded samples are priming and should be skipped (MP4 edit
- `bandwidth` (method) — Audio bandwidth in Hz.
- `encode` (method) — Feed planar samples (±1.0 full scale); returns any complete access units. Missing channels are
- `flush` (method) — Encode the remaining input (zero-padded). Afterwards the decoded stream, minus
- `available` (method) — Absolute sample index one past the buffered input.
- `needed_for` (method) — Input needed (absolute end) before frame `t` can be encoded (window + transient look-ahead).
- `transient` (method) — Transient in the region covered by frame `t`'s short windows.
- `encode_frame` (method) — `last`: final frame of the stream — a CBR stream spends (or pads away) the whole reservoir so
- `write_fill` (function) — Write fill elements totalling at least `bits - 7` bits (at most `bits + 8`); returns bits written.
- `analyse` (method) — Analyse a spectrum: 1024 lines (long) or 8×128 (short).
- `new` (method) — `spec` is window-major (short windows at stride 128); `thr[g][sfb]` and the grouping come from
- `quantise` (function) — Quantise a slice at `sf`, returning the distortion; writes the (signed) values to `out` if given.
- `search_sf` (function) — Largest scalefactor whose distortion stays within `allowed`.
- `candidates` (function) — Candidate codebooks for a band whose largest magnitude is `m` (0 for all-zero bands).
- `quantise_channel` (function) — Quantise one channel at rate-distortion multiplier `lambda` and select sections.
- `write_ics` (function) — Write an `individual_channel_stream`; `write_info` is false inside a common-window CPE.
- `book` (function) — Spectrum codebook 1..=11.
- `decode_sf` (function) — Decode one scalefactor difference (`-60..=60`).
- `write_sf` (function) — Write one scalefactor difference (`-60..=60`).
- `sf_bits` (function) — Bits of one scalefactor difference.
- `decode_spectral` (function) — Decode one codeword of codebook `cb` (1..=11) into `out[..dim]`, including sign bits and escapes.
- `index_of` (function) — Codebook index of the (sign-stripped for unsigned books) values.
- `count_bits` (function) — Bits needed to code `vals` (a multiple of the codebook dimension) with codebook `cb` (1..=11).
- `write_spectral` (function) — Write `vals` with codebook `cb` (1..=11).
- `swb_offsets` (method) — Band offsets of one window.
- `num_swb` (method) — Number of bands for this window length (`num_swb`).
- `group_start` (method) — First window of group `g`.
- `dct4` (method) — DCT-IV: `out[k] = Σ u[n] cos(π/M (n+½)(k+½))`.
- `forward` (method) — Forward MDCT of `x` (length 2M, already windowed) into `out` (length M).
- `inverse` (method) — Inverse MDCT (unscaled): `y[n] = Σ X[k] cos(π/M (n + ½ + M/2)(k + ½))`, `y` has length 2M.
- `mdct_long` (function) — Cached transforms for 1024 and 128 lines.
- `window` (function) — Rising half (length N/2) of the window of the given shape; `long` selects N = 2048, else N = 256.
- `sample_rate_index` (function) — Map an arbitrary sample rate to its `samplingFrequencyIndex`, if it is one of the standard rates.
- `table_index_for_rate` (function) — The table index used for scalefactor-band tables when a non-standard rate is signalled explicitly
- `swb_offsets_long` (function) — Scalefactor band offsets (`swb_offset_long_window`, 1024-line frames); `len() == num_swb + 1`.
- `swb_offsets_short` (function) — Scalefactor band offsets for one short window (128 lines).
- `tns_max_bands` (function) — `TNS_MAX_BANDS` for AAC-LC (long, short).
- `tns_max_order` (function) — `TNS_MAX_ORDER` for AAC-LC.
- `pow43` (function) — `x^(4/3)` for the integer quantised magnitudes 0..=8191.
- `sf_gain` (function) — `2^(0.25 * (sf - 100))`, the dequantisation gain of scalefactor `sf`.
- `bit_count` (method) — Bits `write` would produce.
- `dequant_coef` (function) — Dequantise one reflection coefficient.
- `quant_coef` (function) — Quantise a reflection coefficient (inverse of [`dequant_coef`], nearest index).
- `parcor_to_lpc` (function) — Reflection coefficients → direct-form LPC `a[0..=order]` (`a[0] = 1`).
- `regions` (function) — Filter region `[start, end)` of every TNS filter of window `w`, in spectrum lines of that window.
- `apply_decoder` (function) — Decoder: apply the all-pole TNS synthesis filters to `spec` (1024 lines; short windows at 128 stride).
- `apply_encoder` (function) — Encoder: apply the all-zero TNS analysis filters (exact inverse of [`apply_decoder`]).
- `levinson` (function) — Levinson–Durbin on autocorrelation `r[0..=order]`: returns reflection coefficients and the
- `ffmpeg` (function) — ffmpeg (see `media_test_support::oracle`); `None` after printing `SKIPPED`.
- `sweep` (function) — Logarithmic sine sweep 40 Hz → 16 kHz.
- `speech` (function) — Speech-like: glottal pulse train (gliding pitch) through three resonant formant filters with a
- `chords` (function) — Music-like: a sequence of decaying harmonic chords.
- `clicks` (function) — Clicks: sharp impulses every 250 ms over a quiet low tone (transient test).
- `ffmpeg_decode` (function) — Decode with ffmpeg → planar f32 (ffmpeg's own channel order), plus stderr.
- `ffmpeg_encode` (function) — Encode with ffmpeg's AAC encoder to ADTS.
- `our_decode` (function) — Decode an ADTS file with our decoder.
- `snr` (function) — SNR in dB of `dec` against `refr`.
- `seg_snr` (function) — Segmental SNR (1024-sample segments above -50 dBFS, each clamped to [-10, 60] dB).
- `lowpass` (function) — Windowed-sinc (Blackman, 401 taps) low-pass at `fc` Hz, zero-phase (delay-compensated).
- `compare` (function) — Returns (max abs error, samples compared).
- `pns_matches_ffmpeg` (function) — PNS output is random by design, and ffmpeg's encoder does not emit it: build noise-substituted

**graph**

- `ath_db` (function) — Terhardt's threshold in quiet (dB SPL), capped at 40 dB so content near the band edge is not

_108 undocumented functions — see `modules/crates_audio-aac-codec.md`._

### `crates/audio-device-cpal` — 539 functions (86 documented)

_coreaudio on iOS looks a bit different from macOS. A lot of configuration needs to use
the AVAudioSession objc API which doesn't exist on macOS.

TODO:
- Use AVAudioSession to enumerate buffer size / sample rate / number of channels and set
buffer size._

**general**

- `open` (method) — Create `DeviceHandles` for `name` and try to open a handle for both
- `try_open` (method) — Get a mutable reference to the `Option` for a specific `stream_type`.
- `get_mut` (method) — Get a mutable reference to the `alsa::PCM` handle for a specific `stream_type`.
- `take` (method) — Take ownership of the `alsa::PCM` handle for a specific `stream_type`.
- `supported_input_configs` (method) — Gets the supported input configs.
- `supported_output_configs` (method) — Gets the supported output configs.
- `default_input_config` (method) — Returns the default input config
- `default_output_config` (method) — Returns the default output config
- `next` (method) — Load drivers and return device
- `process_input_callback` (function) — 1. Write from the ASIO buffer to the interleaved CPAL buffer.
- `process_output_callback` (function) — 1. Render the given callback to the given buffer of interleaved samples.
- `get_or_create_input_stream` (method) — Create a new CPAL Input Stream.
- `get_or_create_output_stream` (method) — Create a new CPAL Output Stream.
- `system_time_to_stream_instant` (function) — Asio retrieves system time via `timeGetTime` which returns the time in milliseconds.
- `frames_to_duration` (function) — Convert the given duration in frames at the given sample rate to a `std::time::Duration`.
- `check_config` (function) — Check whether or not the desired config is supported by the stream.
- `cast_slice_mut` (function) — Cast a byte slice into a mutable slice of desired type.
- `from_le` (function) — Helper function to convert from little endianness.
- `from_be` (function) — Helper function to convert from little endianness.
- `asio_channel_slice` (function) — Shorthand for retrieving the asio buffer slice associated with a channel.
- `asio_channel_slice_mut` (function) — Shorthand for retrieving the asio buffer slice associated with a channel.
- `build_output_stream_raw` (method) — Create an output stream.
- `add_disconnect_listener` (function) — Register the on-disconnect callback.
- `set_sample_rate` (function) — Attempt to set the device sample rate to the provided rate.
- `new` (method) — Attach the provided callback as a audio object property listener.
- `remove` (method) — Explicitly remove the property listener.
- `property_listener_handler_shim` (function) — Callback used to call user-provided closure as a property listener.
- `default_input_config` (method) — Returns the default input config
- `default_output_config` (method) — Returns the default output config
- `set_connect_automatically` (method) — Set whether the ports should automatically be connected to system
- `set_start_server_automatically` (method) — Set whether a JACK server should be automatically started if it isn't already.
- `is_available` (method) — JACK is available if
- `connect_to_system_outputs` (method) — Connect to the standard system outputs in jack, system:playback_1 and system:playback_2
- `connect_to_system_inputs` (method) — Connect to the standard system outputs in jack, system:capture_1 and system:capture_2
- `build_output_stream_raw` (method) — Create an output stream.
- `com_initialized` (function) — Ensures that COM is initialized in this thread.
- `ensure_future_audio_client` (method) — Ensures that `future_audio_client` contains a `Some` and returns a locked mutex to it.
- `build_audioclient` (method) — Returns an uninitialized `IAudioClient`.
- `get_audio_clock` (function) — Get the audio clock used to produce `StreamInstant`s.
- `stop_and_reset` (method) — Stop the WASAPI client and reset its pending stream buffer on the
- `frames_to_duration` (function) — Convert the given duration in frames at the given sample rate to a `std::time::Duration`.
- `stream_instant` (function) — Use the stream's `IAudioClock` to produce the current stream instant.
- `input_timestamp` (function) — Produce the input stream timestamp.
- `output_timestamp` (function) — Produce the output stream timestamp.
- `build_output_stream_raw` (method) — Create an output stream.
- `audio_context` (method) — Return the [`AudioContext`](https://developer.mozilla.org/docs/Web/API/AudioContext) used
- `duration_since` (method) — The amount of time elapsed from another instant to this one.
- `add` (method) — Returns the instant in time after the given duration has passed.
- `sub` (method) — Returns the instant in time one `duration` ago.
- `timestamp` (method) — The timestamp associated with the call to an input stream's data callback.
- `timestamp` (method) — The timestamp associated with the call to an output stream's data callback.
- `sample_format` (method) — The sample format of the internal audio data.
- `len` (method) — The full length of the buffer in samples.
- `bytes` (method) — The raw slice of memory representing the underlying audio data as a slice of bytes.
- `bytes_mut` (method) — The raw slice of memory representing the underlying audio data as a slice of bytes.
- `as_slice` (method) — Access the data as a slice of sample type `T`.
- `as_slice_mut` (method) — Access the data as a slice of sample type `T`.
- `with_sample_rate` (method) — Retrieve a [`SupportedStreamConfig`] with the given sample rate and buffer size.
- `try_with_sample_rate` (method) — Retrieve a [`SupportedStreamConfig`] with the given sample rate and buffer size.
- `with_max_sample_rate` (method) — Turns this [`SupportedStreamConfigRange`] into a [`SupportedStreamConfig`] corresponding to the maximum samples rate.
- `cmp_default_heuristics` (method) — A comparison function which compares two [`SupportedStreamConfigRange`]s in terms of their priority of
- `default_host` (function) — The default host for the current compilation target platform.
- `default_host` (function) — The default host for the current compilation target platform.
- `default_host` (function) — The default host for the current compilation target platform.
- `default_host` (function) — The default host for the current compilation target platform.
- `default_host` (function) — The default host for the current compilation target platform.
- `default_host` (function) — The default host for the current compilation target platform.
- `default_host` (function) — The default host for the current compilation target platform.
- `sample_size` (method) — Returns the size in bytes of a sample of this format.
- `is_available` (method) — Whether or not the host is available on the system.
- `devices` (method) — An iterator yielding all [`Device`](DeviceTrait)s currently available to the host on the system.
- `default_input_device` (method) — The default input audio device on the system.
- `default_output_device` (method) — The default output audio device on the system.
- `input_devices` (method) — An iterator yielding all `Device`s currently available to the system that support one or more
- `output_devices` (method) — An iterator yielding all `Device`s currently available to the system that support one or more
- `name` (method) — The human-readable name of the device.
- `supported_input_configs` (method) — An iterator yielding formats that are supported by the backend.
- `supported_output_configs` (method) — An iterator yielding output stream formats that are supported by the device.
- `default_input_config` (method) — The default input stream format for the device.
- `default_output_config` (method) — The default output stream format for the device.
- `build_input_stream` (method) — Create an input stream.
- `build_output_stream` (method) — Create an output stream.
- `build_input_stream_raw` (method) — Create a dynamically typed input stream.
- `build_output_stream_raw` (method) — Create a dynamically typed output stream.
- `play` (method) — Run the stream.
- `pause` (method) — Some devices support pausing the audio stream. This can be useful for saving energy in

_453 undocumented functions — see `modules/crates_audio-device-cpal.md`._

### `crates/audio-opus-codec` — 203 functions (77 documented)

_CELT layer decoder (RFC 6716 §4.3)._

**general**

- `decode_pulses` (function) — Decodes a PVQ codeword of `k` pulses in `n` dimensions; returns the sum of squares.
- `exp_rotation` (function) — Inverse spreading rotation (decoder direction).
- `sdiv` (function) — C-style truncating signed division.
- `quant_all_bands` (function) — Decodes all band shapes (`quant_all_bands`, decoder side).
- `anti_collapse` (function) — Anti-collapse noise injection (RFC 6716 §4.3.5).
- `denormalise_bands` (function) — Multiplies the normalised shapes by the band energies (`denormalise_bands`).
- `laplace_decode` (function) — Decodes a Laplace-distributed integer (`fs` = probability of 0 in Q15, `decay` in Q14).
- `unquant_coarse_energy` (function) — `unquant_coarse_energy`.
- `backward` (method) — Inverse transform of `n/2` coefficients read from `input` at `stride`.
- `imdct_matches_direct_formula` (function) — The folded output must equal the direct IMDCT formula folded by TDAC symmetry.
- `new` (method) — `sample_rate` is the output rate (48000, 24000, 16000, 12000 or 8000).
- `reset` (method) — `OPUS_RESET_STATE`.
- `decode` (method) — Decodes one CELT frame of `frame_size` samples (at the output rate) into interleaved `pcm`
- `synthesis` (method) — Denormalisation + IMDCT into the decode memory (`celt_synthesis`).
- `decode_lost` (method) — Packet-loss concealment: pitch-periodic extension for the first lost frames, then
- `comb_filter` (function) — Pitch post-filter (in place on `buf[off .. off + n]`, reading history before `off`).
- `get_pulses` (function) — Number of pulses represented by pseudo-pulse index `i`.
- `log2_frac` (function) — Conservative (rounded up) log2 of `val` with `frac` fractional bits.
- `pvq_v` (function) — PVQ codebook size V(N, K) as u128 (saturating far above 2^32).
- `init_caps` (method) — Per-band allocation caps for this frame (`init_caps`).
- `required_bits` (function) — Bits (1/2^frac units, rounded up) needed for each K in `0..=maxk` for dimension `n`.
- `compute_allocation` (function) — `clt_compute_allocation` (decoder side).
- `new` (method) — Creates a decoder producing `channels` (1 or 2) at `rate` (8/12/16/24/48 kHz).
- `final_range` (method) — Final range coder state of the last decoded frame (for conformance checks).
- `last_packet_duration` (method) — Duration (samples per channel) of the last decoded packet.
- `set_gain_q8` (method) — Sets the output gain in Q8 dB (as in the OpusHead header).
- `set_phase_inversion_disabled` (method) — Disables the 180-degree intensity-stereo phase inversion (RFC 8251 §10).
- `reset` (method) — `OPUS_RESET_STATE`.
- `decode_interleaved` (method) — Decodes a packet into interleaved samples appended to `out`. `None` conceals one lost
- `conceal` (method) — Conceals `n` samples (a multiple of 2.5 ms).
- `decode_fec` (method) — Decodes the in-band FEC (LBRR) of `packet` for the previous (lost) packet of `n` samples.
- `decode_frame` (method) — `opus_decode_frame`: decodes one frame (or conceals when `data` is `None`/≤1 byte).
- `simple` (method) — A family-0 configuration for plain mono/stereo streams (no header present).
- `parse` (method) — Parses an `OpusHead` packet (Ogg first packet, Matroska `CodecPrivate`).
- `from_dops` (method) — Parses the payload of an ISO-BMFF `dOps` box (Opus in MP4, big-endian fields).
- `to_bytes` (method) — Serialises as an `OpusHead` packet.
- `new` (method) — Creates a 48 kHz decoder from an `OpusHead` packet (Ogg / Matroska `CodecPrivate`).
- `simple` (method) — Creates a decoder for plain mono/stereo packets without a header.
- `from_head` (method) — Creates a decoder for a parsed header at `sample_rate` (8/12/16/24/48 kHz).
- `pre_skip` (method) — Pre-skip in samples at the output rate.
- `set_trim_pre_skip` (method) — When enabled, the first [`Self::pre_skip`] output samples are dropped.
- `set_phase_inversion_disabled` (method) — Disables intensity-stereo phase inversion (useful when downmixing; RFC 8251 section 10).
- `final_range` (method) — Final range coder state of the first stream (conformance testing).
- `decode` (method) — Decodes one packet (`None` = lost packet, concealed) into planar channels.
- `reframe` (function) — Rebuilds a regular (code 3 VBR) packet from a parsed self-delimited one.
- `celt_end_band` (method) — Number of CELT bands coded for this bandwidth.
- `frame_samples_48k` (method) — Samples per frame at 48 kHz.
- `frame_samples` (method) — Samples per frame at `rate`.
- `parse` (method) — Parses a packet (RFC 6716 section 3.2), enforcing requirements R1 to R7.
- `parse_self_delimited` (method) — Parses a self-delimited packet (RFC 6716 Appendix B, used for all but the last stream of
- `packet_samples_48k` (function) — Number of samples (at 48 kHz) in a packet, or an error for malformed framing.
- `ilog` (function) — Number of bits needed to represent `x` (0 for 0).
- `storage` (method) — Size of the buffer in bytes as seen by the decoder.
- `shrink_storage` (method) — Shrinks the buffer seen by the decoder (raw bits are then read from the new end).
- `decode` (method) — Returns the cumulative frequency of the next symbol for total `ft` (call [`Self::update`] next).
- `decode_bin` (method) — Like [`Self::decode`] with `ft = 1 << bits`.
- `update` (method) — Consumes the symbol with cumulative range `[fl, fh)` of total `ft`.
- `update_bin` (method) — Like [`Self::update`] for a symbol decoded with [`Self::decode_bin`].
- `bit_logp` (method) — Decodes a binary symbol whose probability of being 1 is `1/2^logp`.
- `icdf` (method) — Decodes a symbol with an "inverse CDF" table (`icdf[i] = ft - cdf[i+1]`, `ft = 1 << ftb`).
- `uint` (method) — Decodes a uniformly distributed integer in `[0, ft)` (`ft >= 2`).
- `bits` (method) — Reads `bits` raw bits (0..=25) from the end of the buffer.
- `skip_to_end` (method) — Advances the bit counter so that [`Self::tell`] reports `total` (CELT silence frames).
- `tell` (method) — Number of bits consumed so far (rounded up).
- `tell_frac` (method) — Number of 1/8 bits consumed so far (rounded up).
- `done` (method) — Finalises and returns a buffer of exactly `size` bytes.
- `inverse32_varq` (function) — `silk_INVERSE32_varQ`: approximation of `(1 << q_res) / b32`.
- `div32_varq` (function) — `silk_DIV32_varQ`: approximation of `(a32 << q_res) / b32`.
- `nlsf_decode` (function) — Decodes the stage-1/stage-2 indices into stabilised NLSFs (Q15).
- `bwexpander` (function) — `silk_bwexpander` on Q12 coefficients (16-bit).
- `nlsf2a` (function) — Converts NLSFs (Q15) to stable Q12 LPC coefficients (`silk_NLSF2A`).
- `conceal` (method) — Basic concealment: pitch-periodic repetition for voiced history, otherwise LPC-shaped
- `decode` (method) — Decodes one SILK frame (10 or 20 ms) into interleaved `out` at the API rate.
- `design_fractional` (function) — Least-squares fractional-delay interpolator: taps at offsets `-past+1 ..= future` (in input
- `process` (method) — Resamples `input` (16-bit scale) and appends the output samples.
- `icdf` (function) — Converts a PDF (summing to 256) into an inverse CDF (`256 - cdf[i+1]`).

**numerics**

- `gain_linear` (method) — Linear output gain factor.

_126 undocumented functions — see `modules/crates_audio-opus-codec.md`._

### `crates/audio-timebase` — 111 functions (50 documented)

_Audio timebase, synchronization, metric and SMPTE conversions.

Provides deterministic conversions between musical time (bars, beats, ticks at PPQ = 960),
real elapsed seconds, raw sample indices across sample rates (8 kHz to 768 kHz),
drop-frame and non-drop-frame SMPTE timecodes, 35mm film Feet+Frames, and dynamic tempo maps.

Grounded in international human rights instruments (UDHR Articles 19, 27; ICESCR Article 15)
and Informatics Fiduciary duties ensuring lossless temporal synchronization and moral attribution._

**general**

- `ticks` (method) — Ticks in a straight note of this value in 4/4.
- `step_samples` (method) — Step size in samples at position `at`.
- `snap` (method) — Snap `pos` to the nearest grid line.
- `line_at_or_before` (method) — The grid line at or immediately before `pos`.
- `next_line` (method) — The first grid line strictly after `line`.
- `lines` (method) — List all grid lines within `[start, end)`, capped at `max` entries.
- `to_samples` (function) — Round a float sample count to `i64`, mapping NaN to 0 and saturating infinities.
- `seconds` (method) — Convert samples to real seconds.
- `samples` (method) — Convert real seconds to samples, rounded to nearest and saturated.
- `ticks_per_beat` (method) — Number of ticks in one beat under this meter.
- `ticks_per_bar` (method) — Number of ticks in a complete bar under this meter.
- `set_tempo` (method) — Insert or update the tempo at `tick`.
- `remove_tempo` (method) — Remove a tempo event (the initial event at tick 0 is pinned).
- `set_meter` (method) — Insert or update the meter at `tick` (snapped to the bar line at or before it).
- `remove_meter` (method) — Remove a meter event (the initial event at tick 0 is pinned).
- `tempo_at_tick` (method) — Active tempo at `tick`.
- `meter_at_tick` (method) — Active meter at `tick`.
- `tick_to_samples` (method) — Convert ticks to samples.
- `samples_to_ticks_f` (method) — Convert samples to fractional ticks.
- `samples_to_ticks` (method) — Convert samples to integer ticks.
- `bar_start_tick` (method) — Starting tick of 1-based `bar`.
- `bar_beat_at_tick` (method) — Musical `BarBeat` position at `tick`.
- `tick_at_bar_beat` (method) — Musical `BarBeat` to absolute `tick`.
- `bar_beat_at` (method) — Musical `BarBeat` at sample index `s`.
- `samples_at_bar_beat` (method) — Sample index at musical `BarBeat`.
- `scale_tempos` (method) — Scale all tempos by a constant ratio.
- `rational` (method) — Exact rational frame rate (numerator, denominator).
- `nominal` (method) — Nominal frames per second integer base.
- `is_drop` (method) — Whether this is a drop-frame SMPTE timecode rate.
- `label` (method) — Short human-readable display label.
- `frames_at` (method) — Total whole frames at a sample position (floored).
- `samples_at_frame` (method) — Sample position at the beginning of frame `f`.
- `samples_per_frame` (method) — Samples per frame (fractional).
- `from_frames` (method) — Compute timecode label for an absolute frame count.
- `to_frames` (method) — Absolute frame count corresponding to this timecode label.
- `from_samples` (method) — Derive timecode label from sample position.
- `to_samples` (method) — Sample index at the start of this timecode.
- `format` (method) — Format as standard `HH:MM:SS:FF` or drop-frame `HH:MM:SS;FF`.
- `parse` (method) — Parse timecode string (`HH:MM:SS:FF`, with `:` / `;` / `.` separators).
- `from_samples` (method) — Derive FeetFrames from raw audio samples.
- `to_total_frames` (method) — Total frames represented by this FeetFrames value.
- `to_samples` (method) — Convert FeetFrames to audio samples.
- `format` (method) — Format as standard `FEET+FRAMES` (e.g. `1+08`).
- `parse` (method) — Parse `FEET+FRAMES` format string.
- `feet_frames` (function) — Compatibility function returning raw `(feet, frames)` tuple for 35mm film.
- `from_samples` (method) — Calculate all multi-timebase coordinates from raw audio samples.
- `format` (method) — Format this position according to the specified `TimeFormat`.
- `format_position` (function) — Format an absolute sample position into a string.
- `format_length` (function) — Format a duration or length starting at `start`.
- `parse_position` (function) — Parse a user-entered position string into samples.

_61 undocumented functions — see `modules/crates_audio-timebase.md`._

### `crates/biosphere-authoring-forge` — 266 functions (159 documented)

_# `biosphere-authoring-forge`

Unified cross-kingdom (**Flora, Fauna, Funga, Slime Molds, Lichens**) and multi-physics
(**Water, Sky/Solar, 3D Wind Pressure FSI, Hydrometeors/Cryosphere, Sub-Surface Pedology/Thixotropy,
Australian Pyro-Botany, Bio-Acoustics, Capillary Surface Tension, Atmospheric Electricity/Aeolian,
Ecological Persistence, and Quantum/Bio-Optical Horizons**) authoring and simulation domain engine
for **Webizen AI Synth**, **Poet**, and **Ecopunk**.

## 21 Zero-Heap Domain Modules (`#![forbid(unsafe_code)]`)

### Core & First-Wave Biosphere Modules (11 Modules)
1. [`arthropod`] — Zero-heap 6–16 leg arthropod gaits, exoskeleton joint limits, and 64-byte (`16 × f32`)
physical-metre `Q42EMF64` cuticle thin-film interference & Bouligand circular polarization synthesis.
2. [`ik_contact`] — Analytical two-bone Law-of-Cosines terrain foot-contact IK and coupled batch multi-leg solver.
3. [`skeletal_admission`] — `SKL1` & `SKL2 (0x0304)` 6-DoF Projective Geometric Algebra (`Cl(3,0,1)`) bone motors,
barycentric UV tendon entheses, polyaxial retinacular pulleys, and non-identity vertex lineage weight remapping.
4. [`botanical_junction`] — Arbitrary-$N$ organ 3D space colonization, Da Vinci pipe-model radii, multi-branch
SDF collar welding with split-UV seam pairs, and Discrete Differential Geometry (`DDG`) smooth vertex normals.
5. [`containers_10d_m64`] — Holographic 10D v2 (`HOLO 0x0306`) checked section editing and millimetre-exact
`M64 v3` (`GRM3`) terrain brush elevation strokes with the `0.0005 m` half-millimetre narrowing guard.
6. [`funga_mycelium`] — 3D hyphal foraging & lateral anastomosis networks ($b_1 > 0$ Betti loops), negative-gravitropic
fruiting-body morphogenesis, Turing-bifurcating hymenophore gills (`lamellae`), Buller's drop spore plumes,
525 nm bioluminescent `Q42EMF64` cells, and enzymatic wood-decay modulus softening.
7. [`hydrometeor_cryosphere`] — Marshall–Palmer rain DSD & impact impulses, fog LWC/Koschmieder visibility &
occult fog-drip harvesting, Nakaya snow crystal habit & slope accumulation, radiative hoar frost vs. windward
supercooled rime icing, conformal glaze ice + stalactitic icicles, black-ice friction collapse, and Stefan lake ice.
8. [`wind_pressure_fsi`] — 3D orographic ridge speed-up & lee recirculation eddy field, dynamic pressure tensor
$q = \frac{1}{2}\rho U^2$ & surface $C_p$, 3D canopy wake shelter cones, 4-level hierarchical tree Vogel crown
streamlining & abscission, Kelvin–Helmholtz `honami` meadow waves, and fauna wind-lean / arthropod wind-crouch reflex.
9. [`hydro_surface_coupling`] — 2D Saint-Venant / Manning shallow-water velocity, Froude supercritical rapids,
obstacle bow wakes, Karman vortex streets, hydrodynamic drag/buoyancy, and Washburn porous capillary wetting
with Lekner–Dorf internal-reflection optical darkening hysteresis.
10. [`sky_microclimate`] — 6-band Rayleigh/Mie/Ozone spectral sky dome with Stokes `[Q,U,V]` arthropod sky-compass
polarization for `Q42EMF64`, Beer–Lambert canopy light extinction, Penman–Monteith evaporative cooling, and
diurnal anabatic/katabatic cold-air drainage & valley frost-hollow pooling.
11. [`fauna_flora_extensions`] — Tetrapod, bipedal saltatorial (macropod), undulatory, and avian CPG gaits,
isochoric volume-preserving muscle belly bulging along `SKL2` entheses, pelage/plumage wet-clumping/piloerection/frost,
and subterranean root anchorage, fluted buttress flare, and geodesic bryophyte/lichen/epiphyte colonization.

### Second-Wave Multi-Physics & Cross-Kingdom Gap-Audit Horizons (10 Modules, 40 Exact `#[repr(C)]` PODs)
12. [`pedology_thixotropy`] (**Vector 1**) — Coussot thixotropic mud rheology, cyclic liquefaction, cavitation-bounded
fauna IK suction mire pullout forces, Bishop–van Genuchten desiccation mud-cracking ($90^\circ$ T- to $120^\circ$ Y-junctions),
Konrad–Morgenstern frost heave, and wombat/woylie/magnetic-termite bioturbation.
13. [`pyro_botany`] (**Vector 2**) — Australian bushfire bark thermal insulation & charring recession, Van Wagner
crown scorch height vs. active crown combustion, *Banksia*/*Hakea* serotinous follicle dehiscence, deep
epicormic "fuzzy tree" & lignotuber resprouting, Modified Byram pyrocumulus (`pyroCu`) blow-up, and DeBano hydrophobic ash.
14. [`bio_acoustics`] (**Vector 3**) — *Casuarina*/pine Aeolian needle Strouhal whistling vs. broadleaf rustle,
raindrop underwater bubble Minnaert resonance, cicada 4-rib tymbal buckling, Orthoptera stridulation,
anuran vocal-sac impedance matching, and nighttime inversion acoustic ducting vs. daytime lapse shadow zones.
15. [`botanical_morph_hydraulics`] (**Vector 4**) — Vogel golden-angle spiral phyllotaxis, fern circinate vernation
uncoiling, Pammenter–Vander Willigen ($P_{50}$) xylem cavitation & VPD leaf-wilting tensors, osmotic pulvinus
motors (*Mimosa* thigmonasty / nyctinasty), 6-band PROSPECT-MP leaf senescence & 700 nm red-edge shift, and bark rhytidome peeling.
16. [`capillary_intertidal`] (**Vector 5**) — Gerridae water-strider meniscus support & dipolar vortex thrust,
Lotus Cassie–Baxter superhydrophobicity & splash crowns/Worthington jets, viscid spider silk Plateau–Rayleigh
beading & electrostatic capture, intertidal *Avicennia* pneumatophores & Langmuir windrows, and shear-triggered
dinoflagellate bioluminescent wakes.
17. [`atmo_electricity_aeolian`] (**Vector 6**) — Atmospheric electric fields, Peek's law corona inception,
spider electrostatic dragline ballooning, bumblebee floral electro-reception, Shao–Lu aeolian sand saltation
& migrating impact ripples, Rankine dust devils, Edlén–Stull mirages, and 6-band rainbows & $22^\circ$ ice halos.
18. [`fauna_physio_sensory`] (**Vector 7**) — Allometric mammalian/avian/insect DGC respiration cycles &
Clausius–Clapeyron cold-air breath condensation plumes, vascular counter-current heat exchange & Band-5 LWIR
radiators (macropod saliva-licked forearms, bilby ears), Cosserat muscular hydrostats, gecko Kendall dry-vdW
peel & tree-frog capillary toe pads, and `L6` Cry4 quantum radical-pair magnetoreception, platypus electro-sense & pit-viper IR.
19. [`funga_slime_lichen`] (**Vector 8**) — Tero–Alim *Physarum polycephalum* peristaltic tube network optimization,
*Cyathus* splash-cup peridiole ballistics & funicular tetherball stem wrapping, Gray–Scott fairy rings,
Seminara edge-limited lichen growth & oxalic acid rock etching, stinkhorn VOC fly recruitment, and *Coprinus* deliquescence.
20. [`ecological_persistence`] (**Vector 9**) — Cole elasto-plastic vegetation trampling & `.m64` game-trail compaction,
Couvreur epizoochory burr dispersal & pelage mud/snow loading, Australian bloodwood kino resin exudation,
and larval IAA/cytokinin gall & green-island morphogenesis.
21. [`biosphere_horizons`] (**Vector 10**) — Timoshenko–Reyssat hygromorph bilayer actuation (cones, *Banksia* separators,
self-burying awns), Guenther MEGAN *Eucalyptus* BVOC blue-haze SOA, underwater CDOM tannin blackwater absorption
& chromatic Snell's Window, Brewster-angle aquatic insect polarotaxis & Krisciunas–Schaefer nocturnal sky/airglow,
wet beach-sand Reynolds dilatancy footprint halos, wildfire/frost rock spalling, and plant bio-electrical AP/VP + albatross dynamic soaring._

**3d**

- `evaluate_emf_spectral_cell` (method) — Synthesizes a physical-metre EMF v4 (`CuticleEmfSpectralCell`) optical sample at a 3D surface point `pos_m`
- `eval_atmo_optics_wavefront` (function) — Evaluates Edlén–Stull mirage ray curvature and 4-band chromatic rainbow & $22^\circ$ ice halo radii.
- `eval_acoustic_refraction_loss_db` (function) — Zero-heap curved-ray atmospheric attenuation, nighttime inversion ducting & forest scattering evaluator (20 Hz).
- `evaluate_botanical_growth` (function) — Evaluates 3D space colonization, Da Vinci pipe-model cross-sectional radii ($r^n = \sum r_i^n$),
- `unpack_normal` (method) — Unpacks the quantized surface normal vector as `[f32; 3]`.
- `pack_normal` (method) — Quantizes and stores a surface normal vector `[f32; 3]`.
- `sample_elevation_and_material` (method) — Evaluates smooth corridor elevation, surface normal, and material at `(wx_m, wz_m)`.
- `synthesize_bioluminescent_emf_v4_cell` (method) — Synthesizes a 64-byte (`16 × f32`) `Q42EMF64` spectral cell for fungal bioluminescence
- `evaluate_hydrometeor_cryosphere_effects_zero_heap` (function) — Evaluates all hydrometeor (rain, fog, snow) and cryosphere (hoar frost, rime, glaze ice, icicles,
- `from_view_proj` (method) — Extracts normalized Gribb–Hartmann frustum planes from a column-major 4x4 `view_proj` matrix
- `intersects_sphere` (method) — Tests whether a world-space bounding sphere intersects or lies inside the frustum.
- `cull_frustum_and_distance` (method) — Performs frustum and distance culling with LOD selection across all `INST` records.
- `synthesize_biome_pbr_maps` (function) — Synthesizes deterministic normal, roughness, albedo, and 6-band EMF reflectance tile buffers
- `remap_skin_weights_by_lineage_zero_heap` (function) — Remaps skin weights across non-identity vertex lineage (e.g. after UV-atlas seam splitting)
- `evaluate_topographic_microclimate_zero_heap` (function) — Evaluates topographic solar insolation, Beer–Lambert canopy light extinction ($I = I_0 e^{-k \cdot \text{LAI}}$),

**general**

- `leg_count` (method) — Number of articulating walking appendages for this body plan.
- `enforce_limit` (method) — Enforces joint rotation limits, clamping or failing closed on NaN / invalid range.
- `clamp_limit` (method) — Clamps an angle within the permitted joint limits.
- `evaluate_arthropod_gait_zero_heap` (function) — Evaluates multi-leg phase-coupled gait stepping with zero heap allocations.
- `validate` (method) — Validates physical plausibility of optical cuticle properties.
- `evaluate_thin_film_reflectance` (method) — Evaluates thin-film interference reflectance $R \in [0.0, 1.0]$ at a specific wavelength.
- `evaluate_iridescence_rgb` (method) — Evaluates RGB spectral iridescence `[R, G, B]` at wavelengths `[650nm, 532nm, 460nm]`.
- `synthesize_cuticle_emf_field_zero_heap` (function) — Zero-heap batch evaluator that populates a slice of [`CuticleEmfSpectralCell`] across a 3D physical-metre grid.
- `eval_atmo_electro_field_cell` (function) — Evaluates Peek's law corona inception, spider electrostatic ballooning lift, and bee floral bias.
- `step_aeolian_saltation_field` (function) — Zero-heap Shao–Lu aeolian saltation flux & `.m64` (`GRM3`) ripple evolution stepper (20 Hz).
- `step_bio_acoustic_emitters` (function) — Zero-heap bio-acoustic & aeroacoustic oscillator stepper (64 Hz).
- `step_hygromorph_bilayers` (function) — Zero-heap Timoshenko–Reyssat hygromorph bilayer curvature & Washburn imbibition stepper (20 Hz).
- `step_eucalypt_bvoc_blue_haze` (function) — Zero-heap Guenther MEGAN *Eucalyptus* BVOC & Blue-Haze optical depth stepper (20 Hz).
- `eval_underwater_cdom_and_snell_window` (function) — Zero-heap underwater CDOM tannin blackwater 6-band absorption & chromatic Snell's Window evaluator.
- `eval_brewster_polarization_and_nocturnal_sky` (function) — Zero-heap Brewster-angle Fresnel polarization & Krisciunas–Schaefer nocturnal sky radiance evaluator.
- `step_wet_sand_dilatancy` (function) — Zero-heap wet beach sand Reynolds dilatancy footprint halo & bearing boost stepper (64 Hz).
- `compute_pipe_model_radii_zero_heap` (function) — Computes Da Vinci pipe-model radii ($r_{\text{parent}}^n = \sum r_{\text{child}}^n$) bottom-up in zero heap.
- `weld_multi_junction` (function) — Welds `1..=12` child branches onto a parent trunk/branch collar with SDF fillet blending,
- `evaluate_vogel_phyllotaxis_and_vernation_zero_heap` (function) — Populates Vogel golden-angle spiral phyllotaxis primordia and evaluates fern circinate vernation curvature.
- `step_xylem_cavitation_and_wilt` (function) — Zero-heap Pammenter–Vander Willigen xylem cavitation ($P_{50}$) & VPD leaf-wilting tensor update (20 Hz).
- `step_dinoflagellate_bioluminescence` (function) — Zero-heap dinoflagellate wake shear-stress kinetics into `Q42EMF64` Band 1 (`Blue`, 64 Hz).
- `inspect_holographic_10d_v2` (function) — Inspects a `.10d` v2 container without blocking Holographic 10D v2 (`HOLO 0x0306`), `SDFB`, `SKL2`,
- `replace_10d_section_preserving_holo_v2` (function) — Replaces a section's payload of identical length inside a `.10d` v2 container while preserving
- `apply_to_millimetre_grid_zero_heap` (method) — Evaluates the brush stroke directly onto an integer-millimetre elevation grid (`elevations_mm`),
- `crc32c_castagnoli` (function) — Castagnoli reflected CRC-32C (`poly = 0x82F6_3B78`, init `0xFFFF_FFFF`, final XOR `0xFFFF_FFFF`).
- `crc32c_castagnoli_update` (function) — Incremental Castagnoli CRC-32C state update (unfinalized state).
- `to_le_bytes` (method) — Serializes this 64-byte header into canonical little-endian bytes.
- `from_le_bytes` (method) — Safely decodes a 64-byte little-endian buffer into an [`E64Header`].
- `compute_crc32c` (method) — Computes the Castagnoli CRC-32C covering bytes `0x00..0x38` and `0x3C..0x40`.
- `update_crc` (method) — Recomputes and stores `header_crc32c`.
- `validate` (method) — Validates magic, version, header size, finite bounds, and CRC-32C checksum.
- `to_le_bytes` (method) — Serializes this 64-byte holographic record into canonical little-endian bytes.
- `from_le_bytes` (method) — Safely decodes a 64-byte little-endian buffer into an [`E64HoloRecord`].
- `to_le_bytes` (method) — Serializes this 64-byte LUT record into canonical little-endian bytes.
- `from_le_bytes` (method) — Safely decodes a 64-byte little-endian buffer into an [`E64LutEntry`].
- `compute_crc32c` (method) — Computes CRC-32C over bytes `0..60`.
- `update_crc` (method) — Updates `entry_crc32c` with the computed CRC-32C.
- `validate` (method) — Validates porosity bounds and CRC-32C checksum.
- `to_le_bytes` (method) — Serializes this 64-byte point record into canonical little-endian bytes.
- `from_le_bytes` (method) — Safely decodes a 64-byte little-endian buffer into an [`E64PointRecord`].
- `to_le_bytes` (method) — Serializes this 64-byte chunk directory entry into canonical little-endian bytes.
- `from_le_bytes` (method) — Safely decodes a 64-byte little-endian buffer into an [`E64ChunkDirectoryEntry`].
- `compute_crc32c` (method) — Computes CRC-32C over bytes `0..60`.
- `update_crc` (method) — Updates `entry_crc32c`.
- `validate` (method) — Validates the entry CRC-32C checksum.
- `xy_to_hilbert` (function) — Converts 2D chunk grid coordinates `(x, y)` to a 1D Hilbert index of `order` bits per axis (`1..=31`).
- `hilbert_to_xy` (function) — Converts a 1D Hilbert index `d` back to 2D grid coordinates `(x, y)` for `order` in `1..=31`.
- `tire_friction` (method) — Friction coefficient against rubber tires.
- `rolling_resistance` (method) — Rolling resistance coefficient.
- `infer_from_lithology` (method) — Infers surface material from a lithology / biome descriptor string.
- `standard_stratigraphy` (method) — Constructs a 6-layer profile around a dominant surface horizon.
- `surface` (method) — Returns the surface epipedon layer (`0-5 cm`).
- `validate` (method) — Validates site coordinates, elevation bounds, rainfall, and non-empty labels.
- `nominal_elevation_m` (method) — Nominal mid-point elevation in metres.
- `from_sites` (method) — Constructs a corridor world from caller-supplied [`StudySiteDescriptor`] records.
- `from_sites_json` (method) — Parses UTF-8 JSON (array of [`StudySiteDescriptor`] or `{"sites": [...]}`) into a world.
- `assign_lod_with_hysteresis` (method) — Evaluates LOD assignment with hysteresis promotion/demotion thresholds.
- `chunk_coord_to_hilbert` (method) — Maps signed chunk grid coordinates to 2D Hilbert index using a biased grid offset.
- `hilbert_to_chunk_coord` (method) — Maps a 2D Hilbert index back to signed chunk grid coordinates `[cx, cz]`.
- `update_active_resident_ring` (method) — Updates `active_resident_ring` around `(observer_x_m, observer_z_m)` with hysteresis LODs.
- `locate_nearest_site` (method) — Finds the nearest study site and Euclidean distance in metres.
- `new` (method) — Creates a specimen loupe dissection session for `taxon_slug` with caller-supplied organs.
- `set_organ_peel` (method) — Applies an anatomical peel offset `[0.0, 1.0]` to an organ part.
- `toggle_organ_visibility` (method) — Toggles visibility of a named organ layer.
- `set_scale` (method) — Switches biological magnification scale (`1..=5`) and updates default layer visibility.
- `new` (method) — Initializes an exploration session at the first site of `world`.
- `step_tick` (method) — Advances the exploration session by `dt_s` seconds and refreshes the resident Hilbert ring.
- `step_vegetation_trampling` (function) — Zero-heap Cole elasto-plastic trampling & `.m64` (`GRM3`) game-trail compaction stepper (20 Hz).
- `step_pelage_debris_and_epizoochory` (function) — Zero-heap Couvreur epizoochory burr dispersal & pelage mud/snow loading stepper (20 Hz).
- `step_plant_wound_kino_and_galls` (function) — Steps Australian bloodwood kino Bingham-film resin exudation & larval IAA/CK gall morphogenesis (20 Hz).
- `evaluate_fauna_cpg_locomotion_zero_heap` (function) — Evaluates zero-heap Central Pattern Generator (`CPG`) kinematics for tetrapods, saltatorial
- `evaluate_undulatory_spine_curvature` (function) — Evaluates serpentine / carangiform lateral spine curvature $\kappa(s, t)$ (in $\text{m}^{-1}$)
- `evaluate_pelage_plumage_hydro_thermal_response` (function) — Evaluates mammalian pelage (fur) or avian plumage response to wetting, cold piloerection,
- `evaluate_root_buttress_and_epiphyte_ecology` (function) — Evaluates Da Vinci root collar accumulation, fluted windward/tension buttress flare at azimuth
- `step_fauna_respiration` (function) — Zero-heap allometric respiration cycle & Clausius–Clapeyron breath condensation stepper (64 Hz).
- `step_vascular_thermoregulation_lwir` (function) — Evaluates vascular thermoregulation, counter-current exchange, macropod forearm saliva cooling,
- `eval_bio_adhesive_pad_capacity` (function) — Zero-heap gecko Kendall peel / tree-frog wet-pad adhesion evaluator for `ik_contact.rs` (64 Hz).
- `eval_quantum_and_emf_receptors` (function) — Zero-heap `L6` Cry4 quantum radical-pair magnetoreception, platypus/shark electro-sense & pit-viper IR evaluator (20 Hz).
- `ghost_fungus_omphalotus` (method) — Preset for the Australian Ghost Fungus (*Omphalotus nidiformis*): pleurotoid fan/funnel
- `evaluate_gravitropic_stipe_frame` (method) — Evaluates the negative-gravitropic stipe centerline `[x, y, z]` and tangent at normalized
- `evaluate_turing_lamellae_at` (method) — Evaluates Turing-bifurcating gill (`lamellae`) count and surface relief at radial distance
- `step_splash_cup_peridioles` (function) — Steps *Cyathus* splash-cup raindrop ballistic ejection and funicular hapteron tetherball wrapping around stems (64 Hz).
- `step_fairy_ring_and_lichen_grid` (function) — Zero-heap 2D Gray–Scott fairy-ring PDE, Seminara lichen weathering & *Coprinus* deliquescence stepper (20 Hz).
- `parameters` (method) — Returns `(capillary_absorption_rate, drying_rate, max_albedo_darkening_fraction, max_capillary_rise_m)`.
- `evaluate_shallow_water_obstacle_interaction_zero_heap` (function) — Evaluates 2D Saint-Venant / Manning shallow-water channel flow and its hydrodynamic wake,
- `evaluate_washburn_porous_wetting_and_optics` (function) — Steps Washburn porous capillary wetting & evaporative drying hysteresis, and computes the
- `step_desiccation_fracture_network` (function) — Zero-heap desiccation crack aperture & $90^\circ$ T-to-$120^\circ$ Y-junction relaxation stepper (20 Hz).
- `step_pyro_botany_stems` (function) — Zero-heap pyro-botanical stem heating, Van Wagner scorch/crown check & epicormic update (20 Hz).
- `step_serotinous_follicles` (function) — Zero-heap serotinous *Banksia*/*Hakea* follicle thermal rupture & post-fire hygroscopic seed release stepper (20 Hz).
- `evaluate_pyrocumulus_column_zero_heap` (function) — Evaluates Modified Byram convective number $N_c$, pyrocumulus (`pyroCu`) LCL blow-up, and DeBano hydrophobic ash.
- `from_translation_axis_angle` (method) — Builds a 6-DoF transform from translation, unit rotation axis, and angle in radians.
- `max_scale` (method) — Maximum scalar scale factor across X/Y/Z axes for conservative sphere bounds.
- `register_archetype` (method) — Registers a Mode-A archetype (`AREF`), rejecting duplicate `archetype_id` or invalid bounds.
- `spawn_instance` (method) — Spawns a 6-DoF transform instance (`INST`) bound to a registered `AREF` archetype.
- `set_physiological_override` (method) — Attaches or replaces a physiological override (`IOVR`) for an existing instance.
- `manifest_sha256_digest` (method) — Computes a deterministic SHA-256 manifest digest across `AREF`, `INST`, and `IOVR` tables.
- `manifest_sha256_hex` (method) — Returns the hex-encoded SHA-256 manifest digest.
- `emit_sonic_token` (function) — Emits a packed 64-bit sonic telemetry token compatible with `.q42` acoustic rings.
- `new` (method) — Creates an empty soundscape for `sector_slug`.
- `add_emitter` (method) — Registers an acoustic stem emitter.
- `guild_activity_weight` (method) — Computes diurnal/wind/rain/canopy-cover modulation factor for a given guild.
- `check_band_occupancy_collisions` (method) — Detects frequency-band masking collisions among spatially overlapping bioacoustic emitters
- `suggest_non_colliding_freq_hz` (method) — Suggests the nearest uncolliding center frequency near `desired_hz` for `bandwidth_hz`.
- `listener_right` (method) — Computes listener right axis from `listener_forward` and world up `[0, 1, 0]`.
- `mix_spatial_stems` (method) — Synthesizes and mixes spatialized stereo stems into `out_l` and `out_r`.
- `emit_tokens_for_active_stems` (method) — Emits [`SonicTokenPacket`] events for all currently audible spatial stems.
- `new` (method) — Creates a governed chunk streamer with explicit fuel and byte budgets.
- `classify_tier` (method) — Classifies an entry key/kind into its progressive hydration priority tier.
- `enqueue_chunk` (method) — Enqueues a chunk/entry and sorts the schedule strictly by `(tier, offset)`.
- `dispatch_in_flight` (method) — Transitions the next up to `max_tasks` queued entries into `InFlight` within fuel/byte budgets.
- `admit_chunk_bytes` (method) — Verifies arrived payload bytes for `key` against length and SHA-256, updating resident state.
- `step_hydration_frame` (method) — Convenience frame step: dispatches up to `max_tasks` queued entries and admits matching payloads.
- `state_counts` (method) — Returns counts of `(queued, in_flight, verified_resident, failed_integrity)`.
- `enforce_rotation` (method) — Enforces joint rotation limits across flexion/extension, abduction, and twist axes.
- `validate` (method) — Validates that the rotor part has unit norm and satisfies the Study condition $s e_{0123} + e_{23} e_{01} + e_{31} e_{02} + e_{12} e_{03} \approx 0$.
- `validate_hierarchy` (method) — Validates bone parent pointers, rejecting cycles, self-references, and out-of-range indices.
- `validate_skin_weights` (function) — Validates that all skin weights are non-negative, finite, indexed within bounds,
- `normalize_skin_weights_checked` (function) — Normalizes 4-joint skin weights, failing closed on zero weights, NaNs, or out-of-range indices.
- `evaluate_spectral_sky_dome_and_polarization_zero_heap` (function) — Evaluates the 6-band spectral sky radiance, Rayleigh polarization pattern (including UV sky-compass
- `parse_flora_catalog_json` (function) — Parses a UTF-8 JSON array or `{"taxa": [...]}` / `{"species": [...]}` / `{"entries": [...]}` flora manifest.
- `parse_fauna_catalog_json` (function) — Parses a UTF-8 JSON array or `{"taxa": [...]}` / `{"species": [...]}` / `{"entries": [...]}` fauna manifest.
- `compile_flora_catalog_manifest` (function) — Validates and compiles a caller-supplied flora slice into biophysical + `Q42EMF64` profiles.
- `compile_fauna_catalog_manifest` (function) — Validates and compiles a caller-supplied fauna slice into biomechanical & allometric profiles.
- `build_default_review_checklist` (function) — Builds an initial unaccepted [`SpeciesAuthoredReviewChecklist`] bound to a compiled profile.
- `verify_species_authored_review` (function) — Verifies a [`SpeciesAuthoredReviewChecklist`] against its [`TaxonBiophysicalProfile`] fail-closed.
- `evaluate_hierarchical_flora_wind_response` (function) — Evaluates 4-level hierarchical tree aeroelasticity (trunk/bough bend, Vogel crown streamlining
- `evaluate_honami_meadow_wave_at` (function) — Evaluates coherent Kelvin–Helmholtz `honami` travelling wave deflection `[dx, dz]` and stalk

**graph**

- `eval_prospect_leaf_emf_bands` (function) — Zero-heap 6-band PROSPECT leaf reflectance/transmittance & Red-Edge Inflection Point (`REIP`) synthesizer for `Q42EMF64`.
- `step_mycelium_foraging_and_anastomosis_zero_heap` (function) — Zero-heap 3D hyphal foraging, apical branching, and lateral anastomosis solver.
- `step_physarum_network` (function) — Zero-heap Tero–Alim *Physarum* Poiseuille network solver (20 Hz, caller-allocated pressure scratch).
- `new` (method) — Creates an empty sector scene graph for `sector_slug`.

**numerics**

- `solve_terrain_foot_contact_zero_heap` (function) — Solves zero-heap terrain-conforming foot-contact inverse kinematics.
- `solve_arthropod_terrain_ik_batch_zero_heap` (function) — Zero-heap coupled arthropod gait + terrain foot-contact IK solver across all appendages (`6..=16` legs).

**physics**

- `sample_dust_devil_wind_and_dp` (function) — Zero-heap Rankine dust-devil velocity & cyclostrophic pressure perturbation query (64 Hz).
- `step_water_strider_meniscus` (function) — Zero-heap Gerridae water-strider meniscus support & dipolar vortex propulsion stepper (64 Hz).
- `evaluate_isochoric_muscle_belly_deformation` (function) — Evaluates volume-preserving ($\det \mathbf{F} = \lambda_1 \lambda_2 \lambda_3 = 1$) muscle belly
- `evaluate_spore_plume_concentration` (method) — Evaluates ballistic Buller's drop basidiospore discharge range, Stokes terminal settling
- `evaluate_fungal_wood_decay_modulus` (function) — Evaluates progressive enzymatic wood-decay softening (white-rot / brown-rot) on fallen logs
- `step_thixotropic_mire_contact` (function) — Zero-heap Coussot thixotropic viscosity update & fauna IK mire pullout force evaluator (64 Hz).
- `evaluate_3d_wind_pressure_field_zero_heap` (function) — Evaluates the 3D wind velocity, dynamic pressure $q = \frac{1}{2}\rho U^2$, orographic ridge
- `evaluate_surface_pressure_coefficient_cp` (function) — Evaluates surface pressure coefficient $C_p \in [-1.2, +1.0]$ and normal pressure force per unit area
- `evaluate_fauna_wind_posture_compensation` (function) — Evaluates aerodynamic postural compensation for terrestrial fauna & arthropods in high winds:

**semantics**

- `focus_organ` (method) — Focuses an organ by slug and selects its ontology CURIE.
- `fnv1a_64` (function) — Deterministic 64-bit FNV-1a subject hash for taxon IRIs and ontology tokens.

_107 undocumented functions — see `modules/crates_biosphere-authoring-forge.md`._

### `crates/bitstream-codec` — 42 functions (14 documented)

_Bit-level reading and writing shared by the chronicle media codec crates.

- [`BitReader`]: MSB-first reader with Exp-Golomb (`ue(v)`, `se(v)`), as used by H.264/HEVC/AV1 headers.
- [`BitWriter`]: the matching writer (for encoders and header rewriting).
- [`unescape_rbsp`] / [`escape_rbsp`]: remove/insert H.264/HEVC emulation-prevention bytes.
- [`annexb_nals`] / [`length_prefixed_nals`]: split Annex-B byte streams and AVCC/HVCC samples into NAL units._

**general**

- `position` (method) — Bit position from the start.
- `byte_pos` (method) — Byte offset of the current position (rounded down).
- `peek` (method) — Peek up to 32 bits without consuming (zero-padded past the end).
- `read_ue` (method) — Unsigned Exp-Golomb `ue(v)`.
- `read_se` (method) — Signed Exp-Golomb `se(v)`.
- `read_te` (method) — Truncated Exp-Golomb `te(v)` with range `max`.
- `more_rbsp_data` (method) — H.264/HEVC `more_rbsp_data()`: true if there is data before the rbsp trailing bits.
- `align_zero` (method) — Pad with zero bits to a byte boundary.
- `rbsp_trailing` (method) — `rbsp_trailing_bits()`: a one bit then zeros to alignment.
- `unescape_rbsp` (function) — Remove emulation-prevention bytes (`00 00 03` → `00 00`) from a NAL payload.
- `escape_rbsp` (function) — Insert emulation-prevention bytes so no `00 00 0x` (x ≤ 3) sequence appears.
- `annexb_nals` (function) — Split an Annex-B byte stream (start codes `00 00 01` / `00 00 00 01`) into NAL units (escaped payloads).
- `length_prefixed_nals` (function) — Split a length-prefixed sample (AVCC/HVCC, `length_size` 1/2/4 bytes) into NAL units.
- `crc32` (function) — CRC-32 (IEEE, reflected) — used by containers (e.g. Matroska CRC-32 elements, PNG).

_28 undocumented functions — see `modules/crates_bitstream-codec.md`._

### `crates/chronicle-broadcast-containers` — 150 functions (27 documented)

_SMPTE VC-3 Avid DNxHD / DNxHR broadcast intermediate frame decoder._

**general**

- `idct8x8` (function) — In-place inverse DCT. `block` holds dequantised coefficients in raster order
- `fdct8x8` (function) — In-place forward DCT (samples in, coefficients out).
- `read_vint` (function) — Decode an unsigned VINT. Returns `(value, length, all_ones)`.
- `read_size` (function) — Decode an element size.
- `read_id` (function) — Decode an element ID (marker bits retained).
- `read_svint` (function) — Decode a signed VINT as used by EBML lacing (value − (2^(7·len−1) − 1)).
- `write_id` (function) — Encode an element ID.
- `write_vint` (function) — Encode an unsigned integer as a VINT with a specific width (1..=8 bytes).
- `write_size` (function) — Encode a data size as a VINT using the shortest length (or `min_len` if larger).
- `write_unknown_size` (function) — Encode the "unknown size" marker of the given length.
- `uint` (function) — Big-endian unsigned integer of 0..=8 bytes.
- `int` (function) — Big-endian two's-complement signed integer of 0..=8 bytes.
- `float` (function) — IEEE float of 0, 4 or 8 bytes.
- `string` (function) — String / UTF-8 value: bytes up to the first NUL, lossily decoded.
- `write_frame` (method) — Add one frame.
- `finish` (method) — Write Cues, back-patch SeekHead / Segment size / Duration, and return writer.
- `build_pes_packet` (function) — Create a PES packet containing `data` with optional PTS/DTS.
- `crc32_mpeg` (function) — CRC-32 MPEG-2 (polynomial 0x04C11DB7, initial 0xFFFFFFFF).
- `build_pat` (function) — Build a PAT section including CRC-32.
- `build_pmt` (function) — Build a PMT section including CRC-32.
- `parse_ts_packet` (function) — Parse a single 188-byte TS packet.
- `write_ts_packet` (function) — Write a 188-byte TS packet into `out`.
- `is_smpte` (method) — Every SMPTE label starts with the object identifier 06 0E 2B 34.
- `matches` (method) — Compare ignoring byte 7 (the registry version, which varies between writers).
- `item_starts_with` (method) — Bytes 8.. start with `prefix` (registry-independent comparison of the item designator).
- `ber_length` (function) — Decode a BER length at `b[0..]`: (length, bytes used). `None` if truncated or longer than 8 bytes.
- `write_ber4` (function) — Write a 4-byte BER length.

_123 undocumented functions — see `modules/crates_chronicle-broadcast-containers.md`._

### `crates/chronicle-fiduciary-ledger` — 56 functions (19 documented)

_`chronicle-fiduciary-ledger`

UI-agnostic categorical fiduciary ledger engine:
- Exact fixed-point multi-currency money arithmetic (`money`)
- Chart of accounts and balance sheet classifications (`accounts`)
- Balanced double-entry journal posting with period lock enforcement (`journal`)
- ASC 606 / IFRS 15 multi-period revenue recognition amortization schedules (`revrec`)
- Fixed-asset depreciation schedules with residual salvage protection (`depreciation`)
- Multi-entity currency translation & intercompany elimination consolidation (`consolidation`)
- Tamper-evident hash-chained fiduciary audit trail grounded in UDHR/ICCPR/ICESCR (`audit`)_

**economics**

- `line_amount` (function) — Calculates line net amount (before tax) = qty * unit price * (1 - discount).

**general**

- `standard_template` (method) — Sets up a standard standard chart of accounts:
- `append` (method) — Appends a new verified audit event to the tamper-evident chain.
- `verify_chain` (method) — Validates the complete cryptographic hash chain from genesis to head.
- `consolidate_entities` (function) — Performs consolidation across entities with translation and elimination.
- `annual_rate_bp` (function) — Computes the effective annual rate in basis points (bp) from method and life.
- `month_depreciation` (function) — Calculates depreciation for one calendar month with residual value clamp.
- `post_journal` (method) — Post a balanced journal entry. Fails closed on imbalance, lock dates, or missing accounts.
- `reverse_journal` (method) — Reverses a previously posted journal entry with inverted amounts.
- `account_balances` (method) — Calculates net balances for all accounts: positive = net debit, negative = net credit.
- `trial_balance_totals` (method) — Calculates total debits and total credits across all posted entries.
- `div_round` (function) — Commercial rounding: divide rounding half away from zero.
- `div_round_bankers` (function) — Banker's rounding: divide rounding half to even.
- `to_base` (function) — Converts an amount in foreign currency to base currency (1 base = rate foreign).
- `parse_fixed` (function) — Parse a decimal string like "-1,234.50" into a fixed-point integer with `dp` decimals.
- `fmt_money_grouped` (function) — Formats money with thousands separators: e.g. `12,345.60` or `-1,234.56`.
- `new` (method) — Generates a new multi-period revenue recognition schedule.
- `post_due_entries` (method) — Recognises all unposted periods due on or before `as_of_date` by posting to `ledger`.
- `remaining_unrecognized` (method) — Returns the remaining unrecognized deferred revenue balance.

_37 undocumented functions — see `modules/crates_chronicle-fiduciary-ledger.md`._

### `crates/chronicle-office-codecs` — 83 functions (22 documented)

_Document interchange codecs (Markdown, HTML, RTF, LaTeX)._

**general**

- `parse_html` (function) — Parse HTML string into a `FlowDoc`.
- `to_latex` (function) — Export a `FlowDoc` to standard LaTeX source.
- `parse_latex` (function) — Simple parser for LaTeX `.tex` documents into `FlowDoc`.
- `parse_markdown` (function) — Parse a Markdown string into a `FlowDoc`.
- `parse_inlines` (function) — Parse inline formatting: bold, italic, code, link, inline math.
- `to_markdown` (function) — Serialize a `FlowDoc` to CommonMark / GFM Markdown.
- `to_rtf` (function) — Serialize a `FlowDoc` to standard RTF 1.5.
- `parse_rtf` (function) — Simple parser for RTF 1.5 files into `FlowDoc`.
- `to_pptx_package` (function) — Serialize a `Presentation` into an OpenXML `.pptx` ZIP package.
- `parse_pptx_package` (function) — Parse an OpenXML `.pptx` ZIP package into a `Presentation`.
- `sniff_delimiter` (function) — Sniff the most likely delimiter based on counts in the first line.
- `to_xlsx_package` (function) — Serialize an `XlsxWorkbook` into an OpenXML `.xlsx` ZIP package.
- `parse_xlsx_package` (function) — Parse an OpenXML `.xlsx` ZIP package into an `XlsxWorkbook`.
- `to_docx_package` (function) — Serialize a `FlowDoc` into an OpenXML `.docx` ZIP package.
- `parse_docx_package` (function) — Parse an OpenXML `.docx` ZIP package into a `FlowDoc`.
- `parse_xml` (function) — Parse XML string into an element tree.
- `crc32` (function) — Standard CRC-32 (IEEE 802.3).
- `write_to_bytes` (method) — Serialize all contained files into a standard ZIP archive byte vector.
- `parse` (method) — Parse a ZIP byte slice and extract uncompressed (stored) entries.

**numerics**

- `parse_csv` (function) — Parse CSV/TSV input into a 2D matrix of strings (`Vec<Vec<String>>`).
- `to_csv` (function) — Serialize a 2D matrix of string cells into RFC 4180 CSV / TSV format.

**semantics**

- `to_html` (function) — Serialize a `FlowDoc` to clean, semantic HTML5.

_61 undocumented functions — see `modules/crates_chronicle-office-codecs.md`._

### `crates/chronicle-tabular-engine` — 274 functions (17 documented)

_Calculation engine: DAG recalculation, evaluator, workbook model._

**3d**

- `std_norm_pdf` (function) — Standard normal PDF: phi(x)
- `std_norm_cdf` (function) — Standard normal CDF: Phi(x)
- `std_norm_inv` (function) — Inverse standard normal CDF (Acklam approximation)

**general**

- `a1` (method) — `A1`-style text, e.g. `B7`.
- `offset` (method) — Moved by `(dr, dc)`, `None` when the result leaves the sheet.
- `offset_clamped` (method) — Moved by `(dr, dc)` and clamped to the sheet boundaries.
- `parse` (method) — Parses `A1`, `$A$1`, `xfd1048576` (case-insensitive). `None` if malformed or out of range.
- `parse_a1_prefix` (function) — Parses an A1 reference at the start of `s`: `(col, row, col_abs, row_abs, rest)`.
- `col_to_letters` (function) — 0 -> `A`, 25 -> `Z`, 26 -> `AA`, 16383 -> `XFD`.
- `letters_to_col` (function) — `A` -> 0, `xfd` -> 16383. `None` for empty, non-letters or beyond `XFD`.
- `rows` (method) — Whole rows `r0..=r1`.
- `cols` (method) — Whole columns `c0..=c1`.
- `iter` (method) — Row-major iterator over the cells.
- `a1` (method) — `A1:B2`, `A1` for single cells, `1:3` for full rows, `A:C` for full columns.
- `parse` (method) — Parses `A1`, `A1:B2`, `$A$1:$B$2`, `A:C`, `3:5` (no sheet prefix).
- `days_from_civil` (function) — Days from 0000-03-01 style civil algorithm (Howard Hinnant), days since 1970-01-01.
- `erf` (function) — Error function erf(x) via Chebyshev approximation

_257 undocumented functions — see `modules/crates_chronicle-tabular-engine.md`._

### `crates/chronicle-timeline-interchange` — 90 functions (21 documented)

_Caption formats (SRT, WebVTT, CEA-608, CEA-708, and MacCaption MCC)._

**general**

- `align_cues` (function) — Align all cues in a caption document according to the specified options.
- `with_parity` (function) — Add odd parity bit to a 7-bit value.
- `strip_parity` (function) — Verify and strip odd parity bit from a byte.
- `basic_char` (function) — Decode basic character set (0x20..=0x7F).
- `from_sequence` (method) — Convert a TimelineSequence into an AAF Document model.
- `to_sequence` (method) — Convert this AAF Document model into a TimelineSequence.
- `parse_edl` (function) — Parse a CMX 3600 EDL document into a TimelineSequence.
- `write_edl` (function) — Serialize a TimelineSequence to CMX 3600 EDL text format.
- `parse_fcp7_xml` (function) — Parse FCP7 XML text into a TimelineSequence.
- `write_fcp7_xml` (function) — Serialize a TimelineSequence to FCP7 XML (`xmeml`) string.
- `parse_fcpxml_time` (function) — Parse an FCPXML time string (`"1001/24000s"`, `"5s"`, `"0s"`, `"3.5s"`) into a `Tick`.
- `format_fcpxml_time` (function) — Format a `Tick` as an FCPXML rational time string.
- `parse_fcpxml` (function) — Parse an FCPXML document string into a TimelineSequence.
- `write_fcpxml` (function) — Serialize a TimelineSequence to an FCPXML document string.
- `parse_otio` (function) — Parse an OpenTimelineIO JSON string into a TimelineSequence.
- `write_otio` (function) — Serialize a TimelineSequence to OpenTimelineIO JSON format.
- `format_timecode` (function) — Convert frame count to SMPTE timecode (HH:MM:SS:FF or HH:MM:SS;FF).
- `parse_timecode` (function) — Parse a timecode string (`HH:MM:SS:FF` or `HH:MM:SS;FF`) into frame count.
- `parse_clock` (function) — Parse clock format: `HH:MM:SS.mmm` or `HH:MM:SS,mmm` into `Tick`.
- `format_clock` (function) — Format `Tick` as SRT/WebVTT clock (`HH:MM:SS,mmm` or `HH:MM:SS.mmm`).
- `parse` (method) — Parse an XML text document into an `XmlNode` tree.

_69 undocumented functions — see `modules/crates_chronicle-timeline-interchange.md`._

### `crates/color-transforms` — 287 functions (91 documented)

_Pure-Rust ICC v2/v4 color management module.

Provides ICC profile parsing & serialization, PCS XYZ/Lab D50 conversion,
4 rendering intents, Black Point Compensation, tetrahedral CLUT interpolation,
built-in standard profiles, and out-of-gamut detection._

**2d**

- `peak_nits` (method) — The content's peak for tone mapping: MaxCLL when signalled (the brightest pixel actually
- `has_pixel_stage` (method) — Whether anything happens after the per-channel table.
- `apply` (method) — The per-pixel stage (input: the table's output).
- `convert` (method) — Signal → working linear for one RGB triple (table + pixel stage).

**3d**

- `primaries` (method) — (x, y) of R, G, B. Sources: ITU-R BT.709-6, BT.2020-2, SMPTE EG 432-1 (P3), and the camera
- `gamut_compress` (function) — Compress out-of-gamut colours towards the achromatic axis (see module docs). Used on input,
- `log_to_rec709` (function) — Convenience: a log colour space → display Rec. 709 (tone mapped), used for the built-in

**computational geometry**

- `to_3dl` (method) — Write a `.3dl` (10-bit input mesh, 12-bit output). Shapers are baked into the cube.

**general**

- `new` (method) — The grading space of a working space, with HDR White `white_nits` (ignored for SDR).
- `white_nits` (method) — HDR White in cd/m² (None for SDR).
- `signal_of_nits` (method) — The signal of a grey of `nits` cd/m² (HDR) — what a nit-scaled slider position means.
- `nits_of_signal` (method) — The cd/m² of a grey of signal `s` (HDR).
- `nodes` (method) — Number of nodes in the grid.
- `eval` (method) — Interpolates at `input` into `out`.
- `tetra` (method) — Tetrahedral interpolation inside one cube of three dimensions.
- `eval_trilinear` (method) — Trilinear interpolation (3 inputs).
- `eval_multilinear` (method) — Multilinear interpolation over all 2^n cube corners.
- `srgb_trc` (function) — The sRGB transfer function (IEC 61966-2.1) as ICC parametric type 3.
- `eval64` (method) — Evaluates the curve at `x` (f64 reference path).
- `eval_inverse64` (method) — Evaluates the inverse curve at `y`.
- `eval32` (method) — Evaluates the curve at `x` (f32).
- `generate_mask` (method) — Evaluates a mask buffer: writes 255 for out-of-gamut pixels, 0 for in-gamut pixels.
- `invert` (function) — Inverse, or `None` when (nearly) singular.
- `s15f16_round` (function) — Round to 16-bit fractional fixed point.
- `d50_quantized` (function) — Exact quantized D50 in ICC header fixed-point representation.
- `xy_to_xyz` (function) — XYZ (Y = 1) of a chromaticity `(x, y)`.
- `xyz_to_lab` (function) — CIE XYZ → CIE L*a*b* under white point `white`.
- `lab_to_xyz` (function) — CIE L*a*b* → CIE XYZ under white point `white`.
- `delta_e76` (function) — CIE ΔE*ab (1976) Euclidean color difference.
- `convert_f32` (method) — Converts interleaved float pixels.
- `convert_u8` (method) — Converts interleaved 8-bit pixels.
- `kr_kb` (method) — (Kr, Kb) luma coefficients.
- `normalize_y` (function) — Normalise an integer code value to (Y 0..1, C -0.5..0.5) given bit depth and range.
- `pq_eotf` (function) — SMPTE ST 2084 EOTF, output normalised to 10 000 nits = 1.0.
- `rgb_to_hsl` (function) — RGB (0..1) â†’ HSL (h in 0..1).
- `parse_hex` (function) — Parse `#rrggbb` / `#rrggbbaa` into 0..1 floats.
- `signal_from_normalized` (function) — Decoder-normalised value (0..1 in the file's range) → curve-domain signal.
- `normalized_from_signal` (function) — Curve-domain signal → decoder-normalised value (0..1 in the file's range).
- `published_reference_values` (function) — Reference points from the published specifications (code values are 10-bit).
- `from_fn` (method) — Sample a colour transform on a `size³` grid over 0..1.
- `parse_cube` (method) — Parse a `.cube` file that contains a 3D table (a shaper, if present, is rejected; use
- `coord` (method) — Normalised grid coordinate (0..size-1) of an input value.
- `apply` (method) — Tetrahedral interpolation.
- `apply_trilinear` (method) — Trilinear interpolation (kept for comparison; LUTs render tetrahedrally).
- `parse` (method) — Parse by format (sniffs `LUT_*_SIZE` for `.cube` when the format is unknown).
- `parse_3dl` (method) — Parse an Autodesk `.3dl`.
- `baked_cube` (method) — The LUT as a single cube over 0..1 (resampled when there is a shaper or a non-unit domain).
- `bit_max` (function) — Full-scale value of the smallest common integer depth that holds `v`.
- `parse_grd` (function) — Parses a `.grd` binary stream.
- `write_grd` (function) — Serializes gradients into `.grd` format.
- `to_xyz` (method) — RGB → CIE XYZ (normalised so white Y = 1).
- `luma` (method) — Luminance weights (the Y row of [`Gamut::to_xyz`]).
- `id` (method) — Stable id used in commands and project files.
- `parse` (method) — Parse an id or a label (case-insensitive, punctuation ignored).
- `is_hdr` (method) — Carries more than SDR range (needs tone mapping into an SDR working space).
- `from_info` (method) — The colour space signalled by stream metadata (VUI / `colr` / MKV Colour).
- `output_space` (method) — The colour space exports of this sequence are encoded in.
- `for_curve` (method) — The decode table for a colour space's curve.
- `bt2390_eetf` (function) — ITU-R BT.2390 EETF: maps `nits` from a display with peak `src_peak` to one with peak
- `new` (method) — `src_peak_nits` is the mastering/content peak of PQ media when the file signals it.
- `gamut_within` (function) — Whether gamut `a` lies inside gamut `b` (so no compression is needed going a → b).
- `desaturate_into_gamut` (function) — Bring a colour with negative components into gamut by desaturating towards its luminance
- `new` (method) — For export/encode into `target` (Rec709, Rec2100Pq or Rec2100Hlg).
- `domain_value` (function) — Decoder-normalised value of a curve-domain value — re-exported for callers that build their

**graph**

- `new` (method) — Builds a table from node data.
- `sample` (method) — Builds a table by sampling `f` at every node (inputs normalised to `[0, 1]`).

**numerics**

- `encode` (method) — Working linear → grading signal (1 = white; HDR values above HDR White are > 1).
- `decode` (method) — Grading signal → working linear. SDR clamps to 0…1 (white); HDR keeps values above HDR
- `bradford` (function) — Bradford chromatic adaptation matrix from white `src` to white `dst` (both XYZ).
- `rgb_to_xyz_matrix` (function) — RGB → XYZ matrix (relative to `white`, Y = 1) for primaries given as chromaticities.
- `from_code` (method) — From an ISO/IEC 23091-2 `matrix_coefficients` code.
- `ycbcr_to_rgb` (function) — Convert normalised Y'CbCr (Y in 0..1, Cb/Cr in -0.5..0.5) to non-linear R'G'B'.
- `rgb_to_ycbcr` (function) — Convert non-linear R'G'B' to normalised Y'CbCr.
- `srgb_to_linear` (function) — sRGB electro-optical transfer (encoded â†’ linear).
- `to_linear` (function) — Encoded â†’ linear for a transfer function (display-referred; PQ normalised to 100 nits = 1.0).
- `srgb_u8_to_linear_table` (function) — 256-entry table: sRGB-encoded u8 â†’ linear f32.
- `linear_to_srgb_u8_table` (function) — 4096-entry table: linear (0..1, quantised to 12 bits) â†’ sRGB-encoded u8.
- `encode` (method) — Scene-linear → signal (curve domain).
- `decode` (method) — Signal (curve domain) → scene-linear.
- `peak_linear` (method) — Scene-linear value of the maximum signal (code 1023), used as the source peak for tone
- `npm` (function) — Normalised primary matrix (SMPTE RP 177).
- `gamut_matrix` (function) — Linear RGB in `src` → linear RGB in `dst`.
- `working_gamut` (method) — Linear primaries of the compositing space.
- `is_plain` (method) — The classic pipeline: linear BT.709, display-referred SDR.
- `decode_channel` (function) — Decode one channel: decoder-normalised signal → working-linear (no OOTF, no matrix).
- `encode_channel` (function) — Encode one channel: working-linear → decoder-normalised signal (inverse of [`decode_channel`]).
- `display` (method) — For the monitors: SDR BT.709 linear (encode with the sRGB curve as usual).
- `apply` (method) — Working linear → target linear (SDR: 1.0 = white; HDR: working units).
- `encode` (method) — Working linear → encoded signal (0..1, full scale) of the target colour space.

**physics**

- `brute_tetra` (function) — Brute-force tetrahedral reference: find the Kuhn simplex (one of the 6 tetrahedra along the

**semantics**

- `luma709` (function) — Rec.709 luma of a linear or encoded RGB triple.

_196 undocumented functions — see `modules/crates_color-transforms.md`._

### `crates/discourse-academic-tex` — 215 functions (46 documented)

_Academic bibliography utilities: identifier parsing, format conversion, and audit._

**general**

- `audit_bib` (function) — Run audit rules over a [`BibFile`].
- `parse_identifier` (function) — Parse any pasted identifier into a normalized [`Ident`].
- `sniff` (function) — Sniff source format: JSON openers -> CSL-JSON, `TY  -` tagged lines -> RIS.
- `bibval` (function) — BibTeX-safe value: braces kept balanced.
- `emit` (function) — Emit `@kind{key, fields…}` from `(name, value)` pairs.
- `year_of` (function) — First 4-digit run.
- `norm_title` (function) — Normalized title for duplicate detection.
- `convert` (function) — Convert source buffer (CSL-JSON or RIS) to BibTeX entries.
- `catalog` (function) — The full catalog, sorted by [`CommandSpec::name`].
- `find_prefix` (function) — Commands and environments whose `name` starts with `prefix` (case-sensitive).
- `find_exact` (function) — Exact lookup by `name` (case-sensitive).
- `packages` (function) — Distinct package names present in the catalog, sorted.
- `environments` (function) — The catalog entries that are environments (`\begin{name}`…`\end{name}`).
- `propose_edits` (function) — Propose a set of deterministic line edits to repair document structure.
- `apply_edits` (function) — Apply a sequence of edits bottom-up so line numbers remain stable.
- `enrich_diagnostics` (function) — Enrich diagnostic items in place.
- `global_snippets_path` (function) — Global snippets path: `$ACADEMIC_TEX_HOME/snippets.json`, else `~/.academic-tex/snippets.json`.
- `parse_snippets` (function) — Parse a snippet JSON string: accepts `[{trigger,body,...}]` or `{trigger: body}` / `{trigger: {body,...}}`.
- `read_snippets_file` (function) — Read a snippet file bounded; missing or invalid returns empty vec.
- `load_snippets` (function) — Load and merge all snippets given an optional project directory root.
- `expand` (function) — Render `body`: `${n:default}` -> `default`, `$n` -> removed; caret lands
- `resolve` (function) — Resolve anchor against source text.
- `context_around` (function) — Capture context around a range in `src` on char boundaries.
- `apply_suggestion` (function) — Apply a suggestion to `src`, returning the new source if uniquely anchored.
- `field` (method) — Case-insensitive field lookup.
- `get` (method) — Entry lookup by key (exact match).
- `parse_bib` (function) — Parse a `.bib` source string. Always returns a file object; problems land in `issues`.
- `extract_deps` (function) — Extract every file-level dependency reference from `src`.
- `lex` (function) — Tokenize `src`. Never fails: every byte lands in some token.
- `engine_hint` (method) — Normalised build engine hinted by `program`/`ts-program`, falling back to `% !BIB program`.
- `parse` (function) — Read magic-comment header of a `.tex` source.
- `analyze` (function) — Compute stats for `.tex` source `src` in single O(n) pass.
- `parse_structure` (function) — Lex `src` and extract its structure. Always succeeds — malformed input lands in `issues`.
- `parse` (method) — Parse TrueType table directory + consumed tables.
- `gid` (method) — Unicode scalar -> glyph ID (0 = .notdef).
- `advance` (method) — Advance width of a glyph in font units.
- `char_width` (method) — Advance width of a character in font units (0 for .notdef).
- `scale` (method) — Font-units -> pt scale at `size` pt.
- `width_pt` (method) — Advance of `c` in pt at `size`.
- `save` (method) — Serialize document to valid PDF 1.5 format.
- `save_tagged` (method) — Serialize a tagged text document with embedded fonts and tagged reading order.
- `save_tagged_with_page_layout` (method) — Preserve the authoring recipe for lossless reflow with the same retained font.
- `symbol_of` (function) — Greek + symbol command names -> their Unicode scalar.
- `char_class` (function) — Class of a raw character for spacing purposes.
- `sep` (function) — Space (in fractions of `size`) between adjacent atoms.
- `math` (function) — Typeset a math fragment to positioned items.

_169 undocumented functions — see `modules/crates_discourse-academic-tex.md`._

### `crates/discourse-pdf-compliance` — 53 functions (16 documented)

_PDF/UA and WCAG accessibility compliance module._

**general**

- `flatten_form` (function) — Flattens an AcroForm: renders the appearance of every field into static elements
- `export_xfdf` (function) — Export AcroForm field values as an XML XFDF document.
- `import_xfdf` (function) — Import field values from an XML XFDF document into an AcroForm.
- `sanitize_document` (function) — Sanitizes a document manifest by removing all selected hidden information categories.
- `luhn_check` (function) — Luhn algorithm for credit card checksum verification.
- `scan_credit_cards` (function) — Scan text for credit card numbers (Visa, MasterCard, Amex, Discover, etc.) with Luhn verification.
- `scan_ssns` (function) — Scan text for US Social Security Numbers (format `AAA-GG-SSSS` or 9 continuous digits with valid area).
- `scan_tax_ids` (function) — Scan text for Employer Identification Numbers / Tax IDs (`XX-XXXXXXX`).
- `scan_emails` (function) — Scan text for email addresses.
- `scan_phones` (function) — Scan text for phone numbers (E.164, North American NANP, and international trunk).
- `scan_all_pii` (function) — Scans for all PII patterns concurrently.
- `verify_zero_residue` (function) — Zero-residue verification pass:
- `sha256_slices` (function) — Computes SHA-256 hash over an array of byte slices (e.g. non-contiguous ByteRange segments).
- `validate` (method) — Verifies that the ByteRange covers the file cleanly without overlaps,
- `verify_pades_byte_range` (function) — Verifies that a signed document's byte range digest matches the signed content.

**semantics**

- `apply_semantic_redaction` (function) — Applies irreversible, fail-closed redaction to an in-memory text buffer.

_37 undocumented functions — see `modules/crates_discourse-pdf-compliance.md`._

### `crates/discourse-scientific-matlang` — 77 functions (7 documented)

_Pure-Rust M-code interpreter module._

**3d**

- `svd` (function) — SVD via normal equations A'A: A = U S V'.

**general**

- `slice` (method) — 2D slicing: extracts submatrix over [r_start..r_end] x [c_start..c_end] (0-based, half-open).
- `to_svg` (method) — Renders figure to a standalone SVG XML string.

**numerics**

- `lu` (function) — LU decomposition with partial pivoting: P A = L U.
- `chol` (function) — Cholesky factorization: R' R = A for symmetric positive-definite A.
- `qr` (function) — Householder QR decomposition: A = Q R.
- `eig_symmetric` (function) — Jacobi eigenvalue decomposition of a symmetric matrix: V' A V = diag(lambda).

_70 undocumented functions — see `modules/crates_discourse-scientific-matlang.md`._

### `crates/drafting-geometry` — 264 functions (62 documented)

_Double-precision 2D/3D math for drafting.

Everything a drafting kernel needs below the document model: vectors and affine transforms,
bounding boxes, angles, lines, circular arcs (and polyline bulges), ellipses, NURBS splines,
intersections, closest points, offsets and tessellation. All angles are radians,
counter-clockwise from +X, as in DXF._

**2d**

- `project` (method) — Foot of the perpendicular on the infinite line.
- `side` (method) — Signed side: > 0 left of a→b.
- `at` (method) — Point at parameter `t` in 0..1 along the sweep.
- `from_3_points` (method) — Arc through three points, or `None` when collinear.
- `from_start_center_end` (method) — Arc from start point, center and end point (CCW).
- `tangent_points` (method) — Tangent points from external point `p`.
- `common_tangents` (method) — Lines tangent to both `self` and `other`, as (point on `self`, point on `other`) pairs:
- `param_of` (method) — Parameter of the point on the ellipse nearest the direction of `p` (approximate).
- `nearest_on_polyline` (function) — The nearest point to `p` on a polyline (through tessellated points).
- `tessellate` (method) — Points along the segment in its direction, including both ends.
- `at` (method) — Point at parameter `t` (0..1) in segment direction.
- `tangent` (method) — Tangent direction (unit) at parameter t.
- `bulge_to_arc` (function) — Convert a bulge segment to an arc. `None` for a straight (zero-bulge or degenerate) segment.
- `contains` (method) — True if `p` is inside a closed polyline (even-odd on the tessellation).
- `line_circle` (function) — Intersections of the infinite line through `l` with a circle. Returns points with line params.
- `circle_circle` (function) — Intersections of two full circles.
- `intersect_segments` (function) — Intersections between two segments (finite).
- `intersect_segments_ext` (function) — Intersections; with `extend` true, lines are infinite and arcs are full circles
- `scale_about` (method) — Scale about `base`.
- `mirror` (method) — Reflection across the line through `p1`, `p2`.
- `enclosing_loop` (function) — The closed loop enclosing `p`, counter-clockwise, or `None`.
- `boundary_at` (function) — The closed loop enclosing `p` plus the islands inside it, or `None` when `p` isn't enclosed.
- `from_control` (method) — A clamped uniform spline over control points.
- `from_fit_points` (method) — Cubic interpolation through fit points (chord-length parametrisation, natural-ish ends
- `from_fit_points_closed` (method) — Smooth closed (periodic) cubic interpolation through fit points. Chord-length parameters
- `from_fit` (method) — Interpolation through fit points, open or closed (see `from_fit_points_closed`).
- `eval` (method) — Evaluate at parameter `t` (de Boor via basis functions).
- `cross` (method) — z of the 3D cross product.
- `normalized` (method) — Unit vector, or zero for a zero-length vector.
- `perp` (method) — Rotated 90° counter-clockwise.
- `mirror` (method) — Mirror across the infinite line through `a` and `b`.

**3d**

- `param_of` (method) — Parameter (0..1 on the segment) of the projection of `p`.
- `ocs` (method) — The "arbitrary axis algorithm" frame for an extrusion direction (DXF OCS → WCS).
- `trace` (function) — Trace the face left of half-edge u→v (vertex indices), giving up after `max_steps` edges.
- `outer_face` (function) — The face around `p`, as vertex indices (counter-clockwise).
- `components` (function) — Connected component id of every vertex.
- `islands` (function) — Outlines of the groups of curves inside the face `outer` (vertex indices into `g`).

**computational geometry**

- `closest` (method) — Closest point on the segment.
- `shoelace` (function) — Signed polygon area (CCW positive).
- `point_in_polygon` (function) — Even-odd point-in-polygon test.
- `line_line_infinite` (function) — Intersection of two infinite lines through (a1,a2) and (b1,b2), with parameters on each.
- `line_line` (function) — Intersection of two finite segments.

**general**

- `contains_box` (method) — True when `o` lies entirely inside.
- `offset` (method) — Offset by `d` to the left of travel direction. `None` if an arc collapses.
- `arc_to_bulge` (function) — Bulge for an arc traversed from `a` to `b` with the given sweep (signed: + = CCW).
- `segments` (method) — The segments, including the closing segment when closed.
- `area` (method) — Signed area (CCW positive) of a closed polyline including bulge areas.
- `parse_dxf` (function) — Parses a DXF ASCII string into drafting entities.
- `haversine_km` (function) — Great-circle distance between two (latitude, longitude) pairs in degrees.
- `vincenty_wgs84_km` (function) — Vincenty inverse geodesic calculation on the WGS84 ellipsoid.
- `norm_angle` (function) — Normalize an angle to `[0, 2π)`.
- `ccw_sweep` (function) — Counter-clockwise sweep from `start` to `end`, in `(0, 2π]`.
- `angle_in_sweep` (function) — True when angle `a` lies on the CCW sweep from `start` to `end` (inclusive, with tolerance).
- `arc_segments` (function) — Number of segments needed to approximate an arc of `radius` and `sweep` within `tol`.
- `then_before` (method) — `self * o`: apply `o` first, then `self`.
- `then` (method) — Apply `self` first, then `o`.
- `scale_factor` (method) — Uniform scale factor (geometric mean of the axis scales).
- `rotation` (method) — Rotation angle of the transformed X axis.
- `is_periodic` (method) — Closed with an unclamped (periodic) knot vector, as DXF flags it (group 70 bit 2).
- `from_angle` (method) — Unit vector at `angle` radians.

**graph**

- `prune` (function) — The graph without dangling ends: vertices of degree one are removed until none remain, so

**numerics**

- `solve` (function) — Gaussian elimination with partial pivoting.

_202 undocumented functions — see `modules/crates_drafting-geometry.md`._

### `crates/electromagnetics-rf-sensing` — 41 functions (16 documented)

_Pure-Rust Wi-Fi 802.11n/ax/be Channel State Information (CSI) spatial sensing,
contactless vital signs extraction, MUSIC Angle-of-Arrival (AoA) beamforming,
17-keypoint RF skeletal pose, and camera-free privacy witness verification.

Grounded in international human rights instruments (UDHR Articles 12, 18, 19, 27; ICCPR Article 17)
and Informatics Fiduciary duties ensuring camera-free privacy-first physical sensing._

**general**

- `steering_vector` (method) — Computes steering vector $a(\theta)$ for incidence angle $\theta$ (degrees, -90..+90).
- `music_aoa_spectrum` (function) — Evaluates MUSIC pseudospectrum over angular search grid (-90..+90 degrees).
- `find_dominant_aoa_peak` (function) — Finds the dominant peak in a MUSIC spectrum.
- `get_amplitudes` (method) — Extracts amplitudes for a specific Tx-Rx antenna pair across all subcarriers.
- `get_phases` (method) — Extracts raw phases (radians) for a specific Tx-Rx antenna pair.
- `unwrap_phase` (function) — Unwraps phase values along a sequence to remove 2pi phase wrap discontinuities.
- `hampel_filter` (function) — Hampel outlier removal filter: replaces outliers with local window median.
- `radius_at_distance` (method) — Calculates the radius $r_n$ of the $n$-th Fresnel zone at distance $d_1$ from Tx along the LOS path.
- `synthesize_standing` (method) — Generates a normalized human skeletal pose centered at (center_x, center_depth, height_z).
- `create` (method) — Creates and cryptographically signs a privacy witness receipt.
- `verify` (method) — Verifies the cryptographic witness receipt integrity and human-rights compliance guarantee.
- `extract_vital_signs` (function) — Extracts respiration and cardiac pulse rates from a time-series of CSI amplitude / sanitized phase variations.

**numerics**

- `compute_spatial_covariance` (function) — Computes the $M \times M$ complex spatial covariance matrix $R_{xx} = \frac{1}{K} \sum x_k x_k^H$.
- `sanitize_csi_phase` (function) — Removes Carrier Frequency Offset (CFO) and Sampling Time Offset (STO) via linear regression.

**physics**

- `compute_doppler_spectrum` (function) — Computes a short-time Doppler velocity spectrum from a time-series of CSI amplitude changes.
- `update` (method) — Feeds max Doppler velocity (m/s) observed in the current frame and updates fall status.

_25 undocumented functions — see `modules/crates_electromagnetics-rf-sensing.md`._

### `crates/geodesy-spatial-analysis` — 177 functions (95 documented)

_Categorical geodesy, planetary ellipsoids, Karney WGS84 geodesic solvers, Ordinary Kriging,
DEM morphometry, network topology, and cartographic layout.

Grounded in international human rights instruments (UDHR Articles 12, 19, 27; ICESCR Article 15)
and Informatics Fiduciary duties ensuring scientific precision and geographic accuracy._

**3d**

- `sample_normal` (method) — Computes the upward-pointing unit surface normal `[nx_east, ny_north, nz_up]` in ENU space.
- `forward` (method) — Forward projection: lon/lat in degrees -> planar metres east and north of centre.
- `inverse` (method) — Inverse projection: planar metres -> lon/lat in degrees.
- `forward` (method) — Forward projection: lon/lat degrees -> projected metres.
- `inverse` (method) — Inverse projection: projected metres -> lon/lat degrees.
- `tissot_distortion` (function) — Computes Tissot distortion of a projection at a given coordinate using Snyder's central differences.

**computational geometry**

- `build_geomorph_sector_mesh` (function) — Builds a LOD-stepped [`MultiScaleTerrainSectorMesh`] with upward ENU normals, UVs,
- `geodesic_ring_area_m2` (function) — Area of a closed polygon ring on the spherical earth (square metres, always positive).
- `geodesic_buffer_point` (function) — Buffers a single point by `distance_m` on the geodetic manifold, returning a polygon ring.
- `segment_intersection` (function) — Returns the intersection point of two 2D segments if they intersect strictly.

**general**

- `compute_class_breaks` (function) — Computes class break boundaries for graduated symbology.
- `fisher_jenks_breaks` (function) — Fisher-Jenks natural breaks optimization algorithm for 1D sorted data.
- `layout_curved_line_label` (function) — Places text characters along a polyline, rotating each character to follow the line's curvature.
- `nice_scale_distance` (function) — Computes nice distance for scale bars given a nominal distance.
- `generate_graticule` (function) — Generates geographic graticule lines (meridians and parallels) at specified degree step.
- `new` (method) — Creates a new borrowed view over a little-endian `i32` millimetre raster.
- `expected_byte_len` (method) — Expected minimum byte length (`width * height * 4`), if representable.
- `is_valid` (method) — Returns `true` when dimensions, spacing, origin, and backing byte slice are valid.
- `cell_elevation_mm` (method) — Decodes a single cell `[col, row]` as raw little-endian `i32` millimetres.
- `cell_elevation_m` (method) — Decodes a single cell `[col, row]` into metres (`0.001 * mm as f64`).
- `try_sample_elevation_m` (method) — Bilinearly interpolates elevation in metres at `(easting_m, northing_m)`.
- `sample_elevation_m` (method) — Bilinearly interpolates elevation in metres at `(easting_m, northing_m)`, returning `0.0`
- `sample_gradient` (method) — Evaluates surface gradient `(dz/deasting, dz/dnorthing)` in metres per metre using
- `sample_slope_ratio` (method) — Surface slope magnitude `sqrt((dz/de)^2 + (dz/dn)^2)` (rise/run).
- `sample_slope_deg` (method) — Surface slope angle in degrees `[0, 90)`.
- `sample_aspect_deg` (method) — Downhill aspect angle in degrees clockwise from North (`0` = North, `90` = East, `-1.0` = flat).
- `sample_curvature` (method) — Computes second-order profile, plan, mean, and Gaussian surface curvatures at `(easting_m, northing_m)`.
- `to_dem_grid_top_down` (method) — Converts this bottom-up millimetre DEM into a north-top `morphometry::DemGrid` in metres.
- `from_elevations_m` (method) — Encodes a row-major slice of elevations in metres into an owned little-endian millimetre raster.
- `as_ref` (method) — Borrows a zero-copy [`DemMillimeterRasterRef`] view over this owned buffer.
- `encode_elevations_m_to_le_mm` (function) — Encodes elevation values in metres into little-endian `i32` millimetre bytes.
- `generate_analytical_valley_ridge_dem` (function) — Generates a deterministic analytical valley-and-ridge millimetre DEM raster for procedural
- `rock_density_kg_m3` (method) — Canonical lithology rock bulk density in `kg/m^3`.
- `joint_spacing_m` (method) — Mean structural discontinuity / rock joint spacing in metres.
- `cliff_step_benching_amplitude_m` (method) — Characteristic structural cliff-step benching amplitude in metres.
- `talus_angle_of_repose_deg` (method) — Talus scree angle of repose in degrees.
- `channel_modifiers` (method) — Fluvial channel, karst solution, and cobble point-bar modifiers for this lithology.
- `physical_spec` (method) — Returns the full physical specification and mineral/biomantle palette for this regime.
- `code` (method) — Standard horizon mnemonic code (`O`, `A1`, `A2`, `B2`, `C`, `R`).
- `horizon_index` (method) — Zero-based stratigraphic index `0..6` from surface (`OOrganic = 0`) to bedrock (`RBedrock = 5`).
- `rgba_for_lithology` (method) — Nominal RGBA cutaway tint modulated by parent [`LithologyRegime`].
- `typical_bulk_density_kg_m3` (method) — Typical horizon bulk density in `kg/m^3` under the specified lithology.
- `nominal_regolith_thicknesses_m` (method) — Nominal unweathered-to-surface soil/saprolite thicknesses `[O, A1, A2, B2, C]` in metres.
- `evaluate_at` (method) — Evaluates a strictly monotonic 6-horizon SLGA profile at `(easting_m, northing_m)`
- `build_subsurface_cutaway_along_transect` (function) — Builds a 6-horizon [`SubsurfaceCutawayMesh`] cross-section along an arbitrary 2D transect polyline
- `build_subsurface_cutaway_from_dem` (function) — Convenience wrapper generating a 6-horizon [`SubsurfaceCutawayMesh`] directly from a [`DemMillimeterRasterRef`].
- `to_local_f32_positions` (method) — Converts ENU `[f64; 3]` positions to local `[f32; 3]` positions relative to `origin_enu_m`
- `sample_thalweg_easting_m` (function) — Evaluates the meandering river thalweg easting at a given `northing_m`.
- `sample_thalweg_second_deriv` (function) — Evaluates second derivative `d2e/dn2` of the meandering river thalweg at `northing_m`.
- `sample_geomorph_sector_elevation_m` (function) — Evaluates the multi-scale geomorphological terrain elevation and fluvial features
- `new` (method) — Constructs a validated [`CubicHermiteCorridorSpline`] from explicit 3D waypoints and tangents.
- `from_positions` (method) — Constructs a smooth $C^1$ [`CubicHermiteCorridorSpline`] from 3D positions using Catmull-Rom
- `total_arc_length_m` (method) — Total 3D arc length of the corridor spline in metres.
- `segment_count` (method) — Number of cubic Hermite segments.
- `with_vertical_offset` (method) — Returns a vertically shifted copy of this spline with every waypoint elevation offset by
- `sample_segment` (method) — Evaluates the spline on segment `seg_idx` at local parameter `u` in `[0, 1]`.
- `sample_at_arc_length` (method) — Evaluates the corridor spline at a target 3D arc length `arc_length_m` in `[0, total_arc_length_m]`.
- `formation_half_width_m` (method) — Half-width of the formed road platform including carriageway and shoulders (`m`).
- `validate` (method) — Validates positive widths and batter slope ratios.
- `default_archetype_slot_key` (method) — Canonical `.10d` `AREF` archetype slot key associated with this civil asset role.
- `transform_local_point` (method) — Transforms a local 3D point into ENU world space using `self.pga_motor`.
- `integrate_segment_arc_length` (function) — 5-point Gauss-Legendre quadrature of `||P'(u)||` over `[ua, ub]`.
- `transform_point_by_pga_motor` (function) — Applies rigid $\mathcal{G}_{3,0,1}$ PGA motor `[s, e23, e31, e12, e01, e02, e03, e0123]`
- `compute_actor_entity_hash` (function) — Deterministic 64-bit FNV-1a entity identity hash for `INST` batch indexing.
- `haversine_m` (function) — Great-circle Haversine distance in metres between two points in degrees (lon, lat).
- `wgs84_inverse` (function) — WGS84 geodesic inverse problem: computes distance in metres and initial/final azimuths in degrees.
- `wgs84_direct` (function) — WGS84 geodesic direct problem: computes destination (lat, lon) and arrival azimuth from start, azimuth, and distance.
- `cell_area_m2` (method) — Nominal area of a DGGS cell at resolution `res` (0..=30) in square metres.
- `cell_boundary` (method) — Generates boundary vertices for an approximate DGGS hexagonal/pentagonal cell given its centre and resolution.
- `cut_antimeridian_line` (function) — Splits a polyline at the antimeridian (where consecutive points jump across > 180 degrees longitude).
- `semivariance` (method) — Evaluates semivariance $\gamma(h)$ for lag distance $h$.
- `empirical_variogram` (function) — Computes experimental semivariogram bins from sample points.
- `fit_variogram` (function) — Automatically fits a variogram model to empirical bins using weighted least squares.
- `ordinary_kriging_grid` (function) — Interpolates a regular raster grid from scattered points using Ordinary Kriging.
- `surface_gradient` (function) — Computes the surface gradient $(dz/dx, dz/dy)$ at a cell in metres per metre.
- `compute_slope` (function) — Computes slope in degrees (0..90).
- `compute_aspect` (function) — Computes aspect in degrees clockwise from North (0..360, 0 = North, 90 = East, etc.). Flat terrain is assigned -1.0.
- `compute_hillshade` (function) — Computes analytical hillshade illumination values (0..255).
- `compute_curvature_at` (function) — Computes profile and plan curvature at (col, row) using Zevenbergen-Thorne polynomial coefficients.
- `marching_squares_contours` (function) — Extracts contour polylines from a DEM grid at a specified interval using the Marching Squares algorithm.
- `compute_zonal_stats` (function) — Computes zonal statistics for cells matching `target_zone` in a zone integer raster.
- `tsp_2opt_solver` (function) — Traveling Salesperson Problem (TSP) solver using Nearest-Neighbor tour + 2-Opt heuristic optimization.
- `check_duplicate_vertices` (function) — Checks for consecutive duplicate vertices within a distance tolerance.
- `check_self_intersections` (function) — Checks for self-intersections within a polyline.
- `check_dangles` (function) — Checks for dangles (endpoints of lines that do not connect to any other line endpoint within tolerance).

**graph**

- `node_extent_m` (method) — Planar bounding extent `(min_easting_m, min_northing_m, max_easting_m, max_northing_m)`
- `is_monotonic` (method) — Verifies monotonic boundary invariants (`z_top >= z_bottom` and exact adjacency).
- `dijkstra_shortest_path` (function) — Computes the shortest route between start_node and end_node using Dijkstra's algorithm.
- `calculate_isochrone` (function) — Computes isochrone reachable nodes from start within `max_cost` budget.

**numerics**

- `predict_kriging` (function) — Solves Ordinary Kriging linear system for a target point.
- `solve_linear_system` (function) — In-place linear solver for `Ax = b` using Gauss-Jordan elimination with partial pivoting.

**physics**

- `new` (method) — Constructs a [`CorridorActorPlacement`] with exact $\mathcal{G}_{3,0,1}$ PGA rotor and motor
- `solve_corridor_cut_and_fill_dem` (function) — Solves cut-and-fill corridor benching, prismoidal earthworks volumes, mass-haul balance,
- `solve_corridor_cut_and_fill` (function) — Solves cut-and-fill corridor benching, exact prismoidal earthworks volumes (`m^3`),
- `euler_enu_to_quat_wxyz` (function) — Converts ENU intrinsic `(yaw_rad around +Z, pitch_rad around -Y, roll_rad around -X for right-up bank)`

_82 undocumented functions — see `modules/crates_geodesy-spatial-analysis.md`._

### `crates/gpu-command-profiler` — 72 functions (21 documented)

_!

Easy to use profiler scopes for [Etalon](https://github.com/mediaprophet/etalon) using timer queries.

`etalon_profiler` manages all the necessary [`etalon::QuerySet`] and [`etalon::Buffer`] behind the scenes
and allows you to create to create timer scopes with minimal overhead!

# How to use

```
use etalon_profiler::*;

# async fn etalon_init() -> (etalon::Instance, etalon::Adapter, etalon::Device, etalon::Queue) {
    # let instance = etalon::Instance::new(etalon::InstanceDescriptor::new_without_display_handle());
    # let adapter = instance.request_adapter(&etalon::RequestAdapterOptions::default()).await.unwrap();
    # let (device, queue) = adapter
    #     .request_device(&etalon::DeviceDescriptor {
    #         required_features: etalon::Features::TIMESTAMP_QUERY,
    #         ..Default::default()
    #     })
    #     .await
    #     .unwrap();
    # (instance, adapter, device, queue)
# }
# let (instance, adapter, device, queue) = futures_lite::future::block_on(etalon_init());
# let cs_module = device.create_shader_module(etalon::ShaderModuleDescriptor {
#     label: None,
#     source: etalon::ShaderSource::Wgsl(std::borrow::Cow::Borrowed(include_str!("../examples/compute_shader.wgsl"))),
# });
# let pipeline = device.create_compute_pipeline(&etalon::ComputePipelineDescriptor {
#        label: None,
#        layout: None,
#        module: &cs_module,
#        entry_point: Some("main"),
#        compilation_options: etalon::PipelineCompilationOptions::default(),
#        cache: None,
#    });
// ...

let mut profiler = GpuProfiler::new(&device, GpuProfilerSettings::default()).unwrap();

// ...

# let mut encoder = device.create_command_encoder(&etalon::CommandEncoderDescriptor::default());
{
    // You can now open profiling scopes on any encoder or pass:
    let mut scope = profiler.scope("name of your scope", &mut encoder);

    // Scopes can be nested arbitrarily!
    let mut nested_scope = scope.scope("nested!");

    // Scopes on encoders can be used to easily create profiled passes!
    let mut compute_pass = nested_scope.scoped_compute_pass("profiled compute");


    // Scopes expose the underlying encoder or pass they wrap:
    compute_pass.set_pipeline(&pipeline);
    // ...

    // Scopes created this way are automatically closed when dropped.
}

// Etalon-profiler needs to insert buffer copy commands.
profiler.resolve_queries(&mut encoder);
# drop(encoder);

// ...

// And finally, to end a profiling frame, call `end_frame`.
// This does a few checks and will let you know if something is off!
profiler.end_frame().unwrap();

// Retrieving the oldest available frame and writing it out to a chrome trace file.
if let Some(profiling_data) = profiler.process_finished_frame(queue.get_timestamp_period()) {
    # let button_pressed = false;
    // You usually want to write to disk only under some condition, e.g. press of a key.
    if button_pressed {
        etalon_profiler::chrometrace::write_chrometrace(
            std::path::Path::new("mytrace.json"), &profiling_data);
    }
}
```
See the maintained `examples/demo.rs` in this package for a complete example.

## Tracy integration

If you want to use [tracy](https://github.com/wolfpld/tracy) for profiling, you can enable the `tracy` feature.

This adds `etalon_profiler::new_with_tracy_client` which will automatically report profiling data to tracy.

For details check the example code.

## Puffin integration

If you want to use [puffin](https://github.com/EmbarkStudios/puffin) for profiling, you can enable the `puffin` feature.

This adds `etalon_profiler::puffin::output_frame_to_puffin` which makes it easy to report profiling data to a `puffin::GlobalProfiler`.

You can run the demo example with puffin by running `cargo run --example demo --features puffin`.
All CPU profiling goes to port `8585`, all GPU profiling goes to port `8586`. You can open puffin viewers for both.
```sh
puffin_viewer --url 127.0.0.1:8585
puffin_viewer --url 127.0.0.1:8586
```

For details check the example code.

# Internals

For every frame that hasn't completely finished processing yet
(i.e. hasn't returned results via [`GpuProfiler::process_finished_frame`])
we keep a `PendingFrame` around.

Whenever a profiling scope is opened, we allocate two queries.
This is done by either using the most recent `QueryPool` or creating a new one if there's no non-exhausted one ready.
Ideally, we only ever need a single `QueryPool` per frame! In order to converge to this,
we allocate new query pools with the size of all previous query pools in a given frame, effectively doubling the size.
On [`GpuProfiler::end_frame`], we memorize the total size of all `QueryPool`s in the current frame and make this the new minimum pool size.

`QueryPool` from finished frames are re-used, unless they are deemed too small._

**general**

- `new` (method) — Creates a new Profiler object.
- `new_with_tracy_client` (method) — Creates a new profiler and connects to a running Tracy client.
- `settings` (method) — Returns currently active settings.
- `change_settings` (method) — Changes the settings of an existing profiler.
- `scope` (method) — Starts a new auto-closing profiler scope.
- `owning_scope` (method) — Starts a new auto-closing profiler scope that takes ownership of the passed encoder or rendering/compute pass.
- `manual_owning_scope` (method) — Starts a new **manually closed** profiler scope that takes ownership of the passed encoder or rendering/compute pass.
- `begin_query` (method) — Starts a new profiler query on the given encoder or rendering/compute pass (if enabled).
- `end_query` (method) — Ends passed query.
- `resolve_queries` (method) — Puts query resolve commands in the encoder for all unresolved, pending queries of the active profiler frame.
- `end_frame` (method) — Marks the end of a frame.
- `process_finished_frame` (method) — Checks if all timer queries for the oldest pending finished frame are done and returns that snapshot if any.
- `timestamp_query_support` (function) — Returns true if a timestamp query is supported.
- `is_pass` (method) — Returns `true` if it's a pass or `false` if it's an encoder
- `render_pass_timestamp_writes` (method) — Use the reserved query for render pass timestamp writes if any.
- `compute_pass_timestamp_writes` (method) — Use the reserved query for compute pass timestamp writes if any.
- `with_parent` (method) — Makes this scope a child of the passed scope.
- `output_frame_to_puffin` (function) — Visualize the query results in a `puffin::GlobalProfiler`.
- `end_query` (method) — Ends the scope allowing the extraction of the owned [`ProfilerCommandRecorder`].

**graph**

- `write_chrometrace` (function) — Writes a .json trace file that can be viewed as a flame graph in Chrome or Edge via <chrome://tracing>

**physics**

- `begin_pass_query` (method) — Starts a new profiler query to be used for render/compute pass timestamp writes.

_51 undocumented functions — see `modules/crates_gpu-command-profiler.md`._

### `crates/gpu-device-context` — 48 functions (21 documented)

_Simple helpers for managing etalon state and surfaces._

**general**

- `new` (method) — Create a blitter that applies `conversion` and writes to a target
- `copy` (method) — Copy `source` into `target`, applying the alpha conversion.
- `new` (method) — Creates a new render surface for the specified window and dimensions.
- `new_from_compatible_surface` (method) — Creates a `DeviceHandle` with `Device` that's compatible with the specified `Surface`
- `create_surface` (method) — Creates a new surface for the specified window and dimensions.
- `create_surface` (method) — Creates a new surface for the specified window and dimensions.
- `create_surface_renderer` (method) — Creates a new surface for the specified window and dimensions.
- `create_buffer_renderer` (method) — Creates a new `BufferRenderer` for the specified dimensions.
- `find_or_create_device` (method) — Finds or creates a compatible device handle id.
- `find_compatible_device_handle` (method) — Finds or creates a compatible device handle id.
- `find_existing_device_idx` (method) — Finds  a compatible device handle id.
- `create_device` (method) — Creates a compatible device handle id.
- `new` (method) — Creates a new render surface for the specified window and dimensions.
- `resize` (method) — Resizes the surface to the new dimensions.
- `acquire` (method) — Acquire the next surface frame.
- `acquire_reconfiguring_if_stale` (method) — Acquire a usable surface texture. A `Suboptimal` texture is still
- `target_texture_view` (method) — Get a target texture view to render to.
- `maybe_blit_and_present` (method) — Present the texture to the surface. If there is an intermediate texture, this first blits
- `blit_from_intermediate_texture_to_surface` (method) — Blit from the intermediate texture to the surface texture
- `block_on_etalon` (function) — Block on a future, polling the device as needed.
- `create_texture` (function) — Create a Etalon Texture, returning a default TextureView

_27 undocumented functions — see `modules/crates_gpu-device-context.md`._

### `crates/kinetics-block-simulation` — 269 functions (1 documented)

_Standard simulation blocks library._

**general**

- `run_with_state_observer` (method) — Observe each sampled state, including the initial and terminal states.

_268 undocumented functions — see `modules/crates_kinetics-block-simulation.md`._

### `crates/kinetics-continuum-multiphysics` — 95 functions (55 documented)

_Explicit dynamics: central-difference time integration, hourglass control, and damage erosion._

**computational geometry**

- `export_gmsh_22` (function) — Export mesh to Gmsh MSH 2.2 ASCII format.
- `export_vtu_hex` (function) — Export hexahedral mesh to VTK XML UnstructuredGrid (.vtu) format with nodal displacements.
- `triangulate_2d` (function) — Compute 2D Delaunay triangulation via incremental point insertion.
- `generate_box_hex_mesh` (function) — Generate regular mapped hexahedral grid of nx x ny x nz cells.
- `hex_to_tets` (function) — Generate 5 or 6 tetrahedra from a hexahedral bounding box.

**economics**

- `equilibrium_d3q19` (function) — Equilibrium distribution for incompressible Navier-Stokes.

**general**

- `fracture_strain` (method) — Fracture strain eps_f = [d1 + d2 * exp(d3 * sigma*)] * [1 + d4 * ln(eps_dot*)] * [1 + d5 * T*]
- `update_damage` (method) — Update damage index D = sum(delta_eps_p / eps_f). Returns true if element is eroded (D >= 1.0).
- `step` (method) — Advance one time step using central differences:
- `flaprismn_belytschko_hex8` (function) — Compute Flaprismn-Belytschko hourglass resisting nodal forces (8 nodes x 3 DOFs).
- `lame_lambda` (method) — First Lamé parameter lambda = E * nu / ((1 + nu) * (1 - 2*nu)).
- `shear_modulus` (method) — Second Lamé parameter (shear modulus) mu = E / (2 * (1 + nu)).
- `bulk_modulus` (method) — Bulk modulus K = E / (3 * (1 - 2*nu)).
- `compute_pk2_stress` (method) — Compute Second Piola-Kirchhoff stress tensor S from Green-Lagrange strain tensor E (3x3).
- `compute_cauchy_stress` (method) — Compute Cauchy stress sigma from deformation gradient F (3x3).
- `radial_return` (method) — Classical radial return algorithm: updates stress, backstress, and equivalent plastic strain.
- `shape_deriv_tri3` (function) — Tri3 shape function derivatives: [d/dxi, d/deta].
- `shape_deriv_quad4` (function) — Quad4 derivatives: [[dN_i/dxi, dN_i/deta]; 4].
- `shape_deriv_tet4` (function) — Tet4 derivatives: [[d/dxi, d/deta, d/dzeta]; 4].
- `shape_deriv_hex8` (function) — Hex8 derivatives: [[d/dxi, d/deta, d/dzeta]; 8].
- `gauss_quad_2x2` (function) — 2x2 Gauss-Legendre quadrature points for quadrilaterals in [-1, 1]^2.
- `gauss_hex_2x2x2` (function) — 2x2x2 Gauss-Legendre quadrature points for hexahedra in [-1, 1]^3.
- `export_abaqus_inp` (function) — Export nodes and hexahedral elements to Abaqus `.inp` format.
- `export_lsdyna_k` (function) — Export to LS-DYNA `.k` format.
- `export_nastran_bdf` (function) — Export to 8-field small-field Nastran BDF format.
- `collide` (method) — Two-relaxation-time (TRT) collision operator with magic parameter Lambda = 1/4.
- `stream` (method) — Stream step with half-way bounce-back on solid boundaries.
- `step` (method) — Step simulation forward one time increment.
- `orient2d` (function) — Orientation test: positive if p0 -> p1 -> p2 is counter-clockwise.
- `in_circle` (function) — In-circle test: positive if p is inside the circumcircle of counter-clockwise (p0, p1, p2).
- `hex_scaled_jacobian` (function) — Scaled Jacobian metric for a hexahedral element: in [-1, 1], where 1 is an ideal cube.
- `tet_volume` (function) — Signed volume of a tetrahedron (positive if nodes satisfy right-hand rule).
- `lanczos_eigensolver` (function) — Shift-and-invert Lanczos iteration to extract lowest eigenvalues of K * x = lambda * M * x.
- `inertia` (method) — Compute Sylvester's inertia from the diagonal entries of D.

**graph**

- `shape_tri3` (function) — Linear 3-node triangle (Tri3) shape functions in area coordinates (xi, eta).
- `shape_tri6` (function) — Quadratic 6-node triangle (Tri6) shape functions.
- `shape_quad4` (function) — Bilinear 4-node quadrilateral (Quad4) shape functions in [-1, 1]^2.
- `shape_quad8` (function) — Serendipity 8-node quadrilateral (Quad8) shape functions in [-1, 1]^2.
- `shape_tet4` (function) — Linear 4-node tetrahedron (Tet4) shape functions in volume coordinates (xi, eta, zeta).
- `shape_hex8` (function) — Trilinear 8-node hexahedron (Hex8) shape functions in [-1, 1]^3.
- `timoshenko_beam_3d` (function) — 3D Timoshenko beam element stiffness matrix (12x12 for 2 nodes with 6 DOFs per node).
- `mitc4_shear_strains` (function) — MITC4 (Mixed Interpolation of Tensorial Components) 4-node shell element.
- `thermal_conduction_quad4` (function) — 4-node 2D thermal conduction element conductivity matrix (4x4).
- `laplacian_smooth_step` (function) — Laplacian smoothing step for interior node positions given neighbor adjacency.

**numerics**

- `elasticity_matrix_3d` (method) — 6x6 elasticity matrix (Voigt notation: [eps_xx, eps_yy, eps_zz, gamma_yz, gamma_xz, gamma_xy]).
- `plane_stress_matrix` (method) — 3x3 plane stress elasticity matrix [eps_xx, eps_yy, gamma_xy].
- `plane_strain_matrix` (method) — 3x3 plane strain elasticity matrix [eps_xx, eps_yy, gamma_xy].
- `gauss_tet_1pt` (function) — 1-point quadrature for linear tetrahedron.
- `factorize` (method) — Factorize symmetric positive-definite n x n matrix in row-major slice.
- `solve` (method) — Solve A * x = b via forward substitution (L * y = b) and backward substitution (L^T * x = y).
- `factorize` (method) — Factorize symmetric n x n matrix.
- `solve` (method) — Solve A * x = b via L * z = b, D * y = z, L^T * x = y.
- `newton_raphson_solve` (function) — Standard full Newton-Raphson nonlinear solver for residual R(u, lambda) = lambda * P_ref - F_int(u) = 0.
- `from_triplets` (method) — Construct CSR matrix from triplets (row, col, value).
- `matvec` (method) — Matrix-vector multiplication y = A * x.

_40 undocumented functions — see `modules/crates_kinetics-continuum-multiphysics.md`._

### `crates/kinetics-garment-draping` — 76 functions (8 documented)

_kinetics-garment-draping: UI-agnostic categorical garment mechanics and draping.

Provides second-order forward automatic differentiation (Jet<N>), nonlinear
orthotropic membrane & flat-rest hinge bending energies, calibrated textile libraries,
CPU f64 Vertex Block Descent (VBD), and implicit Euler regularized Newton-PCG solver.

Grounded in international human rights instruments (UDHR Articles 12, 19, 27; ICESCR Article 15)
and Informatics Fiduciary duties._

**computational geometry**

- `vbd_step` (function) — Executes one VBD simulation step.

**general**

- `axial` (function) — Smooth tension/compression blend.
- `membrane` (function) — Nonlinear orthotropic membrane energy on a single triangle.
- `bending` (function) — Flat-rest hinge bending energy.
- `eval_cubic_bezier` (function) — Cubic Bézier curve evaluator.
- `flatten_cubic_bezier` (function) — Adaptive subdivision of a cubic Bézier curve within given tolerance in meters.
- `polyline_arclength_point` (function) — Evaluates a point along an arc-length polyline at a normalized fraction in [0, 1].

**physics**

- `newton_step` (function) — Executes one implicit Euler step via regularized Newton-PCG.

_68 undocumented functions — see `modules/crates_kinetics-garment-draping.md`._

### `crates/kinetics-motion-compositor` — 65 functions (23 documented)

_Keyframe structures, temporal ease velocity graphs, and spatial paths._

**general**

- `bez` (function) — 1D cubic Bézier point evaluation: B(u) for u in [0, 1].
- `bez_d` (function) — Derivative of 1D cubic Bézier: B'(u).
- `ease_progress` (function) — Compute temporal progress in [0, 1] for a segment given normalized speeds and influences.
- `eval_spatial_bezier` (function) — Evaluate a 3D cubic Bézier curve at parameter `u` in [0, 1].
- `distance_3d` (function) — Distance between two 3D points.
- `build` (method) — Build an arc-length table for a 3D spatial Bézier segment.
- `u_at_progress` (method) — Map arc-length progress fraction s in [0, 1] to Bézier parameter `u` in [0, 1].
- `eval_scalar_prop` (function) — Evaluate a scalar property at frame `f`.
- `eval_multi_prop` (function) — Evaluate a 2D multi-dimensional property at frame `f`.
- `eval_layer_transform` (function) — Evaluate the transform of a layer at frame `f`.
- `parse_lottie` (function) — Parse a Lottie JSON document string.
- `write_lottie` (function) — Serialize a LottieAnimation structure to JSON string.
- `track_point_ncc` (function) — Match template inside target image within search window using Normalized Cross-Correlation.
- `transform_point` (method) — Transform a 2D point [x, y] by this homography.
- `build` (method) — Construct a Gaussian pyramid with `num_levels` downsampled by 2x each.
- `detect_shi_tomasi_corners` (function) — Detect good features to track using the Shi-Tomasi minimum eigenvalue criterion.
- `track_klt_point` (function) — Track a point from frame I to frame J using pyramidal Lucas-Kanade.
- `evaluate_text_animators` (function) — Evaluate all characters of a string through a set of kinetic text animators.
- `evaluate_unit` (method) — Evaluate the selector weight in [-1, 1] for unit index `i` out of `total_units`.
- `evaluate_unit` (method) — Evaluate wiggly weight for unit `i` at time `t_sec`.
- `smooth_noise_2d` (function) — 2D coherent gradient noise.

**numerics**

- `solve_u` (function) — Solve `bez(x0, x1, x2, x3, u) = x` for parameter `u` in [0, 1] using Newton-Raphson with bisection fallback.
- `solve_corner_pin_homography` (function) — Solve for the 3x3 homography mapping 4 source points to 4 destination points using DLT.

_42 undocumented functions — see `modules/crates_kinetics-motion-compositor.md`._

### `crates/kinetics-schedule-cpm` — 99 functions (2 documented)

_`kinetics-schedule-cpm`

UI-agnostic project schedule and CPM computation engine:
- Unified document model (`model`)
- CPM forward/backward passes, EVM, levelling, Monte Carlo (`schedule`)
- Multi-format import/export & SVG Gantt chart renderer (`format`)
- Content-addressed immutable change DAG and role enforcement (`change_dag`)_

**general**

- `schedule_project` (function) — Run CPM forward and backward pass on `project`, updating every task's schedule fields in place.

**graph**

- `topological_sort` (function) — Topologically sort task indices, returning [`SchedError::CycleDetected`] if any cycle exists.

_97 undocumented functions — see `modules/crates_kinetics-schedule-cpm.md`._

### `crates/layout-box-autolayout` — 35 functions (4 documented)

_`layout-box-autolayout` — UI-agnostic categorical Flexbox and CSS Grid auto-layout engine.

Provides:
- Full Flexbox auto-layout (`LayoutDirection::{Horizontal, Vertical}`)
- CSS Grid auto-layout with fractional `fr` tracks (`LayoutDirection::Grid`, `GridTrack`)
- Sizing modes: `Fixed`, `Hug` (fit content), `Fill` (share free space)
- Free space distribution algorithm (`distribute`) respecting min/max bounds
- Multi-line wrapping with content alignment (`ContentAlign`) and cross alignment (`CrossAlign`)
- Text baseline alignment (`CrossAlign::Baseline`)
- Constraint propagation on frame resize (`HConstraint`, `VConstraint`, `apply_constraints`)
- Top-level `solve_autolayout` orchestrator with nested container support_

**general**

- `apply_constraints` (function) — Adjusts children positions and sizes when their parent changes size from `(ow, oh)` to `(nw, nh)`.
- `distribute` (function) — Distributes free main-axis space among open fill items like CSS flexbox.
- `resolve_tracks` (function) — Resolves track sizes for a list of track specs, given content sizes and available space.

**numerics**

- `solve_autolayout` (function) — Solves auto-layout on a frame with the given available dimensions.

_31 undocumented functions — see `modules/crates_layout-box-autolayout.md`._

### `crates/layout-nodegraph-compiler` — 41 functions (4 documented)

_Pure-Rust typed dataflow node graph compiler._

**general**

- `prune_dead_nodes` (function) — Dead-code elimination:
- `to_base_scale` (method) — Converts standard unit to its base canonical dimension:

**graph**

- `compute_node_hashes` (function) — Compute deterministic hash trees for all nodes in topological order.
- `cse_deduplicate` (function) — Deduplicate identical subexpressions:

_37 undocumented functions — see `modules/crates_layout-nodegraph-compiler.md`._

### `crates/layout-paged-typesetter` — 61 functions (9 documented)

_Citation and bibliography engine._

**2d**

- `paginate` (method) — Paginates paragraphs into pages.

**general**

- `is_east_asian` (function) — Determines if character `c` is East Asian text (CJK ideographs, kana, bopomofo, CJK punctuation).
- `line_break_opportunities` (function) — Computes valid line-break opportunities (byte offsets) in `text` respecting Kinsoku rules.
- `parse` (method) — Parse TeX-style patterns, whitespace-separated (e.g. `hy3ph he2n hena4`).
- `english_standard` (method) — Standard English patterns compiled for common typography.
- `points` (method) — Break points (character indices where a hyphen may be inserted before that char)
- `hyphenate` (method) — Hyphenates a word, inserting hyphen strings.
- `autofit_widths` (function) — Auto-fits column widths to available table width.
- `measure_table_columns` (function) — Measures the (min_width, max_width) for each column in points.

_52 undocumented functions — see `modules/crates_layout-paged-typesetter.md`._

### `crates/layout-presentation-deck` — 63 functions (11 documented)

_Presentation deck model, shape morphing, transition interpolation, and animation timeline.
Grounded in UDHR Articles 19 & 27 and Informatics Fiduciary standards._

**general**

- `parents` (function) — Layout and master placeholders a shape inherits from.
- `resolve_xfrm` (function) — Effective bounding transform of a shape after placeholder resolution.
- `resolve_fill` (function) — Effective fill of a shape after placeholder resolution.
- `resolve_line` (function) — Effective line/border of a shape after placeholder resolution.
- `with_paragraphs` (method) — One DrawingML paragraph per string so U+000A never lives in a single `a:t`.
- `morph_xfrm` (function) — Interpolate a box from `a` to `b` at `t` (0..1):
- `morph_pairs` (function) — Pairs of (shape on `a`, shape on `b`) that Morph animates from one to the other:
- `build_morph_frame` (function) — Compute a morph transition frame between slide `a` and slide `b` at progress `t` (0.0 .. 1.0).
- `point_at` (method) — Evaluate position (fractional x, y) at progress t (0.0 .. 1.0).
- `show_order` (function) — Slide indices visited in order, filtering out hidden slides and applying ranges/custom shows.
- `is_shape_visible` (method) — Check if shape is visible at a given step and progress t.

_52 undocumented functions — see `modules/crates_layout-presentation-deck.md`._

### `crates/locus-geospatial-codecs` — 61 functions (21 documented)

_Geospatial container and exchange file format codecs._

**general**

- `parse_filegdb_geometry` (function) — Decodes an ESRI FileGDB shape binary buffer into standard Geometry.
- `parse_kml` (function) — Parses KML XML text into a collection of Placemarks without external parser crates.
- `serialize_kml` (function) — Serializes placemarks into a valid KML 2.2 XML document string.
- `parse_landxml` (function) — Parses LandXML content into alignments and TIN surfaces without external XML crate dependencies.
- `parse_las_header` (function) — Parses LAS header block from raw file bytes.
- `parse_las_points` (function) — Decodes points from LAS bytes according to the header.
- `parse_mif_mid` (function) — Parses a MapInfo MIF geometry stream and corresponding MID attribute lines.
- `decode_adsb_packet` (function) — Decodes 14-byte (112-bit) raw ADS-B Mode S packet.
- `decode_cpr_global` (function) — Decodes geographic position (latitude, longitude) from an even and an odd CPR frame.
- `evaluate` (method) — Evaluates the expression against an attribute dictionary.
- `match_sql_like` (function) — Simple SQL LIKE pattern matcher (% matches any sequence, _ matches single character).
- `decode_ais_char` (function) — Decodes an AIS 6-bit ASCII character to its 6-bit integer value (0..63).
- `decode_aivdm_sentence` (function) — Decodes an NMEA 0183 `!AIVDM` sentence into an `AisMessage`.
- `decode_zigzag` (function) — Decodes MVT zigzag-encoded integer parameter: `(n >> 1) ^ -(n & 1)`.
- `decode_mvt_geometry` (function) — Decodes an MVT command integer sequence into vector Geometry.
- `parse_pmtiles_header` (function) — Parses PMTiles v3 header from a 127-byte slice.
- `read_varint` (function) — Decodes varint from byte stream.
- `decode_pmtiles_directory` (function) — Decodes an uncompressed PMTiles v3 directory into tile entries.
- `zxy_to_tile_id` (function) — Converts (zoom, x, y) tile coordinates to PMTiles Hilbert tile ID.
- `decode_wkb` (function) — Decodes a geometry from binary WKB bytes.
- `encode_wkb` (function) — Encodes a geometry as ISO WKB little-endian bytes.

_40 undocumented functions — see `modules/crates_locus-geospatial-codecs.md`._

### `crates/locus-parametric-solver` — 70 functions (11 documented)

_`locus-parametric-solver` — Categorical 2D sketch constraint solver and CAD typography.

Provides:
- Weighted minimum-norm damped Gauss-Newton (Levenberg-Marquardt) 2D parametric sketch constraint solver (`solver`)
- Conflict detection and minimal conflicting subset reporting
- Over-constraint / redundancy check via Jacobian rank
- Parametric formula expression evaluator with dependency environment and cycle detection
- Heuristic autoconstrain inference across geometric primitives
- Single-stroke CAM/plotter stick font polyline evaluator (`typography::stroke`)
- AutoCAD MTEXT formatting parser, control code decoder, and word wrap layout engine (`typography::mtext`)_

**general**

- `eval_target` (function) — Evaluates target value for dimensional constraints from environment.
- `check_redundancy` (function) — Check if a candidate constraint is redundant with existing active constraints.
- `jacobian` (function) — Numerical Jacobian over the free parameters (row-major, rows x free.len()).
- `extract` (method) — Extract updated entity from solved parameters.
- `decode_controls` (function) — Decode `%%` control codes:
- `plain_mtext` (function) — Convert MTEXT formatting codes to plain text with `\n` line breaks.
- `layout_mtext` (function) — Layout an MTEXT string into positioned lines and strokes.

**numerics**

- `solve_system` (function) — Solve the constraint system on the given model entities.
- `solve_dense` (function) — Solve the dense system `a y = b` (n x n, row-major) by Gaussian elimination with partial pivoting.
- `rank` (function) — Numerical rank of a row-major `rows x cols` matrix (rows normalised first).
- `solve` (function) — Run the damped Levenberg-Marquardt solver from `x0`. Only `free` parameters change.

_59 undocumented functions — see `modules/crates_locus-parametric-solver.md`._

### `crates/manifold-bim-csg` — 99 functions (21 documented)

_`manifold-bim-csg`

UI-agnostic parametric BIM and solid geometry engine:
- Work-metered, non-recursive 3D BSP CSG booleans (`csg`)
- ISO 10303-21 STEP physical file parser (`step`)
- IFC4 / ISO 16739 architectural entity exporter (`ifc`)
- Parametric multi-layer walls, stairs, and MEP runs (`parametric`)_

**computational geometry**

- `prism_from_xz_ring` (function) — Extrudes a strictly convex CCW XZ 2D quad/polygon `[p0, p1, p2, p3]` vertically `[y_min, y_max]`.
- `volume` (function) — Signed volume of a closed triangle mesh.
- `area` (function) — Surface area of a triangle mesh.
- `mitre_corner` (function) — Calculates mitred corner intersection between two straight walls meeting at an angle.

**general**

- `box_brush` (function) — Builds an axis-aligned convex box brush `[min .. max]` with 6 normalized half-space planes.
- `wedge_ramp_brush` (function) — Builds a convex sloped ramp wedge occupying `[min .. max]` along rise axis `0 (+X), 1 (-X), 2 (+Z), 3 (-Z)`.
- `room_shell_brushes` (function) — Composes a convex half-space room shell (floor, ceiling, and 4 walls split around `openings`).
- `corridor_brushes` (function) — Composes an arbitrarily oriented enclosed corridor between `start` and `end`.
- `stairwell_brushes` (function) — Composes a straight stairwell flight (`StairStep` + top/bottom `StairLanding`) using `generate_straight_stair`.
- `arch_brushes` (function) — Composes a semicircular vaulted masonry arch (2 piers + `segments` convex voussoir wedges).
- `brushes_to_map_text` (function) — Serializes convex half-space brushes to a Quake/TrenchBroom-style `.map` worldspawn entity.
- `subtract` (function) — Subtracts `void` solid from `solid`.
- `union` (function) — Unions two solids together.
- `intersect` (function) — Intersects two solids.
- `step_string` (function) — Formats a string as an ISO 10303-21 STEP string literal with Unicode escapes.
- `ifc_guid` (function) — Generates a deterministic 22-character IFC GlobalId from a 64-bit integer seed.
- `finish` (method) — Finishes the document, wrapping it in standard ISO-10303-21 HEADER and DATA sections.
- `export_minimal_building` (function) — Architectural project exporter creating standard hierarchy: Project -> Site -> Building -> Storey -> Wall.
- `generate_straight_stair` (function) — Generates a straight stair flight with uniform risers and treads.

**graph**

- `brushes_to_usda_text` (function) — Emits a valid UTF-8 `.usda` ASCII USD scene graph for the compiled architectural brushes.

**semantics**

- `parse_map_text` (function) — Parses `.map` brush face triple-points back into normalized `ArchBrush` records.

_78 undocumented functions — see `modules/crates_manifold-bim-csg.md`._

### `crates/media-isobmff` — 255 functions (71 documented)

_Clean-room ISO Base Media File Format (MP4, ISO/IEC 14496-12/14/15) and QuickTime (MOV) support.

- **Demux:** [`open`] parses box headers plus `moov` (and `moof` for fragmented files) from a
[`ByteSource`] and builds per-track [`Sample`] tables; media data is read on demand with
[`Mp4File::read_sample`].
- **Mux:** [`Mp4Writer`] writes progressive MP4/MOV (optionally faststart);
[`FragmentedWriter`] writes fragmented MP4.

See the crate README for supported boxes and limitations._

**general**

- `to_string_lossy` (method) — Lossy string form; `©` (0xA9) is mapped to U+00A9, other non-printables to `?`.
- `full_header` (method) — Full-box header: (version, flags).
- `count` (method) — Read a count and verify that `count * entry_size` bytes remain (allocation guard).
- `parse_box_header` (function) — Parse a box header from `buf` (needs up to 32 bytes; fewer if available).
- `find` (function) — Find the first child of the given type (malformed trailing children are ignored).
- `start` (method) — Begin a box; returns a marker to pass to [`end`](Self::end).
- `leaf` (method) — Append a complete box with the given payload.
- `bt2020` (method) — BT.2020 primaries, D65, with the given peak and black in cd/m².
- `to_bytes` (method) — The 24-byte payload shared by `mdcv` and the SEI message.
- `name` (method) — A short human-readable codec name.
- `new` (method) — Build from parameter sets (NAL units without start codes); profile/level taken from the first SPS.
- `from_asc` (method) — Build from an AudioSpecificConfig, decoding its header fields.
- `channels` (method) — Channel count implied by the channel configuration (0 if unspecified).
- `parse_asc` (function) — Decode (audio object type, sampling frequency, channel configuration) from an AudioSpecificConfig.
- `bytes_per_frame` (method) — Bytes per interleaved audio frame (all channels).
- `format_frame` (method) — Format a frame number as `HH:MM:SS:FF` (`;` before the frames when drop-frame).
- `from_record` (method) — Build from a raw `APVDecoderConfigurationRecord` (starting with `configurationVersion = 1`).
- `parse` (method) — Parse the payload of an `apvC` box (with or without the 4-byte `FullBox` header).
- `to_bytes` (method) — Serialize the full `apvC` box payload (4-byte `FullBox` header + `APVDecoderConfigurationRecord`).
- `parse_sample_entry` (function) — Parse one `stsd` entry. `handler` is the track handler type; `is_qt` selects QuickTime
- `video` (method) — Convenience constructor for a video entry.
- `audio` (method) — Convenience constructor for an audio entry (ISO v0 layout; the muxer upgrades PCM in MOV to v2).
- `avc` (method) — H.264 entry (`avc1`).
- `hevc` (method) — HEVC entry (`hvc1`, parameter sets in the config only).
- `av1` (method) — AV1 entry (`av01`).
- `prores` (method) — ProRes entry; `fourcc` one of `apch`/`apcn`/`apcs`/`apco`/`ap4h`/`ap4x`.
- `dnx` (method) — Avid DNxHD / DNxHR entry (`AVdn`, or `AVdh` for DNxHR).
- `apv` (method) — Advanced Professional Video entry (`apv1` + `apvC`).
- `jpeg` (method) — Motion-JPEG entry (`jpeg`).
- `aac` (method) — AAC entry (`mp4a` + `esds`) from an AudioSpecificConfig.
- `pcm` (method) — PCM entry. The muxer picks the on-disk format (`sowt`/`twos`/`lpcm` for MOV, `ipcm`/`fpcm` for MP4).
- `write` (method) — Serialize as a complete sample entry box. For PCM the format is chosen from the brand.
- `quicktime_mpeg_audio_entries` (function) — QuickTime's `.mp2` entry (what ffmpeg writes for MP2 in MOV) is MPEG audio, as `.mp3` is,
- `codec` (method) — The first sample entry's codec configuration.
- `presentation_pts` (method) — Presentation (edit-adjusted) pts of sample `i`.
- `sample_at_pts` (method) — Index of the sample being presented at raw media time `pts` (the last sample, in
- `sample_at_presentation_time` (method) — Like [`sample_at_pts`](Self::sample_at_pts) but for edit-adjusted presentation time.
- `sync_sample_before` (method) — The closest sync sample at or before `index` (decode order); 0 if there is none.
- `sync_samples` (method) — Indices of all sync samples.
- `title` (method) — Title from `©nam` or the `com.apple.quicktime.title` key.
- `read_sample` (method) — Read the bytes of sample `index` of track `track` (index into [`tracks`](Self::tracks)).
- `track_of_kind` (method) — First track of the given kind.
- `open` (function) — Parse an MP4/MOV file. Only box headers, `ftyp`, `moov` and `moof` boxes are read.
- `validate_self_contained_data` (function) — Narrow local-file profile; no external URLs, aliases, extra entries or duplicate tables.
- `take` (method) — Advance by `n` samples, returning the summed duration.
- `handmade` (function) — Hand-built file: uuid/wide/skip boxes, stz2 sizes, co64, ctts v1 with negative offsets,
- `new` (method) — Start a file: writes `ftyp`, a placeholder box and the `mdat` header.
- `add_track` (method) — Add a track; returns its index (track ids are index + 1).
- `add_timecode_track` (method) — Add a QuickTime timecode track referenced by `video_track`. Its single sample (the start
- `write_sample` (method) — Append one sample to track `track` (decode order). For PCM tracks `data` may hold any whole
- `finish` (method) — Finish the file with `moov` after `mdat`. Returns the underlying writer.
- `finish_faststart` (method) — Finish with `moov` in front of `mdat` ("fast start"): media data is shifted forward in place.
- `add_track` (method) — Add a track (before the first fragment). PCM is not supported in fragments.
- `write_sample` (method) — Buffer a sample for the next fragment.
- `flush_fragment` (method) — Write all buffered samples as one `moof` + `mdat` fragment (no-op if nothing is buffered).
- `finish` (method) — Flush remaining samples and return the writer.
- `len` (method) — Total length in bytes.
- `read_at` (method) — Fill `buf` entirely with bytes starting at `offset`; fail with `UnexpectedEof` if past the end.
- `is_empty` (method) — True if the source holds no bytes.
- `tool` (function) — Find a tool silently (see `media_test_support::oracle`).
- `ffmpeg` (function) — ffmpeg, or `None` after printing `SKIPPED` (a failure with `FILMCRAFT_REQUIRE_ORACLES=1`).
- `ffprobe` (function) — ffprobe, or `None` after printing `SKIPPED` (a failure with `FILMCRAFT_REQUIRE_ORACLES=1`).
- `fixture_specs` (function) — (fixture name, ffmpeg arguments after the global options, output file name derived from the name).
- `fixture` (function) — Path to a fixture, generating it with ffmpeg if needed. `None` if ffmpeg is missing or the
- `ffmpeg_decode_errors` (function) — Decode a file with ffmpeg to the null muxer; returns stderr (empty on success).
- `check_packets` (function) — `strict`: ffprobe timestamps must equal ours + edit offset. Otherwise (edit starting mid-frame,
- `generate_fixtures` (function) — Pre-generate every fixture (`cargo xtask fixtures`).
- `interleave` (function) — All samples of all tracks in decode order interleaved by decode time: (track, sample index).
- `assert_same_packets` (function) — Compare ffprobe's view of two files (per-stream packets: pts, dts, size, key flag).
- `all_empty_samples_roundtrip` (function) — Found by `progressive_roundtrip`: only zero-byte samples must not be written as uniform

**numerics**

- `display_rotation` (method) — Clockwise quarter turns (0–3) the `tkhd` matrix applies for display, or None when it is not

_184 undocumented functions — see `modules/crates_media-isobmff.md`._

### `crates/media-ogg` — 43 functions (12 documented)

_Clean-room Ogg demuxer, written from RFC 3533 (the Ogg encapsulation format), RFC 7845 (Ogg
Opus) and the Vorbis I specification's Ogg mapping (section A).

[`open`] reads every page (capture pattern, header, lacing values, CRC-32 checked; damaged
regions are skipped by searching for the next `OggS`), groups them by logical bitstream and
assembles packets — including packets that continue across pages — as lists of byte ranges,
with the granule position of the page each packet completes on. Codec headers (Opus:
`OpusHead` + `OpusTags`; Vorbis: identification, comment, setup) are collected separately from
the audio packets.

[`OpusTiming`] implements RFC 7845 §4: packet start positions from granule positions and
TOC-derived durations, the pre-skip, and end trimming of the final page, so a player can seek
to any 48 kHz sample.

Layer L0: no dependencies beyond `std`, no `unsafe`, builds for `wasm32-unknown-unknown`._

**general**

- `sniff` (function) — The capture pattern at the start of a file.
- `crc32` (function) — CRC-32 of RFC 3533 §6: polynomial 0x04C11DB7, initial value 0, no reflection, no final XOR.
- `header_count` (method) — Header packets before the audio packets.
- `open` (function) — Read every page and assemble the packets of every logical bitstream.
- `stream_of` (method) — The first stream of `codec`.
- `read_packet` (method) — The bytes of packet `i` of stream `s`.
- `opus_packet_samples` (function) — Duration of an Opus packet in 48 kHz samples from its TOC (RFC 6716 §3.1); `None` if invalid.
- `of` (method) — Timing of the Opus stream `s` (`pre_skip` from its `OpusHead`).
- `open_bounded_opus` (function) — Validate framing, checksums, sequence and timing before invoking the
- `page` (function) — Write one page holding `segments` (lacing already computed by `lace`).
- `pkt` (function) — A CELT 20 ms packet (960 samples): TOC config 31, code 0.
- `opus_file` (function) — Header pages, then pages of 3 packets each; the last page's granule trims `trim` samples.

_31 undocumented functions — see `modules/crates_media-ogg.md`._

### `crates/media-test-support` — 52 functions (28 documented)

_Test-only helpers shared by every FilmCraft crate (used as a dev-dependency only).

- [`oracle`]: find `ffmpeg` / `ffprobe` (env vars, `PATH`, well-known dirs) and skip — or, with
`FILMCRAFT_REQUIRE_ORACLES=1`, fail — when they are missing ([`require_ffmpeg!`] & co.).
- [`fixtures`]: the shared fixture directory (`<workspace>/target/fixtures/<crate>`) and
collision-free temporary names for concurrent generators.
- [`golden`]: RGBA8 images, PNG I/O, image-difference metrics and golden-file checks
(`FILMCRAFT_BLESS=1` regenerates references).

ffmpeg/ffprobe are external test oracles and fixture generators only; they are never linked
or shipped (AGENTS.md §2)._

**general**

- `workspace_root` (function) — The workspace root (the directory holding the top-level `Cargo.toml`).
- `fixtures_root` (function) — Root of all generated fixtures: `$FILMCRAFT_FIXTURES_DIR` or `<workspace>/target/fixtures`.
- `fixtures_dir` (function) — `<fixtures root>/<sub>` (created). `sub` may contain `/` (e.g. `"opus/oracle"`).
- `temp_path` (function) — A temporary sibling of `out` that no other thread or process will pick: the stem gets
- `generate` (function) — Return `out` if it already exists (non-empty); otherwise run `make(tmp)` on a [`temp_path`]
- `report` (function) — Print a `FIXTURE <made|cached|skipped> <name>` line (parsed by `cargo xtask fixtures`).
- `generate_and_report` (function) — Run a fixture generator and [`report`] it: `cached` when every path in `outputs` existed
- `encode_png` (function) — Encode as PNG (RGB when fully opaque, else RGBA), maximum compression.
- `decode_png` (function) — Decode a PNG (8-bit gray/RGB/RGBA, palette expanded) to RGBA8.
- `diff` (function) — Compare two images of equal size.
- `blessing` (function) — Whether `FILMCRAFT_BLESS` asks to regenerate references.
- `failures_dir` (function) — Where failing comparisons write `<name>.actual.png` / `<name>.diff.png`.
- `diff_image` (function) — Difference image: |a − b| per channel ×8, opaque.
- `today` (function) — Today's date (UTC) as YYYY-MM-DD, for attribution sidecars.
- `sidecar_text` (function) — The attribution sidecar text for a generated golden image.
- `attribution_row` (function) — The `ATTRIBUTION.md` table row for a golden image at workspace-relative `rel`.
- `check_golden` (function) — Compare `actual` with the golden PNG at `golden` (or bless it). `title` and `generated_by`
- `assert_golden` (function) — [`check_golden`] that panics on failure.
- `find_tool_in` (function) — Find `name` given an explicit override, a `PATH`-style list and extra directories.
- `find_tool` (function) — Find a tool using the process environment (uncached).
- `ffmpeg` (function) — Path of ffmpeg, if available (cached for the process).
- `ffprobe` (function) — Path of ffprobe, if available (cached for the process).
- `oracles_required` (function) — Whether `FILMCRAFT_REQUIRE_ORACLES` is set to a true value.
- `skip` (function) — Report a skipped test: prints `SKIPPED (<context>): <reason>`. With
- `ffmpeg_or_skip` (function) — ffmpeg, or `None` after reporting a skip (see [`skip`]).
- `ffprobe_or_skip` (function) — ffprobe, or `None` after reporting a skip (see [`skip`]).
- `encode_f32` (function) — Encode planar `f32` channels (equal lengths) as a 32-bit float WAV file.
- `write_f32` (function) — Write planar `f32` channels to `path` as a float WAV.

_24 undocumented functions — see `modules/crates_media-test-support.md`._

### `crates/multimodal-synthesis-schema` — 67 functions (7 documented)

_`multimodal-synthesis-schema`

UI-agnostic multimodal synthesis schemas:
- Comprehensive multimodal model capability catalog (`catalog`)
- Reference media attachments and frame coordination (`references`)
- Generation job feed status and deterministic progress/ETA estimation (`job_feed`)
- 2D/3D composition stages and inpainting mask normalization (`stage`)
- 3D Gaussian Splatting and radiance field cost calculation (`splat_cost`)_

**general**

- `requires_audio_ref` (function) — Returns true if the given audio model ID requires an existing audio reference track.
- `pending_status` (function) — Computes estimated progress percentage (0..=99) and a human-readable remaining time label.
- `time_ago` (function) — Relative human-readable time formatting: "just now", "5 minutes ago", etc.
- `calculate_splat_cost` (function) — Calculate the cost of a 3D Gaussian Splat / radiance field generation.
- `credits_for` (function) — Returns the credit cost for a given model and input type.
- `credits_to_usd_cents` (function) — Converts credits to US dollar cents.
- `normalize_mask_bytes` (function) — Normalizes raw RGBA8 or Grayscale image bytes into a deterministic binary mask (255 = target, 0 = ignore).

_60 undocumented functions — see `modules/crates_multimodal-synthesis-schema.md`._

### `crates/pcm-device-output` — 31 functions (2 documented)

_Native PCM device lifecycle; source, decoding, scheduling and authority retain
their existing QualiaDB/host owners. No application-shell dependency._

**general**

- `prepare` (method) — `live` is called on the native device worker, NEVER inside the realtime
- `render` (method) — All slot storage is retained: no allocation/deallocation or source lookup

_29 undocumented functions — see `modules/crates_pcm-device-output.md`._

### `crates/pixel-buffer-output` — 53 functions (43 documented)

_A tiny library providing a GPU-powered pixel buffer.

[`Pixels`] represents a 2D pixel buffer with an explicit image resolution, making it ideal for
prototyping simple pixel-based games, animations, and emulators. The pixel buffer is rendered
entirely on the GPU, allowing developers to easily incorporate special effects with shaders and
a customizable pipeline.

The GPU interface is offered by [`etalon`](https://github.com/mediaprophet/etalon), and is re-exported for
your convenience. Use a windowing framework or context manager of your choice;
[`winit`](https://crates.io/crates/winit) is a good place to start. Any windowing framework that
uses [`raw-window-handle`](https://crates.io/crates/raw-window-handle) will work.

# Environment variables

The builder uses Etalon's environment settings unless explicit builder options override them.

* `ETALON_BACKEND`: Select the graphics backend from those supported by the build and host.
* `ETALON_ADAPTER_NAME`: Select an adapter by a substring of its name.
* `ETALON_POWER_PREF`: Set the fallback adapter power preference (`low` or `high`).

An adapter selected by name takes precedence over the fallback power preference._

**2d**

- `texture_format` (method) — Set the texture format.
- `surface_texture_format` (method) — Set the surface texture format.
- `build_impl` (method) — Create a pixel buffer from the options builder.
- `build` (method) — Create a pixel buffer from the options builder.
- `build_async` (method) — Create a pixel buffer from the options builder without blocking the current thread.
- `new` (method) — Create a pixel buffer instance with default options.
- `new_async` (method) — Asynchronously create a pixel buffer instance with default options.
- `set_scaling_mode` (method) — Set the scaling mode.
- `resize_buffer` (method) — Resize the pixel buffer and zero its contents.
- `resize_surface` (method) — Resize the surface upon which the pixel buffer texture is rendered.
- `render` (method) — Draw this pixel buffer to the configured [`SurfaceTexture`].
- `render_with` (method) — Draw this pixel buffer to the configured [`SurfaceTexture`] using a custom user-provided
- `frame_mut` (method) — Get a mutable byte slice for the pixel buffer. The buffer is _not_ cleared for you; it will
- `frame` (method) — Get an immutable byte slice for the pixel buffer.
- `window_pos_to_pixel` (method) — Calculate the pixel location from a physical location on the window,
- `clamp_pixel_pos` (method) — Clamp a pixel position to the pixel buffer texture size.
- `texture` (method) — Provides access to the internal source [`etalon::Texture`].
- `render` (method) — Draw the pixel buffer to the render target.
- `clip_rect` (method) — Get the clipping rectangle for the scaling renderer.

**3d**

- `render_texture_format` (method) — Set the render texture format.

**general**

- `request_adapter_options` (method) — Add options for requesting a [`etalon::Adapter`].
- `device_descriptor` (method) — Add options for requesting a [`etalon::Device`].
- `etalon_backend` (method) — Set which backends etalon will attempt to use.
- `enable_vsync` (method) — Enable or disable Vsync.
- `present_mode` (method) — Optimistically set the `etalon` present mode.
- `blend_state` (method) — Set the blend state.
- `alpha_mode` (method) — Sets the alpha mode.
- `clear_color` (method) — Set the clear color.
- `check_texture_size` (function) — Compare the given size to the limits defined by `device`.
- `new` (method) — Create a logical texture for a window surface.
- `clear_color` (method) — Change the clear color.
- `adapter` (method) — Returns a reference of the `etalon` adapter used by the crate.
- `enable_vsync` (method) — Enable or disable Vsync.
- `present_mode` (method) — Get the `etalon` present mode.
- `set_present_mode` (method) — Set the `etalon` present mode.
- `reconfigure_surface` (method) — Reconfigure the surface.
- `device` (method) — Provides access to the internal [`etalon::Device`].
- `queue` (method) — Provides access to the internal [`etalon::Queue`].
- `context` (method) — Provides access to the internal [`PixelsContext`].
- `surface_texture_format` (method) — Get the surface texture format.
- `render_texture_format` (method) — Get the render texture format.

**physics**

- `new` (method) — Create a builder that can be finalized into a [`Pixels`] pixel buffer.
- `pixel_aspect_ratio` (method) — Set the pixel aspect ratio to simulate non-square pixels.

_10 undocumented functions — see `modules/crates_pixel-buffer-output.md`._

### `crates/pixel-window-render-adapter` — 17 functions (0 documented)

_An AnyRender WindowRenderer for rendering pixel buffers using the pixels crate_

_17 undocumented functions — see `modules/crates_pixel-window-render-adapter.md`._

### `crates/profile-authoring` — 48 functions (2 documented)

_Bounded metric profile authoring. Source, units and project history remain host-owned._

**computational geometry**

- `profile_sweep` (function) — A metric profile swept along a finite 3-D axis. Concave end caps reuse the

**general**

- `replace` (method) — Pure successor, never a second document store or undo journal.

_46 undocumented functions — see `modules/crates_profile-authoring.md`._

### `crates/provenance-stego-physical` — 207 functions (98 documented)

_Material-gated physical 3D carrier selection and `S3`–`S6` encoding/decoding.

Covers:
- [`s3_aircode`]: Subsurface NIR-transmissive dielectric voids (`carrier = 3`)
- [`s4_sundial_brdf`]: Differential Maker's Sundial Crest & BRDF micro-facets (`carrier = 4`)
- [`s5_tpms_qac`]: Mass-neutral `±3%` TPMS Gyroid eigenmode ratios for `.qac` CQT (`carrier = 5`)
- [`s6_chipless_rf`]: Multi-notch `20%` vs `100%` infill dielectric permittivity slots (`carrier = 6`)

Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0._

**general**

- `from_nibble` (method) — Decode a 4-bit mode nibble fail-closed.
- `to_nibble` (method) — Encode this mode into its 4-bit wire discriminant (`1..=5`).
- `crc16_ccitt` (function) — Compute CRC-16/CCITT-FALSE (`poly = 0x1021`, `init = 0xFFFF`, MSB-first).
- `bits_to_bytes` (function) — Convert 112 MSB-first `{0, 1}` bits into 14 bytes (masking bit `0` LSB).
- `bytes_to_bits` (function) — Expand 14 bytes into 112 MSB-first `{0, 1}` bits.
- `verify_crc16_bytes` (function) — Verify only the trailing 16-bit CRC-16-CCITT over the first 12 bytes.
- `new` (method) — Construct a validated [`Anchor92`], rejecting out-of-range 12-bit shard keys.
- `from_digest_128_prefix` (method) — Construct a Profile B anchor sharing the exact 12-bit `shard_id` of a
- `try_to_bytes` (method) — Encode this anchor into the canonical 14-byte (112-bit) wire frame,
- `to_bytes` (method) — Encode this anchor into the 14-byte (112-bit) wire frame (masking `shard_id`
- `to_bits` (method) — Encode this anchor into 112 MSB-first `{0, 1}` bits.
- `from_bytes` (method) — Decode and fail-closed verify a 14-byte Profile B frame.
- `from_bits` (method) — Decode and fail-closed verify a 112-bit `{0, 1}` slice.
- `validate` (method) — Validate that transmittance fields are finite normalized fractions in `0.0..=1.0`.
- `id` (method) — Numeric Profile A carrier identifier (`1..=6`).
- `from_id` (method) — Decode a numeric carrier identifier (`1..=6`) fail-closed.
- `check_femc_stress` (function) — Validate that a single slot's von Mises stress lies strictly below [`FEMC_MAX_YIELD_PERMILLE`] (`< 250`).
- `check_femc_stress_slice` (function) — Validate a non-empty slice of per-slot von Mises stresses against [`FEMC_MAX_YIELD_PERMILLE`].
- `validate_carrier_material` (function) — Validate whether `carrier` is physically admissible under `profile` fail-closed.
- `select_carrier_for_material` (function) — Deterministically select the highest-priority valid physical carrier for `profile`.
- `validate` (method) — Validate that cavity diameter, skin depth, pitch, and NIR decode thresholds lie within specification bounds.
- `min_wall_thickness_mm` (method) — Minimum total local wall thickness (`skin_depth + cavity_diameter + back_wall`) required to keep a void subsurface.
- `select_safe_aircode_slots` (function) — Filter an arbitrary caller slice of shell candidates down to `512` non-protected,
- `encode_aircode` (function) — Encode a `CreationTreeAnchor` (`carrier = 3`) into 512 subsurface `S3` AirCode placements.
- `decode_aircode_nir` (function) — Decode normalized NIR transillumination observations (`None` or deadband values become `RS(64,32)` erasures).
- `decode_aircode_voids` (function) — Decode direct subsurface tomography / void placement observations with erasure tolerance.
- `validate` (method) — Validate crest diameter, relief amplitude, BRDF micro-facet tilt angle, and decoder tolerances.
- `orient_ring64` (function) — Apply forward `D_4` orientation (`Mirror` then clockwise `Rotation`) to a 64-sector ring.
- `deorient_ring64` (function) — Invert a `D_4` orientation on a 64-sector ring (`deorient_ring64(orient_ring64(r, o), o) == r`).
- `orient_sundial_readout` (function) — Apply forward `D_4` rotation/mirror transform to a [`SundialCrestReadout`].
- `deorient_sundial_readout` (function) — Invert a `D_4` rotation/mirror transform on a [`SundialCrestReadout`].
- `to_readout` (method) — Convert the encoded crest directly into an unoriented differential readout.
- `encode_sundial_crest` (function) — Encode a `CreationTreeAnchor` (`carrier = 4`) into an `S4` Maker's Sundial Crest.
- `decode_sundial_crest` (function) — Decode an `S4` Maker's Sundial Crest readout using differential adjacent-bin subtraction
- `validate` (method) — Validate baseline ratios, `±3%` perturbation bound, modal sensitivity, and residual tolerance.
- `decode_tpms_ratios` (function) — Decode scale- and temperature-invariant eigenfrequency ratios `(f_2/f_1 .. f_10/f_1)` directly.
- `decode_tpms_eigenmodes` (function) — Decode raw acoustic modal frequencies `[f_1..=f_10]` (Hz, e.g. from `.qac` `ModalRecord`s).
- `decode_tpms_cqt_bins` (function) — Decode `.qac` Constant-Q Transform (CQT) spectral peak bin positions `[b_1..=b_10]`
- `validate` (method) — Validate solid relative permittivity (`1.5..=25.0`) and erasure margin bounds.
- `effective_permittivity_for_infill` (function) — Compute effective relative permittivity via Lichtenecker dielectric mixing
- `slot_center_freq_ghz` (function) — Compute the nominal slot center frequency in GHz for `band_index` (`0..64`).
- `encode_chipless_rf` (function) — Encode a `CreationTreeAnchor` (`carrier = 6`) into 512 chipless RF dielectric permittivity slots.
- `decode_chipless_rf_permittivity` (function) — Decode `S6` chipless RF measurements expressed as effective relative permittivity (`epsilon_eff`).
- `decode_chipless_rf_notch_shifts` (function) — Decode `S6` chipless RF measurements expressed as resonant frequency-shift ratios (`1 / sqrt(epsilon_eff)`).
- `inverse` (method) — Return the inverse rotation (`R^{-1}`).
- `quarter_turns` (method) — Number of 90-degree clockwise steps (`0..=3`).
- `index` (method) — Canonical index `0..8` into [`Self::ALL`].
- `is_locked` (method) — Returns `true` when the correlation margin strictly exceeds `min_margin`
- `orient_4x4` (function) — Apply forward `D_4` orientation (`Mirror` then clockwise `Rotation`) to a `4x4` patch.
- `deorient_4x4` (function) — Invert a `D_4` orientation on a `4x4` patch (`deorient_4x4(orient_4x4(g, o), o) == g`).
- `orient_16x16` (function) — Apply forward `D_4` orientation (`Mirror` then clockwise `Rotation`) to a `16x16` codeword grid.
- `deorient_16x16` (function) — Invert a `D_4` orientation on a `16x16` codeword grid (`deorient_16x16(orient_16x16(g, o), o) == g`).
- `orient_ring16` (function) — Apply forward `D_4` orientation to a 16-chip azimuthal ring (`0..16` clockwise).
- `deorient_ring16` (function) — Invert a `D_4` orientation on a 16-chip azimuthal ring (`deorient_ring16(orient_ring16(r, o), o) == r`).
- `pilot_4x4_bits` (function) — Generate the canonical 16-chip `{0, 1}` pattern for a `4x4` pilot topology
- `pilot_4x4_bipolar` (function) — Generate the signed bipolar `{-1.0, +1.0}` reference pilot (`1 -> +1.0`, `0 -> -1.0`).
- `pilot_ring16_bits` (function) — Generate the canonical 16-chip `{0, 1}` ring pilot (`0xF9AD`) for a given `D_4` state.
- `pilot_ring16_bipolar` (function) — Generate the signed bipolar `{-1.0, +1.0}` ring pilot for a given `D_4` state.
- `build_sign_table` (function) — Precomputed sign table `(+1.0 / -1.0)` for all 8 `D_4` states of a given topology.
- `detect_4x4` (function) — Detect all 8 `D_4` orientation/mirror states on a `4x4` pilot patch in a single
- `detect_4x4_with` (function) — Detect all 8 `D_4` orientation/mirror states using an explicit [`SyncTopology`].
- `new` (method) — Construct a 2D tile coordinate from row and column indices.
- `seed` (method) — Deterministic 32-bit avalanche seed for this tile.
- `encode_tile` (function) — Encode one 64-symbol Luby/RaptorQ micro-block tile `{0, 1}` from a 256-bit
- `encode_tile_bipolar` (function) — Encode one 64-symbol micro-block tile directly into bipolar LLRs (`0 -> +1.0`, `1 -> -1.0`).
- `new` (method) — Construct an empty zero-heap accumulator.
- `reset` (method) — Clear all accumulated tile observations.
- `ingested_tiles` (method) — Number of tiles ingested since initialization or [`Self::reset`].
- `parity_count` (method) — Number of active degree-2/3 parity constraints held in the fixed pool.
- `ingest_tile` (method) — Ingest a 64-symbol surviving tile of `f32` LLRs.
- `ingest_tile_f16` (method) — Ingest a 64-symbol surviving tile of IEEE-754 `f16` (`u16`) LLRs.
- `finalize_llrs` (method) — Run damped soft min-sum belief propagation over all ingested direct and
- `decode_anchor92` (method) — Reconstruct the 256-slot soft LLR codeword and decode via `CA-Polar(256, 112) SCL-8`.
- `shard_id` (method) — Return the top 12 bits of `self.digest_128` (`0..=4095`), matching the
- `encode_anchor` (function) — Encode the anchor in a 512-bit RS(64,32) block with fixed zero padding.
- `decode_anchor` (function) — Decode a framed RS block. Missing or low-confidence symbols are erasures.
- `interleave_slot` (function) — Compute the 2D `16x16` toroidal coprime-stride shear interleaver channel slot
- `deinterleave_slot` (function) — Map a Polar codeword bit index to its 2D interleaved channel index.
- `deinterleave_llrs` (function) — Gather and sanitize 256 channel LLRs back into Polar codeword index order.
- `f16_to_f32` (function) — Convert an IEEE-754 binary16 (`f16`) bit pattern into `f32` without external crates.
- `f32_to_f16` (function) — Convert an `f32` into IEEE-754 binary16 (`f16`) using round-to-nearest-ties-to-even.
- `accumulate_llrs` (function) — Sum multi-frame temporal `f32` LLRs in-place (clamping NaN to `0.0` erasure
- `accumulate_llrs_f16` (function) — Sum a temporal frame of IEEE-754 `f16` (`u16`) LLRs into an `f32` accumulator.
- `encode_polar_256_uninterleaved` (function) — Encode 112 information/CRC bits directly into 256 uninterleaved Polar codeword bits
- `encode_polar_256` (function) — Encode a 14-byte (`112`-bit) block through `CA-Polar(256, 112)` and the `16x16`
- `encode_anchor92` (function) — Encode a validated [`Anchor92`] directly into 256 2D-interleaved channel bits.
- `decode_polar_256_scl8` (function) — Decode 256 2D-interleaved soft `f32` LLRs using `CA-Polar(256, 112) SCL-8`,
- `decode_polar_256_scl8_f16` (function) — Decode 256 2D-interleaved IEEE-754 `f16` (`u16`) LLRs using `CA-Polar(256, 112) SCL-8`.
- `decode_anchor92_scl8` (function) — Decode 256 2D-interleaved soft `f32` LLRs directly into a validated [`Anchor92`].
- `decode_anchor92_scl8_f16` (function) — Decode 256 2D-interleaved IEEE-754 `f16` (`u16`) LLRs into a validated [`Anchor92`].

**numerics**

- `detect_ring16` (function) — Detect all 8 `D_4` orientation/mirror states on a 16-chip circular/linear
- `from_index` (method) — Construct a tile coordinate from a linear tile index (`0..=u32::MAX`).
- `interleave_bits` (function) — Scatter 256 Polar codeword bits onto the `16x16` toroidal channel matrix.

**physics**

- `simulate_aircode_nir_contrast` (function) — Simulate calibrated Beer-Lambert NIR transillumination contrast (`0.0` solid -> `~1.0` void)
- `simulate_biased_readout` (method) — Simulate camera/grazing-light observation under strong directional illumination bias
- `verify_tpms_mass_neutrality` (function) — Verify that every strut perturbation in `schedule` stays within `±3%` and sums to zero net mass change.
- `encode_tpms_gyroid` (function) — Encode a `CreationTreeAnchor` (`carrier = 5`) into a mass-neutral `±3%` TPMS Gyroid strut schedule.
- `simulate_tpms_eigenfrequencies` (function) — Simulate physical tap/ultrasonic eigenfrequencies `[f_1..=f_10]` (Hz) under arbitrary

_109 undocumented functions — see `modules/crates_provenance-stego-physical.md`._

### `crates/radiance-camera-raw` — 35 functions (14 documented)

_# Radiance Camera RAW & Computational Sensor Optics

Provides pure-Rust, memory-bounded, zero-unsafe algorithms for:
- Camera sensor CFA demosaicing (Bayer RGGB/BGGR/GRBG/GBRG with Bilinear, AHD, and RCD, plus Fujifilm 6x6 X-Trans)
- Sensor black/white level calibration and dual-illuminant color matrix white balance
- Non-destructive parametric RAW development pipeline (EV, WB, tonal recovery, tone curves, 8-band HSL, split toning, detail, vignette, radial distortion)
- Multi-exposure bracket HDR radiance map fusion with motion deghosting
- Multi-image panorama stitching with multi-band Burt-Adelson Laplacian pyramid blending
- Metadata structures (EXIF, XMP, IPTC), GPX tracklog geotag interpolation with meridian wrapping
- Reversible append-only catalog journal with undo/redo and smart album boolean query evaluation

Execution and provenance guarantees are grounded in international human rights instruments
(UDHR Articles 12, 18, 19, 27; ICCPR Articles 17, 19; ICESCR Article 15) and Informatics Fiduciary duties._

**3d**

- `normalize_raw` (function) — Normalizes 16-bit raw sensor data to scene-linear f32 in [0.0, 1.0]
- `stitch_panorama` (function) — Multi-band Burt-Adelson pyramid blending for multi-image panorama stitching.

**general**

- `color_at` (method) — Returns 0 for Red, 1 for Green, 2 for Blue at sensor coordinate (x, y).
- `demosaic_bilinear` (function) — Bilinear demosaicing for Bayer sensor data.
- `demosaic_ahd` (function) — Adaptive Homogeneity-Directed (AHD) demosaicing for Bayer CFA.
- `demosaic_rcd` (function) — Ratio-based Color Difference (RCD) demosaicing for Bayer CFA.
- `cache_digest` (method) — Computes deterministic 64-bit FNV-1a hash over all parameters.
- `hat_weight` (function) — Hat weighting function: favors midtones, drops to 0 at extremes (over/underexposure).
- `merge_hdr` (function) — Multi-exposure bracket HDR radiance map fusion with motion deghosting.
- `interpolate_position` (method) — Interpolates GPS location at `time` (seconds since epoch) with a maximum gap limit.

**graph**

- `demosaic_xtrans` (function) — Edge-weighted color-difference demosaicing for Fujifilm 6×6 X-Trans CFA patterns.

**numerics**

- `interpolate_dual_illuminant_matrix` (function) — Dual-illuminant color matrix white balance.
- `demosaic_raw` (function) — Demosaics a raw 16-bit sensor buffer into linear RGB f32.
- `develop_image` (function) — Applies non-destructive develop pipeline to linear RGB image data.

_21 undocumented functions — see `modules/crates_radiance-camera-raw.md`._

### `crates/radiance-color-grading` — 175 functions (40 documented)

_`radiance-color-grading` — Categorical film color science, color space transforms, and real-time scopes.

Provides:
- Standard color space transforms: Rec.709, Rec.2020, ACEScc, ACEScct, ACEScg, P3-D65
- ASC CDL v1.2 (Slope / Offset / Power / Saturation) forward, inverse, and XML parsing
- 3-way color wheels (Lift / Gamma / Gain / Offset / Balance)
- `.cube` and `.3dl` 3D LUT parser, generator, and tetrahedral/trilinear interpolation
- Camera log curves: Sony S-Log3, Panasonic V-Log, Canon Log 2/3, ARRI LogC3/4, Apple Log, DJI D-Log
- Tone mapping operators: Reinhard, ACES fitted, Filmic, ITU-R BT.2446a
- Real-time video scopes: Waveform monitor, Vectorscope (with skin-tone line and 75%/100% targets), RGB Parade, Histograms

Grounded in international human rights instruments protecting creative expression, moral rights,
cultural heritage, and informatics fiduciary integrity (UDHR Articles 12, 19, 27; ICCPR Articles 17, 19;
ICESCR Article 15)._

**general**

- `apply` (method) — Forward ASC CDL: `out = clamp((in * slope + offset)^power)`.
- `invert` (method) — Exact inverse of ASC CDL (within clamped range).
- `parse_xml` (method) — Parse ASC CDL XML string (`.cc`, `.ccc`, `.cdl`).
- `apply` (method) — Apply Lift/Gamma/Gain + Offset grading to an RGB triplet.
- `apply` (method) — Tetrahedral 3D interpolation.
- `apply_trilinear` (method) — Trilinear 3D interpolation.
- `parse_cube` (method) — Parse a `.cube` file string.
- `to_cube` (method) — Serialize this 3D LUT to `.cube` format string.
- `parse_cube` (method) — Parse a `.cube` text representation.
- `to_cube` (method) — Serialize to `.cube` format string.
- `kr_kb` (method) — (Kr, Kb) luma coefficients.
- `peak_nits` (method) — The content peak for tone mapping.
- `normalize_y` (function) — Quantized integer sample -> normalized Y float (0..1 nominal).
- `normalize_c` (function) — Quantized integer sample -> normalized Cb/Cr float (-0.5..0.5 nominal).
- `denormalize_y` (function) — Normalized Y float (0..1 nominal) -> integer sample clamped to range.
- `denormalize_c` (function) — Normalized Cb/Cr float (-0.5..0.5 nominal) -> integer sample clamped to range.
- `rgb_to_hsl` (function) — RGB (0..1) -> HSL (h in 0..1).
- `parse_hex` (function) — Parse `#rrggbb` / `#rrggbbaa` into 0..1 floats.
- `primaries` (method) — (x, y) coordinates of R, G, B primaries.
- `to_xyz` (method) — RGB -> CIE XYZ (normalised so white Y = 1).
- `luma` (method) — Luminance weights (Y row of `to_xyz`).

**numerics**

- `encode` (method) — Working linear -> grading signal.
- `decode` (method) — Grading signal -> working linear.
- `encode` (method) — Linear scene reflectance -> log signal.
- `decode` (method) — Log signal -> linear scene reflectance.
- `from_code` (method) — From an ISO/IEC 23091-2 `matrix_coefficients` code.
- `ycbcr_to_rgb` (function) — Convert normalized Y'CbCr (Y in 0..1, Cb/Cr in -0.5..0.5) to non-linear R'G'B'.
- `rgb_to_ycbcr` (function) — Convert non-linear R'G'B' (nominal 0..1) to normalized Y'CbCr.
- `to_linear` (function) — Convert encoded display value to linear light.
- `from_linear` (function) — Convert linear light to encoded display value.
- `srgb_u8_to_linear_table` (function) — 256-entry table: sRGB-encoded u8 -> linear f32.
- `linear_to_srgb_u8_table` (function) — 4096-entry table: linear (0..1 quantised to 12 bits) -> sRGB u8.
- `npm` (function) — Normalised primary matrix (SMPTE RP 177).
- `gamut_matrix` (function) — Linear RGB in `src` -> linear RGB in `dst`.
- `bradford` (function) — Bradford chromatic adaptation transform matrix between two white points.
- `map_luma` (method) — Apply tone mapping to a linear luminance value `y` with target peak `peak_nits`.
- `apply_rgb` (method) — Apply tone mapping to an RGB triplet in linear working units.
- `apply` (method) — Transform an encoded source color triplet to sequence working linear light.
- `apply` (method) — Transform sequence working linear color to target encoded display/export color.

**semantics**

- `luma709` (function) — Rec.709 luma of a linear or encoded RGB triple.

_135 undocumented functions — see `modules/crates_radiance-color-grading.md`._

### `crates/raster-blend-operators` — 62 functions (23 documented)

_Pure channel blend operators, HDRI operators, and W3C/PDF blend modes.

Inputs are expected in the normalized channel range `[0, 1]` or HDR floating-point ranges.
This crate does not own persistent image formats, document state, or display pipelines._

**general**

- `blend_channel` (function) — Evaluates one operator for one backdrop/source channel pair.
- `color_burn_u8` (function) — Byte-quantized Color Burn operator in `0..=255`.
- `color_dodge_u8` (function) — Byte-quantized Color Dodge operator in `0..=255`.
- `vivid_light_u8` (function) — Byte-quantized Vivid Light operator in `0..=255`.
- `hard_mix_u8` (function) — Byte-quantized Hard Mix operator in `0..=255`.
- `blend_operator_rgb` (function) — Evaluates a `BlendOperator` independently for three RGB channels.
- `group` (method) — Index of the separator group (0..=5).
- `is_separable` (method) — Whether the mode works on each colour channel separately (all but Hue, Saturation, Color, Luminosity).
- `parse` (method) — Parse a label or identifier, case/space-insensitively.
- `blend_mode_rgb` (function) — Evaluates a `BlendMode` on straight (not premultiplied) RGB in `[0, 1]`.
- `blend_rgb` (function) — Evaluates an operator or blend mode independently across RGB channels.
- `composite` (function) — Source-over compositing of `source` onto `backdrop` with `mode` (straight RGBA in `0..=1`).
- `cmyk_planes` (function) — Splits a CMYK colour into two additive planes for blending.
- `planes_cmyk` (function) — Combines blended CMY and K planes back into CMYK.
- `pin_light_f32` (function) — HDRI Pin Light: conditional min/max against thresholded source.
- `pegtop_light_f32` (function) — HDRI Pegtop Soft Light approximation.
- `soft_light_f32` (function) — W3C/PDF Soft Light channel blend function.
- `exclusion_f32` (function) — HDRI Exclusion: `backdrop + source - 2.0 * backdrop * source`.
- `difference_f32` (function) — HDRI Difference: `|backdrop - source|`.
- `divide_f32` (function) — HDRI Divide: `backdrop / source` (safeguarded against division by zero).

**numerics**

- `linear_dodge_f32` (function) — HDRI Linear Dodge (Additive): `backdrop + source`.
- `linear_burn_f32` (function) — HDRI Linear Burn: `backdrop + source - 1.0`.
- `linear_light_f32` (function) — HDRI Linear Light: `backdrop + 2.0 * source - 1.0`.

_39 undocumented functions — see `modules/crates_raster-blend-operators.md`._

### `crates/raster-layer-mask-adapter` — 60 functions (19 documented)

_Checked conversion adapter between QualiaDB's layer-mask operations,
digital painting brush dynamics, and selection-morphology pipelines.

Grounded in international human rights instruments (UDHR Articles 12, 19, 27; ICESCR Article 15)
and Informatics Fiduciary duties._

**2d**

- `preflight_dimensions` (function) — Validates shape, radius, coverage, and caller-selected limits without allocating algorithm
- `preflight` (function) — Validates shape, radius, coverage, and caller-selected limits without allocating algorithm
- `try_expand` (function) — Checked Euclidean expansion. Caller-selected limits are enforced before mask or EDT buffers
- `preflight` (function) — Validates shape, radius, coverage, and caller-selected limits without allocating algorithm
- `try_expand` (function) — Checked Euclidean expansion. Caller-selected limits are enforced before mask or EDT buffers
- `evaluate_knockout` (function) — Evaluates knockout composition for a single straight-alpha RGBA pixel.
- `evaluate` (method) — Evaluates effective Blend If multiplier for a pixel.
- `mix_dab` (function) — Simulates a single dab of the wet mixer brush over a sampled canvas pixel.

**general**

- `try_contract` (function) — Checked Euclidean contraction, preserving PhotoCraft's inversion/expansion/inversion behavior.
- `try_contract` (function) — Checked Euclidean contraction, preserving PhotoCraft's inversion/expansion/inversion behavior.
- `generate_dabs` (function) — Generates a list of dabs from discrete input points using brush spacing and dynamics.
- `preflight_mask` (function) — Admits a checked edit without converting or allocating the source mask.
- `modify_layer_mask` (function) — Transform the current U8 layer mask and return replacement bytes only after
- `scale_mask_density` (function) — Scales layer mask density in-place or returns scaled copy.
- `feather_mask` (function) — Applies separable 2D Gaussian feathering to an 8-bit mask buffer.
- `propagate_clipping_mask_alpha` (function) — Propagates clipping mask base alpha onto a clipped layer's alpha buffer.
- `weight` (method) — Evaluates visibility weight (0.0..=1.0) for a sample `v` in `0.0..=255.0`.

**graph**

- `try_border` (function) — Checked soft band on both sides of the mask edge, following PhotoCraft's measured source oracle.
- `try_border` (function) — Checked soft band on both sides of the mask edge, following PhotoCraft's measured source oracle.

_41 undocumented functions — see `modules/crates_raster-layer-mask-adapter.md`._

### `crates/raster-selection-morphology` — 46 functions (20 documented)

_Euclidean morphology for caller-owned, row-major selection coverage masks.

Use the checked `try_*` operations to validate finite coverage, dimensions, radius,
and caller-selected work and logical-payload budgets before allocating. The returned
values remain the responsibility of the caller's authoritative editable image state.
This crate owns no document, selection identity, history, canvas-boundary policy,
persistent mask format, or compositor._

**2d**

- `edt` (function) — Euclidean distance to the nearest `true` pixel, in row-major order.
- `old_edt` (function) — Euclidean distance to the nearest `true` pixel.
- `skeletonize_mask` (function) — Topological skeletonization via the Zhang-Suen thinning algorithm.

**general**

- `row_distance` (function) — Lower envelope of parabolas with integer vertical distances. Work is O(row length): each
- `old_dt1` (function) — 1D squared distance transform (Felzenszwalb & Huttenlocher).
- `square` (method) — Square structuring element of width `2 * radius + 1`.
- `disk` (method) — Circular disk structuring element of given floating-point radius.
- `diamond` (method) — Diamond structuring element with Manhattan radius `|dx| + |dy| <= radius`.
- `cross` (method) — Cross structuring element (`dx == 0 || dy == 0`).
- `rectangle` (method) — Flat rectangular structuring element.
- `from_slice` (method) — Custom structuring element from row-major slice.
- `grayscale_dilate` (function) — Grayscale morphological dilation: `out(x, y) = max (input + kernel)`.
- `grayscale_erode` (function) — Grayscale morphological erosion: `out(x, y) = min (input - kernel)`.
- `apply_morphology` (function) — Applies a morphological method to a 2D grayscale raster.
- `distance_transform_f32` (function) — Euclidean distance transform on a thresholded raster mask (`>= 0.5` inside).
- `preflight_dimensions` (function) — Validates shape, radius, and caller-selected limits before any buffer conversion/allocation.
- `preflight` (function) — Validates shape, radius, coverage, and caller-selected limits without allocating algorithm buffers.
- `try_expand` (function) — Checked Euclidean expansion. Caller-selected limits are enforced before mask or EDT buffers
- `try_contract` (function) — Checked Euclidean contraction.

**graph**

- `try_border` (function) — Checked soft band on both sides of the mask edge.

_26 undocumented functions — see `modules/crates_raster-selection-morphology.md`._

### `crates/raster-spatial-operators` — 62 functions (24 documented)

_Pure Rust raster spatial operators.

Provides five high-performance, UI-agnostic spatial image processing engines:
1. `seam_carve`: Avidan-Shamir dynamic-programming energy-map seam carving.
2. `distort`: Affine, 8-DOF Perspective homography, Arc, Polar/DePolar, and Barrel lens distortion.
3. `convolve`: Separable 2D Gaussian blur, unsharp mask, Sobel/Laplacian edge detection, and general 2D kernel convolution.
4. `resample`: Filter-bank image resampling (`MitchellNetravali`, `CatmullRom`, `Lanczos3`, `Kaiser`, `Blackman`, `Bessel`).
5. `octree`: Octree palette reduction and color quantization with Floyd-Steinberg error diffusion._

**2d**

- `gaussian_blur_rgba8` (function) — Separable 2D Gaussian blur for RGBA8 buffer.
- `distort_rgba8` (function) — Distort an RGBA8 buffer.
- `distort_rgba32f` (function) — Distort an RGBA32F buffer.
- `seam_carve_rgba32f` (function) — Carve seams from an RGBA32F buffer (`[f32]`, 4 values per pixel).

**computational geometry**

- `fit_size` (function) — Compute target dimensions to fit aspect ratio inside bounding box.

**general**

- `normalized` (method) — Normalize kernel weights so their sum is 1.0 (if sum is non-zero).
- `gaussian_kernel_1d` (function) — Create a 1D Gaussian kernel with radius and standard deviation sigma.
- `convolve_rgba8` (function) — General 2D convolution for RGBA8 image buffer.
- `convolve_rgba32f` (function) — General 2D convolution for RGBA32F image buffer.
- `gaussian_blur_rgba32f` (function) — Separable 2D Gaussian blur for RGBA32F buffer.
- `unsharp_mask_rgba8` (function) — Unsharp mask sharpening for RGBA8 buffer.
- `map_inverse` (method) — Maps destination coordinate `(dst_x, dst_y)` back to source coordinate `Option<(src_x, src_y)>`.
- `build_palette` (method) — Reduce octree leaves to `max_colors`.
- `octree_quantize_rgba8` (function) — Quantize RGBA8 image to at most `max_colors` using Octree reduction with optional Floyd-Steinberg dithering.
- `octree_quantize_rgba32f` (function) — Quantize RGBA32F image to at most `max_colors` using Octree reduction.
- `support` (method) — Spatial support radius in pixels.
- `weight` (method) — Continuous weighting function at distance `x`.
- `bessel_i0` (function) — Zeroth-order modified Bessel function of the first kind I_0(x).
- `bessel_j1` (function) — First-order Bessel function of the first kind J_1(x).
- `resample_rgba8` (function) — Resample an RGBA8 buffer to new target dimensions.
- `resample_rgba32f` (function) — Resample an RGBA32F buffer to new target dimensions.
- `seam_carve_rgba8` (function) — Carve seams from an RGBA8 buffer to achieve target dimensions.

**graph**

- `sobel_edge_rgba8` (function) — Sobel gradient magnitude edge detection for RGBA8 buffer.
- `laplacian_edge_rgba8` (function) — Laplacian 2D second-derivative edge detector for RGBA8 buffer.

_38 undocumented functions — see `modules/crates_raster-spatial-operators.md`._

### `crates/surface-layered-codecs` — 50 functions (15 documented)

_# Surface Layered Codecs & Multi-Layer Document Exchange

Provides pure-Rust, memory-bounded, zero-unsafe codecs for layered raster document formats:
- Adobe Photoshop PSD (v1) and PSB (v2 64-bit Large Document Format) encoder and decoder
- Channel compression: Apple PackBits RLE and Raw codecs
- Layer records: geometry, clipping masks, blend mode tags (`8BIM`), and Pascal layer names
- Adobe Brush Resource (`.abr`) parser for legacy v1/v2 and modern v6+ sampled brush tips
- Serif Affinity suite container format reader (`.afphoto`, `.afdesign`, `.afpub`)
- GIMP XCF (`.xcf`) and OpenRaster (`.ora`) multi-layer image decoders

All execution and provenance guarantees are grounded in international human rights instruments
(UDHR Articles 12, 18, 19, 27; ICCPR Articles 17, 19; ICESCR Article 15) and Informatics Fiduciary duties._

**general**

- `read_affinity_header` (function) — Reads and validates the 72-byte Affinity container header.
- `parse_affinity_archive` (function) — Parses an Affinity archive, indexing its FAT entries and preview metadata.
- `extract_affinity_preview` (function) — Inspects the embedded preview thumbnail record without full image decode.
- `encode` (function) — Encodes data using PackBits run-length encoding.
- `decode` (function) — Decodes PackBits compressed data until `expected_len` bytes are produced.
- `new` (method) — Creates a blank document with given dimensions and color mode.
- `decode` (method) — Decodes a PSD or PSB document from bytes.
- `encode` (method) — Serializes the document into PSD or PSB binary format with PackBits compression.
- `to_rgba8` (method) — Converts layer channel data to standard 8-bit RGBA pixels.
- `parse_abr` (function) — Parses an Adobe Brush (`.abr`) file from bytes.
- `parse_xcf` (function) — Decodes an XCF image file from bytes.
- `parse_ora` (function) — Decodes an OpenRaster package (.ora) from raw ZIP archive bytes.
- `read_zip_entries` (function) — Minimal pure-Rust ZIP local file record parser for stored (uncompressed) or raw members.
- `parse_stack_xml` (function) — Parses dimensions and layers from `stack.xml`.
- `extract_attribute` (function) — Helper to extract XML attribute value.

_35 undocumented functions — see `modules/crates_surface-layered-codecs.md`._

### `crates/surface-pbr-studio` — 119 functions (22 documented)

_surface-pbr-studio: UI-agnostic categorical PBR surface and radiance studio.

Provides zero-allocation BVH ray acceleration, multi-channel PBR layer compositing,
3D UV texture painting, ray-cast mesh map baking, OpenPBR/MaterialX 1.39 export,
and clean-room brush dynamics.

Grounded in international human rights instruments (UDHR Articles 12, 19, 27; ICESCR Article 15)
and Informatics Fiduciary duties._

**2d**

- `apply_dab` (function) — Applies a single dab centered at `(uv.x, uv.y)` with the current brush.
- `apply_eraser_dab` (function) — Erases pixels within a dab area.

**3d**

- `generate_materialx_document` (function) — Generates a complete MaterialX 1.39 XML document connecting maps to a surface shader.
- `compute_normals` (method) — Compute face/area-weighted vertex normals if not provided.

**computational geometry**

- `mikkt_tangents_for_mesh` (function) — Derive MikkTSpace-compatible per-vertex orthogonal tangent frames `[tx, ty, tz, sign]`
- `normal_gated_cage_raycast` (function) — Two-pass normal-gated bidirectional cage raycast against `high_mesh`:
- `dilate_uv_gutter_jfa` (function) — Jump-Flood Voronoi UV gutter dilation (`dilate_uv_gutter_jfa`) filling invalid exterior texels
- `bake_map` (function) — Bake a single-mesh PBR map using BVH raycasting, MikkTSpace tangent normal projection,
- `bake_map_high_to_low` (function) — Bake a PBR map onto `low_mesh`'s UV space using two-pass normal-gated BVH raycasting against
- `build` (method) — Build a BVH for a mesh. An empty mesh yields an empty tree.
- `intersect` (method) — Finds the closest ray-mesh intersection.
- `ray_triangle` (function) — Möller–Trumbore ray-triangle intersection (hits both front and back faces).
- `polyfill` (function) — Fills a connected UV island or polygon bounding region with constant color.

**general**

- `composite` (method) — Evaluates the layer stack into rendered images for all present channels.
- `standard_presets` (function) — Catalog of standard calibrated PBR materials.
- `create_quad` (method) — Creates a unit quad on the XY plane with UVs in [0, 1].
- `create_cube` (method) — Creates a unit cube centered at origin.
- `paint_stroke` (function) — Paints an interpolated stroke along a path.
- `procedural_round` (method) — Generates a procedural circular tip mask with smooth falloff.
- `parse_brush_properties` (function) — Parses clean-room brush settings from key-value pairs.
- `box_blur` (method) — Fast separable box blur of all channels.

**semantics**

- `guard_pbr_semantic_drift` (function) — Guard linear PBR albedo and optional glTF ORM (`R=AO, G=Roughness, B=Metallic`) against

_97 undocumented functions — see `modules/crates_surface-pbr-studio.md`._

### `crates/terrain-brushes` — 104 functions (13 documented)

_Copy-on-Write (`Arc<Vec<f32>>`) tile heightfield snapshot & delta undo/redo stack
with a local 64-byte in-memory StrokeSample journal; no wire format is implied.

Adapted from EarthCraft-main v0.2.0 under MIT License.
Copyright (c) EarthCraft contributors.
Licensed under the MIT License._

**general**

- `load_tile` (method) — Import one already-decoded finite height tile before local history begins.
- `apply_stroke_sample` (method) — Prepare all touched tile successors, then install atomically for this sample.
- `commit_stroke` (method) — Commit preparation refuses without changing preview, redo, IDs or history.
- `cancel_stroke` (method) — Restore the precise original tile Arcs without committing or changing history.
- `discard_local_history` (method) — Deliberately discard local undo/redo history, retaining current tile data and Arcs.
- `payload_memory_bytes` (method) — Conservative tile-reference/sample payload estimate, not distinct allocation or heap bytes.
- `new_with_neighborhood_sampling` (method) — Explicitly select neighbourhood semantics for new work or known-version replay.
- `load_tile` (method) — Import one already-decoded finite height tile before local history begins.
- `apply_stroke_sample` (method) — Prepare all touched tile successors, then install atomically for this sample.
- `commit_stroke` (method) — Commit preparation refuses without changing preview, redo, IDs or history.
- `cancel_stroke` (method) — Restore the precise original tile Arcs without committing or changing history.
- `discard_local_history` (method) — Deliberately discard local undo/redo history, retaining current tile data and Arcs.
- `payload_memory_bytes` (method) — Conservative tile-reference/sample payload estimate, not distinct allocation or heap bytes.

_91 undocumented functions — see `modules/crates_terrain-brushes.md`._

### `crates/terrain-erosion-solvers` — 50 functions (18 documented)

_Deterministic geomorphological heightfield erosion and surface modeling solvers.

Provides pure mathematical 2D heightfield solvers for physical terrain processes:
- Multi-scale thermal slope relaxation and scree synthesis (`thermal_shaper`)
- Particle-based hydraulic droplet erosion and sediment transport (`hydraulic_droplet`)
- Hydrological priority-flood depression conditioning and D8 flow routing (`drainage_pyramid`)
- Elevation-dependent snowfall, freeze/thaw, and avalanche mass transport (`snow_accumulation`)
- Hydrostatic water-table lake filling and coastal shoreline smoothing (`lacustrine_fill`)
- Planetary impact crater cavity and ejecta rim lip morphology (`crater_morphology`)
- Stratigraphic stepped terrace rock layer modulation (`fractal_terrace`)

Grounded in international human rights instruments (UDHR Article 27; ICESCR Article 15)
and Informatics Fiduciary duties ensuring scientific rigor, deterministic simulation,
and moral attribution in environmental modeling._

**economics**

- `fill_lakes` (function) — Fill lakes, depressions, and seas up to hydrostatic equilibrium across a 2D heightfield.

**general**

- `crater_profile` (function) — Profile calculation for relative crater elevation offset at `normalized_dist` (0 = center, 1 = outer rim lip).
- `apply_crater` (function) — Apply a single impact crater cavity and raised rim onto a 2D heightfield.
- `generate_craterfield` (function) — Generate a multi-crater planetary field using deterministic cell distribution.
- `priority_flood_fill` (function) — Condition a heightfield by filling all internal depression sinks to their spillway elevation.
- `d8_flow_directions` (function) — Compute D8 steepest descent flow directions for each cell.
- `flow_accumulation` (function) — Compute upstream flow accumulation area for every cell from D8 directions.
- `carve_channels` (function) — Carve fluvial river channels into a conditioned heightfield along high-accumulation paths.
- `drainage_network` (function) — Execute full drainage analysis pipeline: priority-flood conditioning, D8 routing, accumulation, and channel carving.
- `build_perm_table` (function) — PRNG table generator for strata hash lookup.
- `evaluate_stratum` (function) — Compute single-elevation terraced profile and strata color index.
- `apply_terraces` (function) — Apply stratigraphic terracing to an entire 2D heightfield in-place.
- `lcg` (function) — LCG step: deterministically advances generator state.
- `thermal_shape` (function) — Apply multi-scale thermal shaping to relax steep slopes across a resolution pyramid.
- `thermal_shape_with` (function) — Apply multi-scale thermal shaping with custom world scale configuration.

**numerics**

- `lcg` (function) — Linear congruential generator step.

**physics**

- `hydraulic_erosion` (function) — Simulate hydraulic erosion over a mutable 2D heightfield.
- `simulate_snow` (function) — Simulate snow precipitation, elevation-based freezing, melting, and avalanche transport.

_32 undocumented functions — see `modules/crates_terrain-erosion-solvers.md`._

### `crates/timeline-editing` — 43 functions (16 documented)

_Application-neutral editorial time and transition editing.

The selected chronicle media operations are adapted to a small public surface with
no application model, codec, renderer, file, GPU, or runtime dependencies.
`Tick` uses the chronicle media exact media scale. Simulation time remains owned by
simulation systems; this crate describes editorial positions and frame
boundaries._

**general**

- `from_rational` (method) — Convert a rational timestamp `pts * num / den` seconds. A zero timebase
- `to_rational_floor` (method) — Inverse rational conversion rounded down in the requested timebase.
- `from_units` (method) — Convert a count of units at `per_second`, such as audio samples,
- `to_units_floor` (method) — Convert to units at `per_second`, rounded down (unlike `from_units`,
- `mul_ratio` (method) — Floor-scale by a rational factor. A zero divisor maps to zero, matching
- `sane` (method) — Invalid or non-positive rates use the source's documented default.
- `frame_at` (method) — Index of the frame containing `time`, rounded down.
- `tick_of` (method) — Start tick for frame `frame`, rounded up so the tick belongs to that frame.
- `snap` (method) — Snap down to a frame boundary.
- `frame_index` (function) — Keep the mathematical frame index wide until the public API needs an i64.
- `frame_boundary` (function) — Ceiling division for a frame boundary, matching the chronicle media exact rational
- `transition_bounds` (function) — Return the allowed interval and cut for the referenced clips.
- `transition_alignment` (function) — Infer the alignment stored or shown for a span over the supplied cut.
- `set_transition_span` (function) — Validate an edit before a host mutates its sequence/session. On refusal the
- `start_for_alignment` (function) — Compute a new start when a user changes the typed duration/alignment. The

**graph**

- `drag_transition_span` (function) — Compute a drag preview without changing a document. The host commits the

_27 undocumented functions — see `modules/crates_timeline-editing.md`._

### `crates/vector-compute-renderer` — 161 functions (77 documented)

_Vello is a compute-centric 2D graphics rendering engine written in Rust,
using [`etalon`].
It efficiently draws large 2D scenes with interactive or near-interactive
performance.

![image](https://github.com/linebender/vello/assets/8573618/cc2b742e-2135-4b70-8051-c49aeddb5d19)


## Motivation

Vello is meant to fill the same place in the graphics stack as other vector graphics renderers like [Skia](https://skia.org/), [Cairo](https://www.cairographics.org/), and its predecessor project [Piet](https://www.cairographics.org/).
On a basic level, that means it provides tools to render shapes, images, gradients, texts, etc, using a PostScript-inspired API, the same that powers SVG files and [the browser `<canvas>` element](https://developer.mozilla.org/en-US/docs/Web/API/CanvasRenderingContext2D).

Vello's selling point is that it gets better performance than other renderers by better leveraging the GPU.
In traditional PostScript-style renderers, some steps of the render process like sorting and clipping either need to be handled in the CPU or done through the use of intermediary textures.
Vello avoids this by using prefix-scan algorithms to parallelize work that usually needs to happen in sequence, so that work can be offloaded to the GPU with minimal use of temporary buffers.

This means that Vello needs a GPU with support for compute shaders to run.


## Getting started

Vello is meant to be integrated deep in UI render stacks.
While drawing in a Vello [`Scene`] is easy, actually rendering that scene to a surface setting up a etalon context, which is a non-trivial task.

To use Vello as the renderer for your PDF reader / GUI toolkit / etc, your code will have to look roughly like this:

```ignore
// Initialize etalon and get handles
let (width, height) = ...;
let device: etalon::Device = ...;
let queue: etalon::Queue = ...;
let mut renderer = Renderer::new(
&device,
RendererOptions {
use_cpu: false,
antialiasing_support: vello::AaSupport::all(),
num_init_threads: NonZeroUsize::new(1),
},
).expect("Failed to create renderer");

// Create scene and draw stuff in it
let mut scene = vello::Scene::new();
scene.fill(
vello::peniko::Fill::NonZero,
vello::Affine::IDENTITY,
vello::Color::from_rgb8(242, 140, 168),
None,
&vello::Circle::new((420.0, 200.0), 120.0),
);

// Draw more stuff
scene.push_layer(...);
scene.fill(...);
scene.stroke(...);
scene.pop_layer(...);

let texture = device.create_texture(&...);
// Render to a etalon Texture
renderer
.render_to_texture(
&device,
&queue,
&scene,
&texture,
&vello::RenderParams {
base_color: palette::css::BLACK, // Background color
width,
height,
antialiasing_method: AaConfig::Msaa16,
},
)
.expect("Failed to render to a texture");
// Do things with surface texture, such as blitting it to the Surface using
// etalon::util::TextureBlitter.
```

See the [`research/examples/`](https://github.com/linebender/vello/tree/main/research/examples) folder to see how that code integrates with frameworks like winit.
Utilities which can be used to create an alternative Vello renderer to [`Renderer`][crate::Renderer].

These APIs have not been carefully designed, and might not be powerful enough for this use case._

**2d**

- `draw_blurred_rounded_rect` (method) — Draw a rounded rectangle blurred with a gaussian filter.
- `draw_blurred_rounded_rect_in` (method) — Draw a rounded rectangle blurred with a gaussian filter in `shape`.

**3d**

- `add_compute_shader` (method) — Add a shader.
- `all` (method) — Support every anti-aliasing method.
- `dispatch_indirect` (method) — Do an indirect dispatch.
- `create_targets` (function) — Vello uses a compute shader to render to the provided texture, which means that it can't bind the surface

**economics**

- `register_texture` (method) — Register a [`etalon::Texture`] with Vello, to allow drawing GPU-resident data.

**general**

- `from_bits` (method) — Construct a `DebugLayers` from the raw bits.
- `bits` (method) — Get the raw representation of this value.
- `none` (method) — A `DebugLayers` with no layers enabled.
- `all` (method) — A `DebugLayers` with all layers enabled.
- `is_empty` (method) — True if this `DebugLayers` has no layers enabled.
- `contains` (method) — Determine whether `self` is a superset of `mask`.
- `toggle` (method) — Toggle the value of the layers specified in mask.
- `use_parallel_initialisation` (method) — Enable creating any remaining shaders in parallel
- `build_shaders_if_needed` (method) — Initialise (in parallel) any shaders which are yet to be created
- `get_gpu_buf` (method) — Get a buffer, only if it's on GPU.
- `get_cpu_buf` (method) — Get a CPU buffer.
- `get_buf` (method) — Get a buffer from the pool or create one.
- `size_class` (method) — Quantize a size up to the nearest size class.
- `new` (method) — Create new transient bind map, seeded from external resources
- `area_only` (method) — Support only [`AaConfig::Area`].
- `new` (method) — Creates a new renderer for the specified device.
- `render_to_texture` (method) — Renders a scene to the target texture.
- `override_image` (method) — Overwrite `image` with `texture`.
- `mark_override_image_dirty` (method) — Marks `image` as dirty in the atlas cache, so its override texture will be recopied on
- `unregister_texture` (method) — Unregister a [`etalon::Texture`] that was registered with [`register_texture`](Self::register_texture).
- `reload_shaders` (method) — Reload the shaders. This should only be used during `vello` development
- `push` (method) — Appends a [`Command`] to the back of the [`Recording`].
- `upload` (method) — Commands to upload the given data to a new buffer with the given name.
- `upload_uniform` (method) — Commands to upload the given data to a new buffer as a uniform with the given name.
- `upload_image` (method) — Commands to upload the given data to a new image with the given dimensions and format.
- `draw` (method) — Issue a draw call
- `download` (method) — Prepare a buffer for downloading.
- `clear_all` (method) — Commands to clear the whole buffer.
- `free_buffer` (method) — Commands to free the given buffer.
- `free_image` (method) — Commands to free the given image.
- `free_resource` (method) — Commands to free the given resource.
- `into_commands` (method) — Returns a [`Vec`] containing all the [`Command`]s in order.
- `render_encoding_full` (function) — Create a single recording with both coarse and fine render stages.
- `render_encoding_coarse` (method) — Prepare a recording for the coarse rasterization phase.
- `record_fine` (method) — Run fine rasterization assuming the coarse phase succeeded.
- `out_image` (method) — Get the output image.
- `new` (method) — Creates a new scene.
- `reset` (method) — Removes all content from the scene.
- `bump_estimate` (method) — Tally up the bump allocator estimate for the current state of the encoding,
- `encoding` (method) — Returns the underlying raw encoding.
- `encoding_mut` (method) — Returns a mutable reference to the underlying raw encoding.
- `push_layer` (method) — Pushes a new layer clipped by the specified shape and composed with
- `push_luminance_mask_layer` (method) — Pushes a new layer clipped by the specified shape and treated like a luminance
- `push_clip_layer` (method) — Pushes a new layer clipped by the specified `clip` shape.
- `push_layer_inner` (method) — Helper for logic shared between [`Self::push_layer`] and [`Self::push_luminance_mask_layer`]
- `pop_layer` (method) — Pops the current layer.
- `fill` (method) — Fills a shape using the specified style and brush.
- `stroke` (method) — Strokes a shape using the specified style and brush.
- `stroke_gpu_inner` (method) — Encodes the stroke of a shape using the specified style. The stroke style must have
- `draw_image` (method) — Draws an image at its natural size with the given transform.
- `draw_glyphs` (method) — Returns a builder for encoding a glyph run.
- `append` (method) — Appends a child scene.
- `new` (method) — Creates a new builder for encoding a glyph run for the specified
- `brush_transform` (method) — Sets the transform applied to the brush contents.
- `font_size` (method) — Sets the font size in pixels per em units.
- `font_embolden` (method) — Sets synthetic embolden settings.
- `hint` (method) — Sets whether to enable hinting.
- `normalized_coords` (method) — Sets the normalized design space coordinates for a variable font instance.
- `brush` (method) — Sets the brush.
- `brush_alpha` (method) — Sets an additional alpha multiplier for the brush.
- `draw` (method) — Encodes a fill or stroke for the given sequence of glyphs and consumes the builder.
- `create_surface` (method) — Creates a new surface for the specified window and dimensions.
- `create_render_surface` (method) — Creates a new render surface for the specified window and dimensions.
- `resize_surface` (method) — Resizes the surface to the new dimensions.
- `device` (method) — Finds or creates a compatible device handle id.
- `new_device` (method) — Creates a compatible device handle id.
- `adapter` (method) — Returns the adapter associated with the device.
- `block_on_etalon` (function) — Block on a future, polling the device as needed.

**numerics**

- `transform` (method) — Sets the global transform. This is applied to all glyphs after the offset

**physics**

- `glyph_transform` (method) — Sets the per-glyph transform. This is applied to all glyphs prior to

_84 undocumented functions — see `modules/crates_vector-compute-renderer.md`._

### `crates/vector-compute-shaders` — 269 functions (7 documented)

_This is a utility library to help integrate the [Vello] shader modules into any renderer
project. It provides the necessary metadata to construct the individual compute pipelines
on any GPU API while leaving the responsibility of all API interactions
(such as resource management and command encoding) up to the client.

The shaders can be pre-compiled to any target shading language at build time based on
feature flags. Currently only WGSL and Metal Shading Language are supported.

Your first choice should be to use the build time generated [`SHADERS`].

Alternatively you could use runtime compiled shaders via the [`compile`] module
by enabling the `compile` feature. This option is useful for active development
as it enables you to do hot reloading of shaders.

[Vello]: https://github.com/linebender/vello_

**2d**

- `eval` (method) — Evaluate the curve at the given parameter.
- `eval_cubic_and_deriv` (function) — Evaluate both the point and derivative of a cubic bezier.

**3d**

- `from_default` (method) — Same as [`ShaderInfo::from_dir`] but uses the default shader directory provided by [`shader_dir`].

**general**

- `cubic_from_points_derivs` (function) — Compute cubic parameters from endpoints and derivatives.
- `read_draw_tag_from_scene` (function) — Read draw tag, guarded by number of draw objects.

**physics**

- `from_points_derivs` (method) — Compute parameters from endpoints and derivatives.
- `integ_euler_10` (function) — Integrate Euler spiral.

_262 undocumented functions — see `modules/crates_vector-compute-shaders.md`._

### `crates/vector-cpu-render-adapter` — 45 functions (8 documented)

_A [`vello_cpu`] backend for the [`anyrender`] 2D drawing abstraction_

**general**

- `get_or_register` (method) — Look up the converted image for `image`, converting and registering it
- `maintain` (method) — Advance the frame counter and evict stale entries.
- `clear` (method) — Drop all cached conversions and their registry entries.
- `convert_image` (function) — Convert a [`peniko::ImageData`] to a premultiplied RGBA8 [`Pixmap`].
- `with_image_cache_config` (method) — Create a renderer with a custom image cache configuration.
- `clear_image_cache` (method) — Drop all cached image conversions.
- `maintain` (method) — Advance the image cache's frame counter and evict stale entries.
- `clear_image_cache` (method) — Drop all cached image conversions.

_37 undocumented functions — see `modules/crates_vector-cpu-render-adapter.md`._

### `crates/vector-glyph-shaping` — 49 functions (16 documented)

_# Vector Glyph Shaping & Typography Engine

A pure Rust, UI-agnostic categorical typography domain crate providing OpenType
feature selection, UAX #9 Bidirectional algorithm run reordering, Knuth-Plass
optimal total-fit paragraph composition, syllable hyphenation, area text /
threaded frame / text-on-path layout, and TrueType/CFF font subsetting.

Grounded in international human rights guarantees of linguistic diversity,
artistic expression, and cultural heritage (UDHR Articles 19 & 27; ICESCR Article 15)
and Informatics Fiduciary duties._

**2d**

- `layout_area_text` (function) — Lay out simple area text into a bounded rectangle.

**general**

- `bidi_class` (function) — Character classification according to Unicode bidirectional rules.
- `resolve_bidi_runs` (function) — Resolve paragraph direction and decompose text into directional runs.
- `reorder_visual` (function) — Reorder run indices from logical reading order into visual left-to-right display order.
- `compose` (function) — Knuth-Plass line composition over glyph slice `g`.
- `from_tags` (method) — Parse a feature list like `["dlig", "smcp", "-liga"]`.
- `to_tags` (method) — List of tag strings that differ from default settings.
- `known_tag` (method) — Check if a tag name is recognized.
- `should_keep_ligatures` (method) — Determine if standard ligatures should be kept given tracking value.
- `hyphen_points` (function) — Allowed hyphenation points in `word` as char indices (hyphen inserted before char).
- `layout_text_on_path` (function) — Lay out characters along a sequence of 2D curve points.
- `calc_table_checksum` (function) — Calculate OpenType table checksum (sum of big-endian u32 words).
- `parse_sfnt_directory` (function) — Parse the SFNT table directory from raw font bytes.
- `build_sfnt_font` (function) — Assemble a valid standalone SFNT font binary from a set of table records.
- `story` (function) — Join all frame slices back into the full story text.
- `distribute` (function) — Distribute a sequence of story runs across linked text frames in thread order.

_33 undocumented functions — see `modules/crates_vector-glyph-shaping.md`._

### `crates/vector-gpu-render-adapter` — 44 functions (2 documented)

_A [`vello`] backend for the [`anyrender`] 2D drawing abstraction_

**general**

- `with_pipeline_cache` (method) — Like [`ImageRenderer::new`], but reusing compiled pipelines from a cache
- `spawn_init` (function) — Drive the etalon init future. On wasm32 we spawn it onto the JS microtask

_42 undocumented functions — see `modules/crates_vector-gpu-render-adapter.md`._

### `crates/vector-hybrid-render-adapter` — 57 functions (1 documented)

_A [`vello_gpu`] backend for the [`anyrender`] 2D drawing abstraction_

**general**

- `spawn_init` (function) — Drive the etalon init future. On wasm32 we spawn it onto the JS microtask

_56 undocumented functions — see `modules/crates_vector-hybrid-render-adapter.md`._

### `crates/vector-hybrid-renderer` — 804 functions (209 documented)

_A GPU renderer for 2D vector graphics with CPU-side preprocessing.

Vello GPU uses the Sparse Strips architecture to divide work between CPU
preprocessing and GPU rendering:

- The CPU processes paths, tiles, and schedules sparse strips.
- The GPU rasterizes those strips and performs compositing.
- The compact strip representation limits data transfer between them.

## Key Features

- Efficient path rendering with CPU-side processing
- GPU-accelerated compositing and blending
- Support for both windowed and headless rendering

## Feature Flags

- `etalon` (enabled by default): Enables the GPU rendering backend via etalon and
includes the required Vello GPU shaders.
- `etalon_default` (enabled by default): Enables etalon with its default hardware
backends (such as Vulkan, Metal, and DX12).
- `text` (enabled by default): Enables glyph rendering ([`Scene::glyph_run`]).
- `webgl`: Enables the WebGL rendering backend for browser support, using GLSL
shaders for compatibility.

If you need to customize the set of enabled etalon features, disable this crate's
default features then enable its `etalon` feature. You can then depend on etalon
directly, setting the specific features you require. Don't forget to also
disable etalon's default features.

## Architecture

The renderer is split into several key components:

- `Scene`: Manages the render context and path processing on the CPU
- `Renderer` or `WebGlRenderer`: Handles GPU resource management and executes
draw operations

See the individual module documentation for more details on usage and
implementation.

## Current state

Vello GPU is a solid GPU-accelerated 2D renderer with broad, reliable feature
support. Although it does not match the compute-centric `vello` renderer's raw
performance on dynamic and vector-heavy workloads, it provides excellent
performance on workloads that benefit from GPU acceleration, such as images,
gradients, and filters. Overall, we still consider it to be slightly less mature
than its CPU-only counterpart Vello CPU.

Vello GPU remains under active development. Known limitations include:

- The following features are not yet supported and will panic: Mask layers,
complex filter graphs as well as certain blend modes for non-isolated
blending.
- Parts of the API and its documentation are still suboptimal, for example the
lifecycle and ownership of external resources through [`Resources`][].
- Some exposed features remain experimental and are not recommended for use,
including glyph caching. Experimental APIs are identified in their method
documentation.
- Parts of the rendering pipeline are not yet fully optimized, particularly the
etalon backend, but also other aspects.
- Some failures panic instead of being reported through a user-facing error.

With that said, we are continuously improving Vello GPU and will address these
and other limitations in future releases.

## Package rename

This package was previously named `vello_hybrid`. New dependencies and Rust
imports should use `vello_gpu`; no compatibility re-export package is provided
in this repository. Existing crates.io releases under `vello_hybrid` remain
available, and publication under the new name may lag behind the repository
rename._

**2d**

- `write_to_atlas` (method) — Write pixel data to an existing atlas allocation.
- `new_with` (method) — Creates a new WebGL2 renderer and its persistent resources with specific settings.
- `begin_with` (method) — Begins creating a WebGL2 renderer with specific settings.
- `write_to_atlas` (method) — Write pixel data to an existing atlas allocation.
- `probe` (method) — Conduct a probing operation.
- `paint_transform_has_area` (method) — Whether the effective paint transform maps paint space onto a non-zero area.
- `push_clip_rect` (method) — Push a rectangular clip path.
- `set_aliasing_threshold` (method) — Set the aliasing threshold.
- `fill_rect` (method) — Fill a rectangle with the current paint and fill rule.
- `stroke_rect` (method) — Stroke a rectangle with the current paint and stroke settings.
- `fill_blurred_rounded_rect` (method) — Fill a blurred rectangle with the given corner radius and standard deviation.
- `texture_rect` (method) — Translate a scene-space rectangle within this layer to texture coordinates.

**3d**

- `vertex_attributes` (method) — Vertex attributes for the strip
- `new` (method) — Creates a new WebGL2 renderer and its persistent resources.
- `begin` (method) — Begins creating a WebGL2 renderer and its persistent resources.
- `try_finish` (method) — Polls shader compilation and program linking without blocking when
- `finish` (method) — Blocks until shader compilation and program linking finish.
- `draw_strip_range` (method) — Draw `count` strip instances starting at `first_instance`.
- `set_strip_attrib_offset` (method) — Point the strip vertex attributes at the instance at `first_instance`.

**general**

- `main` (function) — Main entry point for the headless rendering example.
- `reverse` (method) — Reverse opaque strips for front-to-back rendering.
- `get_or_insert` (method) — Return the existing slot for `texture_source`, or insert it into the first empty slot.
- `n_decimations` (method) — Returns the number of decimation levels encoded in the header.
- `apply_pass_dimensions` (method) — Compute and update source and destination sizes based on the pass kind.
- `emit` (method) — Emit one pass, reading from the current region and writing to the other texture parity.
- `emit_blur_sequence` (method) — Apply the sequences of passes that is needed to create a full Gaussian blur with
- `required_filter_data_height` (method) — Calculate the required height for the filter data texture.
- `new` (method) — Create a new gradient ramp cache with the specified retained count.
- `maintain` (method) — Maintain the gradient cache by evicting old entries.
- `luts_size` (method) — Get the size of the packed luts.
- `is_empty` (method) — Check if the packed luts is empty.
- `has_changed` (method) — Check if the luts data has changed.
- `mark_synced` (method) — Mark the luts as synced.
- `take_luts` (method) — Take ownership of the luts, leaving an empty vector in its place.
- `restore_luts` (method) — Restore the luts. The restored luts should have the same logical content as the original.
- `evict` (method) — Remove multiple LRU entries and compact the LUTs vector.
- `remove_lru_entries` (method) — Identify and remove the LRU cache entries.
- `compact_luts` (method) — Remove LUT data for evicted entries with compacting the LUTs vector, and update remaining offsets.
- `with_image_cache` (method) — Add the image cache needed to resolve internal image paints.
- `as_bytes` (method) — Returns the byte representation of this paint.
- `size_texels` (method) — Number of `RGBA32Uint` texels occupied by this paint.
- `serialize_to_buffer` (method) — Serialize paint enums directly into the provided buffer. Returns the number of bytes written.
- `pack_texture_width_and_extend_mode` (function) — Pack `extend_mode` and `texture_width` into a single u32.
- `pack_radial_kind_and_swapped` (function) — Pack radial gradient `kind` and `f_is_swapped` into a single u32.
- `pack_image_size` (function) — Pack image `width` and `height` into a single u32.
- `pack_image_offset` (function) — Pack image offset coordinates `x` and `y` into a single u32.
- `pack_image_params` (function) — Pack image `quality` and extend modes into a single u32.
- `pack_tint` (function) — Pack an optional [`Tint`](vello_common::paint::Tint) into a (`tint_color_u32`, `tint_mode_u32`) pair for the GPU.
- `new` (method) — Create an empty binding map.
- `insert` (method) — Insert or replace a texture binding.
- `get` (method) — Get a texture binding.
- `remove` (method) — Remove a texture binding.
- `new` (method) — Creates a new renderer and its persistent resources.
- `new_with` (method) — Creates a new renderer and its persistent resources with specific settings.
- `create_depth_texture_view` (method) — Creates a depth texture view compatible with [`render`](Self::render).
- `render` (method) — Render `scene`.
- `render_to_atlas` (method) — Render a `scene` directly into an atlas layer.
- `render_scene` (method) — Shared render pipeline: prepares GPU resources, runs the scheduler against
- `upload_image` (method) — Upload image to cache and atlas in one step. Returns the `ImageId`.
- `destroy_image` (method) — Destroy an image from the cache and clear the allocated slot in the atlas.
- `atlas_texture` (method) — Returns an individual image atlas texture.
- `clear_atlas_region` (method) — Clear a specific region of the atlas texture.
- `prepare` (method) — Prepare GPU buffers for rendering, given alphas.
- `maybe_resize_alphas_tex` (method) — Update the alpha texture size if needed.
- `maybe_resize_encoded_paints_tex` (method) — Update the encoded paints texture size if needed.
- `maybe_resize_gradient_tex` (method) — Update the gradient texture size if needed.
- `maybe_update_config_buffer` (method) — Update config buffer if dimensions changed.
- `maybe_create_atlas_textures` (method) — Create any newly allocated atlas textures.
- `upload_alpha_texture` (method) — Upload alpha data to the texture.
- `upload_encoded_paints_texture` (method) — Upload encoded paints to the texture.
- `upload_gradient_texture` (method) — Upload gradient data to the texture.
- `upload_strip_pair` (method) — Uploads two strip slices (opaque then alpha) into the frame arena and
- `strip_pass_inner` (method) — Render the strips to the specified render target.
- `width` (method) — Get the width of the image.
- `height` (method) — Get the height of the image.
- `write_to_atlas` (method) — Write image data to an atlas texture at the specified offset.
- `map_js_error` (method) — Attach the WebGL operation that produced this JavaScript result.
- `get_max_texture_dimension_2d` (function) — Query the WebGL context for the max texture size.
- `new` (method) — Create an empty binding map.
- `get` (method) — Get a texture binding.
- `remove` (method) — Remove a texture binding.
- `render` (method) — Render `scene` using WebGL2
- `render_to_atlas` (method) — Render a `scene` directly into an atlas layer.
- `render_scene` (method) — Shared render pipeline: prepares GPU resources, runs the scheduler, and
- `gl_context` (method) — Get a reference to the underlying WebGL context.
- `upload_image` (method) — Upload image to cache and atlas in one step. Returns the `ImageId`.
- `destroy_image` (method) — Destroy an image from the cache and clear the allocated slot in the atlas.
- `atlas_texture` (method) — Returns an individual image atlas texture.
- `atlas_info` (method) — Returns the current allocation state of the image/glyph atlas texture.
- `clear_atlas_region` (method) — Clear a specific region of an atlas texture.
- `offscreen` (method) — If `use_depth_buffer` is true, the framebuffer must have a valid depth attachment!
- `new` (method) — Starts compiling all programs before performing any blocking status queries.
- `prepare` (method) — Prepare resources for rendering.
- `maybe_create_atlas_textures` (method) — Create any newly allocated atlas textures.
- `maybe_resize_filter_data_tex` (method) — Grow the filter data texture if needed.
- `upload_filter_data_texture` (method) — Upload filter data to the texture.
- `maybe_resize_alphas_tex` (method) — Grow the alpha texture if needed.
- `maybe_resize_encoded_paints_tex` (method) — Grow the encoded paints texture if needed.
- `maybe_resize_gradient_tex` (method) — Grow the gradient texture if needed.
- `maybe_update_config_buffer` (method) — Update config buffer if dimensions changed.
- `upload_alpha_texture` (method) — Upload alpha data to the texture.
- `upload_encoded_paints_texture` (method) — Upload encoded paints to the texture.
- `upload_gradient_texture` (method) — Upload gradient data to the texture.
- `upload_strip_pair` (method) — Uploads two strip slices (opaque then alpha) into a single GPU buffer.
- `get_strip_uniforms` (function) — Get the  uniform locations for the `render_strips` program.
- `create_texture_storage` (function) — Create a texture backed by immutable storage (`texStorage2D`).
- `validate_resource_texture_size` (function) — Validate that a resource texture fits within its configured dimension limit.
- `create_data_texture_storage` (function) — Create a zero-initialized data texture backed by immutable storage (`texStorage2D`).
- `create_placeholder_rgba32ui_texture` (function) — Create a 1x1 RGBA32UI placeholder texture.
- `create_placeholder_rgba8_texture` (function) — Create a 1x1 RGBA8 placeholder texture.
- `create_webgl_resources` (function) — Create all WebGL resources needed for rendering.
- `create_atlas_texture` (function) — Create an image atlas texture.
- `create_framebuffer_for_texture` (function) — Create a framebuffer for a texture.
- `initialize_strip_vao` (function) — Initialize strip VAO.
- `draw_instanced_quads` (method) — Draw `instance_count` quad instances using the currently bound VAO.
- `draw_strips` (method) — Draw `count` strip instances starting at `first_instance`, split into one draw per
- `bind_external_textures` (method) — Bind the external texture slots.
- `strip_pass_inner` (method) — Render strips to the specified render target.
- `width` (method) — Get the width of the image.
- `height` (method) — Get the height of the image.
- `write_to_atlas` (method) — Write image data to an atlas texture at the specified offset.
- `copy_to_texture` (function) — Copy from a source texture/framebuffer to an atlas texture.
- `upload_rgba32ui_rows` (function) — Upload full rows of RGBA32UI data into immutable texture storage.
- `try_finish` (method) — Try to finish the probe.
- `new` (method) — Create a new render context with the given width and height in pixels.
- `new_with` (method) — Create a new render context with a specific SIMD level.
- `encode_current_paint` (method) — Encode the current paint into a `Paint` that can be used for rendering.
- `paint_has_area` (method) — Whether drawing with the current paint can produce any pixels.
- `fill_path` (method) — Fill a path with the current paint and fill rule.
- `fill_path_with` (method) — Build strips for a filled path with the given properties and record the draw.
- `push_clip_path` (method) — Push a new clip path to the clip stack.
- `pop_clip` (method) — Pop the most recently pushed clip path or clip rectangle from the clip stack.
- `stroke_path` (method) — Stroke a path with the current paint and stroke settings.
- `stroke_path_with` (method) — Build strips for a stroked path with the given properties and record the draw.
- `glyph_run` (method) — Creates a builder for drawing a run of glyphs that have the same attributes.
- `push_layer` (method) — Push a new layer with the given properties.
- `push_clip_layer` (method) — Push a new clip layer.
- `push_blend_layer` (method) — Push a new blend layer.
- `push_opacity_layer` (method) — Push a new opacity layer.
- `push_mask_layer` (method) — Push a new mask layer.
- `push_filter_layer` (method) — Push a new filter layer.
- `pop_layer` (method) — Pop the last pushed layer.
- `set_blend_mode` (method) — Set the blend mode for subsequent rendering operations.
- `set_stroke` (method) — Set the stroke settings for subsequent stroke operations.
- `stroke` (method) — Get the current stroke.
- `stroke_mut` (method) — Get a mutable reference to the current stroke.
- `set_tint` (method) — Set the tint for subsequent image paint operations.
- `reset_tint` (method) — Clear the tint, so subsequent image paints are drawn without tinting.
- `paint` (method) — Get the current paint.
- `set_paint_transform` (method) — Set the current paint transform.
- `reset_paint_transform` (method) — Reset the current paint transform.
- `set_fill_rule` (method) — Set the fill rule for subsequent fill operations.
- `set_transform` (method) — Set the transform for subsequent rendering operations.
- `reset_transform` (method) — Reset the transform to identity.
- `set_filter_effect` (method) — Apply filter to the current paint (affects next drawn element).
- `reset_filter_effect` (method) — Reset the current filter effect.
- `reset_and_resize` (method) — Reset the scene and update its size.
- `reset` (method) — Reset scene to default values.
- `width` (method) — Get the width of the render context.
- `height` (method) — Get the height of the render context.
- `take_current_state` (method) — Take current rendering state and reset the existing state to its default.
- `save_current_state` (method) — Save a copy of the current rendering state.
- `restore_state` (method) — Restore rendering state.
- `allocation_size` (method) — Size of the atlas allocation needed to hold the region and its padding.
- `scratch_texture` (method) — Whether access to the scratch texture has been requested.
- `require_scratch_texture` (method) — Indicate that access to the scratch texture is required.
- `allocate_reusing` (method) — Try to accommodate the given layer allocation request, possibly advancing the round counter
- `release` (method) — Mark the given allocation as ready to release in the given round.
- `advance` (method) — Advance to the next round.
- `opaque_draw_pass` (method) — Execute the opaque pass against the root target with the given strips. If this method is
- `draw_pass` (method) — Execute a draw pass against the given target.
- `clear_pass` (method) — Execute a clear pass with the given rectangles against the target.
- `blend_pass` (method) — Execute a blend pass between a parent and child texture.
- `filter_pass` (method) — Execute a filter pass according to the filter plan between two textures.
- `combine` (method) — Combine the current set of allocations with another one.
- `texture_count` (method) — Return the total number of physical textures represented by these allocations.
- `validate` (method) — Validate that satisfying these requirements from the backend's existing allocations stays
- `new` (method) — Create a scheduler.
- `build` (method) — Build the complete dependency-ordered schedule.
- `schedule_root` (method) — Schedule the root command stream into the configured output target.
- `schedule_layer` (method) — Schedule an open layer bottom-up and return its completed, still-live allocation.
- `open_layer` (method) — Create an unallocated scheduling view of a recorded layer with the given visible bounds.
- `open_root_layer` (method) — Represent the root command stream as an intermediate layer that can be sampled.
- `layer_texture_parity` (method) — Select the texture group for a recorded layer depth.
- `push_draws` (method) — Append a recorded draw range to the next compatible draw pass for the target.
- `compose_layer` (method) — Compose a rendered child into a parent layer.
- `compose_simple_layer` (method) — Compose a completed child by drawing it directly into its parent using source-over.
- `clear_and_release_allocation` (method) — Schedule an allocation to be cleared and released after the given round.
- `ensure_layer_target` (method) — Lazily allocate a target for an open layer and return its scheduling state.
- `next_draw` (method) — Return the earliest point at which another draw can be appended to this target.
- `next_draw_after` (method) — Return the earliest draw point that executes after an external dependency.
- `required_layer_pages` (method) — Derive the required page count for the even and odd texture groups.
- `bind_at_or_after` (method) — Bind the required texture pages in the first compatible round at or after `point`.
- `validate` (method) — Validate the texture-binding invariants assumed by the render backends.
- `validate` (method) — Validate the bindings required by this round's scheduled work.
- `after` (method) — Return the first occurrence of `stage` strictly after this point.
- `after_or_at` (method) — Return the first occurrence of `stage` at or after this point.
- `merge` (method) — Try to merge this binding with the other one.
- `layer_id` (method) — Return the bound texture for a parity, if present.
- `required_textures` (method) — Return the required textures for this binding.
- `crop_to` (method) — Restrict this region to the given scene-space bounds while preserving its texture mapping.
- `enable_depth` (method) — Whether this target supports the depth-buffer optimization.
- `geometry_shift` (method) — A positional shift that needs to be applied to all geometry when rendering to this target.
- `new` (method) — Create new constraints with given min/max dimensions
- `calculate_dimensions` (method) — Calculate dimensions while preserving aspect ratio within constraints
- `default` (method) — Creates default constraints with reasonable values

**graph**

- `create_texture` (function) — Create a texture with the requested filtering and clamp-to-edge wrapping.
- `schedule_child_layer` (method) — Resolve and schedule the optional child layer referenced by a command node.

**numerics**

- `insert` (method) — Insert or replace a texture binding.

_595 undocumented functions — see `modules/crates_vector-hybrid-renderer.md`._

### `crates/vector-hybrid-shaders` — 51 functions (19 documented)

_WESL shader sources linked to WGSL and optionally compiled to GLSL for `vello_gpu`._

**3d**

- `compile_wgsl_shader` (function) — Compiles the given wgsl source into GLSL using [prism].
- `lint` (function) — Runs every WGSL shader lint over `module` and panics with a single aggregated
- `minify_whitespace` (function) — Removes comments and whitespace that are unnecessary between shader tokens.
- `minify_code` (function) — Removes comments and optional whitespace while preserving shader token boundaries.
- `needs_separator` (function) — Reports whether removing whitespace would merge two adjacent shader tokens.
- `to_generated_code` (method) — Generate Rust modules that contain vertex and fragment source code. Uniforms and texture

**general**

- `check` (function) — Detects user-defined struct values reachable from the `@fragment` entry point.
- `base_variable_load` (function) — If `pointer` is a direct load of a `GlobalVariable` or `LocalVariable` (with no
- `minify_wgsl` (function) — Renames every non-entry-point declaration in linked WGSL and removes redundant whitespace.
- `append_minified_code` (function) — Appends minified code without merging tokens across the append boundary.
- `rename_module` (function) — Assigns short names throughout a module and returns the global-name reverse map.
- `rename_function` (function) — Renames a function declaration, its arguments, locals, and named expressions.
- `rename_optional` (function) — Replaces an optional Prism IR declaration name with the next short name, leaving unnamed
- `validate` (function) — Validates the renamed module and produces the metadata required by Prism's writer.
- `next` (method) — Returns the next spreadsheet-style name: `A` through `Z`, then `AA`, `AB`, and so on.
- `copy_quoted` (function) — Copies one quoted value verbatim, including escaped characters.
- `first_char` (function) — Returns the first character of a known non-empty source section.
- `last_char` (function) — Returns the last character of a known non-empty source section.
- `new` (method) — Create a new `ReflectionMap` given the [`prism`] compile info.

_32 undocumented functions — see `modules/crates_vector-hybrid-shaders.md`._

### `crates/vector-locus-geometry` — 226 functions (109 documented)

_Categorical locus vector geometry kernel.

The editable path model is anchor based: a [`PathData`] is a list of [`SubPath`]s,
each a list of [`Anchor`]s with absolute in/out handle positions.

Coordinates are document points (1/72 in), y pointing down._

**2d**

- `at` (method) — Point and unit tangent at distance `s` along the path.
- `tangent` (function) — Unit tangent of `s` at `t`, robust at ends where control points coincide with the end point.
- `unit` (function) — `v` normalised, or +x when it has no length.
- `radius_change` (method) — How much the radius grows when the centre of the round cut moves by `d`: `d`'s part along
- `square_to` (function) — The unit direction square to unit `a`, on `b`'s side.
- `intersects_rect` (function) — Does the path intersect (or lie inside) the rect?
- `union_opt` (function) — Union of two optional rects.
- `constrain_angle` (function) — Snap a vector to the nearest multiple of `step_deg`.
- `constrain_angle_from` (function) — [`constrain_angle`] in steps counted from `base_deg`.
- `rect_from_points` (function) — Rect from two corner points in any order.
- `reference_point` (function) — The 9 reference points of a rect (row-major from top-left).
- `bounds` (method) — Tight geometric bounds (curve extrema, not control points).
- `control_bounds` (method) — Bounds including control handles (used for quick culling).
- `rectangle` (function) — Rectangle with 4 corner anchors, clockwise from the top-left.
- `rounded_rectangle` (function) — Rounded rectangle (8 anchors). The radius is clamped to half the shorter side.
- `rectangle_with_corners` (function) — Rectangle whose corners (top-left, top-right, bottom-right, bottom-left, y down) each have
- `ellipse` (function) — Ellipse inscribed in `r` with 4 smooth anchors (left, top, right, bottom).
- `ellipse_pie` (function) — The ellipse inscribed in `r` cut as a pie: from `start` to `end` degrees, measured
- `rectangular_grid` (function) — Rectangular grid as separate open lines (plus an optional frame rectangle).
- `polar_grid` (function) — Polar grid: concentric ellipses plus radial dividers.

**3d**

- `offset` (method) — Where `plane` is along its normal (points; 0: default position).
- `set_offset` (method) — Move `plane` to `offset` along its normal.
- `axes` (method) — A plane's axes: `[u, v, normal]`.
- `homography_at` (method) — The homography of the plane parallel to `plane` that lies `depth` points along its normal.

**computational geometry**

- `preset` (method) — Preset for `kind` (1, 2, or 3) fitted to a bounding box.
- `map_rect_bbox` (method) — The bounding box of the image of `r`.
- `polygon` (function) — Regular polygon with `sides` (≥ 3), first vertex straight up from the centre.

**general**

- `len` (method) — The path's length.
- `is_empty` (method) — True if no segment has any length.
- `nearest` (method) — The distance along the path of its point nearest `p`.
- `fraction_at` (method) — Distance as a fraction (0..1) of the path's length.
- `subpaths` (function) — Element ranges of the subpaths of `bp` (each with whether it is closed).
- `segments` (function) — The segments of one subpath.
- `kink` (function) — Do segments `a` and `b` (`b` following `a`) meet at a corner?
- `of` (method) — The corner of anchor `i` of `sp`, whose index in the path is `index`; `None` when the
- `cos` (method) — The cosine of the angle between the sides.
- `sin` (method) — The sine of the angle between the sides.
- `angle_deg` (method) — The angle between the sides, in degrees (90 at a rectangle's corners).
- `setback` (method) — How far from the corner a round cut of radius `r` meets each side: r / tan(angle / 2).
- `max_radius` (method) — The largest radius the corner draws: its cut then reaches halfway along the shorter side,
- `fitted` (method) — The radius the corner is drawn with: `radius`, no larger than [`Corner::max_radius`], 0 when
- `on_bisector` (method) — The point `k` along the bisector, measured in (u + v): the centre of a round cut of radius
- `cut` (method) — The two anchors replacing the corner when cut with `radius` (> 0, fitted): where the cut
- `arc_handle` (function) — The handle length, per unit of radius, of a cubic drawing a circular arc that spans an angle
- `path_corners` (function) — The corners of `path` Live Corners can cut, in anchor order.
- `cut_corners` (function) — `path` with each of its corners ([`path_corners`]) cut by the radius in `radii` and the kind in
- `fill_contains` (function) — Is `p` inside the filled area of `path` under `rule`? Open subpaths are implicitly closed.
- `closed` (function) — `path` with each open subpath closed by a straight line back to its start.
- `distance_to_outline` (function) — Distance from `p` to the nearest point on the path outline.
- `stroke_contains` (function) — Is `p` within `tol` of the path's stroke of width `width`?
- `normalize_deg` (function) — Normalize an angle in degrees to (-180, 180].
- `corner` (method) — A corner anchor without handles.
- `smooth` (method) — A smooth anchor with a symmetric out handle `out` (the in handle is mirrored).
- `set_handle` (method) — Place the end of the outgoing (`out`) or incoming handle at `pos`. `independent` makes the
- `reversed` (method) — Swap handles (used when reversing path direction).
- `retract` (method) — Remove both handles (convert to a sharp corner).
- `polyline` (method) — Polyline from points.
- `segment_count` (method) — Number of segments (a closed path has one more, back to the start).
- `segment` (method) — Segment `i` as a cubic (lines are cubics with handles on the anchors).
- `segment_is_line` (method) — True if segment `i` is a straight line.
- `signed_area` (method) — Signed area, closing an open subpath with a line: positive when it runs clockwise on
- `insert_anchor` (method) — Split segment `seg` at parameter `t`, inserting a new anchor. Returns the new anchor index.
- `smooth_anchor` (method) — Make anchor `i` smooth: handles in line with its neighbours (its one neighbour at an open
- `cut_at` (method) — Cut at the anchors `at`: each becomes the end of one open piece and the start of the next,
- `area` (method) — Signed area via the shoelace formula on the Bézier path (positive = clockwise in y-down).
- `from_bezpath` (method) — Convert a kurbo path to anchors. Quadratics are elevated to cubics.
- `nearest` (method) — Nearest point on any segment: (subpath, segment, t, point, distance).
- `anchors` (method) — Iterate (subpath index, anchor index, anchor).
- `length` (method) — Total length of all segments.
- `foreshortening` (method) — Foreshortening ratios along receding axes: left, right, vertical.
- `axis_col` (method) — The image of `axis`'s point at infinity.
- `homography` (method) — The homography of `plane` at its current offset.
- `frame_homography` (method) — The plane spanned by axes `u` and `v` through the point `at.1` along axis `at.0`.
- `to_page` (method) — Project a 2D point on `plane` (in plane coordinates, points) to page coordinates.
- `from_page` (method) — Map a page coordinate point to plane coordinates.
- `from_cols` (method) — From the images of (1,0,0), (0,1,0) and (0,0,1).
- `from_affine` (method) — The affine map `a` as a homography.
- `from_array` (method) — From nine row-major numbers; `None` unless all are finite and the map is invertible.
- `to_array` (method) — The nine row-major numbers.
- `apply` (method) — Map a point; `None` when it lands on or beyond the horizon (w ≤ 0).
- `inverse` (method) — Inverse.
- `then_after` (method) — `self ∘ other`: `other` first.
- `conjugated` (method) — `self` seen through `a`: the map `a ∘ self ∘ a⁻¹`.
- `affine_at` (method) — The affine map that matches `self` to first order at `p` (its derivative there).
- `simplify` (function) — Douglas–Peucker simplification with bounded stack use.
- `simplify_freehand` (function) — Alias for [`simplify`] for freehand strokes.
- `resample` (function) — Sample by distance.
- `recognize` (function) — Recognise a freehand stroke.
- `recognize_shape` (function) — Alias for [`recognize`].
- `next` (method) — The kind after this one (cycling through them).
- `max_corner_radius` (function) — The largest corner radius a `w` × `h` rectangle draws: half its shorter side.
- `fitted_corner_radius` (function) — The radius a corner of a `w` × `h` rectangle is drawn with.
- `star` (function) — Star with `points` tips (≥ 2), outer radius `r1`, inner radius `r2`, first tip up.
- `straight_star_inner_radius` (function) — Inner radius of a "straight-armed" star (shoulders aligned).
- `line` (function) — Open straight line.
- `arc` (function) — Quarter-ellipse arc from `a` to `b`.
- `spiral` (function) — Archimedean-style spiral (decay-based, `segments` quarter turns).
- `snap_to_grid` (function) — Snap a value to a grid with the given spacing and origin.
- `snap_point_to_grid` (function) — Snap a 2D point to an orthogonal grid with uniform spacing.
- `closest` (function) — Find the closest target within `tol` to `v`. Returns `(target, delta)`.
- `snap_point` (function) — Snap a point `p` against a collection of candidate points within tolerance `tol`.
- `points` (method) — Points per unit.
- `ruler_step` (method) — The rulers' label step at `zoom` (screen pixels per point), in this unit.
- `snap_to_ruler_tick` (method) — Snap `v` (points) to the nearest ruler tick at `zoom`.
- `format` (method) — Format a point value in this unit (e.g. `12.5 pt`).
- `number` (method) — Format without suffix.
- `parse` (method) — Parse a length string in this unit with optional arithmetic (`+ - * /`).
- `key` (method) — Canonical key name.
- `named` (method) — Find a unit by label, suffix, or key.

_117 undocumented functions — see `modules/crates_vector-locus-geometry.md`._

### `crates/vector-locus-pathops` — 125 functions (49 documented)

_Vector effects: distortion, 15 warp envelopes, and scribble hatching._

**2d**

- `pucker_bloat` (function) — Pucker & Bloat: anchors move toward/away from center, handles move opposite.
- `roughen` (function) — Roughen: resamples segments and jitters points.
- `tweak` (function) — Tweak: random displacement of anchors and/or control points.
- `twist` (function) — Twist: rotation strongest at center, fading to zero at bounding circle.
- `scribble` (function) — Scribble: generates zigzag hatching across a shape.
- `split_into_grid` (function) — Split a rectangular boundary into a regular grid of paths.
- `unit` (function) — Unit vector or `None` if nearly zero.
- `start_tangent` (function) — Direction the curve leaves `p0` (robust to retracted handles).
- `end_tangent` (function) — Direction the curve arrives at `p3` (forward travel direction).
- `fit_cubics` (function) — Fit a chain of cubics through `pts` with maximum parametric error `tol`.
- `fit_single` (function) — Best single cubic for `pts` with the given end tangents.
- `fit_single_from` (function) — Fit single starting from given parameter values `u`.
- `revolve` (function) — Evaluate a profile in document space. All subpaths share one axis from `bounds`.

**3d**

- `zig_zag` (function) — Zig Zag: ridges extra points per segment, alternately displaced along normal.

**computational geometry**

- `free_distort` (function) — Free Distort: bilinear mapping of bounding box onto four corners.
- `warp` (function) — Apply a warp envelope to `path` within bounding box `b`.
- `polygon_area` (function) — Signed area of a polyline ring.
- `point_in_polygon` (function) — Point-in-polygon test (winding number test).
- `line_intersection` (function) — Line segment intersection: returns parameter t in [0, 1] for segment (p0, p1) and u in [0, 1] for (p2, p3).
- `clip_polygon` (function) — Greiner-Hormann polygon clipping between two simple polygons.
- `rings_to_path` (function) — Convert clipped polygon rings into smooth cubic Bézier subpaths.
- `interior_point` (function) — Find an interior point inside a closed simple polygon.

**general**

- `noise` (function) — Deterministic hash noise in [-1, 1] using splitmix64.
- `catmull_rom` (function) — Smooth subpath through points using Catmull-Rom tangents.
- `warp_point` (function) — The warp map on normalized coordinates (x, y) in [-1, 1]^2:
- `area` (function) — Total signed area of a path.
- `flatten_subpath` (function) — Flatten a subpath into an ordered sequence of points.
- `boolean` (function) — Execute a binary boolean operation on two paths.
- `unite_all` (function) — Execute N-ary union of all input paths.
- `normalize` (function) — Normalize path by removing degenerate slivers.
- `simplify` (function) — Simplify with default corner threshold (30°).
- `simplify_with` (function) — Least-squares Bézier refit keeping corners sharper than the threshold.
- `smooth` (function) — Smooth handles towards Catmull-Rom tangents.
- `remove_redundant_points` (function) — Remove redundant points along straight edges and collinear joints.
- `add_anchor_points` (function) — Add an anchor point at the midpoint of every segment.
- `average` (function) — Average the position of selected anchors along `axis`.
- `join` (function) — Join open subpaths nearest-endpoint-first.
- `is_straight` (function) — Is the cubic (within `tol`) a straight line from p0 to p3 with handles inside the chord?
- `sample` (function) — Sample a cubic at `n+1` evenly spaced parameters.
- `outline_stroke` (function) — Outline stroke: generate the filled compound path representing the painted stroke of `path`.
- `offset_path` (function) — Offset path: expands (positive) or contracts (negative) a closed path by `offset`.
- `stroke_region` (function) — Area covered by multiple stroke outlines as a single clean compound path.
- `pathfinder` (function) — Execute a Pathfinder operation on a stack of shapes.
- `regions` (function) — Extract all distinct planar faces / regions covered by the shapes.
- `shape_builder` (function) — Shape builder planar region extractor.
- `cut_out` (function) — Cut out the portion of `target` that is covered by `tool`.
- `extrude` (function) — Generate 3D extruded and beveled faces from a 2D path.
- `visible_faces` (function) — Remove covered portions of opaque faces in back-to-front paint order.

**numerics**

- `map_nonlinear` (function) — Non-linear path mapping subdividing segments into pieces of at most `max_piece` length.

_76 undocumented functions — see `modules/crates_vector-locus-pathops.md`._

### `crates/vector-radiance-trace` — 99 functions (18 documented)

_Vector Radiance Trace: raster -> vector image tracing.

A clean-room image tracer:
1. **Quantise**: Black and White threshold, Grayscale k-means, or Color median-cut/k-means.
2. **Denoise**: 4-connected component filtering and pinhole closing.
3. **Follow boundaries**: pixel-crack contour walking into closed loops.
4. **Polygon**: Douglas-Peucker reduction removing staircases.
5. **Bézier fit**: Philip J. Schneider least-squares cubic Bézier fitting with corner preservation.
6. **Centerline**: Zhang-Suen morphological thinning and skeleton graph extraction for stroked paths._

**2d**

- `label` (function) — 4-connected component labels (`u32::MAX` outside) and per-component pixel counts.
- `dejag` (function) — Replace pixel-staircase jogs by their midpoints.
- `fit_loop` (function) — Fit one loop into a closed Bézier subpath (pixel coordinates).

**computational geometry**

- `polygon` (function) — The polygon approximating a closed loop of pixel-corner vertices within `tol`.

**general**

- `lines` (function) — The lines of colour `label` in `labels` (`w` x `h`, row-major) no wider than `max_width`
- `trace_mask` (function) — Trace every component of `mask` (row-major, `w x h`).
- `rdp_slice` (function) — Douglas-Peucker on `pts[a..=b]`, marking kept indices.
- `fit_polyline` (function) — Fit a centre line through `pts` into a Bézier subpath.
- `snap_to_lines` (function) — Retract the handles of curves that stay within `tol` of their chord.
- `trace_rgba` (function) — High-level function tracing raw RGBA8 slice buffer into vector geometry.
- `trace` (function) — Trace `img` with `params`.
- `trace_within` (function) — Trace `img` with `params`, bounded by `max_anchors`.
- `mosaic` (function) — Average colour (straight RGBA) of each of `cols` x `rows` tiles covering `img`, row by row.
- `quantize` (function) — Reduce `img` to a palette according to `params.mode`.
- `compact` (function) — Drop unused palette entries and merge duplicates.
- `kmeans_1d` (function) — 1-D k-means over a 256-bin histogram (Lloyd iterations, evenly spaced start).
- `color_palette` (function) — Color mode's palette for the histogram bins `used`, as `params.palette` asks.
- `denoise` (function) — Merge 4-connected same-label components smaller than `min_area` pixels into their most common

_81 undocumented functions — see `modules/crates_vector-radiance-trace.md`._

### `crates/vector-skia-render-adapter` — 109 functions (7 documented)

**3d**

- `flush_post_multiplied` (method) — Performs the post-processing blit when compositing in POST_MULTIPLIED alpha mode.

**general**

- `new` (method) — Create a new `SkiaSceneCache`
- `next_gen` (method) — Increment the generation on the caches. Should be called once per frame.
- `to_sk_color_channel` (function) — Convert an anyrender displacement-map [`ColorChannel`] to the corresponding Skia channel.
- `distant_light_direction` (function) — Compute the direction vector towards a distant light source from its azimuth and elevation.
- `prepare_intermediate_surface` (method) — Prepares a Skia-allocated intermediate surface.
- `prepare_swapchain_surface` (method) — Prepares a Skia surface that wraps the raw Vulkan swapchain image.

_102 undocumented functions — see `modules/crates_vector-skia-render-adapter.md`._

### `crates/vector-surface-brush` — 58 functions (10 documented)

_Categorical surface brush procedural engines: calligraphic, scatter, art spine warp,
pattern, and bristle brushes._

**2d**

- `frame` (method) — Point and unit tangent at arc length `s`.

**3d**

- `normal` (function) — Left-hand normal in y-down document space (for a path running +x it points +y).
- `in_out` (method) — Incoming and outgoing unit directions at vertex `i`.
- `map` (method) — The point at arc length `s`, offset `d` along the left normal.

**general**

- `expand_brush_stroke` (function) — Expands any procedural brush stroke into vector geometric pieces.
- `corner_positions` (method) — Arc-length positions of the corner vertices.
- `tracks` (function) — Flatten `bp` into tracks (one per subpath) with `tol` accuracy.
- `unit` (method) — Uniform in [0, 1).
- `range` (method) — Uniform in [a, b].
- `seed_of` (function) — A stable seed for a path (FNV-1a over its coordinates' bits, quantised to 1/64 pt).

_48 undocumented functions — see `modules/crates_vector-surface-brush.md`._

### `crates/video-h264-codec` — 332 functions (144 documented)

_Clean-room pure-Rust H.264 / AVC decoder, implemented from ITU-T Rec. H.264 (ISO/IEC 14496-10).

Supported: progressive (frame) coding, 8-bit 4:2:0, Baseline / Main / High profiles — CAVLC and CABAC,
I/P/B slices, 8x8 transform, custom scaling matrices, weighted prediction, spatial/temporal direct,
multiple slices, long-term references and all MMCOs, deblocking.

```no_run
let mut dec = video_h264_codec::Decoder::new();
let stream = std::fs::read("video.h264").unwrap();
for pic in dec.decode(&stream, 0).unwrap() {
println!("{}x{} poc {}", pic.width, pic.height, pic.poc);
}
for pic in dec.flush() {
let _ = pic;
}
```_

**2d**

- `rect` (method) — (x, y, w, h) of partition `i` in 4x4-block units.
- `rect` (method) — (x, y, w, h) of sub-partition `j` relative to the 8x8 block, in 4x4 units.
- `crop_rect` (method) — Cropping rectangle in luma samples: (x, y, width, height).
- `mc_rect` (method) — Motion-compensated prediction of a rectangle (4x4 units) written into the picture.

**general**

- `new` (method) — Create an engine over `data` (slice RBSP) starting at bit `pos` (must be byte aligned),
- `init_engine` (method) — 9.3.1.2: codIRange = 510, codIOffset = read_bits(9) (from the current byte-aligned position).
- `refill` (method) — Load 32 more bits (zeros past the end of the data).
- `bit_pos` (method) — Bit position of the next bit not consumed by the arithmetic decoder (for I_PCM alignment
- `set_bit_pos` (method) — Continue reading at byte-aligned bit position `pos` (call `init_engine` afterwards).
- `overrun` (method) — True when the reader has run past the end of the data (corrupt stream).
- `decode_decision` (method) — 9.3.3.2.1, branch-free: the MPS / LPS outcome of a context-coded bin is close to random
- `decode_cabac` (method) — Decode slice_data() with CABAC. `rbsp` is the whole slice RBSP.
- `decode_mb_type_i` (method) — Intra mb_type suffix / I-slice mb_type (Table 9-36). `base` is 3 (I slice) or 17/32 (prefix
- `decode_ref_idx` (method) — ref_idx_lX for the partition whose top-left 4x4 block is (x, y) (9.3.3.1.1.6).
- `decode_mvd` (method) — One mvd component for the (sub-)partition with top-left 4x4 block (x, y) (9.3.3.1.1.7, UEG3).
- `cbp_luma_cond` (method) — condTermFlagN for coded_block_pattern luma bin from a neighbouring MB; `b8n` is the neighbouring
- `cbf_luma_cond` (method) — coded_block_flag ctxIdxInc condition for a neighbouring luma 4x4 block (cat 0..2) or chroma.
- `residual_block_cabac` (method) — residual_block_cabac for ctxBlockCat `cat` (0..=5). Coefficients are written to `coeff`
- `decode_mb_cabac` (method) — Parse and reconstruct one macroblock_layer() with CABAC.
- `residual_block` (function) — Parse residual_block_cavlc(). Coefficients are written to `coeff[start_idx..=end_idx]` in scan order
- `ref_ids8` (function) — Referenced picture ids per 8x8 block and list (u32::MAX = list unused).
- `deblock_mb` (function) — Deblock one macroblock (macroblocks must be processed in raster order).
- `default_threads` (function) — The worker threads [`Decoder::new`] uses: the available cores (at most 16) with the `threads`
- `new` (method) — A decoder using all available cores (with the `threads` feature).
- `with_threads` (method) — A decoder using up to `threads` worker threads (1 = decode on the calling thread).
- `threads` (method) — Worker threads decoding pictures (1: on the calling thread).
- `set_draft` (method) — Draft mode (off by default) for reduced-resolution playback: pictures submitted from now
- `from_avcc` (method) — Configure from an `avcC` (AVCDecoderConfigurationRecord) box payload.
- `configure_avcc` (method) — Parse an `avcC` record: SPS/PPS and the NAL length size used by [`Decoder::decode`].
- `nal_length_size` (method) — Length of NAL length prefixes (from avcC), or None for Annex-B input.
- `decode` (method) — Decode one access unit (all NAL units of one picture, Annex-B or length-prefixed per
- `flush` (method) — Output all remaining pictures (end of stream).
- `stats` (method) — Statistics accumulated so far (macroblock counts include finished pictures only).
- `take_error` (method) — First error reported by a decoding job since the last call (also returned by
- `submit_pending` (method) — Start decoding the pending picture and do its reference marking / DPB insertion.
- `run_job` (function) — Decode all slices of one picture and publish its rows.
- `prune` (method) — Remove entries not needed for output and not used for reference.
- `bump` (method) — Output the picture with the smallest POC (C.4.5.3 "bumping"). Returns false if none waits.
- `flush` (method) — Output everything in POC order and clear non-reference entries.
- `idr` (method) — IDR: mark all references unused; output (or drop) prior pictures.
- `sliding_window` (method) — Sliding window marking (8.2.5.3).
- `fill_frame_num_gap` (method) — Insert "non-existing" frames for a frame_num gap (8.2.5.2). `make_frame` gives each one's
- `build_ref_lists` (method) — Initial reference picture lists (8.2.4.2) + modification (8.2.4.3) for a frame slice, each
- `apply_mmcos` (method) — Adaptive memory control (8.2.5.4). Returns true if MMCO 5 was executed.
- `store_picture` (method) — Reference marking for the just-decoded picture and insertion into the DPB with output bumping.
- `fetch_window` (function) — Copy the (bw+5)x(bh+5) window whose top-left is (x-2, y-2) into `win` (stride WIN), clamping
- `copy_n` (function) — Copy `n` bytes with a fixed-size move for the common block widths.
- `htap_row` (function) — Horizontal 6-tap (unclipped) at every position of `row` for `n` outputs: out[c] uses row[c..c + 6].
- `vtap_row` (function) — Vertical 6-tap (unclipped) over six rows at columns 0..n.
- `mc_luma` (function) — Luma sample interpolation for a bw x bh block (8.4.2.2.1). (x, y) is the integer sample position
- `mc_luma_win` (function) — Luma interpolation from a prepared window: `src[0]` is the sample at (x - 2, y - 2) and `ss` the
- `mc_chroma` (function) — Chroma sample interpolation (8.4.2.2.2) for a bw x bh block at integer position (x, y) with
- `mc_chroma_win` (function) — Chroma interpolation from a prepared (bw + 1) x (bh + 1) window whose first sample is the integer
- `weighted_store` (function) — Combine prediction(s) into `dst` (stride `ds`). `p0`/`p1` have stride `ps`.
- `mc_luma_ref` (function) — Luma sample interpolation for a bw x bh block. (x, y) is the integer sample position
- `t` (method) — p[x, -1] for x >= -1
- `l` (method) — p[-1, y] for y >= -1
- `pred4x4` (function) — Intra_4x4 prediction written into `plane` at (x, y).
- `pred8x8` (function) — Intra_8x8 prediction (with reference sample filtering) written into `plane` at (x, y).
- `pred16x16` (function) — Intra_16x16 prediction (8.3.3) for the macroblock at luma (x, y).
- `pred_chroma` (function) — Chroma intra prediction for a 4:2:0 macroblock (8x8 block at chroma (x, y)), 8.3.4.
- `intra_mb_type` (function) — Intra mb_type (I-slice numbering 0..=25).
- `p_mb_type` (function) — P-slice mb_type 0..=4 (5.. are intra, handled by the caller).
- `b_mb_type` (function) — B-slice mb_type 0..=22 (23.. are intra).
- `parse_scaling_list` (function) — Result of parsing one scaling_list(): Some(list) or None meaning "use default".
- `parse_scaling_lists` (function) — Parse scaling lists with a fall-back rule. `fallback` gives the lists used for rule B
- `chroma_array_type` (method) — ChromaArrayType.
- `width` (method) — Decoded (uncropped) luma width.
- `crop_unit` (method) — (CropUnitX, CropUnitY).
- `max_dpb_frames` (method) — MaxDpbFrames from Table A-1 (and the VUI max_dec_frame_buffering when present).
- `max_num_reorder_frames` (method) — Number of frames that may precede a frame in decoding order and follow it in output order.
- `parse` (method) — Parse a PPS. Needs the SPS table because the tail depends on chroma_format_idc.
- `publish` (method) — Publish MB row `r` (ignored if already published).
- `row` (method) — MB row `r`, waiting until it has been published.
- `wait_complete` (method) — Wait until the whole frame is available.
- `make_row` (method) — Build a published row from a contiguous plane set (rows of MB row `r`) and motion data.
- `from_planes` (method) — A frame with every row published from `planes` and no motion (intra), e.g. "non-existing"
- `luma_window` (method) — Copy the w x h luma window at (x0, y0) (clamped to the picture) into `out` (stride `os`).
- `chroma_window` (method) — Copy the w x h window of chroma component `c` at (x0, y0) (clamped) into `out`.
- `copy_cropped` (method) — Crop and copy the frame into planar buffers (waits for completion).
- `set_plane_allocator` (function) — Where output planes come from: an empty buffer with room for the given number of samples.
- `copy_line` (function) — Copy `w` samples of `line` starting at x0 into `out`; when possible a fixed-size block of `N`
- `parse` (method) — Parse the slice header. `pps_lookup` resolves pic_parameter_set_id to (PPS, SPS).
- `is_new_picture` (function) — Is `sh` the first slice of a new primary coded picture relative to `prev` (7.4.1.2.4)?
- `compute` (method) — Compute TopFieldOrderCnt/BottomFieldOrderCnt of a frame (8.2.1.1-8.2.1.3).
- `update` (method) — Update after a picture has been decoded. `poc` is the value returned by [`PocState::compute`]
- `update_gap_frame` (method) — Account for a "non-existing" frame inferred by the frame_num gap process (8.2.5.2).
- `reset` (method) — Reuse the buffers of a finished picture of the same size for a new frame.
- `mb_done` (method) — Record a decoded macroblock and deblock / publish rows that became final.
- `flush_rows` (method) — Deblock and publish rows. With `finished`, everything remaining is processed (also rows with
- `predict_block` (function) — Interpolate a bw x bh luma block at (px, py) with motion vector `mv` from reference `f` into `y`,
- `poc_delta` (function) — H.264 temporal weighting uses clipped POC distances; widen before
- `start_mb` (method) — Set up the current macroblock address and neighbour availability.
- `intra_nb` (method) — Neighbour MB usable for intra prediction (constrained_intra_pred aware).
- `nc_luma` (method) — nC for a luma 4x4 block (raster index) - 9.2.1.
- `nb_motion` (method) — Motion data of the neighbouring 4x4 block at (x, y) (4x4 units, relative to the current MB).
- `nb_abc` (method) — Returns (A, B, C) neighbour motion for a partition at (x, y) of width w (4x4 units), with C
- `mvp` (method) — Luma motion vector prediction (8.4.1.3). `shape`: 1 = 16x8, 2 = 8x16, 0 = other.
- `set_motion` (method) — Store motion for a rectangle (4x4 units) of the current MB and mark it decoded.
- `colocated` (method) — Co-located (mvCol, refIdxCol, referenced picture id) for 4x4 block `raster` of the current MB.
- `spatial_direct_base` (method) — Spatial direct: MB-level reference indices, predicted mvs and directZeroPrediction (8.4.1.2.2).
- `derive_direct` (method) — Derive direct-mode motion for the 8x8 blocks in `b8_mask` of the current MB.
- `derive_p_skip` (method) — P_Skip motion (8.4.1.1).
- `derive_inter_motion` (method) — Derive mvs of the current (non-skip) inter MB from `self.cur` (ref_idx, mvd).
- `uniform_motion` (method) — All 16 blocks of the current MB share references and motion vectors.
- `predict_inter` (method) — Inter prediction for the whole current MB, using the stored motion.
- `derive_intra_modes` (method) — Resolve Intra4x4PredMode / Intra8x8PredMode for the current MB from `self.cur.rem_mode`.
- `reconstruct_intra` (method) — Reconstruct an intra MB (prediction + residual) after its syntax has been parsed.
- `reconstruct_inter_residual` (method) — Add the residual of an inter MB (prediction already written).
- `write_pcm` (method) — Write I_PCM samples.
- `finish_pcm` (method) — Common state for an I_PCM MB.
- `apply_qp_delta` (method) — Update QP after mb_qp_delta.
- `put_luma4` (method) — Store a 4x4 luma block given in scan order (levels[0..16]); `ac_only` skips position 0.
- `put_luma8` (method) — Store an 8x8 luma block given in scan order.
- `put_luma_dc` (method) — Intra16x16 DC levels in scan order -> scaled DC of each 4x4 block.
- `put_chroma_dc` (method) — Chroma DC levels (4:2:0: 4 values in raster order) for component `c`.
- `put_chroma_ac` (method) — Chroma AC levels (scan positions 1..16 in levels[1..]) for block `b` of component `c`.
- `decode_skip` (method) — Decode a P_Skip or B_Skip macroblock at the current address.
- `decode_mb_cavlc` (method) — Parse and reconstruct one macroblock_layer() with CAVLC.
- `no_sub_8x8_lt` (method) — Whether transform_size_8x8_flag may be present for an inter MB (NoSubMbPartSizeLessThan8x8 etc.).
- `decode_cavlc` (method) — Decode slice_data() with CAVLC. `r` is positioned after the slice header.
- `render` (function) — Expected cropped planes of a picture made of PCM blocks (`None` = copy from `reference`).
- `cross_check_ffmpeg` (function) — Validate the hand-built stream and its expected output with ffmpeg when available.
- `poc_type1_reordering` (function) — POC type 1: non-reference pictures are displayed before the preceding reference picture.
- `norm_adjust4` (function) — normAdjust4x4(m, i, j) for raster position `pos` (i = row, j = col).
- `norm_adjust8` (function) — normAdjust8x8(m, i, j) for raster position `pos` (i = row, j = col).
- `scale4` (function) — Scale one 4x4 AC coefficient (8.5.12.1, not the DC of Intra16x16 / chroma blocks).
- `scale8` (function) — Scale one 8x8 coefficient (8.5.13.1).
- `luma_dc_dequant` (function) — Intra16x16 luma DC: inverse Hadamard + scaling (8.5.10). `c` is raster order (row*4+col);
- `chroma_dc_dequant_420` (function) — 4:2:0 chroma DC: 2x2 transform + scaling (8.5.11). `c` = [c00, c01, c10, c11].
- `idct4_add` (function) — Inverse 4x4 transform of raster-order `d` and add to `dst` (8.5.12.2, 8.5.14).
- `idct4_dc_add` (function) — DC-only shortcut: all AC coefficients zero.
- `idct8_add` (function) — Inverse 8x8 transform of raster-order `d` and add to `dst` (8.5.13.2): rows, then columns,
- `reference_add` (function) — The straightforward per-column formulation (8.5.12.2 / 8.5.13.2) the vectorised
- `huge_levels_dequantise_without_overflow_panics` (function) — Corrupt streams can carry huge coefficient levels: dequantisation wraps (as release

**graph**

- `filter8` (function) — Filter one set of eight samples p3 p2 p1 p0 | q0 q1 q2 q3 across an edge (8.7.2.3 / 8.7.2.4):
- `filter_lanes` (function) — Filter one edge for `N` lines at once (lane `i` = line `i` across the edge). `s[k][i]` holds
- `filter_vertical` (function) — Filter a vertical edge whose q0 column is at `x`, for `N` lines starting at row `y`.
- `filter_horizontal` (function) — Filter a horizontal edge whose q0 row is `y`, for `N` columns starting at `x`.
- `lane_filter_matches_per_line_reference` (function) — The vectorised edge filter equals the per-line reference [`filter8`] on random edges
- `edge_filter_speed` (function) — Rough timing of the edge filters (`cargo test --release -p video-h264-codec --lib edge_filter_speed -- --ignored --nocapture`).
- `pred_nxn` (function) — Directional / DC prediction shared by Intra_4x4 and Intra_8x8 (8.3.1.2.x, 8.3.2.2.x).
- `copy_clamped` (function) — Copy `out.len()` samples of `line` starting at x0, replicating edge samples outside the line.

**physics**

- `init_tables` (function) — Force table construction (so the first slice does not pay for it).

_188 undocumented functions — see `modules/crates_video-h264-codec.md`._

### `crates/video-h264-preview` — 99 functions (21 documented)

_Bounded, silent, P/I/B-frame MP4/H.264 preview using the existing QualiaDB MP4
demux dependency and H.264/color operations. This is an adapter,
not a project/session, HMC format, media authority, or timeline clock.
Informed by open standards and Informatics Fiduciary guarantees under UDHR Articles 19 and 27._

**3d**

- `project_video_container` (function) — Select one video track without changing source bytes or moving media. For a

**economics**

- `decode_mp4` (function) — Decode a single traversal of the selected media range. Caller must supply a

**general**

- `scale_rgba` (function) — Area-average downscale (or nearest upscale) of packed RGBA.
- `admit` (method) — Mirrors Decoder::start_picture and submit_pending, including a gap on
- `decode_mp4_stream` (function) — Decode to a caller-owned, backpressured sink without retaining the whole
- `admit_sample_table` (function) — Bound every table allocation before passing the input to the MP4 parser.
- `check_top_level` (function) — Admission for the owning demuxer: reject fragmented/event/extended boxes
- `check_sample` (function) — Reject in-band SPS/PPS changes, B/SP/SI slices and mixed IDR/non-IDR
- `validate_picture_headers` (function) — Match the codec's own primary-picture boundary test before it can create
- `fit_size` (function) — The size that fits `w` x `h` inside `max_w` x `max_h`, keeping the aspect ratio (>= 1 px).
- `open` (method) — Open a movie held in memory.
- `open_source` (method) — Open a movie from any random-access byte source.
- `frame_color` (function) — Limited-range Y'CbCr of frame `i` for synthetic test streams.
- `h264_mp4_with` (function) — Build an H.264 MP4 with customized macroblock dimensions, frame count, and color generator.
- `h264_mp4` (function) — 64x48 H.264 MP4 of `n` solid frames at 24 fps, with an IDR picture every `gop` frames.
- `test_pattern_mp4` (function) — Color-bar test movie for demos, tests, and preview verification (320x192 at 24 fps).
- `prores_mov` (function) — QuickTime MOV containing `n` frames of ProRes 422 HQ (64x48) at 25 fps.

**numerics**

- `new` (method) — BT.601 (SD) or BT.709 (HD) coefficients.
- `for_code` (method) — Choose by ITU-T H.273 matrix code (1 = 709, 5/6 = 601), else by picture height.
- `planar_to_rgba` (function) — Planar 8-bit Y'CbCr with chroma subsampled by `cx` horizontally and `cy` vertically

**semantics**

- `rgb` (method) — Convert one 8-bit sample triple.

_78 undocumented functions — see `modules/crates_video-h264-preview.md`._

### `crates/video-prores-codec` — 88 functions (29 documented)

_Clean-room Apple ProRes codec (SMPTE RDD 36) and QuickTime MOV container support.

Technical implementation grounded in open standards and Informatics Fiduciary duties
(supporting open cultural participation and creative expression under UDHR Articles 19 and 27;
ICESCR Article 15).

- **Decoder** ([`decode_frame`], [`decode_frame_with`], [`decode_frame_into`]):
ProRes 422 (Proxy, LT, Standard, HQ) and 4444 / 4444 XQ including 16-bit alpha channel.
- **Encoder** ([`Encoder`]):
ProRes 422 and 4444/XQ progressive encoding with per-slice rate control.
- **QuickTime Container** ([`encode_prores_mov`], [`decode_prores_mov`], [`probe_prores_mov`]):
Full `.mov` muxing, demuxing, and metadata extraction._

**general**

- `refill` (method) — Ensure at least 56 valid bits are cached.
- `only_padding_left` (method) — True when every remaining bit is zero (the component's padding), or nothing is left.
- `read_cw` (method) — Decode one codeword; `None` for codewords longer than 56 bits (never produced by valid streams).
- `cw_len` (function) — Number of bits of the codeword for `val` in codebook `cb`.
- `finish` (method) — Pad with zero bits to a byte boundary and return the bytes.
- `idct8x8` (function) — In-place inverse DCT. `block` holds dequantised coefficients in raster order
- `fdct8x8` (function) — In-place forward DCT (samples in, coefficients out; same layout as [`idct8x8`]).
- `probe` (function) — Parse only the frame header (cheap; for probing geometry and format).
- `decode_frame` (function) — Decode one ProRes frame (the contents of one QuickTime sample) with default options.
- `decode_frame_with` (function) — Decode one ProRes frame.
- `decode_frame_into` (function) — Decode one ProRes frame into `out`, reusing its plane allocations (the fastest way to decode
- `decode_component` (function) — Entropy-decode and dequantise one slice component into `blocks` (raster-order coefficients).
- `decode_alpha` (function) — Decode a slice's alpha plane (raster order over the slice's 16 lines) into `out`
- `target_frame_bytes` (method) — The rate-control target for one frame in bytes (excluding alpha).
- `encode` (method) — Encode one frame. Input planes may be at any bit depth 8..=16 (10 is typical); the frame's
- `parse` (method) — Parse the 8-byte frame prefix and frame header. Returns the header, the byte offset of the
- `write` (method) — Serialise the frame header (without the 8-byte size/identifier prefix).
- `row_slice_widths` (function) — Slice widths (in macroblocks) of one macroblock row: as many `1 << log2` slices as fit, then
- `encode_prores_mov` (function) — Encode a sequence of same-sized frames into a QuickTime `.mov` container at the given frame rate.
- `probe_prores_mov` (function) — Probe a QuickTime `.mov` container and return information about its first ProRes video track.
- `decode_prores_mov` (function) — Decode all ProRes frames from a QuickTime `.mov` container.
- `qscale` (function) — Quantisation scale for a slice `quantization_index` (1..=224).
- `chroma_width` (method) — Width of a chroma plane for a given luma width.
- `fourcc` (method) — The QuickTime sample-entry four-character code.
- `nominal_mbps_1080p30` (method) — Apple's published nominal data rate at 1920x1080, 29.97 fps, in Mbit/s.
- `nominal_bits_per_mb` (method) — Nominal coded bits per 16x16 macroblock (the nominal rate spread over the 8160
- `new` (method) — A black (video-range) frame with the given geometry.

**numerics**

- `qfactors` (function) — Dequantisation factors (matrix x scale) for a slice.
- `default` (method) — BT.709 primaries, transfer and matrix.

_59 undocumented functions — see `modules/crates_video-prores-codec.md`._

