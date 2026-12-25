# `crates/color-transforms`

> **GENERATED — do not edit.** Regenerate with `audit docs`.
>
> **Agent verification protocol:** before implementing, renaming, or claiming
> a function/module does not exist, grep `FUNCTIONS.md` (and the relevant
> `modules/*.md`) for the name or related terms. If it appears here, it exists
> at the listed `path:line` — read the source before writing anything new.
> Absence from this index means absence from the codebase as of the
> generation timestamp, not a guess.


_Pure-Rust ICC v2/v4 color management module.

Provides ICC profile parsing & serialization, PCS XYZ/Lab D50 conversion,
4 rendering intents, Black Point Compensation, tetrahedral CLUT interpolation,
built-in standard profiles, and out-of-gamut detection._

| function | arity | location | domains | doc |
|---|---|---|---|---|
| `impl GradeSpace::new` | 2 | `crates/color-transforms/src/grade.rs:44` | - | The grading space of a working space, with HDR White `white_nits` (ignored for SDR). |
| `impl GradeSpace::is_hdr` | 1 | `crates/color-transforms/src/grade.rs:59` | - |  |
| `impl GradeSpace::white_nits` | 1 | `crates/color-transforms/src/grade.rs:64` | - | HDR White in cd/m² (None for SDR). |
| `impl GradeSpace::encode` | 2 | `crates/color-transforms/src/grade.rs:73` | numerics | Working linear → grading signal (1 = white; HDR values above HDR White are > 1). |
| `impl GradeSpace::decode` | 2 | `crates/color-transforms/src/grade.rs:97` | numerics | Grading signal → working linear. SDR clamps to 0…1 (white); HDR keeps values above HDR |
| `impl GradeSpace::signal_of_nits` | 2 | `crates/color-transforms/src/grade.rs:119` | - | The signal of a grey of `nits` cd/m² (HDR) — what a nit-scaled slider position means. |
| `impl GradeSpace::nits_of_signal` | 2 | `crates/color-transforms/src/grade.rs:125` | - | The cd/m² of a grey of signal `s` (HDR). |
| `luma2020` | 0 | `crates/color-transforms/src/grade.rs:130` | - |  |
| `grey` | 1 | `crates/color-transforms/src/grade.rs:139` | - |  |
| `sdr_is_the_srgb_signal` | 0 | `crates/color-transforms/src/grade.rs:144` | - |  |
| `pq_known_nit_values` | 0 | `crates/color-transforms/src/grade.rs:154` | - |  |
| `hlg_known_nit_values` | 0 | `crates/color-transforms/src/grade.rs:177` | - |  |
| `impl Builtin::id` | 1 | `crates/color-transforms/src/icc/builtin.rs:47` | - |  |
| `impl Builtin::description` | 1 | `crates/color-transforms/src/icc/builtin.rs:62` | - |  |
| `impl Builtin::profile` | 1 | `crates/color-transforms/src/icc/builtin.rs:77` | - |  |
| `srgb` | 0 | `crates/color-transforms/src/icc/builtin.rs:83` | - |  |
| `display_p3` | 0 | `crates/color-transforms/src/icc/builtin.rs:87` | - |  |
| `adobe_rgb` | 0 | `crates/color-transforms/src/icc/builtin.rs:91` | - |  |
| `prophoto_rgb` | 0 | `crates/color-transforms/src/icc/builtin.rs:95` | - |  |
| `rec2020` | 0 | `crates/color-transforms/src/icc/builtin.rs:99` | - |  |
| `generic_cmyk` | 0 | `crates/color-transforms/src/icc/builtin.rs:103` | - |  |
| `d65` | 0 | `crates/color-transforms/src/icc/builtin.rs:107` | - |  |
| `colorants` | 4 | `crates/color-transforms/src/icc/builtin.rs:111` | - |  |
| `rgb` | 4 | `crates/color-transforms/src/icc/builtin.rs:144` | - |  |
| `gray` | 2 | `crates/color-transforms/src/icc/builtin.rs:162` | - |  |
| `lab` | 0 | `crates/color-transforms/src/icc/builtin.rs:179` | - |  |
| `build` | 1 | `crates/color-transforms/src/icc/builtin.rs:202` | - |  |
| `impl Clut::new` | 3 | `crates/color-transforms/src/icc/clut.rs:23` | graph | Builds a table from node data. |
| `impl Clut::nodes` | 1 | `crates/color-transforms/src/icc/clut.rs:46` | - | Number of nodes in the grid. |
| `impl Clut::sample` | 3 | `crates/color-transforms/src/icc/clut.rs:51` | graph | Builds a table by sampling `f` at every node (inputs normalised to `[0, 1]`). |
| `impl Clut::locate` | 3 | `crates/color-transforms/src/icc/clut.rs:76` | - |  |
| `impl Clut::eval` | 3 | `crates/color-transforms/src/icc/clut.rs:88` | - | Interpolates at `input` into `out`. |
| `impl Clut::eval1` | 3 | `crates/color-transforms/src/icc/clut.rs:124` | - |  |
| `impl Clut::tetra` | 5 | `crates/color-transforms/src/icc/clut.rs:135` | - | Tetrahedral interpolation inside one cube of three dimensions. |
| `impl Clut::eval_trilinear` | 3 | `crates/color-transforms/src/icc/clut.rs:173` | - | Trilinear interpolation (3 inputs). |
| `impl Clut::eval_multilinear` | 3 | `crates/color-transforms/src/icc/clut.rs:179` | - | Multilinear interpolation over all 2^n cube corners. |
| `srgb_trc` | 0 | `crates/color-transforms/src/icc/curve.rs:23` | - | The sRGB transfer function (IEC 61966-2.1) as ICC parametric type 3. |
| `impl Curve::param_count` | 1 | `crates/color-transforms/src/icc/curve.rs:39` | - |  |
| `impl Curve::is_identity` | 1 | `crates/color-transforms/src/icc/curve.rs:49` | - |  |
| `impl Curve::eval64` | 2 | `crates/color-transforms/src/icc/curve.rs:66` | - | Evaluates the curve at `x` (f64 reference path). |
| `impl Curve::eval_inverse64` | 2 | `crates/color-transforms/src/icc/curve.rs:76` | - | Evaluates the inverse curve at `y`. |
| `impl Curve::eval32` | 2 | `crates/color-transforms/src/icc/curve.rs:93` | - | Evaluates the curve at `x` (f32). |
| `mirror` | 2 | `crates/color-transforms/src/icc/curve.rs:99` | - |  |
| `para` | 3 | `crates/color-transforms/src/icc/curve.rs:103` | - |  |
| `para_inverse` | 3 | `crates/color-transforms/src/icc/curve.rs:139` | - |  |
| `table` | 2 | `crates/color-transforms/src/icc/curve.rs:170` | - |  |
| `invert_table` | 2 | `crates/color-transforms/src/icc/curve.rs:184` | - |  |
| `impl GamutCheck::new` | 3 | `crates/color-transforms/src/icc/gamut.rs:19` | - |  |
| `impl GamutCheck::inputs` | 1 | `crates/color-transforms/src/icc/gamut.rs:61` | - |  |
| `impl GamutCheck::delta_e` | 2 | `crates/color-transforms/src/icc/gamut.rs:65` | - |  |
| `impl GamutCheck::out_of_gamut` | 2 | `crates/color-transforms/src/icc/gamut.rs:89` | - |  |
| `impl GamutCheck::generate_mask` | 4 | `crates/color-transforms/src/icc/gamut.rs:94` | - | Evaluates a mask buffer: writes 255 for out-of-gamut pixels, 0 for in-gamut pixels. |
| `mul` | 2 | `crates/color-transforms/src/icc/math.rs:18` | - |  |
| `apply` | 2 | `crates/color-transforms/src/icc/math.rs:28` | - |  |
| `det` | 1 | `crates/color-transforms/src/icc/math.rs:36` | - |  |
| `invert` | 1 | `crates/color-transforms/src/icc/math.rs:43` | - | Inverse, or `None` when (nearly) singular. |
| `s15f16_round` | 1 | `crates/color-transforms/src/icc/math.rs:69` | - | Round to 16-bit fractional fixed point. |
| `d50_quantized` | 0 | `crates/color-transforms/src/icc/math.rs:74` | - | Exact quantized D50 in ICC header fixed-point representation. |
| `xy_to_xyz` | 1 | `crates/color-transforms/src/icc/math.rs:83` | - | XYZ (Y = 1) of a chromaticity `(x, y)`. |
| `bradford` | 2 | `crates/color-transforms/src/icc/math.rs:96` | numerics | Bradford chromatic adaptation matrix from white `src` to white `dst` (both XYZ). |
| `rgb_to_xyz_matrix` | 4 | `crates/color-transforms/src/icc/math.rs:109` | numerics | RGB → XYZ matrix (relative to `white`, Y = 1) for primaries given as chromaticities. |
| `lab_f` | 1 | `crates/color-transforms/src/icc/math.rs:128` | - |  |
| `lab_finv` | 1 | `crates/color-transforms/src/icc/math.rs:137` | - |  |
| `xyz_to_lab` | 2 | `crates/color-transforms/src/icc/math.rs:147` | - | CIE XYZ → CIE L*a*b* under white point `white`. |
| `lab_to_xyz` | 2 | `crates/color-transforms/src/icc/math.rs:155` | - | CIE L*a*b* → CIE XYZ under white point `white`. |
| `delta_e76` | 2 | `crates/color-transforms/src/icc/math.rs:168` | - | CIE ΔE*ab (1976) Euclidean color difference. |
| `impl Stage::outputs` | 2 | `crates/color-transforms/src/icc/pipeline.rs:36` | - |  |
| `impl Stage::matrix3` | 1 | `crates/color-transforms/src/icc/pipeline.rs:44` | - |  |
| `impl Stage::eval` | 3 | `crates/color-transforms/src/icc/pipeline.rs:53` | - |  |
| `impl Pipeline::new` | 2 | `crates/color-transforms/src/icc/pipeline.rs:142` | - |  |
| `impl Pipeline::eval` | 3 | `crates/color-transforms/src/icc/pipeline.rs:154` | - |  |
| `impl Pipeline::optimize` | 1 | `crates/color-transforms/src/icc/pipeline.rs:179` | - |  |
| `impl std::fmt::Display for CmsError::fmt` | 2 | `crates/color-transforms/src/icc/profile.rs:18` | - |  |
| `impl Intent::from_u32` | 1 | `crates/color-transforms/src/icc/profile.rs:47` | - |  |
| `impl ProfileClass::from_sig` | 1 | `crates/color-transforms/src/icc/profile.rs:71` | - |  |
| `impl ProfileClass::sig` | 1 | `crates/color-transforms/src/icc/profile.rs:83` | - |  |
| `impl ColorSpace::from_sig` | 1 | `crates/color-transforms/src/icc/profile.rs:115` | - |  |
| `impl ColorSpace::sig` | 1 | `crates/color-transforms/src/icc/profile.rs:138` | - |  |
| `impl ColorSpace::channels` | 1 | `crates/color-transforms/src/icc/profile.rs:161` | - |  |
| `impl Profile::channels` | 1 | `crates/color-transforms/src/icc/profile.rs:210` | - |  |
| `impl Profile::media_white` | 1 | `crates/color-transforms/src/icc/profile.rs:214` | - |  |
| `impl Profile::lut_for` | 2 | `crates/color-transforms/src/icc/profile.rs:222` | - |  |
| `impl Profile::device_to_pcs` | 2 | `crates/color-transforms/src/icc/profile.rs:231` | - |  |
| `impl Profile::pcs_to_device` | 2 | `crates/color-transforms/src/icc/profile.rs:285` | - |  |
| `impl Profile::parse` | 1 | `crates/color-transforms/src/icc/profile.rs:340` | - |  |
| `impl Reader<'a>::slice` | 3 | `crates/color-transforms/src/icc/profile.rs:351` | - |  |
| `impl Reader<'a>::u8` | 2 | `crates/color-transforms/src/icc/profile.rs:356` | - |  |
| `impl Reader<'a>::u32` | 2 | `crates/color-transforms/src/icc/profile.rs:359` | - |  |
| `impl Reader<'a>::s15f16` | 2 | `crates/color-transforms/src/icc/profile.rs:363` | - |  |
| `impl Reader<'a>::xyz` | 2 | `crates/color-transforms/src/icc/profile.rs:366` | - |  |
| `parse_profile` | 1 | `crates/color-transforms/src/icc/profile.rs:375` | - |  |
| `parse_desc` | 1 | `crates/color-transforms/src/icc/profile.rs:474` | - |  |
| `parse_xyz` | 1 | `crates/color-transforms/src/icc/profile.rs:510` | - |  |
| `parse_curve` | 1 | `crates/color-transforms/src/icc/profile.rs:518` | - |  |
| `parse_lut` | 2 | `crates/color-transforms/src/icc/profile.rs:566` | - |  |
| `impl Default for CmykParams::default` | 0 | `crates/color-transforms/src/icc/synth.rs:26` | - |  |
| `coated_cmyk` | 0 | `crates/color-transforms/src/icc/synth.rs:40` | - |  |
| `synth_cmyk` | 1 | `crates/color-transforms/src/icc/synth.rs:44` | - |  |
| `impl Default for TransformOptions::default` | 0 | `crates/color-transforms/src/icc/transform.rs:20` | - |  |
| `impl Transform::new` | 4 | `crates/color-transforms/src/icc/transform.rs:49` | - |  |
| `impl Transform::with_options` | 3 | `crates/color-transforms/src/icc/transform.rs:66` | - |  |
| `impl Transform::inputs` | 1 | `crates/color-transforms/src/icc/transform.rs:103` | - |  |
| `impl Transform::outputs` | 1 | `crates/color-transforms/src/icc/transform.rs:107` | - |  |
| `impl Transform::options` | 1 | `crates/color-transforms/src/icc/transform.rs:111` | - |  |
| `impl Transform::pipeline` | 1 | `crates/color-transforms/src/icc/transform.rs:115` | - |  |
| `impl Transform::eval` | 3 | `crates/color-transforms/src/icc/transform.rs:120` | - |  |
| `impl Transform::eval_fast` | 3 | `crates/color-transforms/src/icc/transform.rs:125` | - |  |
| `impl Transform::convert_f32` | 6 | `crates/color-transforms/src/icc/transform.rs:133` | - | Converts interleaved float pixels. |
| `impl Transform::convert_u8` | 6 | `crates/color-transforms/src/icc/transform.rs:165` | - | Converts interleaved 8-bit pixels. |
| `link_stages` | 4 | `crates/color-transforms/src/icc/transform.rs:201` | - |  |
| `connection` | 4 | `crates/color-transforms/src/icc/transform.rs:249` | - |  |
| `black_point` | 2 | `crates/color-transforms/src/icc/transform.rs:289` | - |  |
| `s15` | 1 | `crates/color-transforms/src/icc/write.rs:6` | - |  |
| `xyz_type` | 1 | `crates/color-transforms/src/icc/write.rs:10` | - |  |
| `mluc` | 1 | `crates/color-transforms/src/icc/write.rs:18` | - |  |
| `curve_elem` | 1 | `crates/color-transforms/src/icc/write.rs:32` | - |  |
| `write_profile` | 1 | `crates/color-transforms/src/icc/write.rs:67` | - |  |
| `impl Matrix::kr_kb` | 1 | `crates/color-transforms/src/lib.rs:49` | - | (Kr, Kb) luma coefficients. |
| `impl Matrix::from_code` | 1 | `crates/color-transforms/src/lib.rs:57` | numerics | From an ISO/IEC 23091-2 `matrix_coefficients` code. |
| `impl Transfer::from_code` | 1 | `crates/color-transforms/src/lib.rs:82` | - |  |
| `impl HdrMetadata::peak_nits` | 1 | `crates/color-transforms/src/lib.rs:137` | 2d | The content's peak for tone mapping: MaxCLL when signalled (the brightest pixel actually |
| `ycbcr_to_rgb` | 4 | `crates/color-transforms/src/lib.rs:165` | numerics | Convert normalised Y'CbCr (Y in 0..1, Cb/Cr in -0.5..0.5) to non-linear R'G'B'. |
| `rgb_to_ycbcr` | 4 | `crates/color-transforms/src/lib.rs:176` | numerics | Convert non-linear R'G'B' to normalised Y'CbCr. |
| `normalize_y` | 3 | `crates/color-transforms/src/lib.rs:189` | - | Normalise an integer code value to (Y 0..1, C -0.5..0.5) given bit depth and range. |
| `normalize_c` | 3 | `crates/color-transforms/src/lib.rs:197` | - |  |
| `srgb_to_linear` | 1 | `crates/color-transforms/src/lib.rs:207` | numerics | sRGB electro-optical transfer (encoded â†’ linear). |
| `linear_to_srgb` | 1 | `crates/color-transforms/src/lib.rs:215` | numerics |  |
| `to_linear` | 2 | `crates/color-transforms/src/lib.rs:224` | numerics | Encoded â†’ linear for a transfer function (display-referred; PQ normalised to 100 nits = 1.0). |
| `from_linear` | 2 | `crates/color-transforms/src/lib.rs:236` | numerics |  |
| `pq_eotf` | 1 | `crates/color-transforms/src/lib.rs:246` | - | SMPTE ST 2084 EOTF, output normalised to 10 000 nits = 1.0. |
| `pq_inverse_eotf` | 1 | `crates/color-transforms/src/lib.rs:252` | - |  |
| `hlg_oetf` | 1 | `crates/color-transforms/src/lib.rs:258` | - |  |
| `hlg_inverse_oetf` | 1 | `crates/color-transforms/src/lib.rs:266` | - |  |
| `srgb_u8_to_linear_table` | 0 | `crates/color-transforms/src/lib.rs:276` | numerics | 256-entry table: sRGB-encoded u8 â†’ linear f32. |
| `linear_to_srgb_u8_table` | 0 | `crates/color-transforms/src/lib.rs:282` | numerics | 4096-entry table: linear (0..1, quantised to 12 bits) â†’ sRGB-encoded u8. |
| `linear_to_srgb_u8` | 1 | `crates/color-transforms/src/lib.rs:292` | numerics |  |
| `luma709` | 3 | `crates/color-transforms/src/lib.rs:299` | semantics, numerics | Rec.709 luma of a linear or encoded RGB triple. |
| `rgb_to_hsl` | 3 | `crates/color-transforms/src/lib.rs:304` | - | RGB (0..1) â†’ HSL (h in 0..1). |
| `hsl_to_rgb` | 3 | `crates/color-transforms/src/lib.rs:327` | - |  |
| `parse_hex` | 1 | `crates/color-transforms/src/lib.rs:353` | - | Parse `#rrggbb` / `#rrggbbaa` into 0..1 floats. |
| `to_hex` | 1 | `crates/color-transforms/src/lib.rs:367` | - |  |
| `ycbcr_roundtrip` | 0 | `crates/color-transforms/src/lib.rs:387` | - |  |
| `limited_range_levels` | 0 | `crates/color-transforms/src/lib.rs:399` | - |  |
| `transfer_roundtrips` | 0 | `crates/color-transforms/src/lib.rs:407` | - |  |
| `hsl_roundtrip` | 0 | `crates/color-transforms/src/lib.rs:425` | - |  |
| `test_icc_transform_roundtrip` | 0 | `crates/color-transforms/src/lib.rs:435` | - |  |
| `test_tetrahedral_clut_interpolation` | 0 | `crates/color-transforms/src/lib.rs:463` | - |  |
| `test_gamut_warning` | 0 | `crates/color-transforms/src/lib.rs:478` | - |  |
| `test_aco_roundtrip` | 0 | `crates/color-transforms/src/lib.rs:489` | - |  |
| `test_ase_roundtrip` | 0 | `crates/color-transforms/src/lib.rs:509` | - |  |
| `test_gpl_roundtrip` | 0 | `crates/color-transforms/src/lib.rs:538` | - |  |
| `hex` | 0 | `crates/color-transforms/src/lib.rs:569` | - |  |
| `impl LogCurve::domain` | 1 | `crates/color-transforms/src/log.rs:59` | - |  |
| `impl LogCurve::label` | 1 | `crates/color-transforms/src/log.rs:66` | - |  |
| `impl LogCurve::encode` | 2 | `crates/color-transforms/src/log.rs:80` | numerics | Scene-linear → signal (curve domain). |
| `impl LogCurve::decode` | 2 | `crates/color-transforms/src/log.rs:94` | numerics | Signal (curve domain) → scene-linear. |
| `impl LogCurve::peak_linear` | 1 | `crates/color-transforms/src/log.rs:109` | numerics | Scene-linear value of the maximum signal (code 1023), used as the source peak for tone |
| `signal_from_normalized` | 3 | `crates/color-transforms/src/log.rs:119` | - | Decoder-normalised value (0..1 in the file's range) → curve-domain signal. |
| `normalized_from_signal` | 3 | `crates/color-transforms/src/log.rs:128` | - | Curve-domain signal → decoder-normalised value (0..1 in the file's range). |
| `slog3_encode` | 1 | `crates/color-transforms/src/log.rs:139` | - |  |
| `slog3_decode` | 1 | `crates/color-transforms/src/log.rs:146` | - |  |
| `vlog_encode` | 1 | `crates/color-transforms/src/log.rs:161` | - |  |
| `vlog_decode` | 1 | `crates/color-transforms/src/log.rs:168` | - |  |
| `clog2_encode` | 1 | `crates/color-transforms/src/log.rs:180` | - |  |
| `clog2_decode` | 1 | `crates/color-transforms/src/log.rs:188` | - |  |
| `clog3_encode` | 1 | `crates/color-transforms/src/log.rs:197` | - |  |
| `clog3_decode` | 1 | `crates/color-transforms/src/log.rs:207` | - |  |
| `logc3_encode` | 1 | `crates/color-transforms/src/log.rs:225` | - |  |
| `logc3_decode` | 1 | `crates/color-transforms/src/log.rs:233` | - |  |
| `logc4_consts` | 0 | `crates/color-transforms/src/log.rs:245` | - |  |
| `logc4_encode` | 1 | `crates/color-transforms/src/log.rs:253` | - |  |
| `logc4_decode` | 1 | `crates/color-transforms/src/log.rs:261` | - |  |
| `apple_log_encode` | 1 | `crates/color-transforms/src/log.rs:282` | - |  |
| `apple_log_decode` | 1 | `crates/color-transforms/src/log.rs:292` | - |  |
| `dlog_encode` | 1 | `crates/color-transforms/src/log.rs:307` | - |  |
| `dlog_decode` | 1 | `crates/color-transforms/src/log.rs:314` | - |  |
| `roundtrip_every_curve` | 0 | `crates/color-transforms/src/log.rs:327` | - |  |
| `published_reference_values` | 0 | `crates/color-transforms/src/log.rs:351` | - | Reference points from the published specifications (code values are 10-bit). |
| `domain_conversion_roundtrip` | 0 | `crates/color-transforms/src/log.rs:405` | - |  |
| `impl Lut1d::identity` | 1 | `crates/color-transforms/src/lut.rs:27` | - |  |
| `impl Lut1d::size` | 1 | `crates/color-transforms/src/lut.rs:35` | - |  |
| `impl Lut1d::apply` | 2 | `crates/color-transforms/src/lut.rs:39` | - |  |
| `impl Lut3d::identity` | 1 | `crates/color-transforms/src/lut.rs:65` | - |  |
| `impl Lut3d::from_fn` | 2 | `crates/color-transforms/src/lut.rs:70` | - | Sample a colour transform on a `size³` grid over 0..1. |
| `impl Lut3d::at` | 4 | `crates/color-transforms/src/lut.rs:90` | - |  |
| `impl Lut3d::parse_cube` | 1 | `crates/color-transforms/src/lut.rs:96` | - | Parse a `.cube` file that contains a 3D table (a shaper, if present, is rejected; use |
| `impl Lut3d::to_cube` | 1 | `crates/color-transforms/src/lut.rs:105` | - |  |
| `impl Lut3d::coord` | 3 | `crates/color-transforms/src/lut.rs:116` | - | Normalised grid coordinate (0..size-1) of an input value. |
| `impl Lut3d::apply` | 2 | `crates/color-transforms/src/lut.rs:122` | - | Tetrahedral interpolation. |
| `impl Lut3d::apply_trilinear` | 2 | `crates/color-transforms/src/lut.rs:162` | - | Trilinear interpolation (kept for comparison; LUTs render tetrahedrally). |
| `impl LutFormat::from_path` | 1 | `crates/color-transforms/src/lut.rs:206` | - |  |
| `impl LutFormat::extension` | 1 | `crates/color-transforms/src/lut.rs:214` | - |  |
| `floats` | 1 | `crates/color-transforms/src/lut.rs:222` | - |  |
| `impl Lut::from_cube` | 1 | `crates/color-transforms/src/lut.rs:229` | - |  |
| `impl Lut::parse` | 2 | `crates/color-transforms/src/lut.rs:238` | - | Parse by format (sniffs `LUT_*_SIZE` for `.cube` when the format is unknown). |
| `impl Lut::parse_cube` | 1 | `crates/color-transforms/src/lut.rs:249` | - |  |
| `impl Lut::to_cube` | 1 | `crates/color-transforms/src/lut.rs:369` | - |  |
| `impl Lut::parse_3dl` | 1 | `crates/color-transforms/src/lut.rs:415` | - | Parse an Autodesk `.3dl`. |
| `impl Lut::to_3dl` | 1 | `crates/color-transforms/src/lut.rs:529` | computational geometry | Write a `.3dl` (10-bit input mesh, 12-bit output). Shapers are baked into the cube. |
| `impl Lut::baked_cube` | 2 | `crates/color-transforms/src/lut.rs:553` | - | The LUT as a single cube over 0..1 (resampled when there is a shaper or a non-unit domain). |
| `impl Lut::apply` | 2 | `crates/color-transforms/src/lut.rs:567` | - |  |
| `write_domain` | 3 | `crates/color-transforms/src/lut.rs:579` | - |  |
| `fmt6` | 1 | `crates/color-transforms/src/lut.rs:586` | - |  |
| `bit_max` | 1 | `crates/color-transforms/src/lut.rs:596` | - | Full-scale value of the smallest common integer depth that holds `v`. |
| `brute_tetra` | 2 | `crates/color-transforms/src/lut.rs:609` | physics | Brute-force tetrahedral reference: find the Kuhn simplex (one of the 6 tetrahedra along the |
| `wild` | 1 | `crates/color-transforms/src/lut.rs:662` | - |  |
| `tetrahedral_matches_brute_force` | 0 | `crates/color-transforms/src/lut.rs:674` | physics |  |
| `tetrahedral_exact_on_affine_and_nodes` | 0 | `crates/color-transforms/src/lut.rs:699` | - |  |
| `cube_roundtrip_3d_1d_and_shaper` | 0 | `crates/color-transforms/src/lut.rs:721` | - |  |
| `cube_sizes_up_to_65_and_errors` | 0 | `crates/color-transforms/src/lut.rs:769` | - |  |
| `threedl_roundtrip_and_orientation` | 0 | `crates/color-transforms/src/lut.rs:789` | - |  |
| `impl NQuin48::new` | 5 | `crates/color-transforms/src/ontology.rs:15` | - |  |
| `impl NQuin48::precondition` | 3 | `crates/color-transforms/src/ontology.rs:31` | - |  |
| `impl NQuin48::postcondition` | 3 | `crates/color-transforms/src/ontology.rs:35` | - |  |
| `impl NQuin48::invariant` | 3 | `crates/color-transforms/src/ontology.rs:39` | - |  |
| `impl std::fmt::Display for PaletteError::fmt` | 2 | `crates/color-transforms/src/palette/aco.rs:13` | - |  |
| `impl AcoColor::from_record` | 2 | `crates/color-transforms/src/palette/aco.rs:45` | - |  |
| `impl AcoColor::to_record` | 1 | `crates/color-transforms/src/palette/aco.rs:60` | - |  |
| `parse_aco` | 1 | `crates/color-transforms/src/palette/aco.rs:84` | - |  |
| `write_aco` | 1 | `crates/color-transforms/src/palette/aco.rs:164` | - |  |
| `impl AseKind::from_u16` | 1 | `crates/color-transforms/src/palette/ase.rs:25` | - |  |
| `impl AseKind::to_u16` | 1 | `crates/color-transforms/src/palette/ase.rs:32` | - |  |
| `parse_ase` | 1 | `crates/color-transforms/src/palette/ase.rs:60` | - |  |
| `write_ase` | 1 | `crates/color-transforms/src/palette/ase.rs:236` | - |  |
| `parse_gpl` | 1 | `crates/color-transforms/src/palette/gpl.rs:19` | - |  |
| `write_gpl` | 1 | `crates/color-transforms/src/palette/gpl.rs:75` | - |  |
| `parse_grd` | 1 | `crates/color-transforms/src/palette/grd.rs:35` | - | Parses a `.grd` binary stream. |
| `write_grd` | 1 | `crates/color-transforms/src/palette/grd.rs:139` | - | Serializes gradients into `.grd` format. |
| `impl Gamut::primaries` | 1 | `crates/color-transforms/src/spaces.rs:42` | 3d | (x, y) of R, G, B. Sources: ITU-R BT.709-6, BT.2020-2, SMPTE EG 432-1 (P3), and the camera |
| `impl Gamut::from_primaries` | 1 | `crates/color-transforms/src/spaces.rs:57` | - |  |
| `impl Gamut::to_xyz` | 1 | `crates/color-transforms/src/spaces.rs:67` | - | RGB → CIE XYZ (normalised so white Y = 1). |
| `impl Gamut::luma` | 1 | `crates/color-transforms/src/spaces.rs:72` | - | Luminance weights (the Y row of [`Gamut::to_xyz`]). |
| `npm` | 2 | `crates/color-transforms/src/spaces.rs:78` | numerics | Normalised primary matrix (SMPTE RP 177). |
| `mul` | 2 | `crates/color-transforms/src/spaces.rs:90` | - |  |
| `mul_vec` | 2 | `crates/color-transforms/src/spaces.rs:100` | - |  |
| `inverse` | 1 | `crates/color-transforms/src/spaces.rs:108` | - |  |
| `gamut_matrix` | 2 | `crates/color-transforms/src/spaces.rs:134` | numerics | Linear RGB in `src` → linear RGB in `dst`. |
| `to_f32` | 1 | `crates/color-transforms/src/spaces.rs:141` | - |  |
| `apply3` | 2 | `crates/color-transforms/src/spaces.rs:146` | - |  |
| `impl ColorSpace::id` | 1 | `crates/color-transforms/src/spaces.rs:217` | - | Stable id used in commands and project files. |
| `impl ColorSpace::label` | 1 | `crates/color-transforms/src/spaces.rs:238` | - |  |
| `impl ColorSpace::parse` | 1 | `crates/color-transforms/src/spaces.rs:260` | - | Parse an id or a label (case-insensitive, punctuation ignored). |
| `impl ColorSpace::gamut` | 1 | `crates/color-transforms/src/spaces.rs:273` | - |  |
| `impl ColorSpace::curve` | 1 | `crates/color-transforms/src/spaces.rs:291` | - |  |
| `impl ColorSpace::is_hdr` | 1 | `crates/color-transforms/src/spaces.rs:310` | - | Carries more than SDR range (needs tone mapping into an SDR working space). |
| `impl ColorSpace::is_log` | 1 | `crates/color-transforms/src/spaces.rs:313` | - |  |
| `impl ColorSpace::from_info` | 1 | `crates/color-transforms/src/spaces.rs:318` | - | The colour space signalled by stream metadata (VUI / `colr` / MKV Colour). |
| `impl WorkingSpace::id` | 1 | `crates/color-transforms/src/spaces.rs:348` | - |  |
| `impl WorkingSpace::label` | 1 | `crates/color-transforms/src/spaces.rs:355` | - |  |
| `impl WorkingSpace::parse` | 1 | `crates/color-transforms/src/spaces.rs:362` | - |  |
| `impl WorkingSpace::is_hdr` | 1 | `crates/color-transforms/src/spaces.rs:374` | - |  |
| `impl WorkingSpace::output_space` | 1 | `crates/color-transforms/src/spaces.rs:378` | - | The colour space exports of this sequence are encoded in. |
| `impl ColorPipeline::working_gamut` | 1 | `crates/color-transforms/src/spaces.rs:405` | numerics | Linear primaries of the compositing space. |
| `impl ColorPipeline::is_plain` | 1 | `crates/color-transforms/src/spaces.rs:413` | numerics | The classic pipeline: linear BT.709, display-referred SDR. |
| `bt709_npm_matches_published_matrix` | 0 | `crates/color-transforms/src/spaces.rs:423` | numerics |  |
| `bt2020_to_709_matches_bt2087` | 0 | `crates/color-transforms/src/spaces.rs:446` | - |  |
| `ids_parse` | 0 | `crates/color-transforms/src/spaces.rs:482` | - |  |
| `decode_channel` | 3 | `crates/color-transforms/src/transform.rs:43` | numerics | Decode one channel: decoder-normalised signal → working-linear (no OOTF, no matrix). |
| `encode_channel` | 3 | `crates/color-transforms/src/transform.rs:61` | numerics | Encode one channel: working-linear → decoder-normalised signal (inverse of [`decode_channel`]). |
| `impl DecodeTable::new` | 4 | `crates/color-transforms/src/transform.rs:87` | - |  |
| `impl DecodeTable::for_curve` | 2 | `crates/color-transforms/src/transform.rs:94` | - | The decode table for a colour space's curve. |
| `impl DecodeTable::lookup` | 2 | `crates/color-transforms/src/transform.rs:101` | - |  |
| `bt2390_eetf` | 3 | `crates/color-transforms/src/transform.rs:112` | - | ITU-R BT.2390 EETF: maps `nits` from a display with peak `src_peak` to one with peak |
| `impl ToneMap::new` | 2 | `crates/color-transforms/src/transform.rs:143` | - |  |
| `impl ToneMap::apply` | 2 | `crates/color-transforms/src/transform.rs:161` | - |  |
| `gamut_compress` | 1 | `crates/color-transforms/src/transform.rs:180` | 3d | Compress out-of-gamut colours towards the achromatic axis (see module docs). Used on input, |
| `impl InputTransform::new` | 4 | `crates/color-transforms/src/transform.rs:219` | - | `src_peak_nits` is the mastering/content peak of PQ media when the file signals it. |
| `impl InputTransform::has_pixel_stage` | 1 | `crates/color-transforms/src/transform.rs:267` | 2d | Whether anything happens after the per-channel table. |
| `impl InputTransform::apply` | 2 | `crates/color-transforms/src/transform.rs:277` | 2d | The per-pixel stage (input: the table's output). |
| `impl InputTransform::convert` | 2 | `crates/color-transforms/src/transform.rs:299` | 2d, semantics, numerics | Signal → working linear for one RGB triple (table + pixel stage). |
| `gamut_within` | 2 | `crates/color-transforms/src/transform.rs:305` | - | Whether gamut `a` lies inside gamut `b` (so no compression is needed going a → b). |
| `desaturate_into_gamut` | 2 | `crates/color-transforms/src/transform.rs:313` | - | Bring a colour with negative components into gamut by desaturating towards its luminance |
| `impl OutputTransform::display` | 1 | `crates/color-transforms/src/transform.rs:339` | numerics | For the monitors: SDR BT.709 linear (encode with the sRGB curve as usual). |
| `impl OutputTransform::new` | 2 | `crates/color-transforms/src/transform.rs:343` | - | For export/encode into `target` (Rec709, Rec2100Pq or Rec2100Hlg). |
| `impl OutputTransform::is_identity` | 1 | `crates/color-transforms/src/transform.rs:358` | - |  |
| `impl OutputTransform::apply` | 2 | `crates/color-transforms/src/transform.rs:363` | numerics | Working linear → target linear (SDR: 1.0 = white; HDR: working units). |
| `impl OutputTransform::encode` | 2 | `crates/color-transforms/src/transform.rs:376` | numerics | Working linear → encoded signal (0..1, full scale) of the target colour space. |
| `log_to_rec709` | 3 | `crates/color-transforms/src/transform.rs:396` | 3d | Convenience: a log colour space → display Rec. 709 (tone mapped), used for the built-in |
| `domain_value` | 3 | `crates/color-transforms/src/transform.rs:404` | - | Decoder-normalised value of a curve-domain value — re-exported for callers that build their |
| `hdr` | 1 | `crates/color-transforms/src/transform.rs:413` | - |  |
| `channel_roundtrips_every_curve` | 0 | `crates/color-transforms/src/transform.rs:422` | - |  |
| `pq_and_hlg_reference_white` | 0 | `crates/color-transforms/src/transform.rs:442` | - |  |
| `eetf_properties` | 0 | `crates/color-transforms/src/transform.rs:465` | - |  |
| `tone_map_preserves_hue_and_maps_peak` | 0 | `crates/color-transforms/src/transform.rs:483` | - |  |
| `gamut_compression` | 0 | `crates/color-transforms/src/transform.rs:495` | - |  |
| `log_sources_land_sensibly_in_rec709` | 0 | `crates/color-transforms/src/transform.rs:510` | - |  |
| `sdr_in_hdr_keeps_values_and_display_tone_maps` | 0 | `crates/color-transforms/src/transform.rs:532` | - |  |
