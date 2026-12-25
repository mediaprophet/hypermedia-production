# `crates/surface-pbr-studio`

> **GENERATED — do not edit.** Regenerate with `audit docs`.
>
> **Agent verification protocol:** before implementing, renaming, or claiming
> a function/module does not exist, grep `FUNCTIONS.md` (and the relevant
> `modules/*.md`) for the name or related terms. If it appears here, it exists
> at the listed `path:line` — read the source before writing anything new.
> Absence from this index means absence from the codebase as of the
> generation timestamp, not a guess.


_surface-pbr-studio: UI-agnostic categorical PBR surface and radiance studio.

Provides zero-allocation BVH ray acceleration, multi-channel PBR layer compositing,
3D UV texture painting, ray-cast mesh map baking, OpenPBR/MaterialX 1.39 export,
and clean-room brush dynamics.

Grounded in international human rights instruments (UDHR Articles 12, 19, 27; ICESCR Article 15)
and Informatics Fiduciary duties._

| function | arity | location | domains | doc |
|---|---|---|---|---|
| `impl Default for BakeSettings::default` | 0 | `crates/surface-pbr-studio/src/bake.rs:37` | - |  |
| `impl Default for HighToLowBakeConfig::default` | 0 | `crates/surface-pbr-studio/src/bake.rs:62` | - |  |
| `mikkt_tangents_for_mesh` | 1 | `crates/surface-pbr-studio/src/bake.rs:86` | computational geometry, 3d | Derive MikkTSpace-compatible per-vertex orthogonal tangent frames `[tx, ty, tz, sign]` |
| `fallback_tangent` | 1 | `crates/surface-pbr-studio/src/bake.rs:189` | 3d |  |
| `triangle_tangent_frame` | 7 | `crates/surface-pbr-studio/src/bake.rs:195` | 3d, 2d |  |
| `project_world_normal_to_tangent_space` | 3 | `crates/surface-pbr-studio/src/bake.rs:239` | 3d |  |
| `impl SurfaceAttributes::build` | 3 | `crates/surface-pbr-studio/src/bake.rs:271` | computational geometry |  |
| `impl SurfaceAttributes::rasterize_triangle` | 15 | `crates/surface-pbr-studio/src/bake.rs:340` | 3d, 2d |  |
| `normal_gated_cage_raycast` | 6 | `crates/surface-pbr-studio/src/bake.rs:418` | computational geometry, 3d | Two-pass normal-gated bidirectional cage raycast against `high_mesh`: |
| `dilate_uv_gutter_jfa` | 3 | `crates/surface-pbr-studio/src/bake.rs:462` | computational geometry | Jump-Flood Voronoi UV gutter dilation (`dilate_uv_gutter_jfa`) filling invalid exterior texels |
| `guard_pbr_semantic_drift` | 3 | `crates/surface-pbr-studio/src/bake.rs:574` | semantics, numerics | Guard linear PBR albedo and optional glTF ORM (`R=AO, G=Roughness, B=Metallic`) against |
| `bake_map` | 4 | `crates/surface-pbr-studio/src/bake.rs:652` | computational geometry, 3d, 2d | Bake a single-mesh PBR map using BVH raycasting, MikkTSpace tangent normal projection, |
| `bake_map_high_to_low` | 6 | `crates/surface-pbr-studio/src/bake.rs:659` | computational geometry, 3d | Bake a PBR map onto `low_mesh`'s UV space using two-pass normal-gated BVH raycasting against |
| `hemisphere_sample` | 4 | `crates/surface-pbr-studio/src/bake.rs:802` | 3d |  |
| `hsv_to_rgb` | 3 | `crates/surface-pbr-studio/src/bake.rs:822` | - |  |
| `tangent_normal_bake_is_not_stub_and_rejects_thin_wall_backface_bleed` | 0 | `crates/surface-pbr-studio/src/bake.rs:843` | 3d |  |
| `jfa_gutter_dilation_and_semantic_pbr_drift_guard` | 0 | `crates/surface-pbr-studio/src/bake.rs:922` | semantics |  |
| `impl Bvh::build` | 1 | `crates/surface-pbr-studio/src/bvh.rs:29` | computational geometry | Build a BVH for a mesh. An empty mesh yields an empty tree. |
| `impl Bvh::bounds` | 1 | `crates/surface-pbr-studio/src/bvh.rs:50` | - |  |
| `impl Bvh::node_count` | 1 | `crates/surface-pbr-studio/src/bvh.rs:54` | graph |  |
| `impl Bvh::is_empty` | 1 | `crates/surface-pbr-studio/src/bvh.rs:58` | - |  |
| `impl Bvh::intersect` | 3 | `crates/surface-pbr-studio/src/bvh.rs:63` | computational geometry, 3d | Finds the closest ray-mesh intersection. |
| `safe_inverse` | 1 | `crates/surface-pbr-studio/src/bvh.rs:120` | - |  |
| `aabb_hit` | 5 | `crates/surface-pbr-studio/src/bvh.rs:129` | computational geometry, 3d |  |
| `intersect_triangle` | 3 | `crates/surface-pbr-studio/src/bvh.rs:151` | computational geometry, 3d |  |
| `triangle_bounds` | 2 | `crates/surface-pbr-studio/src/bvh.rs:191` | computational geometry |  |
| `build_range` | 6 | `crates/surface-pbr-studio/src/bvh.rs:202` | computational geometry, graph |  |
| `impl BlendMode::blend` | 3 | `crates/surface-pbr-studio/src/compose.rs:21` | - |  |
| `impl PbrLayer::new_fill` | 4 | `crates/surface-pbr-studio/src/compose.rs:58` | - |  |
| `impl PbrLayerStack::new` | 0 | `crates/surface-pbr-studio/src/compose.rs:90` | - |  |
| `impl PbrLayerStack::add_layer` | 2 | `crates/surface-pbr-studio/src/compose.rs:94` | - |  |
| `impl PbrLayerStack::composite` | 3 | `crates/surface-pbr-studio/src/compose.rs:99` | - | Evaluates the layer stack into rendered images for all present channels. |
| `test_bvh_quad_intersection` | 0 | `crates/surface-pbr-studio/src/lib.rs:40` | computational geometry |  |
| `test_bake_position_and_normal` | 0 | `crates/surface-pbr-studio/src/lib.rs:54` | 3d |  |
| `test_paint_and_polyfill` | 0 | `crates/surface-pbr-studio/src/lib.rs:77` | - |  |
| `test_layer_stack_composition` | 0 | `crates/surface-pbr-studio/src/lib.rs:107` | - |  |
| `test_materialx_export` | 0 | `crates/surface-pbr-studio/src/lib.rs:130` | - |  |
| `test_probrush_dynamics_and_stamp` | 0 | `crates/surface-pbr-studio/src/lib.rs:156` | - |  |
| `impl PbrChannel::id` | 1 | `crates/surface-pbr-studio/src/material.rs:33` | - |  |
| `impl PbrChannel::label` | 1 | `crates/surface-pbr-studio/src/material.rs:47` | - |  |
| `impl PbrChannel::default_value` | 1 | `crates/surface-pbr-studio/src/material.rs:61` | - |  |
| `impl MaterialPreset::metal` | 3 | `crates/surface-pbr-studio/src/material.rs:90` | - |  |
| `impl MaterialPreset::dielectric` | 4 | `crates/surface-pbr-studio/src/material.rs:103` | - |  |
| `impl MaterialPreset::glass` | 3 | `crates/surface-pbr-studio/src/material.rs:116` | - |  |
| `impl MaterialPreset::car_paint` | 3 | `crates/surface-pbr-studio/src/material.rs:129` | - |  |
| `impl MaterialPreset::skin` | 2 | `crates/surface-pbr-studio/src/material.rs:142` | - |  |
| `impl MaterialPreset::fabric` | 3 | `crates/surface-pbr-studio/src/material.rs:155` | - |  |
| `standard_presets` | 0 | `crates/surface-pbr-studio/src/material.rs:170` | - | Catalog of standard calibrated PBR materials. |
| `get_preset_by_name` | 1 | `crates/surface-pbr-studio/src/material.rs:190` | - |  |
| `impl Default for MaterialXOptions::default` | 0 | `crates/surface-pbr-studio/src/materialx.rs:31` | - |  |
| `safe_identifier` | 1 | `crates/surface-pbr-studio/src/materialx.rs:42` | - |  |
| `escape_xml` | 1 | `crates/surface-pbr-studio/src/materialx.rs:71` | - |  |
| `generate_materialx_document` | 3 | `crates/surface-pbr-studio/src/materialx.rs:79` | 3d | Generates a complete MaterialX 1.39 XML document connecting maps to a surface shader. |
| `impl Vec2::new` | 2 | `crates/surface-pbr-studio/src/math.rs:19` | - |  |
| `impl Vec2::dot` | 2 | `crates/surface-pbr-studio/src/math.rs:24` | - |  |
| `impl Vec2::length_squared` | 1 | `crates/surface-pbr-studio/src/math.rs:29` | - |  |
| `impl Vec2::length` | 1 | `crates/surface-pbr-studio/src/math.rs:34` | - |  |
| `impl Vec2::distance` | 2 | `crates/surface-pbr-studio/src/math.rs:39` | - |  |
| `impl Vec2::lerp` | 3 | `crates/surface-pbr-studio/src/math.rs:44` | - |  |
| `impl Add for Vec2::add` | 2 | `crates/surface-pbr-studio/src/math.rs:55` | - |  |
| `impl Sub for Vec2::sub` | 2 | `crates/surface-pbr-studio/src/math.rs:63` | - |  |
| `impl Mul<f32> for Vec2::mul` | 2 | `crates/surface-pbr-studio/src/math.rs:71` | - |  |
| `impl Div<f32> for Vec2::div` | 2 | `crates/surface-pbr-studio/src/math.rs:79` | - |  |
| `impl Vec3::new` | 3 | `crates/surface-pbr-studio/src/math.rs:120` | - |  |
| `impl Vec3::dot` | 2 | `crates/surface-pbr-studio/src/math.rs:125` | - |  |
| `impl Vec3::cross` | 2 | `crates/surface-pbr-studio/src/math.rs:130` | - |  |
| `impl Vec3::length_squared` | 1 | `crates/surface-pbr-studio/src/math.rs:139` | - |  |
| `impl Vec3::length` | 1 | `crates/surface-pbr-studio/src/math.rs:144` | - |  |
| `impl Vec3::normalize` | 1 | `crates/surface-pbr-studio/src/math.rs:149` | - |  |
| `impl Vec3::distance` | 2 | `crates/surface-pbr-studio/src/math.rs:155` | - |  |
| `impl Vec3::min` | 2 | `crates/surface-pbr-studio/src/math.rs:160` | - |  |
| `impl Vec3::max` | 2 | `crates/surface-pbr-studio/src/math.rs:169` | - |  |
| `impl Vec3::lerp` | 3 | `crates/surface-pbr-studio/src/math.rs:178` | - |  |
| `impl Vec3::to_array` | 1 | `crates/surface-pbr-studio/src/math.rs:187` | - |  |
| `impl Vec3::from_array` | 1 | `crates/surface-pbr-studio/src/math.rs:192` | - |  |
| `impl Add for Vec3::add` | 2 | `crates/surface-pbr-studio/src/math.rs:200` | - |  |
| `impl AddAssign for Vec3::add_assign` | 2 | `crates/surface-pbr-studio/src/math.rs:207` | - |  |
| `impl Sub for Vec3::sub` | 2 | `crates/surface-pbr-studio/src/math.rs:217` | - |  |
| `impl Neg for Vec3::neg` | 1 | `crates/surface-pbr-studio/src/math.rs:225` | - |  |
| `impl Mul<f32> for Vec3::mul` | 2 | `crates/surface-pbr-studio/src/math.rs:233` | - |  |
| `impl Mul<Vec3> for Vec3::mul` | 2 | `crates/surface-pbr-studio/src/math.rs:241` | - |  |
| `impl Div<f32> for Vec3::div` | 2 | `crates/surface-pbr-studio/src/math.rs:249` | - |  |
| `impl Vec4::new` | 4 | `crates/surface-pbr-studio/src/math.rs:272` | - |  |
| `impl Vec4::to_array` | 1 | `crates/surface-pbr-studio/src/math.rs:277` | - |  |
| `impl Vec4::from_array` | 1 | `crates/surface-pbr-studio/src/math.rs:282` | - |  |
| `impl Ray::new` | 2 | `crates/surface-pbr-studio/src/math.rs:296` | 3d |  |
| `impl Ray::point_at` | 2 | `crates/surface-pbr-studio/src/math.rs:304` | 3d |  |
| `impl Bounds::new` | 2 | `crates/surface-pbr-studio/src/math.rs:332` | 3d |  |
| `impl Bounds::point` | 1 | `crates/surface-pbr-studio/src/math.rs:336` | 3d |  |
| `impl Bounds::extend` | 2 | `crates/surface-pbr-studio/src/math.rs:340` | 3d |  |
| `impl Bounds::union` | 2 | `crates/surface-pbr-studio/src/math.rs:345` | - |  |
| `impl Bounds::center` | 1 | `crates/surface-pbr-studio/src/math.rs:352` | 3d |  |
| `impl Bounds::extent` | 1 | `crates/surface-pbr-studio/src/math.rs:356` | 3d |  |
| `impl Bounds::radius` | 1 | `crates/surface-pbr-studio/src/math.rs:360` | - |  |
| `impl Bounds::is_empty` | 1 | `crates/surface-pbr-studio/src/math.rs:364` | - |  |
| `ray_triangle` | 4 | `crates/surface-pbr-studio/src/math.rs:370` | computational geometry, 3d | Möller–Trumbore ray-triangle intersection (hits both front and back faces). |
| `impl Mesh::new` | 0 | `crates/surface-pbr-studio/src/mesh.rs:27` | - |  |
| `impl Mesh::vertex_count` | 1 | `crates/surface-pbr-studio/src/mesh.rs:31` | 3d |  |
| `impl Mesh::triangle_count` | 1 | `crates/surface-pbr-studio/src/mesh.rs:35` | - |  |
| `impl Mesh::bounds` | 1 | `crates/surface-pbr-studio/src/mesh.rs:39` | - |  |
| `impl Mesh::compute_normals` | 1 | `crates/surface-pbr-studio/src/mesh.rs:48` | 3d | Compute face/area-weighted vertex normals if not provided. |
| `impl Mesh::create_quad` | 1 | `crates/surface-pbr-studio/src/mesh.rs:70` | - | Creates a unit quad on the XY plane with UVs in [0, 1]. |
| `impl Mesh::create_cube` | 1 | `crates/surface-pbr-studio/src/mesh.rs:104` | - | Creates a unit cube centered at origin. |
| `impl Default for BrushSettings::default` | 0 | `crates/surface-pbr-studio/src/paint.rs:27` | - |  |
| `apply_dab` | 6 | `crates/surface-pbr-studio/src/paint.rs:46` | 2d | Applies a single dab centered at `(uv.x, uv.y)` with the current brush. |
| `apply_eraser_dab` | 5 | `crates/surface-pbr-studio/src/paint.rs:98` | 2d | Erases pixels within a dab area. |
| `paint_stroke` | 4 | `crates/surface-pbr-studio/src/paint.rs:142` | - | Paints an interpolated stroke along a path. |
| `polyfill` | 3 | `crates/surface-pbr-studio/src/paint.rs:198` | computational geometry, 2d | Fills a connected UV island or polygon bounding region with constant color. |
| `impl Default for BrushDynamics::default` | 0 | `crates/surface-pbr-studio/src/probrush.rs:23` | - |  |
| `impl BrushTipStamp::procedural_round` | 2 | `crates/surface-pbr-studio/src/probrush.rs:49` | - | Generates a procedural circular tip mask with smooth falloff. |
| `parse_brush_properties` | 2 | `crates/surface-pbr-studio/src/probrush.rs:93` | - | Parses clean-room brush settings from key-value pairs. |
| `impl RasterImage::new` | 2 | `crates/surface-pbr-studio/src/raster.rs:14` | - |  |
| `impl RasterImage::filled` | 3 | `crates/surface-pbr-studio/src/raster.rs:23` | - |  |
| `impl RasterImage::is_empty` | 1 | `crates/surface-pbr-studio/src/raster.rs:32` | - |  |
| `impl RasterImage::pixel` | 3 | `crates/surface-pbr-studio/src/raster.rs:37` | 2d |  |
| `impl RasterImage::set_pixel` | 4 | `crates/surface-pbr-studio/src/raster.rs:49` | 2d |  |
| `impl RasterImage::sample_nearest` | 3 | `crates/surface-pbr-studio/src/raster.rs:59` | - |  |
| `impl RasterImage::sample_bilinear` | 3 | `crates/surface-pbr-studio/src/raster.rs:70` | - |  |
| `impl RasterImage::box_blur` | 2 | `crates/surface-pbr-studio/src/raster.rs:100` | - | Fast separable box blur of all channels. |
