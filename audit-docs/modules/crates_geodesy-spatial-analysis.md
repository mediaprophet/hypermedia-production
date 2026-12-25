# `crates/geodesy-spatial-analysis`

> **GENERATED — do not edit.** Regenerate with `audit docs`.
>
> **Agent verification protocol:** before implementing, renaming, or claiming
> a function/module does not exist, grep `FUNCTIONS.md` (and the relevant
> `modules/*.md`) for the name or related terms. If it appears here, it exists
> at the listed `path:line` — read the source before writing anything new.
> Absence from this index means absence from the codebase as of the
> generation timestamp, not a guess.


_Categorical geodesy, planetary ellipsoids, Karney WGS84 geodesic solvers, Ordinary Kriging,
DEM morphometry, network topology, and cartographic layout.

Grounded in international human rights instruments (UDHR Articles 12, 19, 27; ICESCR Article 15)
and Informatics Fiduciary duties ensuring scientific precision and geographic accuracy._

| function | arity | location | domains | doc |
|---|---|---|---|---|
| `impl RgbaColor::new` | 4 | `crates/geodesy-spatial-analysis/src/cartography.rs:30` | - |  |
| `impl Default for CartoSymbol::default` | 0 | `crates/geodesy-spatial-analysis/src/cartography.rs:52` | - |  |
| `compute_class_breaks` | 3 | `crates/geodesy-spatial-analysis/src/cartography.rs:81` | - | Computes class break boundaries for graduated symbology. |
| `fisher_jenks_breaks` | 2 | `crates/geodesy-spatial-analysis/src/cartography.rs:130` | - | Fisher-Jenks natural breaks optimization algorithm for 1D sorted data. |
| `variance_range` | 3 | `crates/geodesy-spatial-analysis/src/cartography.rs:174` | - |  |
| `layout_curved_line_label` | 3 | `crates/geodesy-spatial-analysis/src/cartography.rs:196` | - | Places text characters along a polyline, rotating each character to follow the line's curvature. |
| `impl PageSize::dimensions_mm` | 1 | `crates/geodesy-spatial-analysis/src/cartography.rs:285` | - |  |
| `nice_scale_distance` | 1 | `crates/geodesy-spatial-analysis/src/cartography.rs:322` | - | Computes nice distance for scale bars given a nominal distance. |
| `generate_graticule` | 2 | `crates/geodesy-spatial-analysis/src/cartography.rs:339` | - | Generates geographic graticule lines (meridians and parallels) at specified degree step. |
| `impl DemMillimeterRasterRef<'a>::new` | 6 | `crates/geodesy-spatial-analysis/src/corridor_geomorphology.rs:50` | - | Creates a new borrowed view over a little-endian `i32` millimetre raster. |
| `impl DemMillimeterRasterRef<'a>::expected_byte_len` | 1 | `crates/geodesy-spatial-analysis/src/corridor_geomorphology.rs:70` | - | Expected minimum byte length (`width * height * 4`), if representable. |
| `impl DemMillimeterRasterRef<'a>::is_valid` | 1 | `crates/geodesy-spatial-analysis/src/corridor_geomorphology.rs:76` | - | Returns `true` when dimensions, spacing, origin, and backing byte slice are valid. |
| `impl DemMillimeterRasterRef<'a>::node_extent_m` | 1 | `crates/geodesy-spatial-analysis/src/corridor_geomorphology.rs:93` | graph | Planar bounding extent `(min_easting_m, min_northing_m, max_easting_m, max_northing_m)` |
| `impl DemMillimeterRasterRef<'a>::cell_elevation_mm` | 3 | `crates/geodesy-spatial-analysis/src/corridor_geomorphology.rs:106` | - | Decodes a single cell `[col, row]` as raw little-endian `i32` millimetres. |
| `impl DemMillimeterRasterRef<'a>::cell_elevation_m` | 3 | `crates/geodesy-spatial-analysis/src/corridor_geomorphology.rs:118` | - | Decodes a single cell `[col, row]` into metres (`0.001 * mm as f64`). |
| `impl DemMillimeterRasterRef<'a>::try_sample_elevation_m` | 3 | `crates/geodesy-spatial-analysis/src/corridor_geomorphology.rs:125` | - | Bilinearly interpolates elevation in metres at `(easting_m, northing_m)`. |
| `impl DemMillimeterRasterRef<'a>::sample_elevation_m` | 3 | `crates/geodesy-spatial-analysis/src/corridor_geomorphology.rs:155` | - | Bilinearly interpolates elevation in metres at `(easting_m, northing_m)`, returning `0.0` |
| `impl DemMillimeterRasterRef<'a>::sample_gradient` | 3 | `crates/geodesy-spatial-analysis/src/corridor_geomorphology.rs:162` | - | Evaluates surface gradient `(dz/deasting, dz/dnorthing)` in metres per metre using |
| `impl DemMillimeterRasterRef<'a>::sample_normal` | 3 | `crates/geodesy-spatial-analysis/src/corridor_geomorphology.rs:193` | 3d | Computes the upward-pointing unit surface normal `[nx_east, ny_north, nz_up]` in ENU space. |
| `impl DemMillimeterRasterRef<'a>::sample_slope_ratio` | 3 | `crates/geodesy-spatial-analysis/src/corridor_geomorphology.rs:204` | - | Surface slope magnitude `sqrt((dz/de)^2 + (dz/dn)^2)` (rise/run). |
| `impl DemMillimeterRasterRef<'a>::sample_slope_deg` | 3 | `crates/geodesy-spatial-analysis/src/corridor_geomorphology.rs:211` | - | Surface slope angle in degrees `[0, 90)`. |
| `impl DemMillimeterRasterRef<'a>::sample_aspect_deg` | 3 | `crates/geodesy-spatial-analysis/src/corridor_geomorphology.rs:219` | - | Downhill aspect angle in degrees clockwise from North (`0` = North, `90` = East, `-1.0` = flat). |
| `impl DemMillimeterRasterRef<'a>::sample_curvature` | 3 | `crates/geodesy-spatial-analysis/src/corridor_geomorphology.rs:229` | - | Computes second-order profile, plan, mean, and Gaussian surface curvatures at `(easting_m, northing_m)`. |
| `impl DemMillimeterRasterRef<'a>::to_dem_grid_top_down` | 1 | `crates/geodesy-spatial-analysis/src/corridor_geomorphology.rs:284` | - | Converts this bottom-up millimetre DEM into a north-top `morphometry::DemGrid` in metres. |
| `impl OwnedDemMillimeterRaster::from_elevations_m` | 6 | `crates/geodesy-spatial-analysis/src/corridor_geomorphology.rs:326` | - | Encodes a row-major slice of elevations in metres into an owned little-endian millimetre raster. |
| `impl OwnedDemMillimeterRaster::as_ref` | 1 | `crates/geodesy-spatial-analysis/src/corridor_geomorphology.rs:357` | - | Borrows a zero-copy [`DemMillimeterRasterRef`] view over this owned buffer. |
| `encode_elevations_m_to_le_mm` | 1 | `crates/geodesy-spatial-analysis/src/corridor_geomorphology.rs:370` | - | Encodes elevation values in metres into little-endian `i32` millimetre bytes. |
| `generate_analytical_valley_ridge_dem` | 8 | `crates/geodesy-spatial-analysis/src/corridor_geomorphology.rs:387` | - | Generates a deterministic analytical valley-and-ridge millimetre DEM raster for procedural |
| `impl LithologyRegime::rock_density_kg_m3` | 1 | `crates/geodesy-spatial-analysis/src/corridor_geomorphology.rs:510` | - | Canonical lithology rock bulk density in `kg/m^3`. |
| `impl LithologyRegime::joint_spacing_m` | 1 | `crates/geodesy-spatial-analysis/src/corridor_geomorphology.rs:522` | - | Mean structural discontinuity / rock joint spacing in metres. |
| `impl LithologyRegime::cliff_step_benching_amplitude_m` | 1 | `crates/geodesy-spatial-analysis/src/corridor_geomorphology.rs:534` | - | Characteristic structural cliff-step benching amplitude in metres. |
| `impl LithologyRegime::talus_angle_of_repose_deg` | 1 | `crates/geodesy-spatial-analysis/src/corridor_geomorphology.rs:546` | - | Talus scree angle of repose in degrees. |
| `impl LithologyRegime::channel_modifiers` | 1 | `crates/geodesy-spatial-analysis/src/corridor_geomorphology.rs:558` | - | Fluvial channel, karst solution, and cobble point-bar modifiers for this lithology. |
| `impl LithologyRegime::physical_spec` | 1 | `crates/geodesy-spatial-analysis/src/corridor_geomorphology.rs:599` | - | Returns the full physical specification and mineral/biomantle palette for this regime. |
| `impl SlgaSoilHorizonCode::code` | 1 | `crates/geodesy-spatial-analysis/src/corridor_geomorphology.rs:683` | - | Standard horizon mnemonic code (`O`, `A1`, `A2`, `B2`, `C`, `R`). |
| `impl SlgaSoilHorizonCode::horizon_index` | 1 | `crates/geodesy-spatial-analysis/src/corridor_geomorphology.rs:696` | - | Zero-based stratigraphic index `0..6` from surface (`OOrganic = 0`) to bedrock (`RBedrock = 5`). |
| `impl SlgaSoilHorizonCode::rgba_for_lithology` | 2 | `crates/geodesy-spatial-analysis/src/corridor_geomorphology.rs:709` | - | Nominal RGBA cutaway tint modulated by parent [`LithologyRegime`]. |
| `impl SlgaSoilHorizonCode::typical_bulk_density_kg_m3` | 2 | `crates/geodesy-spatial-analysis/src/corridor_geomorphology.rs:733` | - | Typical horizon bulk density in `kg/m^3` under the specified lithology. |
| `impl SlgaSixHorizonProfile::nominal_regolith_thicknesses_m` | 1 | `crates/geodesy-spatial-analysis/src/corridor_geomorphology.rs:773` | - | Nominal unweathered-to-surface soil/saprolite thicknesses `[O, A1, A2, B2, C]` in metres. |
| `impl SlgaSixHorizonProfile::evaluate_at` | 6 | `crates/geodesy-spatial-analysis/src/corridor_geomorphology.rs:786` | - | Evaluates a strictly monotonic 6-horizon SLGA profile at `(easting_m, northing_m)` |
| `impl SlgaSixHorizonProfile::is_monotonic` | 1 | `crates/geodesy-spatial-analysis/src/corridor_geomorphology.rs:876` | graph | Verifies monotonic boundary invariants (`z_top >= z_bottom` and exact adjacency). |
| `build_subsurface_cutaway_along_transect` | 6 | `crates/geodesy-spatial-analysis/src/corridor_geomorphology.rs:921` | - | Builds a 6-horizon [`SubsurfaceCutawayMesh`] cross-section along an arbitrary 2D transect polyline |
| `build_subsurface_cutaway_from_dem` | 6 | `crates/geodesy-spatial-analysis/src/corridor_geomorphology.rs:1106` | - | Convenience wrapper generating a 6-horizon [`SubsurfaceCutawayMesh`] directly from a [`DemMillimeterRasterRef`]. |
| `impl Default for GeomorphSectorConfig::default` | 0 | `crates/geodesy-spatial-analysis/src/corridor_geomorphology.rs:1151` | - |  |
| `impl MultiScaleTerrainSectorMesh::to_local_f32_positions` | 2 | `crates/geodesy-spatial-analysis/src/corridor_geomorphology.rs:1234` | - | Converts ENU `[f64; 3]` positions to local `[f32; 3]` positions relative to `origin_enu_m` |
| `sample_thalweg_easting_m` | 2 | `crates/geodesy-spatial-analysis/src/corridor_geomorphology.rs:1250` | - | Evaluates the meandering river thalweg easting at a given `northing_m`. |
| `sample_thalweg_second_deriv` | 2 | `crates/geodesy-spatial-analysis/src/corridor_geomorphology.rs:1263` | - | Evaluates second derivative `d2e/dn2` of the meandering river thalweg at `northing_m`. |
| `sample_geomorph_sector_elevation_m` | 4 | `crates/geodesy-spatial-analysis/src/corridor_geomorphology.rs:1278` | - | Evaluates the multi-scale geomorphological terrain elevation and fluvial features |
| `build_geomorph_sector_mesh` | 2 | `crates/geodesy-spatial-analysis/src/corridor_geomorphology.rs:1397` | computational geometry | Builds a LOD-stepped [`MultiScaleTerrainSectorMesh`] with upward ENU normals, UVs, |
| `classify_terrain_rgba` | 8 | `crates/geodesy-spatial-analysis/src/corridor_geomorphology.rs:1622` | - |  |
| `smoothstep_f64` | 3 | `crates/geodesy-spatial-analysis/src/corridor_geomorphology.rs:1692` | - |  |
| `hash21_f64` | 2 | `crates/geodesy-spatial-analysis/src/corridor_geomorphology.rs:1698` | - |  |
| `lattice_hash` | 3 | `crates/geodesy-spatial-analysis/src/corridor_geomorphology.rs:1707` | - |  |
| `value_noise_2d` | 3 | `crates/geodesy-spatial-analysis/src/corridor_geomorphology.rs:1718` | - |  |
| `fbm_2d` | 4 | `crates/geodesy-spatial-analysis/src/corridor_geomorphology.rs:1736` | - |  |
| `test_dem_le_i32_decoding_and_bilinear_continuity` | 0 | `crates/geodesy-spatial-analysis/src/corridor_geomorphology.rs:1755` | - |  |
| `test_analytical_valley_ridge_dem_and_demgrid_bridge` | 0 | `crates/geodesy-spatial-analysis/src/corridor_geomorphology.rs:1823` | - |  |
| `test_lithology_regime_properties` | 0 | `crates/geodesy-spatial-analysis/src/corridor_geomorphology.rs:1851` | - |  |
| `test_slga_six_horizon_monotonicity_across_lithologies` | 0 | `crates/geodesy-spatial-analysis/src/corridor_geomorphology.rs:1876` | - |  |
| `test_subsurface_cutaway_along_diagonal_transect` | 0 | `crates/geodesy-spatial-analysis/src/corridor_geomorphology.rs:1909` | - |  |
| `test_multiscale_terrain_sector_lod_and_bathymetry` | 0 | `crates/geodesy-spatial-analysis/src/corridor_geomorphology.rs:1952` | - |  |
| `impl CorridorWaypoint::new` | 2 | `crates/geodesy-spatial-analysis/src/cut_and_fill_corridor.rs:23` | - |  |
| `impl Default for CorridorSplineConfig::default` | 0 | `crates/geodesy-spatial-analysis/src/cut_and_fill_corridor.rs:47` | - |  |
| `impl CubicHermiteCorridorSpline::new` | 2 | `crates/geodesy-spatial-analysis/src/cut_and_fill_corridor.rs:96` | - | Constructs a validated [`CubicHermiteCorridorSpline`] from explicit 3D waypoints and tangents. |
| `impl CubicHermiteCorridorSpline::from_positions` | 2 | `crates/geodesy-spatial-analysis/src/cut_and_fill_corridor.rs:160` | - | Constructs a smooth $C^1$ [`CubicHermiteCorridorSpline`] from 3D positions using Catmull-Rom |
| `impl CubicHermiteCorridorSpline::total_arc_length_m` | 1 | `crates/geodesy-spatial-analysis/src/cut_and_fill_corridor.rs:184` | - | Total 3D arc length of the corridor spline in metres. |
| `impl CubicHermiteCorridorSpline::segment_count` | 1 | `crates/geodesy-spatial-analysis/src/cut_and_fill_corridor.rs:190` | - | Number of cubic Hermite segments. |
| `impl CubicHermiteCorridorSpline::waypoints` | 1 | `crates/geodesy-spatial-analysis/src/cut_and_fill_corridor.rs:195` | - |  |
| `impl CubicHermiteCorridorSpline::config` | 1 | `crates/geodesy-spatial-analysis/src/cut_and_fill_corridor.rs:200` | - |  |
| `impl CubicHermiteCorridorSpline::with_vertical_offset` | 2 | `crates/geodesy-spatial-analysis/src/cut_and_fill_corridor.rs:206` | - | Returns a vertically shifted copy of this spline with every waypoint elevation offset by |
| `impl CubicHermiteCorridorSpline::sample_segment` | 3 | `crates/geodesy-spatial-analysis/src/cut_and_fill_corridor.rs:217` | - | Evaluates the spline on segment `seg_idx` at local parameter `u` in `[0, 1]`. |
| `impl CubicHermiteCorridorSpline::sample_at_arc_length` | 2 | `crates/geodesy-spatial-analysis/src/cut_and_fill_corridor.rs:309` | - | Evaluates the corridor spline at a target 3D arc length `arc_length_m` in `[0, total_arc_length_m]`. |
| `impl Default for CorridorCrossSectionSpec::default` | 0 | `crates/geodesy-spatial-analysis/src/cut_and_fill_corridor.rs:392` | - |  |
| `impl CorridorCrossSectionSpec::formation_half_width_m` | 1 | `crates/geodesy-spatial-analysis/src/cut_and_fill_corridor.rs:406` | - | Half-width of the formed road platform including carriageway and shoulders (`m`). |
| `impl CorridorCrossSectionSpec::validate` | 1 | `crates/geodesy-spatial-analysis/src/cut_and_fill_corridor.rs:411` | - | Validates positive widths and batter slope ratios. |
| `impl Default for CorridorEarthworksConfig::default` | 0 | `crates/geodesy-spatial-analysis/src/cut_and_fill_corridor.rs:453` | - |  |
| `impl CorridorActorRole::default_archetype_slot_key` | 1 | `crates/geodesy-spatial-analysis/src/cut_and_fill_corridor.rs:486` | - | Canonical `.10d` `AREF` archetype slot key associated with this civil asset role. |
| `impl CorridorActorPlacement::new` | 9 | `crates/geodesy-spatial-analysis/src/cut_and_fill_corridor.rs:524` | physics | Constructs a [`CorridorActorPlacement`] with exact $\mathcal{G}_{3,0,1}$ PGA rotor and motor |
| `impl CorridorActorPlacement::transform_local_point` | 2 | `crates/geodesy-spatial-analysis/src/cut_and_fill_corridor.rs:569` | - | Transforms a local 3D point into ENU world space using `self.pga_motor`. |
| `solve_corridor_cut_and_fill_dem` | 4 | `crates/geodesy-spatial-analysis/src/cut_and_fill_corridor.rs:653` | physics, numerics | Solves cut-and-fill corridor benching, prismoidal earthworks volumes, mass-haul balance, |
| `solve_corridor_cut_and_fill` | 4 | `crates/geodesy-spatial-analysis/src/cut_and_fill_corridor.rs:668` | physics, numerics | Solves cut-and-fill corridor benching, exact prismoidal earthworks volumes (`m^3`), |
| `design_elevation_at_offset` | 10 | `crates/geodesy-spatial-analysis/src/cut_and_fill_corridor.rs:793` | - |  |
| `solve_side_daylight` | 8 | `crates/geodesy-spatial-analysis/src/cut_and_fill_corridor.rs:829` | numerics |  |
| `evaluate_cross_section` | 4 | `crates/geodesy-spatial-analysis/src/cut_and_fill_corridor.rs:956` | - |  |
| `detect_thalweg_culverts` | 4 | `crates/geodesy-spatial-analysis/src/cut_and_fill_corridor.rs:1092` | - |  |
| `generate_corridor_actor_placements` | 6 | `crates/geodesy-spatial-analysis/src/cut_and_fill_corridor.rs:1215` | - |  |
| `clean_finite` | 2 | `crates/geodesy-spatial-analysis/src/cut_and_fill_corridor.rs:1407` | - |  |
| `eval_hermite_pos` | 3 | `crates/geodesy-spatial-analysis/src/cut_and_fill_corridor.rs:1412` | - |  |
| `eval_hermite_d1` | 3 | `crates/geodesy-spatial-analysis/src/cut_and_fill_corridor.rs:1436` | - |  |
| `eval_hermite_d2` | 3 | `crates/geodesy-spatial-analysis/src/cut_and_fill_corridor.rs:1459` | - |  |
| `integrate_segment_arc_length` | 4 | `crates/geodesy-spatial-analysis/src/cut_and_fill_corridor.rs:1481` | - | 5-point Gauss-Legendre quadrature of `\|\|P'(u)\|\|` over `[ua, ub]`. |
| `sub3` | 2 | `crates/geodesy-spatial-analysis/src/cut_and_fill_corridor.rs:1516` | - |  |
| `scale3` | 2 | `crates/geodesy-spatial-analysis/src/cut_and_fill_corridor.rs:1521` | - |  |
| `norm3` | 1 | `crates/geodesy-spatial-analysis/src/cut_and_fill_corridor.rs:1526` | - |  |
| `cross3` | 2 | `crates/geodesy-spatial-analysis/src/cut_and_fill_corridor.rs:1531` | - |  |
| `quat_mul_wxyz` | 2 | `crates/geodesy-spatial-analysis/src/cut_and_fill_corridor.rs:1540` | - |  |
| `euler_enu_to_quat_wxyz` | 3 | `crates/geodesy-spatial-analysis/src/cut_and_fill_corridor.rs:1551` | physics, 3d | Converts ENU intrinsic `(yaw_rad around +Z, pitch_rad around -Y, roll_rad around -X for right-up bank)` |
| `transform_point_by_pga_motor` | 2 | `crates/geodesy-spatial-analysis/src/cut_and_fill_corridor.rs:1569` | - | Applies rigid $\mathcal{G}_{3,0,1}$ PGA motor `[s, e23, e31, e12, e01, e02, e03, e0123]` |
| `compute_actor_entity_hash` | 4 | `crates/geodesy-spatial-analysis/src/cut_and_fill_corridor.rs:1593` | - | Deterministic 64-bit FNV-1a entity identity hash for `INST` batch indexing. |
| `test_cubic_hermite_spline_arc_length_curvature_and_superelevation` | 0 | `crates/geodesy-spatial-analysis/src/cut_and_fill_corridor.rs:1619` | - |  |
| `test_prismoidal_earthworks_exact_volume_and_non_negativity` | 0 | `crates/geodesy-spatial-analysis/src/cut_and_fill_corridor.rs:1664` | - |  |
| `test_mass_haul_balance_shift_under_grade_raise_and_lower` | 0 | `crates/geodesy-spatial-analysis/src/cut_and_fill_corridor.rs:1718` | physics |  |
| `test_thalweg_culvert_detection_and_actor_placements` | 0 | `crates/geodesy-spatial-analysis/src/cut_and_fill_corridor.rs:1769` | - |  |
| `impl Coord::new` | 2 | `crates/geodesy-spatial-analysis/src/geodesy.rs:31` | - |  |
| `impl Coord::is_finite` | 1 | `crates/geodesy-spatial-analysis/src/geodesy.rs:35` | - |  |
| `impl Default for Extent::default` | 0 | `crates/geodesy-spatial-analysis/src/geodesy.rs:50` | - |  |
| `impl Extent::new` | 4 | `crates/geodesy-spatial-analysis/src/geodesy.rs:70` | - |  |
| `impl Extent::from_points` | 2 | `crates/geodesy-spatial-analysis/src/geodesy.rs:79` | - |  |
| `impl Extent::contains` | 2 | `crates/geodesy-spatial-analysis/src/geodesy.rs:88` | - |  |
| `impl Extent::width` | 1 | `crates/geodesy-spatial-analysis/src/geodesy.rs:92` | - |  |
| `impl Extent::height` | 1 | `crates/geodesy-spatial-analysis/src/geodesy.rs:100` | - |  |
| `impl Body::find` | 1 | `crates/geodesy-spatial-analysis/src/geodesy.rs:196` | - |  |
| `impl Body::get` | 1 | `crates/geodesy-spatial-analysis/src/geodesy.rs:203` | - |  |
| `impl Body::is_earth` | 1 | `crates/geodesy-spatial-analysis/src/geodesy.rs:207` | - |  |
| `impl Body::b` | 1 | `crates/geodesy-spatial-analysis/src/geodesy.rs:211` | - |  |
| `impl Body::mean_radius_m` | 1 | `crates/geodesy-spatial-analysis/src/geodesy.rs:219` | - |  |
| `impl Body::ratio` | 1 | `crates/geodesy-spatial-analysis/src/geodesy.rs:223` | - |  |
| `impl Body::length` | 2 | `crates/geodesy-spatial-analysis/src/geodesy.rs:231` | - |  |
| `impl Body::area` | 2 | `crates/geodesy-spatial-analysis/src/geodesy.rs:235` | - |  |
| `haversine_m` | 2 | `crates/geodesy-spatial-analysis/src/geodesy.rs:241` | - | Great-circle Haversine distance in metres between two points in degrees (lon, lat). |
| `wgs84_inverse` | 4 | `crates/geodesy-spatial-analysis/src/geodesy.rs:254` | - | WGS84 geodesic inverse problem: computes distance in metres and initial/final azimuths in degrees. |
| `wgs84_direct` | 4 | `crates/geodesy-spatial-analysis/src/geodesy.rs:360` | - | WGS84 geodesic direct problem: computes destination (lat, lon) and arrival azimuth from start, azimuth, and distance. |
| `geodesic_ring_area_m2` | 1 | `crates/geodesy-spatial-analysis/src/geodesy.rs:430` | computational geometry | Area of a closed polygon ring on the spherical earth (square metres, always positive). |
| `impl Aeqd::new` | 1 | `crates/geodesy-spatial-analysis/src/geodesy.rs:456` | - |  |
| `impl Aeqd::forward` | 2 | `crates/geodesy-spatial-analysis/src/geodesy.rs:464` | 3d | Forward projection: lon/lat in degrees -> planar metres east and north of centre. |
| `impl Aeqd::inverse` | 2 | `crates/geodesy-spatial-analysis/src/geodesy.rs:471` | 3d | Inverse projection: planar metres -> lon/lat in degrees. |
| `impl Sinusoidal::new` | 5 | `crates/geodesy-spatial-analysis/src/geodesy.rs:494` | - |  |
| `impl Sinusoidal::wgs84` | 1 | `crates/geodesy-spatial-analysis/src/geodesy.rs:508` | - |  |
| `impl Sinusoidal::forward` | 2 | `crates/geodesy-spatial-analysis/src/geodesy.rs:520` | 3d | Forward projection: lon/lat degrees -> projected metres. |
| `impl Sinusoidal::inverse` | 2 | `crates/geodesy-spatial-analysis/src/geodesy.rs:540` | 3d | Inverse projection: projected metres -> lon/lat degrees. |
| `mlfn_coefficients` | 1 | `crates/geodesy-spatial-analysis/src/geodesy.rs:563` | - |  |
| `mlfn` | 4 | `crates/geodesy-spatial-analysis/src/geodesy.rs:573` | - |  |
| `inv_mlfn` | 3 | `crates/geodesy-spatial-analysis/src/geodesy.rs:579` | - |  |
| `tissot_distortion` | 2 | `crates/geodesy-spatial-analysis/src/geodesy.rs:605` | 3d | Computes Tissot distortion of a projection at a given coordinate using Snyder's central differences. |
| `impl Dggs::cell_area_m2` | 1 | `crates/geodesy-spatial-analysis/src/geodesy.rs:668` | - | Nominal area of a DGGS cell at resolution `res` (0..=30) in square metres. |
| `impl Dggs::cell_boundary` | 2 | `crates/geodesy-spatial-analysis/src/geodesy.rs:678` | - | Generates boundary vertices for an approximate DGGS hexagonal/pentagonal cell given its centre and resolution. |
| `geodesic_buffer_point` | 3 | `crates/geodesy-spatial-analysis/src/geodesy.rs:695` | computational geometry | Buffers a single point by `distance_m` on the geodetic manifold, returning a polygon ring. |
| `cut_antimeridian_line` | 1 | `crates/geodesy-spatial-analysis/src/geodesy.rs:708` | - | Splits a polyline at the antimeridian (where consecutive points jump across > 180 degrees longitude). |
| `impl VariogramParams::new` | 4 | `crates/geodesy-spatial-analysis/src/kriging.rs:30` | - |  |
| `impl VariogramParams::semivariance` | 2 | `crates/geodesy-spatial-analysis/src/kriging.rs:40` | - | Evaluates semivariance $\gamma(h)$ for lag distance $h$. |
| `impl SamplePoint::new` | 3 | `crates/geodesy-spatial-analysis/src/kriging.rs:70` | - |  |
| `empirical_variogram` | 3 | `crates/geodesy-spatial-analysis/src/kriging.rs:87` | - | Computes experimental semivariogram bins from sample points. |
| `fit_variogram` | 2 | `crates/geodesy-spatial-analysis/src/kriging.rs:143` | - | Automatically fits a variogram model to empirical bins using weighted least squares. |
| `predict_kriging` | 3 | `crates/geodesy-spatial-analysis/src/kriging.rs:188` | numerics | Solves Ordinary Kriging linear system for a target point. |
| `solve_linear_system` | 3 | `crates/geodesy-spatial-analysis/src/kriging.rs:259` | numerics | In-place linear solver for `Ax = b` using Gauss-Jordan elimination with partial pivoting. |
| `ordinary_kriging_grid` | 5 | `crates/geodesy-spatial-analysis/src/kriging.rs:316` | - | Interpolates a regular raster grid from scattered points using Ordinary Kriging. |
| `test_wgs84_distance_and_area` | 0 | `crates/geodesy-spatial-analysis/src/lib.rs:63` | - |  |
| `test_ordinary_kriging` | 0 | `crates/geodesy-spatial-analysis/src/lib.rs:91` | - |  |
| `test_dem_slope_and_contours` | 0 | `crates/geodesy-spatial-analysis/src/lib.rs:112` | - |  |
| `test_dijkstra_and_tsp` | 0 | `crates/geodesy-spatial-analysis/src/lib.rs:147` | graph |  |
| `test_topology_validation` | 0 | `crates/geodesy-spatial-analysis/src/lib.rs:175` | - |  |
| `impl DemGrid::new` | 7 | `crates/geodesy-spatial-analysis/src/morphometry.rs:22` | - |  |
| `impl DemGrid::get` | 3 | `crates/geodesy-spatial-analysis/src/morphometry.rs:43` | - |  |
| `impl DemGrid::get_or_edge` | 3 | `crates/geodesy-spatial-analysis/src/morphometry.rs:57` | graph |  |
| `surface_gradient` | 5 | `crates/geodesy-spatial-analysis/src/morphometry.rs:74` | - | Computes the surface gradient $(dz/dx, dz/dy)$ at a cell in metres per metre. |
| `compute_slope` | 3 | `crates/geodesy-spatial-analysis/src/morphometry.rs:116` | - | Computes slope in degrees (0..90). |
| `compute_aspect` | 3 | `crates/geodesy-spatial-analysis/src/morphometry.rs:130` | - | Computes aspect in degrees clockwise from North (0..360, 0 = North, 90 = East, etc.). Flat terrain is assigned -1.0. |
| `compute_hillshade` | 4 | `crates/geodesy-spatial-analysis/src/morphometry.rs:151` | - | Computes analytical hillshade illumination values (0..255). |
| `compute_curvature_at` | 4 | `crates/geodesy-spatial-analysis/src/morphometry.rs:192` | - | Computes profile and plan curvature at (col, row) using Zevenbergen-Thorne polynomial coefficients. |
| `marching_squares_contours` | 3 | `crates/geodesy-spatial-analysis/src/morphometry.rs:247` | - | Extracts contour polylines from a DEM grid at a specified interval using the Marching Squares algorithm. |
| `extract_segments_at_level` | 2 | `crates/geodesy-spatial-analysis/src/morphometry.rs:305` | - |  |
| `stitch_segments_into_lines` | 1 | `crates/geodesy-spatial-analysis/src/morphometry.rs:394` | - |  |
| `compute_zonal_stats` | 3 | `crates/geodesy-spatial-analysis/src/morphometry.rs:457` | - | Computes zonal statistics for cells matching `target_zone` in a zone integer raster. |
| `impl NetworkEdge::effective_cost` | 1 | `crates/geodesy-spatial-analysis/src/network_topology.rs:26` | - |  |
| `impl SpatialGraph::new` | 0 | `crates/geodesy-spatial-analysis/src/network_topology.rs:40` | - |  |
| `impl SpatialGraph::add_node` | 2 | `crates/geodesy-spatial-analysis/src/network_topology.rs:44` | graph |  |
| `impl SpatialGraph::add_edge` | 6 | `crates/geodesy-spatial-analysis/src/network_topology.rs:51` | graph |  |
| `impl SpatialGraph::snap_to_nearest_node` | 3 | `crates/geodesy-spatial-analysis/src/network_topology.rs:83` | graph |  |
| `impl Ord for State::cmp` | 2 | `crates/geodesy-spatial-analysis/src/network_topology.rs:107` | - |  |
| `impl PartialOrd for State::partial_cmp` | 2 | `crates/geodesy-spatial-analysis/src/network_topology.rs:116` | - |  |
| `dijkstra_shortest_path` | 3 | `crates/geodesy-spatial-analysis/src/network_topology.rs:131` | graph | Computes the shortest route between start_node and end_node using Dijkstra's algorithm. |
| `calculate_isochrone` | 3 | `crates/geodesy-spatial-analysis/src/network_topology.rs:202` | graph | Computes isochrone reachable nodes from start within `max_cost` budget. |
| `tsp_2opt_solver` | 1 | `crates/geodesy-spatial-analysis/src/network_topology.rs:243` | - | Traveling Salesperson Problem (TSP) solver using Nearest-Neighbor tour + 2-Opt heuristic optimization. |
| `check_duplicate_vertices` | 2 | `crates/geodesy-spatial-analysis/src/network_topology.rs:312` | - | Checks for consecutive duplicate vertices within a distance tolerance. |
| `check_self_intersections` | 1 | `crates/geodesy-spatial-analysis/src/network_topology.rs:333` | - | Checks for self-intersections within a polyline. |
| `check_dangles` | 2 | `crates/geodesy-spatial-analysis/src/network_topology.rs:373` | - | Checks for dangles (endpoints of lines that do not connect to any other line endpoint within tolerance). |
| `segment_intersection` | 4 | `crates/geodesy-spatial-analysis/src/network_topology.rs:408` | computational geometry | Returns the intersection point of two 2D segments if they intersect strictly. |
