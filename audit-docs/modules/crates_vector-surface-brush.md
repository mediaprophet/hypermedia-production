# `crates/vector-surface-brush`

> **GENERATED — do not edit.** Regenerate with `audit docs`.
>
> **Agent verification protocol:** before implementing, renaming, or claiming
> a function/module does not exist, grep `FUNCTIONS.md` (and the relevant
> `modules/*.md`) for the name or related terms. If it appears here, it exists
> at the listed `path:line` — read the source before writing anything new.
> Absence from this index means absence from the codebase as of the
> generation timestamp, not a guess.


_Categorical surface brush procedural engines: calligraphic, scatter, art spine warp,
pattern, and bristle brushes._

| function | arity | location | domains | doc |
|---|---|---|---|---|
| `impl Default for ArtScale::default` | 0 | `crates/vector-surface-brush/src/art.rs:32` | - |  |
| `impl Default for ArtBrush::default` | 0 | `crates/vector-surface-brush/src/art.rs:50` | - |  |
| `default_arrow_art` | 0 | `crates/vector-surface-brush/src/art.rs:62` | - |  |
| `impl ArtBrush::expand` | 3 | `crates/vector-surface-brush/src/art.rs:79` | - |  |
| `impl ArtBrush::orient_art` | 1 | `crates/vector-surface-brush/src/art.rs:138` | 2d |  |
| `warp_path_geometry` | 2 | `crates/vector-surface-brush/src/art.rs:157` | - |  |
| `art_brush_warps_along_curve` | 0 | `crates/vector-surface-brush/src/art.rs:198` | - |  |
| `impl Default for BristleBrush::default` | 0 | `crates/vector-surface-brush/src/bristle.rs:54` | - |  |
| `impl BristleBrush::expand` | 4 | `crates/vector-surface-brush/src/bristle.rs:68` | - |  |
| `offset_track` | 4 | `crates/vector-surface-brush/src/bristle.rs:123` | - |  |
| `bristle_bundles` | 0 | `crates/vector-surface-brush/src/bristle.rs:157` | - |  |
| `impl Default for CalligraphicBrush::default` | 0 | `crates/vector-surface-brush/src/calligraphic.rs:40` | - |  |
| `impl CalligraphicBrush::modes` | 1 | `crates/vector-surface-brush/src/calligraphic.rs:54` | - |  |
| `impl CalligraphicBrush::uses_pressure` | 1 | `crates/vector-surface-brush/src/calligraphic.rs:66` | - |  |
| `impl CalligraphicBrush::expand` | 5 | `crates/vector-surface-brush/src/calligraphic.rs:70` | - |  |
| `sample_pressure` | 2 | `crates/vector-surface-brush/src/calligraphic.rs:101` | - |  |
| `randomized` | 2 | `crates/vector-surface-brush/src/calligraphic.rs:127` | - |  |
| `pressured` | 3 | `crates/vector-surface-brush/src/calligraphic.rs:151` | - |  |
| `tolerance` | 1 | `crates/vector-surface-brush/src/calligraphic.rs:175` | - |  |
| `impl Nib::new` | 3 | `crates/vector-surface-brush/src/calligraphic.rs:189` | - |  |
| `impl Nib::support` | 2 | `crates/vector-surface-brush/src/calligraphic.rs:202` | 2d |  |
| `rot` | 2 | `crates/vector-surface-brush/src/calligraphic.rs:211` | 2d |  |
| `samples_along` | 2 | `crates/vector-surface-brush/src/calligraphic.rs:215` | 2d |  |
| `sweep` | 3 | `crates/vector-surface-brush/src/calligraphic.rs:250` | - |  |
| `nib_support_axes` | 0 | `crates/vector-surface-brush/src/calligraphic.rs:285` | - |  |
| `calligraphic_sweep` | 0 | `crates/vector-surface-brush/src/calligraphic.rs:294` | - |  |
| `impl Default for BrushInputSample::default` | 0 | `crates/vector-surface-brush/src/lib.rs:35` | - |  |
| `expand_brush_stroke` | 4 | `crates/vector-surface-brush/src/lib.rs:67` | - | Expands any procedural brush stroke into vector geometric pieces. |
| `test_line` | 0 | `crates/vector-surface-brush/src/lib.rs:130` | - |  |
| `expand_all_five_brush_types` | 0 | `crates/vector-surface-brush/src/lib.rs:138` | - |  |
| `impl Default for PatternBrush::default` | 0 | `crates/vector-surface-brush/src/pattern.rs:39` | - |  |
| `default_stitch_tile` | 0 | `crates/vector-surface-brush/src/pattern.rs:55` | - |  |
| `impl PatternBrush::expand` | 3 | `crates/vector-surface-brush/src/pattern.rs:60` | - |  |
| `pattern_brush_repeats` | 0 | `crates/vector-surface-brush/src/pattern.rs:132` | - |  |
| `impl Default for ScatterBrush::default` | 0 | `crates/vector-surface-brush/src/scatter.rs:26` | - |  |
| `default_dot_art` | 0 | `crates/vector-surface-brush/src/scatter.rs:39` | - |  |
| `impl ScatterBrush::modes` | 1 | `crates/vector-surface-brush/src/scatter.rs:51` | - |  |
| `impl ScatterBrush::expand` | 5 | `crates/vector-surface-brush/src/scatter.rs:63` | - |  |
| `impl ScatterBrush::eval_params` | 3 | `crates/vector-surface-brush/src/scatter.rs:113` | - |  |
| `sample_pressure` | 2 | `crates/vector-surface-brush/src/scatter.rs:129` | - |  |
| `scatter_stamps` | 0 | `crates/vector-surface-brush/src/scatter.rs:160` | - |  |
| `unit` | 1 | `crates/vector-surface-brush/src/track.rs:23` | 2d |  |
| `normal` | 1 | `crates/vector-surface-brush/src/track.rs:33` | 3d, 2d | Left-hand normal in y-down document space (for a path running +x it points +y). |
| `impl Track::new` | 2 | `crates/vector-surface-brush/src/track.rs:38` | - |  |
| `impl Track::len` | 1 | `crates/vector-surface-brush/src/track.rs:95` | - |  |
| `impl Track::is_empty` | 1 | `crates/vector-surface-brush/src/track.rs:99` | - |  |
| `impl Track::segments` | 1 | `crates/vector-surface-brush/src/track.rs:103` | - |  |
| `impl Track::in_out` | 2 | `crates/vector-surface-brush/src/track.rs:108` | 3d, 2d | Incoming and outgoing unit directions at vertex `i`. |
| `impl Track::corner_positions` | 1 | `crates/vector-surface-brush/src/track.rs:128` | - | Arc-length positions of the corner vertices. |
| `impl Track::frame` | 2 | `crates/vector-surface-brush/src/track.rs:141` | 2d | Point and unit tangent at arc length `s`. |
| `impl Track::map` | 3 | `crates/vector-surface-brush/src/track.rs:185` | 3d | The point at arc length `s`, offset `d` along the left normal. |
| `tracks` | 2 | `crates/vector-surface-brush/src/track.rs:192` | - | Flatten `bp` into tracks (one per subpath) with `tol` accuracy. |
| `impl Rng::new` | 1 | `crates/vector-surface-brush/src/track.rs:222` | - |  |
| `impl Rng::next_u64` | 1 | `crates/vector-surface-brush/src/track.rs:225` | - |  |
| `impl Rng::unit` | 1 | `crates/vector-surface-brush/src/track.rs:233` | - | Uniform in [0, 1). |
| `impl Rng::range` | 3 | `crates/vector-surface-brush/src/track.rs:237` | - | Uniform in [a, b]. |
| `seed_of` | 2 | `crates/vector-surface-brush/src/track.rs:248` | - | A stable seed for a path (FNV-1a over its coordinates' bits, quantised to 1/64 pt). |
| `straight_track_frames` | 0 | `crates/vector-surface-brush/src/track.rs:277` | - |  |
