# `crates/vector-locus-geometry`

> **GENERATED — do not edit.** Regenerate with `audit docs`.
>
> **Agent verification protocol:** before implementing, renaming, or claiming
> a function/module does not exist, grep `FUNCTIONS.md` (and the relevant
> `modules/*.md`) for the name or related terms. If it appears here, it exists
> at the listed `path:line` — read the source before writing anything new.
> Absence from this index means absence from the codebase as of the
> generation timestamp, not a guess.


_Categorical locus vector geometry kernel.

The editable path model is anchor based: a [`PathData`] is a list of [`SubPath`]s,
each a list of [`Anchor`]s with absolute in/out handle positions.

Coordinates are document points (1/72 in), y pointing down._

| function | arity | location | domains | doc |
|---|---|---|---|---|
| `impl ArcPath::new` | 1 | `crates/vector-locus-geometry/src/arc.rs:19` | - |  |
| `impl ArcPath::len` | 1 | `crates/vector-locus-geometry/src/arc.rs:37` | - | The path's length. |
| `impl ArcPath::is_empty` | 1 | `crates/vector-locus-geometry/src/arc.rs:42` | - | True if no segment has any length. |
| `impl ArcPath::is_closed` | 1 | `crates/vector-locus-geometry/src/arc.rs:46` | - |  |
| `impl ArcPath::at` | 2 | `crates/vector-locus-geometry/src/arc.rs:51` | 2d | Point and unit tangent at distance `s` along the path. |
| `impl ArcPath::nearest` | 2 | `crates/vector-locus-geometry/src/arc.rs:80` | - | The distance along the path of its point nearest `p`. |
| `impl ArcPath::fraction_at` | 2 | `crates/vector-locus-geometry/src/arc.rs:95` | - | Distance as a fraction (0..1) of the path's length. |
| `points_and_nearest_distances_along_a_path` | 0 | `crates/vector-locus-geometry/src/arc.rs:110` | - |  |
| `subpaths` | 1 | `crates/vector-locus-geometry/src/bez.rs:10` | - | Element ranges of the subpaths of `bp` (each with whether it is closed). |
| `segments` | 1 | `crates/vector-locus-geometry/src/bez.rs:35` | - | The segments of one subpath. |
| `tangent` | 2 | `crates/vector-locus-geometry/src/bez.rs:40` | 2d | Unit tangent of `s` at `t`, robust at ends where control points coincide with the end point. |
| `unit` | 1 | `crates/vector-locus-geometry/src/bez.rs:70` | 2d | `v` normalised, or +x when it has no length. |
| `kink` | 2 | `crates/vector-locus-geometry/src/bez.rs:80` | - | Do segments `a` and `b` (`b` following `a`) meet at a corner? |
| `subpaths_and_tangents` | 0 | `crates/vector-locus-geometry/src/bez.rs:89` | - |  |
| `impl Corner::of` | 3 | `crates/vector-locus-geometry/src/corners.rs:34` | - | The corner of anchor `i` of `sp`, whose index in the path is `index`; `None` when the |
| `impl Corner::cos` | 1 | `crates/vector-locus-geometry/src/corners.rs:71` | - | The cosine of the angle between the sides. |
| `impl Corner::sin` | 1 | `crates/vector-locus-geometry/src/corners.rs:76` | - | The sine of the angle between the sides. |
| `impl Corner::angle_deg` | 1 | `crates/vector-locus-geometry/src/corners.rs:81` | - | The angle between the sides, in degrees (90 at a rectangle's corners). |
| `impl Corner::setback` | 2 | `crates/vector-locus-geometry/src/corners.rs:86` | - | How far from the corner a round cut of radius `r` meets each side: r / tan(angle / 2). |
| `impl Corner::max_radius` | 1 | `crates/vector-locus-geometry/src/corners.rs:93` | - | The largest radius the corner draws: its cut then reaches halfway along the shorter side, |
| `impl Corner::fitted` | 2 | `crates/vector-locus-geometry/src/corners.rs:99` | - | The radius the corner is drawn with: `radius`, no larger than [`Corner::max_radius`], 0 when |
| `impl Corner::on_bisector` | 2 | `crates/vector-locus-geometry/src/corners.rs:105` | - | The point `k` along the bisector, measured in (u + v): the centre of a round cut of radius |
| `impl Corner::radius_change` | 2 | `crates/vector-locus-geometry/src/corners.rs:111` | 2d | How much the radius grows when the centre of the round cut moves by `d`: `d`'s part along |
| `impl Corner::cut` | 3 | `crates/vector-locus-geometry/src/corners.rs:117` | - | The two anchors replacing the corner when cut with `radius` (> 0, fitted): where the cut |
| `square_to` | 2 | `crates/vector-locus-geometry/src/corners.rs:154` | 2d | The unit direction square to unit `a`, on `b`'s side. |
| `arc_handle` | 1 | `crates/vector-locus-geometry/src/corners.rs:166` | - | The handle length, per unit of radius, of a cubic drawing a circular arc that spans an angle |
| `path_corners` | 1 | `crates/vector-locus-geometry/src/corners.rs:178` | - | The corners of `path` Live Corners can cut, in anchor order. |
| `cut_corners` | 3 | `crates/vector-locus-geometry/src/corners.rs:193` | - | `path` with each of its corners ([`path_corners`]) cut by the radius in `radii` and the kind in |
| `near` | 2 | `crates/vector-locus-geometry/src/corners.rs:249` | - |  |
| `a_star_has_ten_corners_cut_as_circles` | 0 | `crates/vector-locus-geometry/src/corners.rs:254` | - |  |
| `radii_stop_at_half_the_shorter_side_per_corner` | 0 | `crates/vector-locus-geometry/src/corners.rs:289` | - |  |
| `ends_curves_smooth_and_straight_anchors_are_no_corners` | 0 | `crates/vector-locus-geometry/src/corners.rs:311` | - |  |
| `kinds_share_their_ends` | 0 | `crates/vector-locus-geometry/src/corners.rs:369` | - |  |
| `fill_contains` | 3 | `crates/vector-locus-geometry/src/hit.rs:10` | - | Is `p` inside the filled area of `path` under `rule`? Open subpaths are implicitly closed. |
| `closed` | 1 | `crates/vector-locus-geometry/src/hit.rs:19` | - | `path` with each open subpath closed by a straight line back to its start. |
| `distance_to_outline` | 2 | `crates/vector-locus-geometry/src/hit.rs:57` | - | Distance from `p` to the nearest point on the path outline. |
| `stroke_contains` | 4 | `crates/vector-locus-geometry/src/hit.rs:65` | - | Is `p` within `tol` of the path's stroke of width `width`? |
| `intersects_rect` | 2 | `crates/vector-locus-geometry/src/hit.rs:73` | 2d | Does the path intersect (or lie inside) the rect? |
| `fill_hit` | 0 | `crates/vector-locus-geometry/src/hit.rs:104` | - |  |
| `stroke_hit` | 0 | `crates/vector-locus-geometry/src/hit.rs:119` | - |  |
| `rect_intersection` | 0 | `crates/vector-locus-geometry/src/hit.rs:126` | computational geometry, 2d |  |
| `union_opt` | 2 | `crates/vector-locus-geometry/src/lib.rs:51` | 2d | Union of two optional rects. |
| `normalize_deg` | 1 | `crates/vector-locus-geometry/src/lib.rs:60` | - | Normalize an angle in degrees to (-180, 180]. |
| `constrain_angle` | 2 | `crates/vector-locus-geometry/src/lib.rs:71` | 2d | Snap a vector to the nearest multiple of `step_deg`. |
| `constrain_angle_from` | 3 | `crates/vector-locus-geometry/src/lib.rs:76` | 2d | [`constrain_angle`] in steps counted from `base_deg`. |
| `rect_from_points` | 2 | `crates/vector-locus-geometry/src/lib.rs:87` | 2d | Rect from two corner points in any order. |
| `reference_point` | 2 | `crates/vector-locus-geometry/src/lib.rs:92` | 2d | The 9 reference points of a rect (row-major from top-left). |
| `angle_normalization` | 0 | `crates/vector-locus-geometry/src/lib.rs:103` | - |  |
| `constrain_45` | 0 | `crates/vector-locus-geometry/src/lib.rs:111` | - |  |
| `reference_points` | 0 | `crates/vector-locus-geometry/src/lib.rs:119` | - |  |
| `union_options` | 0 | `crates/vector-locus-geometry/src/lib.rs:127` | - |  |
| `type_aliases_work` | 0 | `crates/vector-locus-geometry/src/lib.rs:139` | - |  |
| `is_corner` | 1 | `crates/vector-locus-geometry/src/path.rs:53` | - |  |
| `impl From<AnchorRepr> for Anchor::from` | 1 | `crates/vector-locus-geometry/src/path.rs:58` | - |  |
| `impl From<Anchor> for AnchorRepr::from` | 1 | `crates/vector-locus-geometry/src/path.rs:70` | - |  |
| `impl Serialize for WirePoint::serialize` | 2 | `crates/vector-locus-geometry/src/path.rs:84` | - |  |
| `impl Deserialize<'de> for WirePoint::deserialize` | 1 | `crates/vector-locus-geometry/src/path.rs:90` | - |  |
| `impl serde::de::Visitor<'de> for V::expecting` | 2 | `crates/vector-locus-geometry/src/path.rs:94` | - |  |
| `impl serde::de::Visitor<'de> for V::visit_seq` | 2 | `crates/vector-locus-geometry/src/path.rs:97` | - |  |
| `impl serde::de::Visitor<'de> for V::visit_map` | 2 | `crates/vector-locus-geometry/src/path.rs:109` | - |  |
| `impl Anchor::corner` | 1 | `crates/vector-locus-geometry/src/path.rs:135` | - | A corner anchor without handles. |
| `impl Anchor::smooth` | 2 | `crates/vector-locus-geometry/src/path.rs:144` | - | A smooth anchor with a symmetric out handle `out` (the in handle is mirrored). |
| `impl Anchor::with_handles` | 3 | `crates/vector-locus-geometry/src/path.rs:152` | - |  |
| `impl Anchor::has_in` | 1 | `crates/vector-locus-geometry/src/path.rs:166` | - |  |
| `impl Anchor::has_out` | 1 | `crates/vector-locus-geometry/src/path.rs:169` | - |  |
| `impl Anchor::transform` | 2 | `crates/vector-locus-geometry/src/path.rs:172` | - |  |
| `impl Anchor::translate` | 2 | `crates/vector-locus-geometry/src/path.rs:180` | 2d |  |
| `impl Anchor::set_handle` | 4 | `crates/vector-locus-geometry/src/path.rs:187` | - | Place the end of the outgoing (`out`) or incoming handle at `pos`. `independent` makes the |
| `impl Anchor::reversed` | 1 | `crates/vector-locus-geometry/src/path.rs:209` | - | Swap handles (used when reversing path direction). |
| `impl Anchor::retract` | 1 | `crates/vector-locus-geometry/src/path.rs:218` | - | Remove both handles (convert to a sharp corner). |
| `is_collinear` | 3 | `crates/vector-locus-geometry/src/path.rs:225` | - |  |
| `impl SubPath::new` | 2 | `crates/vector-locus-geometry/src/path.rs:241` | - |  |
| `impl SubPath::polyline` | 2 | `crates/vector-locus-geometry/src/path.rs:245` | - | Polyline from points. |
| `impl SubPath::segment_count` | 1 | `crates/vector-locus-geometry/src/path.rs:252` | - | Number of segments (a closed path has one more, back to the start). |
| `impl SubPath::segment` | 2 | `crates/vector-locus-geometry/src/path.rs:263` | - | Segment `i` as a cubic (lines are cubics with handles on the anchors). |
| `impl SubPath::segment_is_line` | 2 | `crates/vector-locus-geometry/src/path.rs:270` | - | True if segment `i` is a straight line. |
| `impl SubPath::to_bezpath_into` | 2 | `crates/vector-locus-geometry/src/path.rs:276` | - |  |
| `impl SubPath::reverse` | 1 | `crates/vector-locus-geometry/src/path.rs:293` | - |  |
| `impl SubPath::signed_area` | 1 | `crates/vector-locus-geometry/src/path.rs:301` | - | Signed area, closing an open subpath with a line: positive when it runs clockwise on |
| `impl SubPath::insert_anchor` | 3 | `crates/vector-locus-geometry/src/path.rs:312` | - | Split segment `seg` at parameter `t`, inserting a new anchor. Returns the new anchor index. |
| `impl SubPath::smooth_anchor` | 2 | `crates/vector-locus-geometry/src/path.rs:337` | - | Make anchor `i` smooth: handles in line with its neighbours (its one neighbour at an open |
| `impl SubPath::cut_at` | 2 | `crates/vector-locus-geometry/src/path.rs:377` | - | Cut at the anchors `at`: each becomes the end of one open piece and the start of the next, |
| `impl SubPath::area` | 1 | `crates/vector-locus-geometry/src/path.rs:430` | - | Signed area via the shoelace formula on the Bézier path (positive = clockwise in y-down). |
| `impl PathData::new` | 1 | `crates/vector-locus-geometry/src/path.rs:444` | - |  |
| `impl PathData::single` | 1 | `crates/vector-locus-geometry/src/path.rs:447` | - |  |
| `impl PathData::is_empty` | 1 | `crates/vector-locus-geometry/src/path.rs:450` | - |  |
| `impl PathData::anchor_count` | 1 | `crates/vector-locus-geometry/src/path.rs:453` | - |  |
| `impl PathData::to_bezpath` | 1 | `crates/vector-locus-geometry/src/path.rs:456` | - |  |
| `impl PathData::from_bezpath` | 1 | `crates/vector-locus-geometry/src/path.rs:464` | - | Convert a kurbo path to anchors. Quadratics are elevated to cubics. |
| `impl PathData::bounds` | 1 | `crates/vector-locus-geometry/src/path.rs:534` | 2d | Tight geometric bounds (curve extrema, not control points). |
| `impl PathData::control_bounds` | 1 | `crates/vector-locus-geometry/src/path.rs:547` | 2d | Bounds including control handles (used for quick culling). |
| `impl PathData::transform` | 2 | `crates/vector-locus-geometry/src/path.rs:556` | - |  |
| `impl PathData::transformed` | 2 | `crates/vector-locus-geometry/src/path.rs:563` | - |  |
| `impl PathData::is_closed` | 1 | `crates/vector-locus-geometry/src/path.rs:568` | - |  |
| `impl PathData::nearest` | 2 | `crates/vector-locus-geometry/src/path.rs:572` | - | Nearest point on any segment: (subpath, segment, t, point, distance). |
| `impl PathData::anchors` | 1 | `crates/vector-locus-geometry/src/path.rs:588` | - | Iterate (subpath index, anchor index, anchor). |
| `impl PathData::anchor_mut` | 3 | `crates/vector-locus-geometry/src/path.rs:594` | - |  |
| `impl PathData::reverse` | 1 | `crates/vector-locus-geometry/src/path.rs:597` | - |  |
| `impl PathData::length` | 1 | `crates/vector-locus-geometry/src/path.rs:603` | - | Total length of all segments. |
| `push_curve` | 5 | `crates/vector-locus-geometry/src/path.rs:611` | - |  |
| `square` | 0 | `crates/vector-locus-geometry/src/path.rs:631` | - |  |
| `anchors_serialize_compactly_and_read_v1_maps` | 0 | `crates/vector-locus-geometry/src/path.rs:644` | - |  |
| `square_bounds_and_area` | 0 | `crates/vector-locus-geometry/src/path.rs:665` | - |  |
| `bezpath_roundtrip_polyline` | 0 | `crates/vector-locus-geometry/src/path.rs:673` | - |  |
| `bezpath_roundtrip_curves` | 0 | `crates/vector-locus-geometry/src/path.rs:684` | - |  |
| `insert_anchor_on_line_keeps_shape` | 0 | `crates/vector-locus-geometry/src/path.rs:701` | - |  |
| `insert_anchor_on_curve_keeps_shape` | 0 | `crates/vector-locus-geometry/src/path.rs:712` | - |  |
| `nearest_on_edge` | 0 | `crates/vector-locus-geometry/src/path.rs:721` | graph |  |
| `reverse_flips_area_sign` | 0 | `crates/vector-locus-geometry/src/path.rs:730` | - |  |
| `transform_moves_bounds` | 0 | `crates/vector-locus-geometry/src/path.rs:738` | - |  |
| `smooth_detection` | 0 | `crates/vector-locus-geometry/src/path.rs:744` | - |  |
| `length_of_square` | 0 | `crates/vector-locus-geometry/src/path.rs:760` | - |  |
| `serde_roundtrip` | 0 | `crates/vector-locus-geometry/src/path.rs:765` | - |  |
| `impl Plane::parse` | 1 | `crates/vector-locus-geometry/src/perspective.rs:28` | - |  |
| `impl Plane::id` | 1 | `crates/vector-locus-geometry/src/perspective.rs:38` | - |  |
| `two` | 0 | `crates/vector-locus-geometry/src/perspective.rs:56` | - |  |
| `yes` | 0 | `crates/vector-locus-geometry/src/perspective.rs:59` | - |  |
| `is_zero` | 1 | `crates/vector-locus-geometry/src/perspective.rs:62` | - |  |
| `impl PerspectiveGrid::preset` | 2 | `crates/vector-locus-geometry/src/perspective.rs:117` | computational geometry, 2d | Preset for `kind` (1, 2, or 3) fitted to a bounding box. |
| `impl PerspectiveGrid::offset` | 2 | `crates/vector-locus-geometry/src/perspective.rs:156` | 3d | Where `plane` is along its normal (points; 0: default position). |
| `impl PerspectiveGrid::set_offset` | 3 | `crates/vector-locus-geometry/src/perspective.rs:166` | 3d | Move `plane` to `offset` along its normal. |
| `impl PerspectiveGrid::validate` | 1 | `crates/vector-locus-geometry/src/perspective.rs:175` | - |  |
| `impl PerspectiveGrid::foreshortening` | 1 | `crates/vector-locus-geometry/src/perspective.rs:214` | - | Foreshortening ratios along receding axes: left, right, vertical. |
| `impl PerspectiveGrid::axis_col` | 2 | `crates/vector-locus-geometry/src/perspective.rs:223` | - | The image of `axis`'s point at infinity. |
| `impl PerspectiveGrid::axes` | 2 | `crates/vector-locus-geometry/src/perspective.rs:235` | 3d | A plane's axes: `[u, v, normal]`. |
| `impl PerspectiveGrid::homography` | 2 | `crates/vector-locus-geometry/src/perspective.rs:247` | - | The homography of `plane` at its current offset. |
| `impl PerspectiveGrid::homography_at` | 3 | `crates/vector-locus-geometry/src/perspective.rs:252` | 3d | The homography of the plane parallel to `plane` that lies `depth` points along its normal. |
| `impl PerspectiveGrid::frame_homography` | 4 | `crates/vector-locus-geometry/src/perspective.rs:258` | - | The plane spanned by axes `u` and `v` through the point `at.1` along axis `at.0`. |
| `impl PerspectiveGrid::to_page` | 3 | `crates/vector-locus-geometry/src/perspective.rs:277` | - | Project a 2D point on `plane` (in plane coordinates, points) to page coordinates. |
| `impl PerspectiveGrid::from_page` | 3 | `crates/vector-locus-geometry/src/perspective.rs:282` | - | Map a page coordinate point to plane coordinates. |
| `perspective_grid_preset_and_projections` | 0 | `crates/vector-locus-geometry/src/perspective.rs:292` | - |  |
| `plane_offsets` | 0 | `crates/vector-locus-geometry/src/perspective.rs:320` | - |  |
| `impl Homography::from_cols` | 3 | `crates/vector-locus-geometry/src/projective.rs:13` | - | From the images of (1,0,0), (0,1,0) and (0,0,1). |
| `impl Homography::from_affine` | 1 | `crates/vector-locus-geometry/src/projective.rs:22` | - | The affine map `a` as a homography. |
| `impl Homography::from_array` | 1 | `crates/vector-locus-geometry/src/projective.rs:28` | - | From nine row-major numbers; `None` unless all are finite and the map is invertible. |
| `impl Homography::to_array` | 1 | `crates/vector-locus-geometry/src/projective.rs:37` | - | The nine row-major numbers. |
| `impl Homography::apply` | 2 | `crates/vector-locus-geometry/src/projective.rs:45` | - | Map a point; `None` when it lands on or beyond the horizon (w ≤ 0). |
| `impl Homography::det` | 1 | `crates/vector-locus-geometry/src/projective.rs:56` | - |  |
| `impl Homography::inverse` | 1 | `crates/vector-locus-geometry/src/projective.rs:64` | - | Inverse. |
| `impl Homography::then_after` | 2 | `crates/vector-locus-geometry/src/projective.rs:88` | - | `self ∘ other`: `other` first. |
| `impl Homography::conjugated` | 2 | `crates/vector-locus-geometry/src/projective.rs:100` | - | `self` seen through `a`: the map `a ∘ self ∘ a⁻¹`. |
| `impl Homography::affine_at` | 2 | `crates/vector-locus-geometry/src/projective.rs:112` | - | The affine map that matches `self` to first order at `p` (its derivative there). |
| `impl Homography::map_rect_bbox` | 2 | `crates/vector-locus-geometry/src/projective.rs:122` | computational geometry, 2d | The bounding box of the image of `r`. |
| `h` | 0 | `crates/vector-locus-geometry/src/projective.rs:142` | - |  |
| `compose_invert_and_round_trip` | 0 | `crates/vector-locus-geometry/src/projective.rs:147` | - |  |
| `affine_and_conjugation` | 0 | `crates/vector-locus-geometry/src/projective.rs:164` | - |  |
| `affine_at_is_the_derivative` | 0 | `crates/vector-locus-geometry/src/projective.rs:174` | - |  |
| `rect_bbox_is_the_corners_box` | 0 | `crates/vector-locus-geometry/src/projective.rs:186` | 2d |  |
| `bbox` | 1 | `crates/vector-locus-geometry/src/recognize.rs:33` | 2d |  |
| `path_len` | 1 | `crates/vector-locus-geometry/src/recognize.rs:40` | - |  |
| `dist_to_segment` | 3 | `crates/vector-locus-geometry/src/recognize.rs:44` | - |  |
| `simplify` | 2 | `crates/vector-locus-geometry/src/recognize.rs:55` | - | Douglas–Peucker simplification with bounded stack use. |
| `simplify_freehand` | 2 | `crates/vector-locus-geometry/src/recognize.rs:107` | - | Alias for [`simplify`] for freehand strokes. |
| `resample` | 2 | `crates/vector-locus-geometry/src/recognize.rs:112` | - | Sample by distance. |
| `closed_corners` | 2 | `crates/vector-locus-geometry/src/recognize.rs:137` | - |  |
| `area` | 1 | `crates/vector-locus-geometry/src/recognize.rs:185` | - |  |
| `is_rectangle` | 3 | `crates/vector-locus-geometry/src/recognize.rs:197` | - |  |
| `right_angles` | 2 | `crates/vector-locus-geometry/src/recognize.rs:204` | - |  |
| `polygon_rotation` | 2 | `crates/vector-locus-geometry/src/recognize.rs:219` | computational geometry |  |
| `rectangle_rotation` | 1 | `crates/vector-locus-geometry/src/recognize.rs:252` | - |  |
| `ellipse_rotation` | 1 | `crates/vector-locus-geometry/src/recognize.rs:266` | - |  |
| `oriented_bounds` | 2 | `crates/vector-locus-geometry/src/recognize.rs:288` | 2d |  |
| `reversals` | 2 | `crates/vector-locus-geometry/src/recognize.rs:306` | - |  |
| `recognize` | 1 | `crates/vector-locus-geometry/src/recognize.rs:317` | - | Recognise a freehand stroke. |
| `recognize_shape` | 1 | `crates/vector-locus-geometry/src/recognize.rs:417` | - | Alias for [`recognize`]. |
| `is_polygonal` | 4 | `crates/vector-locus-geometry/src/recognize.rs:421` | - |  |
| `wobbly` | 3 | `crates/vector-locus-geometry/src/recognize.rs:443` | - |  |
| `circle` | 4 | `crates/vector-locus-geometry/src/recognize.rs:458` | - |  |
| `rough_rectangle_and_square` | 0 | `crates/vector-locus-geometry/src/recognize.rs:468` | - |  |
| `ellipse_circle_triangle_hexagon_line` | 0 | `crates/vector-locus-geometry/src/recognize.rs:500` | - |  |
| `scribble_and_noise` | 0 | `crates/vector-locus-geometry/src/recognize.rs:526` | - |  |
| `simplify_freehand_test` | 0 | `crates/vector-locus-geometry/src/recognize.rs:535` | - |  |
| `rectangle` | 1 | `crates/vector-locus-geometry/src/shapes.rs:14` | 2d | Rectangle with 4 corner anchors, clockwise from the top-left. |
| `rounded_rectangle` | 2 | `crates/vector-locus-geometry/src/shapes.rs:28` | 2d | Rounded rectangle (8 anchors). The radius is clamped to half the shorter side. |
| `impl CornerKind::next` | 1 | `crates/vector-locus-geometry/src/shapes.rs:53` | - | The kind after this one (cycling through them). |
| `max_corner_radius` | 2 | `crates/vector-locus-geometry/src/shapes.rs:63` | - | The largest corner radius a `w` × `h` rectangle draws: half its shorter side. |
| `fitted_corner_radius` | 3 | `crates/vector-locus-geometry/src/shapes.rs:68` | - | The radius a corner of a `w` × `h` rectangle is drawn with. |
| `rectangle_with_corners` | 3 | `crates/vector-locus-geometry/src/shapes.rs:74` | 2d | Rectangle whose corners (top-left, top-right, bottom-right, bottom-left, y down) each have |
| `ellipse` | 1 | `crates/vector-locus-geometry/src/shapes.rs:79` | 2d | Ellipse inscribed in `r` with 4 smooth anchors (left, top, right, bottom). |
| `ellipse_pie` | 3 | `crates/vector-locus-geometry/src/shapes.rs:103` | 2d | The ellipse inscribed in `r` cut as a pie: from `start` to `end` degrees, measured |
| `polygon` | 4 | `crates/vector-locus-geometry/src/shapes.rs:152` | computational geometry, 3d | Regular polygon with `sides` (≥ 3), first vertex straight up from the centre. |
| `star` | 5 | `crates/vector-locus-geometry/src/shapes.rs:165` | - | Star with `points` tips (≥ 2), outer radius `r1`, inner radius `r2`, first tip up. |
| `straight_star_inner_radius` | 2 | `crates/vector-locus-geometry/src/shapes.rs:179` | - | Inner radius of a "straight-armed" star (shoulders aligned). |
| `line` | 2 | `crates/vector-locus-geometry/src/shapes.rs:185` | - | Open straight line. |
| `arc` | 4 | `crates/vector-locus-geometry/src/shapes.rs:190` | - | Quarter-ellipse arc from `a` to `b`. |
| `spiral` | 5 | `crates/vector-locus-geometry/src/shapes.rs:217` | - | Archimedean-style spiral (decay-based, `segments` quarter turns). |
| `rectangular_grid` | 4 | `crates/vector-locus-geometry/src/shapes.rs:250` | 2d | Rectangular grid as separate open lines (plus an optional frame rectangle). |
| `polar_grid` | 3 | `crates/vector-locus-geometry/src/shapes.rs:268` | 2d | Polar grid: concentric ellipses plus radial dividers. |
| `corner_sources` | 2 | `crates/vector-locus-geometry/src/shapes.rs:296` | 2d |  |
| `a_pie_is_its_arc_closed_through_the_centre` | 0 | `crates/vector-locus-geometry/src/shapes.rs:303` | - |  |
| `rect_is_4_corners_clockwise` | 0 | `crates/vector-locus-geometry/src/shapes.rs:330` | 2d |  |
| `rect_normalizes_negative` | 0 | `crates/vector-locus-geometry/src/shapes.rs:338` | 2d |  |
| `ellipse_bounds_and_area` | 0 | `crates/vector-locus-geometry/src/shapes.rs:344` | - |  |
| `rounded_rect_clamps` | 0 | `crates/vector-locus-geometry/src/shapes.rs:353` | 2d |  |
| `each_corner_takes_its_own_radius_and_kind` | 0 | `crates/vector-locus-geometry/src/shapes.rs:364` | - |  |
| `polygon_first_vertex_up` | 0 | `crates/vector-locus-geometry/src/shapes.rs:395` | computational geometry, 3d |  |
| `star_alternates_radii` | 0 | `crates/vector-locus-geometry/src/shapes.rs:403` | - |  |
| `straight_star_five_points` | 0 | `crates/vector-locus-geometry/src/shapes.rs:415` | - |  |
| `spiral_has_segments` | 0 | `crates/vector-locus-geometry/src/shapes.rs:421` | - |  |
| `grids` | 0 | `crates/vector-locus-geometry/src/shapes.rs:428` | - |  |
| `arc_open_and_closed` | 0 | `crates/vector-locus-geometry/src/shapes.rs:437` | - |  |
| `snap_to_grid` | 3 | `crates/vector-locus-geometry/src/snap.rs:6` | - | Snap a value to a grid with the given spacing and origin. |
| `snap_point_to_grid` | 2 | `crates/vector-locus-geometry/src/snap.rs:14` | - | Snap a 2D point to an orthogonal grid with uniform spacing. |
| `closest` | 3 | `crates/vector-locus-geometry/src/snap.rs:29` | - | Find the closest target within `tol` to `v`. Returns `(target, delta)`. |
| `snap_point` | 3 | `crates/vector-locus-geometry/src/snap.rs:39` | - | Snap a point `p` against a collection of candidate points within tolerance `tol`. |
| `grid` | 0 | `crates/vector-locus-geometry/src/snap.rs:59` | - |  |
| `closest_target` | 0 | `crates/vector-locus-geometry/src/snap.rs:71` | - |  |
| `snap_point_candidates` | 0 | `crates/vector-locus-geometry/src/snap.rs:77` | - |  |
| `impl Unit::points` | 1 | `crates/vector-locus-geometry/src/units.rs:36` | - | Points per unit. |
| `impl Unit::suffix` | 1 | `crates/vector-locus-geometry/src/units.rs:49` | - |  |
| `impl Unit::label` | 1 | `crates/vector-locus-geometry/src/units.rs:63` | - |  |
| `impl Unit::ruler_step` | 2 | `crates/vector-locus-geometry/src/units.rs:79` | - | The rulers' label step at `zoom` (screen pixels per point), in this unit. |
| `impl Unit::snap_to_ruler_tick` | 3 | `crates/vector-locus-geometry/src/units.rs:92` | - | Snap `v` (points) to the nearest ruler tick at `zoom`. |
| `impl Unit::from_pt` | 2 | `crates/vector-locus-geometry/src/units.rs:100` | - |  |
| `impl Unit::to_pt` | 2 | `crates/vector-locus-geometry/src/units.rs:104` | - |  |
| `impl Unit::format` | 2 | `crates/vector-locus-geometry/src/units.rs:109` | - | Format a point value in this unit (e.g. `12.5 pt`). |
| `impl Unit::number` | 2 | `crates/vector-locus-geometry/src/units.rs:114` | - | Format without suffix. |
| `impl Unit::parse` | 2 | `crates/vector-locus-geometry/src/units.rs:126` | - | Parse a length string in this unit with optional arithmetic (`+ - * /`). |
| `impl Unit::key` | 1 | `crates/vector-locus-geometry/src/units.rs:131` | - | Canonical key name. |
| `impl Unit::named` | 1 | `crates/vector-locus-geometry/src/units.rs:147` | - | Find a unit by label, suffix, or key. |
| `impl Unit::readout` | 2 | `crates/vector-locus-geometry/src/units.rs:165` | - |  |
| `parse_measure` | 2 | `crates/vector-locus-geometry/src/units.rs:170` | - |  |
| `points_conversion` | 0 | `crates/vector-locus-geometry/src/units.rs:222` | - |  |
| `parse_with_units_and_arithmetic` | 0 | `crates/vector-locus-geometry/src/units.rs:230` | - |  |
| `formatting` | 0 | `crates/vector-locus-geometry/src/units.rs:240` | - |  |
| `unit_named` | 0 | `crates/vector-locus-geometry/src/units.rs:247` | - |  |
