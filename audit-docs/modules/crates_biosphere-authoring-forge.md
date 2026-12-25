# `crates/biosphere-authoring-forge`

> **GENERATED — do not edit.** Regenerate with `audit docs`.
>
> **Agent verification protocol:** before implementing, renaming, or claiming
> a function/module does not exist, grep `FUNCTIONS.md` (and the relevant
> `modules/*.md`) for the name or related terms. If it appears here, it exists
> at the listed `path:line` — read the source before writing anything new.
> Absence from this index means absence from the codebase as of the
> generation timestamp, not a guess.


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

| function | arity | location | domains | doc |
|---|---|---|---|---|
| `impl ArthropodBodyPlan::leg_count` | 1 | `crates/biosphere-authoring-forge/src/arthropod.rs:28` | - | Number of articulating walking appendages for this body plan. |
| `impl ExoskeletonJointLimit::enforce_limit` | 2 | `crates/biosphere-authoring-forge/src/arthropod.rs:72` | - | Enforces joint rotation limits, clamping or failing closed on NaN / invalid range. |
| `impl ExoskeletonJointLimit::clamp_limit` | 2 | `crates/biosphere-authoring-forge/src/arthropod.rs:88` | - | Clamps an angle within the permitted joint limits. |
| `evaluate_arthropod_gait_zero_heap` | 7 | `crates/biosphere-authoring-forge/src/arthropod.rs:107` | - | Evaluates multi-leg phase-coupled gait stepping with zero heap allocations. |
| `impl CuticleOpticalProfile::validate` | 1 | `crates/biosphere-authoring-forge/src/arthropod.rs:241` | - | Validates physical plausibility of optical cuticle properties. |
| `impl CuticleOpticalProfile::evaluate_thin_film_reflectance` | 3 | `crates/biosphere-authoring-forge/src/arthropod.rs:264` | - | Evaluates thin-film interference reflectance $R \in [0.0, 1.0]$ at a specific wavelength. |
| `impl CuticleOpticalProfile::evaluate_iridescence_rgb` | 2 | `crates/biosphere-authoring-forge/src/arthropod.rs:290` | - | Evaluates RGB spectral iridescence `[R, G, B]` at wavelengths `[650nm, 532nm, 460nm]`. |
| `impl CuticleOpticalProfile::evaluate_emf_spectral_cell` | 4 | `crates/biosphere-authoring-forge/src/arthropod.rs:300` | 3d | Synthesizes a physical-metre EMF v4 (`CuticleEmfSpectralCell`) optical sample at a 3D surface point `pos_m` |
| `synthesize_cuticle_emf_field_zero_heap` | 5 | `crates/biosphere-authoring-forge/src/arthropod.rs:371` | - | Zero-heap batch evaluator that populates a slice of [`CuticleEmfSpectralCell`] across a 3D physical-metre grid. |
| `hexapod_tripod_gait_alternates_stance_and_swing_zero_heap` | 0 | `crates/biosphere-authoring-forge/src/arthropod.rs:397` | - |  |
| `cuticle_optical_profile_synthesizes_valid_emf_v4_spectral_cells` | 0 | `crates/biosphere-authoring-forge/src/arthropod.rs:425` | - |  |
| `eval_atmo_electro_field_cell` | 2 | `crates/biosphere-authoring-forge/src/atmo_electricity_aeolian.rs:155` | - | Evaluates Peek's law corona inception, spider electrostatic ballooning lift, and bee floral bias. |
| `step_aeolian_saltation_field` | 4 | `crates/biosphere-authoring-forge/src/atmo_electricity_aeolian.rs:186` | - | Zero-heap Shao–Lu aeolian saltation flux & `.m64` (`GRM3`) ripple evolution stepper (20 Hz). |
| `sample_dust_devil_wind_and_dp` | 4 | `crates/biosphere-authoring-forge/src/atmo_electricity_aeolian.rs:247` | physics | Zero-heap Rankine dust-devil velocity & cyclostrophic pressure perturbation query (64 Hz). |
| `eval_atmo_optics_wavefront` | 3 | `crates/biosphere-authoring-forge/src/atmo_electricity_aeolian.rs:289` | 3d | Evaluates Edlén–Stull mirage ray curvature and 4-band chromatic rainbow & $22^\circ$ ice halo radii. |
| `shao_lu_aeolian_saltation_migrates_ripples_and_optics_computes_rainbow_and_22deg_halo` | 0 | `crates/biosphere-authoring-forge/src/atmo_electricity_aeolian.rs:322` | - |  |
| `step_bio_acoustic_emitters` | 4 | `crates/biosphere-authoring-forge/src/bio_acoustics.rs:85` | - | Zero-heap bio-acoustic & aeroacoustic oscillator stepper (64 Hz). |
| `eval_acoustic_refraction_loss_db` | 4 | `crates/biosphere-authoring-forge/src/bio_acoustics.rs:156` | 3d | Zero-heap curved-ray atmospheric attenuation, nighttime inversion ducting & forest scattering evaluator (20 Hz). |
| `nighttime_inversion_duct_reduces_transmission_loss_by_over_15db_vs_daytime_lapse` | 0 | `crates/biosphere-authoring-forge/src/bio_acoustics.rs:197` | - |  |
| `step_hygromorph_bilayers` | 4 | `crates/biosphere-authoring-forge/src/biosphere_horizons.rs:254` | - | Zero-heap Timoshenko–Reyssat hygromorph bilayer curvature & Washburn imbibition stepper (20 Hz). |
| `step_eucalypt_bvoc_blue_haze` | 4 | `crates/biosphere-authoring-forge/src/biosphere_horizons.rs:309` | - | Zero-heap Guenther MEGAN *Eucalyptus* BVOC & Blue-Haze optical depth stepper (20 Hz). |
| `eval_underwater_cdom_and_snell_window` | 1 | `crates/biosphere-authoring-forge/src/biosphere_horizons.rs:363` | - | Zero-heap underwater CDOM tannin blackwater 6-band absorption & chromatic Snell's Window evaluator. |
| `eval_brewster_polarization_and_nocturnal_sky` | 3 | `crates/biosphere-authoring-forge/src/biosphere_horizons.rs:388` | - | Zero-heap Brewster-angle Fresnel polarization & Krisciunas–Schaefer nocturnal sky radiance evaluator. |
| `step_wet_sand_dilatancy` | 3 | `crates/biosphere-authoring-forge/src/biosphere_horizons.rs:429` | - | Zero-heap wet beach sand Reynolds dilatancy footprint halo & bearing boost stepper (64 Hz). |
| `hygromorph_bilayer_curls_on_dryness_and_eucalypt_bvoc_generates_blue_haze` | 0 | `crates/biosphere-authoring-forge/src/biosphere_horizons.rs:481` | - |  |
| `wet_sand_dilatancy_produces_bright_footprint_halo_and_brewster_polarotaxis` | 0 | `crates/biosphere-authoring-forge/src/biosphere_horizons.rs:523` | - |  |
| `impl Default for BotanicalLimits::default` | 0 | `crates/biosphere-authoring-forge/src/botanical_junction.rs:32` | - |  |
| `impl BotanicalRecipe::validate` | 2 | `crates/biosphere-authoring-forge/src/botanical_junction.rs:61` | - |  |
| `sub3` | 2 | `crates/biosphere-authoring-forge/src/botanical_junction.rs:119` | - |  |
| `add3` | 2 | `crates/biosphere-authoring-forge/src/botanical_junction.rs:124` | - |  |
| `scale3` | 2 | `crates/biosphere-authoring-forge/src/botanical_junction.rs:129` | - |  |
| `dot3` | 2 | `crates/biosphere-authoring-forge/src/botanical_junction.rs:134` | - |  |
| `cross3` | 2 | `crates/biosphere-authoring-forge/src/botanical_junction.rs:139` | - |  |
| `len3` | 1 | `crates/biosphere-authoring-forge/src/botanical_junction.rs:148` | - |  |
| `normalize3` | 1 | `crates/biosphere-authoring-forge/src/botanical_junction.rs:153` | - |  |
| `compute_pipe_model_radii_zero_heap` | 4 | `crates/biosphere-authoring-forge/src/botanical_junction.rs:163` | - | Computes Da Vinci pipe-model radii ($r_{\text{parent}}^n = \sum r_{\text{child}}^n$) bottom-up in zero heap. |
| `evaluate_botanical_growth` | 2 | `crates/biosphere-authoring-forge/src/botanical_junction.rs:214` | 3d | Evaluates 3D space colonization, Da Vinci pipe-model cross-sectional radii ($r^n = \sum r_i^n$), |
| `impl MultiJunctionSpec::estimated_voxels` | 1 | `crates/biosphere-authoring-forge/src/botanical_junction.rs:422` | - |  |
| `impl Default for MultiJunctionBudget::default` | 0 | `crates/biosphere-authoring-forge/src/botanical_junction.rs:449` | - |  |
| `impl fmt::Display for MultiJunctionError::fmt` | 2 | `crates/biosphere-authoring-forge/src/botanical_junction.rs:491` | - |  |
| `child_dir` | 2 | `crates/biosphere-authoring-forge/src/botanical_junction.rs:520` | - |  |
| `weld_multi_junction` | 2 | `crates/biosphere-authoring-forge/src/botanical_junction.rs:532` | - | Welds `1..=12` child branches onto a parent trunk/branch collar with SDF fillet blending, |
| `evaluate_botanical_growth_supports_arbitrary_n_organs_and_ddg_normals` | 0 | `crates/biosphere-authoring-forge/src/botanical_junction.rs:796` | - |  |
| `weld_multi_junction_welds_four_child_branches_with_uv_seams` | 0 | `crates/biosphere-authoring-forge/src/botanical_junction.rs:850` | - |  |
| `evaluate_vogel_phyllotaxis_and_vernation_zero_heap` | 5 | `crates/biosphere-authoring-forge/src/botanical_morph_hydraulics.rs:185` | - | Populates Vogel golden-angle spiral phyllotaxis primordia and evaluates fern circinate vernation curvature. |
| `step_xylem_cavitation_and_wilt` | 3 | `crates/biosphere-authoring-forge/src/botanical_morph_hydraulics.rs:221` | - | Zero-heap Pammenter–Vander Willigen xylem cavitation ($P_{50}$) & VPD leaf-wilting tensor update (20 Hz). |
| `eval_prospect_leaf_emf_bands` | 5 | `crates/biosphere-authoring-forge/src/botanical_morph_hydraulics.rs:274` | graph | Zero-heap 6-band PROSPECT leaf reflectance/transmittance & Red-Edge Inflection Point (`REIP`) synthesizer for `Q42EMF64`. |
| `xylem_cavitation_triggers_wilting_and_prospect_shifts_red_edge_on_senescence` | 0 | `crates/biosphere-authoring-forge/src/botanical_morph_hydraulics.rs:329` | graph |  |
| `step_dinoflagellate_bioluminescence` | 5 | `crates/biosphere-authoring-forge/src/capillary_intertidal.rs:160` | - | Zero-heap dinoflagellate wake shear-stress kinetics into `Q42EMF64` Band 1 (`Blue`, 64 Hz). |
| `step_water_strider_meniscus` | 4 | `crates/biosphere-authoring-forge/src/capillary_intertidal.rs:204` | physics | Zero-heap Gerridae water-strider meniscus support & dipolar vortex propulsion stepper (64 Hz). |
| `water_strider_meniscus_supports_weight_and_dinoflagellates_flash_under_wave_shear` | 0 | `crates/biosphere-authoring-forge/src/capillary_intertidal.rs:251` | - |  |
| `impl Default for Holographic10dEditLimits::default` | 0 | `crates/biosphere-authoring-forge/src/containers_10d_m64.rs:30` | - |  |
| `read_u16_le` | 2 | `crates/biosphere-authoring-forge/src/containers_10d_m64.rs:63` | - |  |
| `read_u32_le` | 2 | `crates/biosphere-authoring-forge/src/containers_10d_m64.rs:68` | - |  |
| `read_u64_le` | 2 | `crates/biosphere-authoring-forge/src/containers_10d_m64.rs:73` | - |  |
| `inspect_holographic_10d_v2` | 2 | `crates/biosphere-authoring-forge/src/containers_10d_m64.rs:88` | - | Inspects a `.10d` v2 container without blocking Holographic 10D v2 (`HOLO 0x0306`), `SDFB`, `SKL2`, |
| `replace_10d_section_preserving_holo_v2` | 4 | `crates/biosphere-authoring-forge/src/containers_10d_m64.rs:156` | - | Replaces a section's payload of identical length inside a `.10d` v2 container while preserving |
| `impl TerrainOperation::parse` | 1 | `crates/biosphere-authoring-forge/src/containers_10d_m64.rs:191` | - |  |
| `impl TerrainOperation::code` | 1 | `crates/biosphere-authoring-forge/src/containers_10d_m64.rs:201` | - |  |
| `impl TerrainFalloff::parse` | 1 | `crates/biosphere-authoring-forge/src/containers_10d_m64.rs:222` | - |  |
| `impl TerrainFalloff::code` | 1 | `crates/biosphere-authoring-forge/src/containers_10d_m64.rs:231` | - |  |
| `finite_f32` | 1 | `crates/biosphere-authoring-forge/src/containers_10d_m64.rs:258` | - |  |
| `project_metres_f32_checked` | 2 | `crates/biosphere-authoring-forge/src/containers_10d_m64.rs:266` | - |  |
| `project_weight_f32` | 1 | `crates/biosphere-authoring-forge/src/containers_10d_m64.rs:285` | - |  |
| `impl TerrainStrokeDraft::validate` | 1 | `crates/biosphere-authoring-forge/src/containers_10d_m64.rs:296` | - |  |
| `impl TerrainStrokeDraft::apply_to_millimetre_grid_zero_heap` | 5 | `crates/biosphere-authoring-forge/src/containers_10d_m64.rs:362` | - | Evaluates the brush stroke directly onto an integer-millimetre elevation grid (`elevations_mm`), |
| `terrain_stroke_enforces_half_mm_narrowing_and_modifies_mm_grid` | 0 | `crates/biosphere-authoring-forge/src/containers_10d_m64.rs:435` | - |  |
| `holographic_10d_v2_inspector_preserves_holo_sdfb_skl2_sections` | 0 | `crates/biosphere-authoring-forge/src/containers_10d_m64.rs:457` | - |  |
| `crc32c_castagnoli` | 1 | `crates/biosphere-authoring-forge/src/corridor_continuum_e64.rs:25` | - | Castagnoli reflected CRC-32C (`poly = 0x82F6_3B78`, init `0xFFFF_FFFF`, final XOR `0xFFFF_FFFF`). |
| `crc32c_castagnoli_update` | 2 | `crates/biosphere-authoring-forge/src/corridor_continuum_e64.rs:31` | - | Incremental Castagnoli CRC-32C state update (unfinalized state). |
| `read_u16_le` | 2 | `crates/biosphere-authoring-forge/src/corridor_continuum_e64.rs:43` | - |  |
| `read_i16_le` | 2 | `crates/biosphere-authoring-forge/src/corridor_continuum_e64.rs:48` | - |  |
| `read_u32_le` | 2 | `crates/biosphere-authoring-forge/src/corridor_continuum_e64.rs:53` | - |  |
| `read_f32_le` | 2 | `crates/biosphere-authoring-forge/src/corridor_continuum_e64.rs:58` | - |  |
| `read_u64_le` | 2 | `crates/biosphere-authoring-forge/src/corridor_continuum_e64.rs:63` | - |  |
| `impl Default for E64Header::default` | 0 | `crates/biosphere-authoring-forge/src/corridor_continuum_e64.rs:110` | - |  |
| `impl E64Header::to_le_bytes` | 1 | `crates/biosphere-authoring-forge/src/corridor_continuum_e64.rs:128` | - | Serializes this 64-byte header into canonical little-endian bytes. |
| `impl E64Header::from_le_bytes` | 1 | `crates/biosphere-authoring-forge/src/corridor_continuum_e64.rs:146` | - | Safely decodes a 64-byte little-endian buffer into an [`E64Header`]. |
| `impl E64Header::compute_crc32c` | 1 | `crates/biosphere-authoring-forge/src/corridor_continuum_e64.rs:194` | - | Computes the Castagnoli CRC-32C covering bytes `0x00..0x38` and `0x3C..0x40`. |
| `impl E64Header::update_crc` | 1 | `crates/biosphere-authoring-forge/src/corridor_continuum_e64.rs:202` | - | Recomputes and stores `header_crc32c`. |
| `impl E64Header::validate` | 1 | `crates/biosphere-authoring-forge/src/corridor_continuum_e64.rs:207` | - | Validates magic, version, header size, finite bounds, and CRC-32C checksum. |
| `impl Default for E64HoloRecord::default` | 0 | `crates/biosphere-authoring-forge/src/corridor_continuum_e64.rs:278` | - |  |
| `impl E64HoloRecord::to_le_bytes` | 1 | `crates/biosphere-authoring-forge/src/corridor_continuum_e64.rs:302` | - | Serializes this 64-byte holographic record into canonical little-endian bytes. |
| `impl E64HoloRecord::from_le_bytes` | 1 | `crates/biosphere-authoring-forge/src/corridor_continuum_e64.rs:333` | - | Safely decodes a 64-byte little-endian buffer into an [`E64HoloRecord`]. |
| `impl Default for E64LutEntry::default` | 0 | `crates/biosphere-authoring-forge/src/corridor_continuum_e64.rs:432` | - |  |
| `impl E64LutEntry::to_le_bytes` | 1 | `crates/biosphere-authoring-forge/src/corridor_continuum_e64.rs:462` | - | Serializes this 64-byte LUT record into canonical little-endian bytes. |
| `impl E64LutEntry::from_le_bytes` | 1 | `crates/biosphere-authoring-forge/src/corridor_continuum_e64.rs:493` | - | Safely decodes a 64-byte little-endian buffer into an [`E64LutEntry`]. |
| `impl E64LutEntry::compute_crc32c` | 1 | `crates/biosphere-authoring-forge/src/corridor_continuum_e64.rs:535` | - | Computes CRC-32C over bytes `0..60`. |
| `impl E64LutEntry::update_crc` | 1 | `crates/biosphere-authoring-forge/src/corridor_continuum_e64.rs:541` | - | Updates `entry_crc32c` with the computed CRC-32C. |
| `impl E64LutEntry::validate` | 1 | `crates/biosphere-authoring-forge/src/corridor_continuum_e64.rs:546` | - | Validates porosity bounds and CRC-32C checksum. |
| `impl Default for E64PointRecord::default` | 0 | `crates/biosphere-authoring-forge/src/corridor_continuum_e64.rs:591` | - |  |
| `impl E64PointRecord::unpack_normal` | 1 | `crates/biosphere-authoring-forge/src/corridor_continuum_e64.rs:612` | 3d | Unpacks the quantized surface normal vector as `[f32; 3]`. |
| `impl E64PointRecord::pack_normal` | 2 | `crates/biosphere-authoring-forge/src/corridor_continuum_e64.rs:623` | 3d | Quantizes and stores a surface normal vector `[f32; 3]`. |
| `impl E64PointRecord::to_le_bytes` | 1 | `crates/biosphere-authoring-forge/src/corridor_continuum_e64.rs:632` | - | Serializes this 64-byte point record into canonical little-endian bytes. |
| `impl E64PointRecord::from_le_bytes` | 1 | `crates/biosphere-authoring-forge/src/corridor_continuum_e64.rs:652` | - | Safely decodes a 64-byte little-endian buffer into an [`E64PointRecord`]. |
| `impl Default for E64ChunkDirectoryEntry::default` | 0 | `crates/biosphere-authoring-forge/src/corridor_continuum_e64.rs:707` | - |  |
| `impl E64ChunkDirectoryEntry::to_le_bytes` | 1 | `crates/biosphere-authoring-forge/src/corridor_continuum_e64.rs:726` | - | Serializes this 64-byte chunk directory entry into canonical little-endian bytes. |
| `impl E64ChunkDirectoryEntry::from_le_bytes` | 1 | `crates/biosphere-authoring-forge/src/corridor_continuum_e64.rs:743` | - | Safely decodes a 64-byte little-endian buffer into an [`E64ChunkDirectoryEntry`]. |
| `impl E64ChunkDirectoryEntry::compute_crc32c` | 1 | `crates/biosphere-authoring-forge/src/corridor_continuum_e64.rs:768` | - | Computes CRC-32C over bytes `0..60`. |
| `impl E64ChunkDirectoryEntry::update_crc` | 1 | `crates/biosphere-authoring-forge/src/corridor_continuum_e64.rs:774` | - | Updates `entry_crc32c`. |
| `impl E64ChunkDirectoryEntry::validate` | 1 | `crates/biosphere-authoring-forge/src/corridor_continuum_e64.rs:779` | - | Validates the entry CRC-32C checksum. |
| `hilbert_rot` | 5 | `crates/biosphere-authoring-forge/src/corridor_continuum_e64.rs:793` | - |  |
| `xy_to_hilbert` | 3 | `crates/biosphere-authoring-forge/src/corridor_continuum_e64.rs:804` | - | Converts 2D chunk grid coordinates `(x, y)` to a 1D Hilbert index of `order` bits per axis (`1..=31`). |
| `hilbert_to_xy` | 2 | `crates/biosphere-authoring-forge/src/corridor_continuum_e64.rs:821` | - | Converts a 1D Hilbert index `d` back to 2D grid coordinates `(x, y)` for `order` in `1..=31`. |
| `impl SurfaceMaterialKind::tire_friction` | 1 | `crates/biosphere-authoring-forge/src/corridor_continuum_e64.rs:874` | - | Friction coefficient against rubber tires. |
| `impl SurfaceMaterialKind::rolling_resistance` | 1 | `crates/biosphere-authoring-forge/src/corridor_continuum_e64.rs:891` | - | Rolling resistance coefficient. |
| `impl SurfaceMaterialKind::infer_from_lithology` | 2 | `crates/biosphere-authoring-forge/src/corridor_continuum_e64.rs:907` | - | Infers surface material from a lithology / biome descriptor string. |
| `impl SoilLayerParameters::humic_root_mat` | 0 | `crates/biosphere-authoring-forge/src/corridor_continuum_e64.rs:942` | - |  |
| `impl SoilLayerParameters::loam` | 0 | `crates/biosphere-authoring-forge/src/corridor_continuum_e64.rs:953` | - |  |
| `impl SoilLayerParameters::illuvial_clay` | 0 | `crates/biosphere-authoring-forge/src/corridor_continuum_e64.rs:964` | - |  |
| `impl SoilLayerParameters::saprolite` | 0 | `crates/biosphere-authoring-forge/src/corridor_continuum_e64.rs:975` | - |  |
| `impl SoilLayerParameters::bedrock` | 0 | `crates/biosphere-authoring-forge/src/corridor_continuum_e64.rs:986` | - |  |
| `impl Default for SoilProfile::default` | 0 | `crates/biosphere-authoring-forge/src/corridor_continuum_e64.rs:1005` | - |  |
| `impl SoilProfile::standard_stratigraphy` | 1 | `crates/biosphere-authoring-forge/src/corridor_continuum_e64.rs:1012` | - | Constructs a 6-layer profile around a dominant surface horizon. |
| `impl SoilProfile::surface` | 1 | `crates/biosphere-authoring-forge/src/corridor_continuum_e64.rs:1027` | - | Returns the surface epipedon layer (`0-5 cm`). |
| `impl StudySiteDescriptor::validate` | 1 | `crates/biosphere-authoring-forge/src/corridor_continuum_e64.rs:1047` | - | Validates site coordinates, elevation bounds, rainfall, and non-empty labels. |
| `impl StudySiteDescriptor::nominal_elevation_m` | 1 | `crates/biosphere-authoring-forge/src/corridor_continuum_e64.rs:1082` | - | Nominal mid-point elevation in metres. |
| `impl RegionalCorridorWorld::from_sites` | 1 | `crates/biosphere-authoring-forge/src/corridor_continuum_e64.rs:1127` | - | Constructs a corridor world from caller-supplied [`StudySiteDescriptor`] records. |
| `impl RegionalCorridorWorld::from_sites_json` | 1 | `crates/biosphere-authoring-forge/src/corridor_continuum_e64.rs:1178` | - | Parses UTF-8 JSON (array of [`StudySiteDescriptor`] or `{"sites": [...]}`) into a world. |
| `impl RegionalCorridorWorld::assign_lod_with_hysteresis` | 3 | `crates/biosphere-authoring-forge/src/corridor_continuum_e64.rs:1193` | - | Evaluates LOD assignment with hysteresis promotion/demotion thresholds. |
| `impl RegionalCorridorWorld::chunk_coord_to_hilbert` | 3 | `crates/biosphere-authoring-forge/src/corridor_continuum_e64.rs:1260` | - | Maps signed chunk grid coordinates to 2D Hilbert index using a biased grid offset. |
| `impl RegionalCorridorWorld::hilbert_to_chunk_coord` | 2 | `crates/biosphere-authoring-forge/src/corridor_continuum_e64.rs:1269` | - | Maps a 2D Hilbert index back to signed chunk grid coordinates `[cx, cz]`. |
| `impl RegionalCorridorWorld::update_active_resident_ring` | 4 | `crates/biosphere-authoring-forge/src/corridor_continuum_e64.rs:1276` | - | Updates `active_resident_ring` around `(observer_x_m, observer_z_m)` with hysteresis LODs. |
| `impl RegionalCorridorWorld::sample_elevation_and_material` | 3 | `crates/biosphere-authoring-forge/src/corridor_continuum_e64.rs:1349` | 3d | Evaluates smooth corridor elevation, surface normal, and material at `(wx_m, wz_m)`. |
| `impl RegionalCorridorWorld::sample_elevation_scalar` | 3 | `crates/biosphere-authoring-forge/src/corridor_continuum_e64.rs:1369` | - |  |
| `impl RegionalCorridorWorld::locate_nearest_site` | 3 | `crates/biosphere-authoring-forge/src/corridor_continuum_e64.rs:1400` | - | Finds the nearest study site and Euclidean distance in metres. |
| `impl Default for LoupeDissectionState::default` | 0 | `crates/biosphere-authoring-forge/src/corridor_continuum_e64.rs:1454` | - |  |
| `impl SpecimenLoupeDissection::new` | 2 | `crates/biosphere-authoring-forge/src/corridor_continuum_e64.rs:1491` | - | Creates a specimen loupe dissection session for `taxon_slug` with caller-supplied organs. |
| `impl SpecimenLoupeDissection::focus_organ` | 2 | `crates/biosphere-authoring-forge/src/corridor_continuum_e64.rs:1501` | semantics | Focuses an organ by slug and selects its ontology CURIE. |
| `impl SpecimenLoupeDissection::set_organ_peel` | 3 | `crates/biosphere-authoring-forge/src/corridor_continuum_e64.rs:1513` | - | Applies an anatomical peel offset `[0.0, 1.0]` to an organ part. |
| `impl SpecimenLoupeDissection::toggle_organ_visibility` | 2 | `crates/biosphere-authoring-forge/src/corridor_continuum_e64.rs:1528` | - | Toggles visibility of a named organ layer. |
| `impl SpecimenLoupeDissection::set_scale` | 2 | `crates/biosphere-authoring-forge/src/corridor_continuum_e64.rs:1539` | - | Switches biological magnification scale (`1..=5`) and updates default layer visibility. |
| `impl ContinuumExplorationSession::new` | 2 | `crates/biosphere-authoring-forge/src/corridor_continuum_e64.rs:1608` | - | Initializes an exploration session at the first site of `world`. |
| `impl ContinuumExplorationSession::step_tick` | 3 | `crates/biosphere-authoring-forge/src/corridor_continuum_e64.rs:1636` | - | Advances the exploration session by `dt_s` seconds and refreshes the resident Hilbert ring. |
| `sample_sites` | 0 | `crates/biosphere-authoring-forge/src/corridor_continuum_e64.rs:1857` | - |  |
| `binary_64_byte_records_roundtrip_and_detect_corruption` | 0 | `crates/biosphere-authoring-forge/src/corridor_continuum_e64.rs:1883` | - |  |
| `hilbert_bijection_and_hysteresis_lod_behave_deterministically` | 0 | `crates/biosphere-authoring-forge/src/corridor_continuum_e64.rs:1938` | - |  |
| `continuum_exploration_session_dismount_and_loupe_organ_peel` | 0 | `crates/biosphere-authoring-forge/src/corridor_continuum_e64.rs:1978` | - |  |
| `step_vegetation_trampling` | 5 | `crates/biosphere-authoring-forge/src/ecological_persistence.rs:117` | - | Zero-heap Cole elasto-plastic trampling & `.m64` (`GRM3`) game-trail compaction stepper (20 Hz). |
| `step_pelage_debris_and_epizoochory` | 7 | `crates/biosphere-authoring-forge/src/ecological_persistence.rs:168` | - | Zero-heap Couvreur epizoochory burr dispersal & pelage mud/snow loading stepper (20 Hz). |
| `step_plant_wound_kino_and_galls` | 2 | `crates/biosphere-authoring-forge/src/ecological_persistence.rs:215` | - | Steps Australian bloodwood kino Bingham-film resin exudation & larval IAA/CK gall morphogenesis (20 Hz). |
| `repeated_fauna_passes_wear_persistent_m64_game_trail_and_bloodwood_bleeds_kino` | 0 | `crates/biosphere-authoring-forge/src/ecological_persistence.rs:248` | - |  |
| `evaluate_fauna_cpg_locomotion_zero_heap` | 5 | `crates/biosphere-authoring-forge/src/fauna_flora_extensions.rs:63` | - | Evaluates zero-heap Central Pattern Generator (`CPG`) kinematics for tetrapods, saltatorial |
| `evaluate_undulatory_spine_curvature` | 6 | `crates/biosphere-authoring-forge/src/fauna_flora_extensions.rs:168` | - | Evaluates serpentine / carangiform lateral spine curvature $\kappa(s, t)$ (in $\text{m}^{-1}$) |
| `evaluate_isochoric_muscle_belly_deformation` | 6 | `crates/biosphere-authoring-forge/src/fauna_flora_extensions.rs:204` | physics | Evaluates volume-preserving ($\det \mathbf{F} = \lambda_1 \lambda_2 \lambda_3 = 1$) muscle belly |
| `evaluate_pelage_plumage_hydro_thermal_response` | 5 | `crates/biosphere-authoring-forge/src/fauna_flora_extensions.rs:253` | - | Evaluates mammalian pelage (fur) or avian plumage response to wetting, cold piloerection, |
| `evaluate_root_buttress_and_epiphyte_ecology` | 12 | `crates/biosphere-authoring-forge/src/fauna_flora_extensions.rs:305` | - | Evaluates Da Vinci root collar accumulation, fluted windward/tension buttress flare at azimuth |
| `macropod_saltatorial_hop_stores_achilles_tendon_energy_and_isochoric_muscle_bulges` | 0 | `crates/biosphere-authoring-forge/src/fauna_flora_extensions.rs:372` | - |  |
| `root_buttress_resists_windthrow_and_pelage_clumps_when_soaked` | 0 | `crates/biosphere-authoring-forge/src/fauna_flora_extensions.rs:403` | - |  |
| `step_fauna_respiration` | 4 | `crates/biosphere-authoring-forge/src/fauna_physio_sensory.rs:195` | - | Zero-heap allometric respiration cycle & Clausius–Clapeyron breath condensation stepper (64 Hz). |
| `step_vascular_thermoregulation_lwir` | 4 | `crates/biosphere-authoring-forge/src/fauna_physio_sensory.rs:276` | - | Evaluates vascular thermoregulation, counter-current exchange, macropod forearm saliva cooling, |
| `eval_bio_adhesive_pad_capacity` | 4 | `crates/biosphere-authoring-forge/src/fauna_physio_sensory.rs:312` | - | Zero-heap gecko Kendall peel / tree-frog wet-pad adhesion evaluator for `ik_contact.rs` (64 Hz). |
| `eval_quantum_and_emf_receptors` | 6 | `crates/biosphere-authoring-forge/src/fauna_physio_sensory.rs:356` | - | Zero-heap `L6` Cry4 quantum radical-pair magnetoreception, platypus/shark electro-sense & pit-viper IR evaluator (20 Hz). |
| `cold_air_respiration_condenses_plume_and_avian_cry4_plus_platypus_electro_sense_fire` | 0 | `crates/biosphere-authoring-forge/src/fauna_physio_sensory.rs:431` | - |  |
| `step_mycelium_foraging_and_anastomosis_zero_heap` | 9 | `crates/biosphere-authoring-forge/src/funga_mycelium.rs:135` | graph | Zero-heap 3D hyphal foraging, apical branching, and lateral anastomosis solver. |
| `impl FungalFruitingBodySpec::ghost_fungus_omphalotus` | 0 | `crates/biosphere-authoring-forge/src/funga_mycelium.rs:341` | - | Preset for the Australian Ghost Fungus (*Omphalotus nidiformis*): pleurotoid fan/funnel |
| `impl FungalFruitingBodySpec::evaluate_gravitropic_stipe_frame` | 2 | `crates/biosphere-authoring-forge/src/funga_mycelium.rs:362` | - | Evaluates the negative-gravitropic stipe centerline `[x, y, z]` and tangent at normalized |
| `impl FungalFruitingBodySpec::evaluate_turing_lamellae_at` | 3 | `crates/biosphere-authoring-forge/src/funga_mycelium.rs:400` | - | Evaluates Turing-bifurcating gill (`lamellae`) count and surface relief at radial distance |
| `impl FungalFruitingBodySpec::evaluate_spore_plume_concentration` | 6 | `crates/biosphere-authoring-forge/src/funga_mycelium.rs:424` | physics | Evaluates ballistic Buller's drop basidiospore discharge range, Stokes terminal settling |
| `impl FungalFruitingBodySpec::synthesize_bioluminescent_emf_v4_cell` | 3 | `crates/biosphere-authoring-forge/src/funga_mycelium.rs:457` | 3d | Synthesizes a 64-byte (`16 × f32`) `Q42EMF64` spectral cell for fungal bioluminescence |
| `evaluate_fungal_wood_decay_modulus` | 5 | `crates/biosphere-authoring-forge/src/funga_mycelium.rs:490` | physics | Evaluates progressive enzymatic wood-decay softening (white-rot / brown-rot) on fallen logs |
| `mycelium_foraging_creates_anastomosis_betti_loops_and_colonizes_roots` | 0 | `crates/biosphere-authoring-forge/src/funga_mycelium.rs:519` | - |  |
| `turing_lamellae_bifurcate_and_ghost_fungus_emits_525nm_emf_cell` | 0 | `crates/biosphere-authoring-forge/src/funga_mycelium.rs:595` | - |  |
| `step_physarum_network` | 5 | `crates/biosphere-authoring-forge/src/funga_slime_lichen.rs:119` | graph | Zero-heap Tero–Alim *Physarum* Poiseuille network solver (20 Hz, caller-allocated pressure scratch). |
| `step_splash_cup_peridioles` | 4 | `crates/biosphere-authoring-forge/src/funga_slime_lichen.rs:182` | - | Steps *Cyathus* splash-cup raindrop ballistic ejection and funicular hapteron tetherball wrapping around stems (64 Hz). |
| `step_fairy_ring_and_lichen_grid` | 6 | `crates/biosphere-authoring-forge/src/funga_slime_lichen.rs:236` | - | Zero-heap 2D Gray–Scott fairy-ring PDE, Seminara lichen weathering & *Coprinus* deliquescence stepper (20 Hz). |
| `physarum_reinforces_active_vein_and_cyathus_peridiole_wraps_stem` | 0 | `crates/biosphere-authoring-forge/src/funga_slime_lichen.rs:306` | - |  |
| `impl PorousMaterialClass::parameters` | 1 | `crates/biosphere-authoring-forge/src/hydro_surface_coupling.rs:40` | - | Returns `(capillary_absorption_rate, drying_rate, max_albedo_darkening_fraction, max_capillary_rise_m)`. |
| `evaluate_shallow_water_obstacle_interaction_zero_heap` | 7 | `crates/biosphere-authoring-forge/src/hydro_surface_coupling.rs:80` | - | Evaluates 2D Saint-Venant / Manning shallow-water channel flow and its hydrodynamic wake, |
| `evaluate_washburn_porous_wetting_and_optics` | 8 | `crates/biosphere-authoring-forge/src/hydro_surface_coupling.rs:177` | - | Steps Washburn porous capillary wetting & evaporative drying hysteresis, and computes the |
| `shallow_water_rapids_generate_bow_wake_karman_vortices_and_washburn_wet_darkening` | 0 | `crates/biosphere-authoring-forge/src/hydro_surface_coupling.rs:233` | - |  |
| `impl Default for HydrometeorState::default` | 0 | `crates/biosphere-authoring-forge/src/hydrometeor_cryosphere.rs:80` | - |  |
| `evaluate_hydrometeor_cryosphere_effects_zero_heap` | 6 | `crates/biosphere-authoring-forge/src/hydrometeor_cryosphere.rs:153` | 3d, graph | Evaluates all hydrometeor (rain, fog, snow) and cryosphere (hoar frost, rime, glaze ice, icicles, |
| `nakaya_stellar_dendrites_and_hoar_frost_vs_rime_icing_distinguished` | 0 | `crates/biosphere-authoring-forge/src/hydrometeor_cryosphere.rs:368` | - |  |
| `freezing_rain_forms_glaze_ice_icicles_and_black_ice_friction_collapse` | 0 | `crates/biosphere-authoring-forge/src/hydrometeor_cryosphere.rs:430` | - |  |
| `impl Default for IkContactResult::default` | 0 | `crates/biosphere-authoring-forge/src/ik_contact.rs:51` | - |  |
| `dot3` | 2 | `crates/biosphere-authoring-forge/src/ik_contact.rs:78` | - |  |
| `len3` | 1 | `crates/biosphere-authoring-forge/src/ik_contact.rs:83` | - |  |
| `sub3` | 2 | `crates/biosphere-authoring-forge/src/ik_contact.rs:88` | - |  |
| `add3` | 2 | `crates/biosphere-authoring-forge/src/ik_contact.rs:93` | - |  |
| `scale3` | 2 | `crates/biosphere-authoring-forge/src/ik_contact.rs:98` | - |  |
| `cross3` | 2 | `crates/biosphere-authoring-forge/src/ik_contact.rs:103` | - |  |
| `normalize3_or` | 2 | `crates/biosphere-authoring-forge/src/ik_contact.rs:112` | - |  |
| `solve_terrain_foot_contact_zero_heap` | 5 | `crates/biosphere-authoring-forge/src/ik_contact.rs:122` | numerics | Solves zero-heap terrain-conforming foot-contact inverse kinematics. |
| `solve_arthropod_terrain_ik_batch_zero_heap` | 9 | `crates/biosphere-authoring-forge/src/ik_contact.rs:236` | numerics | Zero-heap coupled arthropod gait + terrain foot-contact IK solver across all appendages (`6..=16` legs). |
| `sample_spec` | 0 | `crates/biosphere-authoring-forge/src/ik_contact.rs:308` | - |  |
| `ik_prevents_substrate_penetration_and_aligns_to_slope` | 0 | `crates/biosphere-authoring-forge/src/ik_contact.rs:320` | - |  |
| `coupled_arthropod_terrain_ik_batch_solves_all_arachnid_legs` | 0 | `crates/biosphere-authoring-forge/src/ik_contact.rs:337` | - |  |
| `step_thixotropic_mire_contact` | 10 | `crates/biosphere-authoring-forge/src/pedology_thixotropy.rs:117` | physics | Zero-heap Coussot thixotropic viscosity update & fauna IK mire pullout force evaluator (64 Hz). |
| `step_desiccation_fracture_network` | 4 | `crates/biosphere-authoring-forge/src/pedology_thixotropy.rs:210` | - | Zero-heap desiccation crack aperture & $90^\circ$ T-to-$120^\circ$ Y-junction relaxation stepper (20 Hz). |
| `thixotropic_mud_shears_thin_and_generates_cavitation_bounded_suction_mire_force` | 0 | `crates/biosphere-authoring-forge/src/pedology_thixotropy.rs:258` | physics |  |
| `step_pyro_botany_stems` | 7 | `crates/biosphere-authoring-forge/src/pyro_botany.rs:130` | - | Zero-heap pyro-botanical stem heating, Van Wagner scorch/crown check & epicormic update (20 Hz). |
| `step_serotinous_follicles` | 5 | `crates/biosphere-authoring-forge/src/pyro_botany.rs:227` | - | Zero-heap serotinous *Banksia*/*Hakea* follicle thermal rupture & post-fire hygroscopic seed release stepper (20 Hz). |
| `evaluate_pyrocumulus_column_zero_heap` | 2 | `crates/biosphere-authoring-forge/src/pyro_botany.rs:277` | - | Evaluates Modified Byram convective number $N_c$, pyrocumulus (`pyroCu`) LCL blow-up, and DeBano hydrophobic ash. |
| `stringybark_insulates_cambium_for_epicormic_fuzzy_tree_resprouting_and_banksia_serotiny_opens` | 0 | `crates/biosphere-authoring-forge/src/pyro_botany.rs:313` | - |  |
| `impl TransformInstance6Dof::from_translation_axis_angle` | 6 | `crates/biosphere-authoring-forge/src/sector_scene_holosonic.rs:45` | - | Builds a 6-DoF transform from translation, unit rotation axis, and angle in radians. |
| `impl TransformInstance6Dof::max_scale` | 1 | `crates/biosphere-authoring-forge/src/sector_scene_holosonic.rs:73` | - | Maximum scalar scale factor across X/Y/Z axes for conservative sphere bounds. |
| `impl CullFrustum::from_view_proj` | 2 | `crates/biosphere-authoring-forge/src/sector_scene_holosonic.rs:104` | 3d, numerics | Extracts normalized Gribb–Hartmann frustum planes from a column-major 4x4 `view_proj` matrix |
| `impl CullFrustum::intersects_sphere` | 3 | `crates/biosphere-authoring-forge/src/sector_scene_holosonic.rs:162` | 3d | Tests whether a world-space bounding sphere intersects or lies inside the frustum. |
| `impl BiosphereSectorSceneGraph::new` | 1 | `crates/biosphere-authoring-forge/src/sector_scene_holosonic.rs:194` | graph | Creates an empty sector scene graph for `sector_slug`. |
| `impl BiosphereSectorSceneGraph::register_archetype` | 2 | `crates/biosphere-authoring-forge/src/sector_scene_holosonic.rs:204` | - | Registers a Mode-A archetype (`AREF`), rejecting duplicate `archetype_id` or invalid bounds. |
| `impl BiosphereSectorSceneGraph::spawn_instance` | 2 | `crates/biosphere-authoring-forge/src/sector_scene_holosonic.rs:224` | - | Spawns a 6-DoF transform instance (`INST`) bound to a registered `AREF` archetype. |
| `impl BiosphereSectorSceneGraph::set_physiological_override` | 2 | `crates/biosphere-authoring-forge/src/sector_scene_holosonic.rs:251` | - | Attaches or replaces a physiological override (`IOVR`) for an existing instance. |
| `impl BiosphereSectorSceneGraph::cull_frustum_and_distance` | 3 | `crates/biosphere-authoring-forge/src/sector_scene_holosonic.rs:275` | 3d | Performs frustum and distance culling with LOD selection across all `INST` records. |
| `impl BiosphereSectorSceneGraph::manifest_sha256_digest` | 1 | `crates/biosphere-authoring-forge/src/sector_scene_holosonic.rs:334` | - | Computes a deterministic SHA-256 manifest digest across `AREF`, `INST`, and `IOVR` tables. |
| `impl BiosphereSectorSceneGraph::manifest_sha256_hex` | 1 | `crates/biosphere-authoring-forge/src/sector_scene_holosonic.rs:392` | - | Returns the hex-encoded SHA-256 manifest digest. |
| `hash21` | 3 | `crates/biosphere-authoring-forge/src/sector_scene_holosonic.rs:427` | - |  |
| `smooth_noise` | 3 | `crates/biosphere-authoring-forge/src/sector_scene_holosonic.rs:433` | - |  |
| `toroidal_fbm` | 4 | `crates/biosphere-authoring-forge/src/sector_scene_holosonic.rs:448` | - |  |
| `synthesize_biome_pbr_maps` | 3 | `crates/biosphere-authoring-forge/src/sector_scene_holosonic.rs:468` | 3d | Synthesizes deterministic normal, roughness, albedo, and 6-band EMF reflectance tile buffers |
| `impl Default for SoundscapeEnvironmentState::default` | 0 | `crates/biosphere-authoring-forge/src/sector_scene_holosonic.rs:684` | - |  |
| `emit_sonic_token` | 6 | `crates/biosphere-authoring-forge/src/sector_scene_holosonic.rs:709` | - | Emits a packed 64-bit sonic telemetry token compatible with `.q42` acoustic rings. |
| `impl BiosphereHolosonicSoundscape::new` | 1 | `crates/biosphere-authoring-forge/src/sector_scene_holosonic.rs:774` | - | Creates an empty soundscape for `sector_slug`. |
| `impl BiosphereHolosonicSoundscape::add_emitter` | 2 | `crates/biosphere-authoring-forge/src/sector_scene_holosonic.rs:785` | - | Registers an acoustic stem emitter. |
| `impl BiosphereHolosonicSoundscape::guild_activity_weight` | 2 | `crates/biosphere-authoring-forge/src/sector_scene_holosonic.rs:805` | - | Computes diurnal/wind/rain/canopy-cover modulation factor for a given guild. |
| `impl BiosphereHolosonicSoundscape::check_band_occupancy_collisions` | 1 | `crates/biosphere-authoring-forge/src/sector_scene_holosonic.rs:850` | - | Detects frequency-band masking collisions among spatially overlapping bioacoustic emitters |
| `impl BiosphereHolosonicSoundscape::suggest_non_colliding_freq_hz` | 4 | `crates/biosphere-authoring-forge/src/sector_scene_holosonic.rs:889` | - | Suggests the nearest uncolliding center frequency near `desired_hz` for `bandwidth_hz`. |
| `impl BiosphereHolosonicSoundscape::listener_right` | 1 | `crates/biosphere-authoring-forge/src/sector_scene_holosonic.rs:926` | - | Computes listener right axis from `listener_forward` and world up `[0, 1, 0]`. |
| `impl BiosphereHolosonicSoundscape::mix_spatial_stems` | 5 | `crates/biosphere-authoring-forge/src/sector_scene_holosonic.rs:939` | - | Synthesizes and mixes spatialized stereo stems into `out_l` and `out_r`. |
| `impl BiosphereHolosonicSoundscape::emit_tokens_for_active_stems` | 2 | `crates/biosphere-authoring-forge/src/sector_scene_holosonic.rs:1001` | - | Emits [`SonicTokenPacket`] events for all currently audible spatial stems. |
| `is_bioacoustic_guild` | 1 | `crates/biosphere-authoring-forge/src/sector_scene_holosonic.rs:1036` | - |  |
| `impl BiospherePackStreamer::new` | 3 | `crates/biosphere-authoring-forge/src/sector_scene_holosonic.rs:1105` | - | Creates a governed chunk streamer with explicit fuel and byte budgets. |
| `impl BiospherePackStreamer::classify_tier` | 2 | `crates/biosphere-authoring-forge/src/sector_scene_holosonic.rs:1119` | - | Classifies an entry key/kind into its progressive hydration priority tier. |
| `impl BiospherePackStreamer::enqueue_chunk` | 6 | `crates/biosphere-authoring-forge/src/sector_scene_holosonic.rs:1139` | - | Enqueues a chunk/entry and sorts the schedule strictly by `(tier, offset)`. |
| `impl BiospherePackStreamer::dispatch_in_flight` | 2 | `crates/biosphere-authoring-forge/src/sector_scene_holosonic.rs:1171` | - | Transitions the next up to `max_tasks` queued entries into `InFlight` within fuel/byte budgets. |
| `impl BiospherePackStreamer::admit_chunk_bytes` | 3 | `crates/biosphere-authoring-forge/src/sector_scene_holosonic.rs:1192` | - | Verifies arrived payload bytes for `key` against length and SHA-256, updating resident state. |
| `impl BiospherePackStreamer::step_hydration_frame` | 3 | `crates/biosphere-authoring-forge/src/sector_scene_holosonic.rs:1227` | - | Convenience frame step: dispatches up to `max_tasks` queued entries and admits matching payloads. |
| `impl BiospherePackStreamer::state_counts` | 1 | `crates/biosphere-authoring-forge/src/sector_scene_holosonic.rs:1256` | - | Returns counts of `(queued, in_flight, verified_resident, failed_integrity)`. |
| `bytes_to_hex` | 1 | `crates/biosphere-authoring-forge/src/sector_scene_holosonic.rs:1273` | - |  |
| `test_perspective_matrix` | 0 | `crates/biosphere-authoring-forge/src/sector_scene_holosonic.rs:1287` | numerics |  |
| `sector_scene_graph_culls_and_computes_deterministic_sha256` | 0 | `crates/biosphere-authoring-forge/src/sector_scene_holosonic.rs:1297` | graph |  |
| `procedural_pbr_maps_synthesize_all_six_biome_substrates` | 0 | `crates/biosphere-authoring-forge/src/sector_scene_holosonic.rs:1365` | - |  |
| `holosonic_soundscape_detects_masking_collisions_and_mixes_stems` | 0 | `crates/biosphere-authoring-forge/src/sector_scene_holosonic.rs:1388` | - |  |
| `pack_streamer_orders_tiers_and_verifies_sha256` | 0 | `crates/biosphere-authoring-forge/src/sector_scene_holosonic.rs:1439` | - |  |
| `impl JointLimitSpec::enforce_single_axis` | 5 | `crates/biosphere-authoring-forge/src/skeletal_admission.rs:54` | - |  |
| `impl JointLimitSpec::enforce_rotation` | 4 | `crates/biosphere-authoring-forge/src/skeletal_admission.rs:87` | - | Enforces joint rotation limits across flexion/extension, abduction, and twist axes. |
| `impl PgaMotor6Dof::validate` | 2 | `crates/biosphere-authoring-forge/src/skeletal_admission.rs:136` | - | Validates that the rotor part has unit norm and satisfies the Study condition $s e_{0123} + e_{23} e_{01} + e_{31} e_{02} + e_{12} e_{03} \approx 0$. |
| `impl BarycentricUvEnthesis::validate` | 3 | `crates/biosphere-authoring-forge/src/skeletal_admission.rs:176` | - |  |
| `impl SkeletalHierarchyValidator::validate_hierarchy` | 1 | `crates/biosphere-authoring-forge/src/skeletal_admission.rs:283` | - | Validates bone parent pointers, rejecting cycles, self-references, and out-of-range indices. |
| `validate_skin_weights` | 2 | `crates/biosphere-authoring-forge/src/skeletal_admission.rs:324` | - | Validates that all skin weights are non-negative, finite, indexed within bounds, |
| `normalize_skin_weights_checked` | 3 | `crates/biosphere-authoring-forge/src/skeletal_admission.rs:357` | - | Normalizes 4-joint skin weights, failing closed on zero weights, NaNs, or out-of-range indices. |
| `remap_skin_weights_by_lineage_zero_heap` | 3 | `crates/biosphere-authoring-forge/src/skeletal_admission.rs:396` | 3d | Remaps skin weights across non-identity vertex lineage (e.g. after UV-atlas seam splitting) |
| `impl AdmittedSkl2Rig::admit` | 8 | `crates/biosphere-authoring-forge/src/skeletal_admission.rs:431` | - |  |
| `skl2_admission_validates_pga_motors_entheses_and_uv_seam_lineage_remap` | 0 | `crates/biosphere-authoring-forge/src/skeletal_admission.rs:491` | - |  |
| `evaluate_spectral_sky_dome_and_polarization_zero_heap` | 4 | `crates/biosphere-authoring-forge/src/sky_microclimate.rs:37` | - | Evaluates the 6-band spectral sky radiance, Rayleigh polarization pattern (including UV sky-compass |
| `evaluate_topographic_microclimate_zero_heap` | 9 | `crates/biosphere-authoring-forge/src/sky_microclimate.rs:150` | 3d | Evaluates topographic solar insolation, Beer–Lambert canopy light extinction ($I = I_0 e^{-k \cdot \text{LAI}}$), |
| `rayleigh_sky_polarization_peaks_at_90_degrees_and_valley_forms_katabatic_frost_hollow` | 0 | `crates/biosphere-authoring-forge/src/sky_microclimate.rs:257` | - |  |
| `fnv1a_64` | 1 | `crates/biosphere-authoring-forge/src/taxa_catalog_compiler.rs:14` | semantics | Deterministic 64-bit FNV-1a subject hash for taxon IRIs and ontology tokens. |
| `parse_flora_catalog_json` | 1 | `crates/biosphere-authoring-forge/src/taxa_catalog_compiler.rs:127` | - | Parses a UTF-8 JSON array or `{"taxa": [...]}` / `{"species": [...]}` / `{"entries": [...]}` flora manifest. |
| `parse_fauna_catalog_json` | 1 | `crates/biosphere-authoring-forge/src/taxa_catalog_compiler.rs:147` | - | Parses a UTF-8 JSON array or `{"taxa": [...]}` / `{"species": [...]}` / `{"entries": [...]}` fauna manifest. |
| `validate_flora_entry` | 1 | `crates/biosphere-authoring-forge/src/taxa_catalog_compiler.rs:166` | - |  |
| `validate_fauna_entry` | 1 | `crates/biosphere-authoring-forge/src/taxa_catalog_compiler.rs:236` | - |  |
| `compile_flora_catalog_manifest` | 1 | `crates/biosphere-authoring-forge/src/taxa_catalog_compiler.rs:279` | - | Validates and compiles a caller-supplied flora slice into biophysical + `Q42EMF64` profiles. |
| `compile_fauna_catalog_manifest` | 1 | `crates/biosphere-authoring-forge/src/taxa_catalog_compiler.rs:353` | - | Validates and compiles a caller-supplied fauna slice into biomechanical & allometric profiles. |
| `build_default_review_checklist` | 3 | `crates/biosphere-authoring-forge/src/taxa_catalog_compiler.rs:422` | - | Builds an initial unaccepted [`SpeciesAuthoredReviewChecklist`] bound to a compiled profile. |
| `verify_species_authored_review` | 2 | `crates/biosphere-authoring-forge/src/taxa_catalog_compiler.rs:452` | - | Verifies a [`SpeciesAuthoredReviewChecklist`] against its [`TaxonBiophysicalProfile`] fail-closed. |
| `hash_profile_sha256` | 1 | `crates/biosphere-authoring-forge/src/taxa_catalog_compiler.rs:516` | - |  |
| `hash_catalog_sha256` | 2 | `crates/biosphere-authoring-forge/src/taxa_catalog_compiler.rs:541` | - |  |
| `flora_catalog_json_parses_validates_and_computes_q42_emf64_bands` | 0 | `crates/biosphere-authoring-forge/src/taxa_catalog_compiler.rs:565` | - |  |
| `fauna_catalog_compiler_rejects_impossible_allometry_and_verifies_valid_entry` | 0 | `crates/biosphere-authoring-forge/src/taxa_catalog_compiler.rs:609` | - |  |
| `evaluate_3d_wind_pressure_field_zero_heap` | 8 | `crates/biosphere-authoring-forge/src/wind_pressure_fsi.rs:65` | physics | Evaluates the 3D wind velocity, dynamic pressure $q = \frac{1}{2}\rho U^2$, orographic ridge |
| `evaluate_surface_pressure_coefficient_cp` | 2 | `crates/biosphere-authoring-forge/src/wind_pressure_fsi.rs:169` | physics, 3d | Evaluates surface pressure coefficient $C_p \in [-1.2, +1.0]$ and normal pressure force per unit area |
| `evaluate_hierarchical_flora_wind_response` | 10 | `crates/biosphere-authoring-forge/src/wind_pressure_fsi.rs:216` | - | Evaluates 4-level hierarchical tree aeroelasticity (trunk/bough bend, Vogel crown streamlining |
| `evaluate_honami_meadow_wave_at` | 6 | `crates/biosphere-authoring-forge/src/wind_pressure_fsi.rs:280` | - | Evaluates coherent Kelvin–Helmholtz `honami` travelling wave deflection `[dx, dz]` and stalk |
| `evaluate_fauna_wind_posture_compensation` | 5 | `crates/biosphere-authoring-forge/src/wind_pressure_fsi.rs:319` | physics | Evaluates aerodynamic postural compensation for terrestrial fauna & arthropods in high winds: |
| `ridge_crest_accelerates_wind_while_upwind_canopy_and_lee_slope_attenuate` | 0 | `crates/biosphere-authoring-forge/src/wind_pressure_fsi.rs:358` | - |  |
