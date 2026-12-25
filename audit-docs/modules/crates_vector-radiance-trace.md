# `crates/vector-radiance-trace`

> **GENERATED — do not edit.** Regenerate with `audit docs`.
>
> **Agent verification protocol:** before implementing, renaming, or claiming
> a function/module does not exist, grep `FUNCTIONS.md` (and the relevant
> `modules/*.md`) for the name or related terms. If it appears here, it exists
> at the listed `path:line` — read the source before writing anything new.
> Absence from this index means absence from the codebase as of the
> generation timestamp, not a guess.


_Vector Radiance Trace: raster -> vector image tracing.

A clean-room image tracer:
1. **Quantise**: Black and White threshold, Grayscale k-means, or Color median-cut/k-means.
2. **Denoise**: 4-connected component filtering and pinhole closing.
3. **Follow boundaries**: pixel-crack contour walking into closed loops.
4. **Polygon**: Douglas-Peucker reduction removing staircases.
5. **Bézier fit**: Philip J. Schneider least-squares cubic Bézier fitting with corner preservation.
6. **Centerline**: Zhang-Suen morphological thinning and skeleton graph extraction for stroked paths._

| function | arity | location | domains | doc |
|---|---|---|---|---|
| `lines` | 6 | `crates/vector-radiance-trace/src/centerline.rs:25` | - | The lines of colour `label` in `labels` (`w` x `h`, row-major) no wider than `max_width` |
| `neighbours` | 3 | `crates/vector-radiance-trace/src/centerline.rs:73` | - |  |
| `distance` | 3 | `crates/vector-radiance-trace/src/centerline.rs:92` | - |  |
| `impl Grid::ring` | 2 | `crates/vector-radiance-trace/src/centerline.rs:152` | - |  |
| `impl Grid::interior` | 1 | `crates/vector-radiance-trace/src/centerline.rs:166` | - |  |
| `impl Grid::neighbours` | 2 | `crates/vector-radiance-trace/src/centerline.rs:170` | - |  |
| `impl Grid::degree` | 2 | `crates/vector-radiance-trace/src/centerline.rs:185` | - |  |
| `impl Grid::centre` | 2 | `crates/vector-radiance-trace/src/centerline.rs:188` | - |  |
| `thin` | 1 | `crates/vector-radiance-trace/src/centerline.rs:196` | - |  |
| `impl Run::length` | 1 | `crates/vector-radiance-trace/src/centerline.rs:265` | - |  |
| `trace_line` | 4 | `crates/vector-radiance-trace/src/centerline.rs:281` | - |  |
| `prune` | 3 | `crates/vector-radiance-trace/src/centerline.rs:410` | - |  |
| `join` | 2 | `crates/vector-radiance-trace/src/centerline.rs:434` | - |  |
| `right_of` | 1 | `crates/vector-radiance-trace/src/contour.rs:32` | - |  |
| `step` | 1 | `crates/vector-radiance-trace/src/contour.rs:41` | - |  |
| `label` | 3 | `crates/vector-radiance-trace/src/contour.rs:51` | 2d | 4-connected component labels (`u32::MAX` outside) and per-component pixel counts. |
| `trace_mask` | 3 | `crates/vector-radiance-trace/src/contour.rs:91` | - | Trace every component of `mask` (row-major, `w x h`). |
| `seg_dist` | 3 | `crates/vector-radiance-trace/src/fit.rs:19` | - |  |
| `rdp_slice` | 5 | `crates/vector-radiance-trace/src/fit.rs:30` | - | Douglas-Peucker on `pts[a..=b]`, marking kept indices. |
| `polygon` | 2 | `crates/vector-radiance-trace/src/fit.rs:53` | computational geometry, 2d | The polygon approximating a closed loop of pixel-corner vertices within `tol`. |
| `dejag` | 1 | `crates/vector-radiance-trace/src/fit.rs:92` | 2d | Replace pixel-staircase jogs by their midpoints. |
| `fit_loop` | 2 | `crates/vector-radiance-trace/src/fit.rs:125` | 2d | Fit one loop into a closed Bézier subpath (pixel coordinates). |
| `fit_polyline` | 3 | `crates/vector-radiance-trace/src/fit.rs:150` | - | Fit a centre line through `pts` into a Bézier subpath. |
| `snap_to_lines` | 2 | `crates/vector-radiance-trace/src/fit.rs:202` | - | Retract the handles of curves that stay within `tol` of their chord. |
| `impl Default for SimplifyOptions::default` | 0 | `crates/vector-radiance-trace/src/fit.rs:235` | - |  |
| `impl Seg::line` | 2 | `crates/vector-radiance-trace/src/fit.rs:251` | - |  |
| `segs_to_subpath` | 2 | `crates/vector-radiance-trace/src/fit.rs:259` | - |  |
| `turn_deg` | 2 | `crates/vector-radiance-trace/src/fit.rs:289` | - |  |
| `no_worse` | 2 | `crates/vector-radiance-trace/src/fit.rs:294` | - |  |
| `subpath_segs` | 1 | `crates/vector-radiance-trace/src/fit.rs:302` | - |  |
| `simplify_with` | 2 | `crates/vector-radiance-trace/src/fit.rs:311` | - |  |
| `rdp_points` | 2 | `crates/vector-radiance-trace/src/fit.rs:378` | - |  |
| `unit` | 1 | `crates/vector-radiance-trace/src/fit.rs:420` | 2d |  |
| `start_tangent` | 1 | `crates/vector-radiance-trace/src/fit.rs:429` | 2d |  |
| `end_tangent` | 1 | `crates/vector-radiance-trace/src/fit.rs:436` | 2d |  |
| `fit_cubics` | 4 | `crates/vector-radiance-trace/src/fit.rs:443` | 2d |  |
| `dedup` | 1 | `crates/vector-radiance-trace/src/fit.rs:453` | - |  |
| `fit_rec` | 6 | `crates/vector-radiance-trace/src/fit.rs:463` | 2d |  |
| `fit_single` | 3 | `crates/vector-radiance-trace/src/fit.rs:486` | 2d |  |
| `fit_single_from` | 4 | `crates/vector-radiance-trace/src/fit.rs:490` | 2d |  |
| `chord_params` | 1 | `crates/vector-radiance-trace/src/fit.rs:515` | - |  |
| `bern` | 1 | `crates/vector-radiance-trace/src/fit.rs:531` | - |  |
| `generate` | 4 | `crates/vector-radiance-trace/src/fit.rs:536` | 2d |  |
| `max_error` | 3 | `crates/vector-radiance-trace/src/fit.rs:571` | - |  |
| `newton` | 3 | `crates/vector-radiance-trace/src/fit.rs:584` | - |  |
| `is_straight` | 2 | `crates/vector-radiance-trace/src/fit.rs:603` | - |  |
| `sample` | 4 | `crates/vector-radiance-trace/src/fit.rs:617` | - |  |
| `impl Raster::new` | 3 | `crates/vector-radiance-trace/src/lib.rs:56` | - |  |
| `impl Raster::from_fn` | 3 | `crates/vector-radiance-trace/src/lib.rs:69` | - |  |
| `impl Raster::pixel` | 3 | `crates/vector-radiance-trace/src/lib.rs:83` | 2d |  |
| `impl Default for TraceParams::default` | 0 | `crates/vector-radiance-trace/src/lib.rs:158` | - |  |
| `impl TraceParams::polygon_tolerance` | 1 | `crates/vector-radiance-trace/src/lib.rs:182` | computational geometry |  |
| `impl TraceParams::fit_tolerance` | 1 | `crates/vector-radiance-trace/src/lib.rs:187` | - |  |
| `impl TraceParams::corner_angle` | 1 | `crates/vector-radiance-trace/src/lib.rs:192` | - |  |
| `impl TracePreset::to_options` | 1 | `crates/vector-radiance-trace/src/lib.rs:216` | - |  |
| `preset` | 1 | `crates/vector-radiance-trace/src/lib.rs:249` | - |  |
| `presets` | 0 | `crates/vector-radiance-trace/src/lib.rs:300` | - |  |
| `impl TraceResult::anchor_count` | 1 | `crates/vector-radiance-trace/src/lib.rs:324` | - |  |
| `is_white` | 1 | `crates/vector-radiance-trace/src/lib.rs:329` | - |  |
| `trace_rgba` | 4 | `crates/vector-radiance-trace/src/lib.rs:334` | - | High-level function tracing raw RGBA8 slice buffer into vector geometry. |
| `trace` | 2 | `crates/vector-radiance-trace/src/lib.rs:355` | - | Trace `img` with `params`. |
| `trace_within` | 3 | `crates/vector-radiance-trace/src/lib.rs:360` | - | Trace `img` with `params`, bounded by `max_anchors`. |
| `impl Layers<'_>::layer` | 3 | `crates/vector-radiance-trace/src/lib.rs:431` | - |  |
| `parallel_map` | 2 | `crates/vector-radiance-trace/src/lib.rs:509` | - |  |
| `parallel_map` | 2 | `crates/vector-radiance-trace/src/lib.rs:541` | - |  |
| `mosaic` | 3 | `crates/vector-radiance-trace/src/mosaic.rs:7` | - | Average colour (straight RGBA) of each of `cols` x `rows` tiles covering `img`, row by row. |
| `averages_each_tile` | 0 | `crates/vector-radiance-trace/src/mosaic.rs:50` | - |  |
| `luma` | 1 | `crates/vector-radiance-trace/src/quantize.rs:16` | - |  |
| `quantize` | 2 | `crates/vector-radiance-trace/src/quantize.rs:21` | - | Reduce `img` to a palette according to `params.mode`. |
| `compact` | 2 | `crates/vector-radiance-trace/src/quantize.rs:110` | - | Drop unused palette entries and merge duplicates. |
| `impl Bin::mean` | 1 | `crates/vector-radiance-trace/src/quantize.rs:149` | - |  |
| `key` | 3 | `crates/vector-radiance-trace/src/quantize.rs:159` | - |  |
| `nearest_1d` | 2 | `crates/vector-radiance-trace/src/quantize.rs:163` | - |  |
| `kmeans_1d` | 2 | `crates/vector-radiance-trace/src/quantize.rs:175` | - | 1-D k-means over a 256-bin histogram (Lloyd iterations, evenly spaced start). |
| `dist2` | 2 | `crates/vector-radiance-trace/src/quantize.rs:212` | - |  |
| `nearest_rgb` | 2 | `crates/vector-radiance-trace/src/quantize.rs:217` | - |  |
| `color_palette` | 2 | `crates/vector-radiance-trace/src/quantize.rs:235` | - | Color mode's palette for the histogram bins `used`, as `params.palette` asks. |
| `flat_colors` | 2 | `crates/vector-radiance-trace/src/quantize.rs:258` | - |  |
| `library_colors` | 3 | `crates/vector-radiance-trace/src/quantize.rs:288` | - |  |
| `centers` | 1 | `crates/vector-radiance-trace/src/quantize.rs:317` | - |  |
| `kmeans_rgb` | 2 | `crates/vector-radiance-trace/src/quantize.rs:321` | - |  |
| `median_cut` | 3 | `crates/vector-radiance-trace/src/quantize.rs:325` | - |  |
| `refine` | 2 | `crates/vector-radiance-trace/src/quantize.rs:398` | - |  |
| `denoise` | 4 | `crates/vector-radiance-trace/src/quantize.rs:426` | - | Merge 4-connected same-label components smaller than `min_area` pixels into their most common |
| `bw` | 0 | `crates/vector-radiance-trace/src/tests.rs:7` | - |  |
| `disc` | 4 | `crates/vector-radiance-trace/src/tests.rs:14` | - |  |
| `net_area` | 1 | `crates/vector-radiance-trace/src/tests.rs:25` | - |  |
| `black_disc_is_one_closed_path_with_disc_area` | 0 | `crates/vector-radiance-trace/src/tests.rs:30` | - |  |
| `small_disc_area_within_tolerance` | 0 | `crates/vector-radiance-trace/src/tests.rs:49` | - |  |
| `ring_has_outer_and_hole` | 0 | `crates/vector-radiance-trace/src/tests.rs:59` | - |  |
| `stripes_give_one_path_per_stripe` | 0 | `crates/vector-radiance-trace/src/tests.rs:84` | - |  |
| `two_colour_stripes_without_ignore_white_trace_both_colours` | 0 | `crates/vector-radiance-trace/src/tests.rs:102` | - |  |
| `noise_removal_drops_speckles` | 0 | `crates/vector-radiance-trace/src/tests.rs:118` | - |  |
| `noise_removal_fills_pinholes` | 0 | `crates/vector-radiance-trace/src/tests.rs:132` | - |  |
| `diagonal_pixels_stay_separate` | 0 | `crates/vector-radiance-trace/src/tests.rs:144` | - |  |
| `contour_loops_are_consistent` | 0 | `crates/vector-radiance-trace/src/tests.rs:157` | - |  |
| `color_mode_palette_size_matches_request` | 0 | `crates/vector-radiance-trace/src/tests.rs:168` | - |  |
| `test_trace_rgba_direct` | 0 | `crates/vector-radiance-trace/src/tests.rs:203` | - |  |
| `test_preset_conversion` | 0 | `crates/vector-radiance-trace/src/tests.rs:223` | - |  |
