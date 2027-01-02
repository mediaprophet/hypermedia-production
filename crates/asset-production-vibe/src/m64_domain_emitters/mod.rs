//! Domain-Authentic `.m64` (`m64\0`) Matter-64 Emitters & Corpus Mode Validator (`WP-12`, `WP-14`, `WP-15`).
//!
//! Replaces the historical copy-pasted `16,512 B` `Mode 0x02` dirt-patch boilerplate across
//! biosphere, clinical anatomy, made-world, and celestial repositories with domain-routed
//! physical `.m64` containers verified by `qualia_core_db::q42::m64_matter::M64Reader`:
//! - **Geological Terrain & Catchments** -> `Mode 0x02` (`M64StrataColumnRecord`)
//! - **Flora (`intenteco/*` plants/trees)** -> `Mode 0x01` (`M64HoloRecord`)
//! - **Fauna & Clinical Anatomy (`humancentrichealth/*`, `homo-sapiens`, `intenteco/*` animals)** -> `Mode 0x05` (`M64BioTissueRecord`)
//! - **Made-World Vehicles, Campers, Buildings, Pontoons, 1834–1858 Heritage & Spacecraft (`qualia-poiesis/*`)** -> `Mode 0x04` (`M64ShellRecord`)
//! - **Celestial Bodies (`intenteco/celestial-*`)** -> `Mode 0x00` (`M64PointRecord`)
//!
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

pub mod catchment_strata;
pub mod domain_modes;
#[cfg(test)]
mod tests;

pub use catchment_strata::{
    build_catchment_strata_m64_from_dem, build_cotter_bend_catchment_m64, extract_dem_hydrology,
    CotterCatchmentM64Config, DemRasterInput, HydrologyNetwork, ThalwegStation,
    COTTER_BEND_AHD_DATUM_M, COTTER_BEND_LAT_LON, MAX_DEM_CELLS,
};
pub use domain_modes::{
    build_celestial_point_m64, build_fauna_or_anatomy_bio_tissue_m64, build_flora_holo_m64,
    build_made_world_shell_m64, BioTissueProfileKind, BioTissueSpec, CelestialGeodeticSpec,
    FloraHoloSpec, MadeMaterialClass, MadeShellSpec,
};

use qualia_core_db::q42::m64_matter::{
    has_m64_magic, M64BioTissueRecord, M64HoloRecord, M64PayloadInterval, M64ReadLimits,
    M64Reader, M64ShellRecord, M64StrataColumnRecord, M64_CODEC_BLAKE3_FULL, M64_MODE_BIO_TISSUE,
    M64_MODE_HOLO, M64_MODE_POINT, M64_MODE_SHELL, M64_MODE_STRATA,
};

/// Canonical domain-to-M64-mode routing classification (`WP-14`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum M64EntityDomain {
    /// Geological terrain, catchments, riverbeds, and soil substrates (`Mode 0x02`: `M64StrataColumnRecord`).
    GeologicalTerrain,
    /// Vascular and non-vascular flora (`Mode 0x01`: `M64HoloRecord`).
    Flora,
    /// Vertebrate/invertebrate fauna, `homo-sapiens`, and clinical organs (`Mode 0x05`: `M64BioTissueRecord`).
    FaunaAndClinicalAnatomy,
    /// Made-world vehicles, campers, buildings, pontoons, historical 1834–1858 heritage, and spacecraft (`Mode 0x04`: `M64ShellRecord`).
    MadeWorldShell,
    /// Planetary and orbital celestial bodies (`Mode 0x00`: `M64PointRecord`).
    CelestialGeodetic,
}

impl M64EntityDomain {
    /// Canonical `.m64` `chunk_record_mode` byte for this entity domain.
    pub const fn expected_record_mode(self) -> u8 {
        match self {
            Self::GeologicalTerrain => M64_MODE_STRATA,
            Self::Flora => M64_MODE_HOLO,
            Self::FaunaAndClinicalAnatomy => M64_MODE_BIO_TISSUE,
            Self::MadeWorldShell => M64_MODE_SHELL,
            Self::CelestialGeodetic => M64_MODE_POINT,
        }
    }

    /// Canonical VibeScript `record_mode` token.
    pub const fn mode_tag(self) -> &'static str {
        match self {
            Self::GeologicalTerrain => "strata",
            Self::Flora => "holo",
            Self::FaunaAndClinicalAnatomy => "bio_tissue",
            Self::MadeWorldShell => "shell",
            Self::CelestialGeodetic => "point",
        }
    }

    /// Canonical output filename `<slug>-<suffix>.m64` per `04-M64-CORPUS-AND-WORLD-CONTINUITY-PLAN.md` §3.1.
    pub fn canonical_filename(self, slug: &str) -> String {
        let suffix = match self {
            Self::GeologicalTerrain => "strata",
            Self::Flora => "holo",
            Self::FaunaAndClinicalAnatomy => "tissue",
            Self::MadeWorldShell => "shell",
            Self::CelestialGeodetic => "geodetic",
        };
        format!("{slug}-{suffix}.m64")
    }
}

const KNOWN_FLORA_PREFIXES: &[&str] = &[
    "acacia-",
    "acer-",
    "adiantum-",
    "adicton-",
    "agaricus-",
    "agave-",
    "allocasuarina-",
    "aloe-",
    "amanita-",
    "angiopteris-",
    "angophora-",
    "anigozanthos-",
    "araucaria-",
    "archontophoenix-",
    "armillaria-",
    "asplenium-",
    "atriplex-",
    "austrostipa-",
    "azolla-",
    "bambusa-",
    "banksia-",
    "betula-",
    "blechnum-",
    "boletus-",
    "brachychiton-",
    "brassica-",
    "bryum-",
    "bulbine-",
    "bursaria-",
    "callistemon-",
    "callitris-",
    "camelina-",
    "cantharellus-",
    "carpobrotus-",
    "casuarina-",
    "ceratodon-",
    "chrysocephalum-",
    "citrus-",
    "cladonia-",
    "clathrus-",
    "coprinus-",
    "cordyceps-",
    "cortinarius-",
    "corymbia-",
    "cotter-woodland-foliage-",
    "crassula-",
    "cyathea-",
    "cycas-",
    "daucus-",
    "dawsonia-",
    "dichondra-",
    "dicksonia-",
    "doryanthes-",
    "drosera-",
    "durvillaea-",
    "ecklonia-",
    "epacris-",
    "equisetum-",
    "eucalyptus-",
    "euphorbia-",
    "fagus-",
    "ficus-",
    "fomes-",
    "funaria-",
    "ganoderma-",
    "geastrum-",
    "grevillea-",
    "groundcover-",
    "hakea-",
    "halophila-",
    "hardened-",
    "helianthus-",
    "heliconia-",
    "hericium-",
    "hygrocybe-",
    "hypochaeris-",
    "jatropha-",
    "lactarius-",
    "laetiporus-",
    "laminaria-",
    "lemna-",
    "lepiota-",
    "leptospermum-",
    "licuala-",
    "liquidambar-",
    "livistona-",
    "lolium-",
    "lomandra-",
    "lycoperdon-",
    "lycopodium-",
    "macrocystis-",
    "macrolepiota-",
    "macrozamia-",
    "malus-",
    "marasmius-",
    "marchantia-",
    "marsilea-",
    "melaleuca-",
    "microlaena-",
    "microseris-",
    "millettia-",
    "monstera-",
    "morchella-",
    "musa-",
    "mycena-",
    "nelumbo-",
    "nepenthes-",
    "nothofagus-",
    "nuytsia-",
    "nymphaea-",
    "omphalotus-",
    "opuntia-",
    "osmunda-",
    "pandanus-",
    "panellus-",
    "parmelia-",
    "persoonia-",
    "peziza-",
    "phallus-",
    "philotheca-",
    "phragmites-",
    "phyllostachys-",
    "picea-",
    "pinus-",
    "piptoporus-",
    "plantago-",
    "platycerium-",
    "pleurotus-",
    "poa-",
    "polyporus-",
    "polystichum-",
    "polytrichum-",
    "posidonia-",
    "psilocybe-",
    "pteridium-",
    "pterostylis-",
    "quercus-",
    "ramaria-",
    "rhizophora-",
    "russula-",
    "rytidosperma-",
    "salicornia-",
    "salix-",
    "sargassum-",
    "schizophyllum-",
    "scleroderma-",
    "selaginella-",
    "sequoia-",
    "solanum-",
    "sphagnum-",
    "suillus-",
    "swainsona-",
    "taraxacum-",
    "telopea-",
    "themeda-",
    "tillandsia-",
    "trametes-",
    "tremella-",
    "tricholoma-",
    "trifolium-",
    "tristaniopsis-",
    "tuber-",
    "typha-",
    "ulva-",
    "usnea-",
    "wahlenbergia-",
    "wolffia-",
    "wollemia-",
    "xanthorrhoea-",
    "xanthoria-",
    "xylaria-",
    "zostera-",
];

const KNOWN_TERRAIN_SLUGS: &[&str] = &[
    "cotter-bend-terrain",
    "cotter-bend-river",
    "cotter-river-riparian-substrate",
    "catchment-600m",
    "talbingo-catchment",
    "snowy-catchment",
    "livingstone-creek",
    "geomorphic-terrain-base-tiles",
];

const KNOWN_TERRAIN_SUFFIXES: &[&str] = &[
    "-terrain",
    "-river",
    "-substrate",
    "-catchment",
    "-estuary",
    "-swell",
    "-surf",
    "-water",
    "-base-tiles",
];

/// Return `true` when `slug` matches an exact known geological terrain slug (ignoring generic suffixes).
pub fn is_known_terrain_slug_exact(slug: &str) -> bool {
    let norm = slug.trim().to_ascii_lowercase().replace('_', "-");
    KNOWN_TERRAIN_SLUGS
        .iter()
        .any(|t| norm == *t || norm.starts_with(t))
}

/// Return `true` when `slug` matches a known geological terrain slug or suffix (normalizing `_` to `-`).
pub fn is_known_terrain_slug(slug: &str) -> bool {
    let norm = slug.trim().to_ascii_lowercase().replace('_', "-");
    is_known_terrain_slug_exact(&norm)
        || KNOWN_TERRAIN_SUFFIXES.iter().any(|s| norm.ends_with(s))
}

/// Return `true` for static terrain, celestial, or road/corridor/architectural slugs that must not carry SKL1/SKL2 skeletons.
pub fn is_static_skeleton_free_domain_or_slug(
    domain: Option<M64EntityDomain>,
    slug: Option<&str>,
) -> bool {
    if matches!(
        domain,
        Some(M64EntityDomain::GeologicalTerrain | M64EntityDomain::CelestialGeodetic)
    ) {
        return true;
    }
    let Some(raw) = slug else {
        return false;
    };
    let lower = raw.trim().to_ascii_lowercase().replace(['_', '\\', '/'], "-");
    let tokens: Vec<&str> = lower
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|t| !t.is_empty())
        .collect();
    const NON_STATIC: &[&str] = &[
        "flora", "fauna", "foliage", "human", "homo", "explorer", "settler", "camper",
        "roadster", "car", "vehicle", "rover", "robot", "bird", "fish", "kangaroo",
        "eucalyptus", "rhizosphere", "acacia", "banksia", "fern", "tree", "shrub", "grass",
        "fungi", "mycena",
    ];
    if tokens.iter().any(|t| NON_STATIC.contains(t)) {
        return false;
    }
    if lower.contains("riparian-substrate")
        || lower.contains("base-tile")
        || lower.contains("world-tile")
        || lower.contains("civil-corridor")
        || lower.contains("road-corridor")
    {
        return true;
    }
    const STATIC_TOKENS: &[&str] = &[
        "terrain", "river", "water", "road", "roads", "riparian", "corridor", "catchment",
        "geomorphic", "building", "house", "library", "parliament", "pavilion", "monument",
        "memorial", "obelisk", "statue", "plaza", "bench", "bridge", "footbridge",
        "celestial", "magnetosphere", "heliospheric",
    ];
    tokens.iter().any(|t| STATIC_TOKENS.contains(t))
}

/// Deterministically classify any Webizen asset repository or authoring request into its
/// physically authentic [`M64EntityDomain`].
pub fn classify_m64_entity_domain(
    org_or_domain: Option<&str>,
    slug: Option<&str>,
    asset_class: Option<&str>,
    explicit_mode: Option<&str>,
) -> Result<M64EntityDomain, String> {
    if let Some(mode) = explicit_mode {
        let norm = mode.trim().to_ascii_lowercase();
        if !norm.is_empty() && norm != "auto" {
            return match norm.as_str() {
                "strata" | "terrain" | "geological" => Ok(M64EntityDomain::GeologicalTerrain),
                "holo" | "flora" | "botanical" | "fungi" | "fungus" | "mycelium" | "lichen" | "bryophyte" | "kelp" => Ok(M64EntityDomain::Flora),
                "bio_tissue" | "biotissue" | "tissue" | "fauna" | "anatomy" => {
                    Ok(M64EntityDomain::FaunaAndClinicalAnatomy)
                }
                "shell" | "brep" | "made_world" | "poiesis" => Ok(M64EntityDomain::MadeWorldShell),
                "point" | "geodetic" | "celestial" => Ok(M64EntityDomain::CelestialGeodetic),
                other => Err(format!(
                    "Unknown M64 record_mode '{other}'; expected strata|holo|bio_tissue|shell|point|auto"
                )),
            };
        }
    }

    let org = org_or_domain.unwrap_or("").trim().to_ascii_lowercase();
    let slug_norm = slug
        .unwrap_or("")
        .trim()
        .to_ascii_lowercase()
        .replace('_', "-");
    let cls = asset_class.unwrap_or("").trim().to_ascii_lowercase();

    if slug_norm.starts_with("celestial-")
        || slug_norm == "earth-magnetosphere"
        || slug_norm == "heliospheric-catchment-light-field"
        || cls.contains("celestial")
        || cls.contains("planet")
    {
        return Ok(M64EntityDomain::CelestialGeodetic);
    }

    let is_poiesis_org =
        org.contains("poiesis") || org == "made_world" || org == "manufactured-property";
    let is_biosphere_org = org.contains("intenteco")
        || org.contains("eco-intent")
        || org == "biosphere"
        || org == "living-taxon";

    if !is_poiesis_org
        && (is_known_terrain_slug(&slug_norm)
            || cls == "terrain"
            || cls == "terrain_zone"
            || cls == "catchment"
            || cls == "hydrology"
            || org == "hydrology")
    {
        return Ok(M64EntityDomain::GeologicalTerrain);
    }

    if org.contains("humancentrichealth")
        || slug_norm.starts_with("anatomyatlas-")
        || slug_norm == "homo-sapiens"
        || slug_norm.starts_with("bos-taurus-")
        || slug_norm.starts_with("equus-caballus-")
        || slug_norm.contains("adult-male")
        || slug_norm.contains("adult-female")
        || cls.contains("anatomy")
        || cls.contains("organ")
        || cls.contains("fauna")
        || cls.contains("vertebrate")
        || cls.contains("animal")
    {
        return Ok(M64EntityDomain::FaunaAndClinicalAnatomy);
    }

    if is_poiesis_org
        || cls.contains("vehicle")
        || cls.contains("camper")
        || cls.contains("building")
        || cls.contains("pontoon")
        || cls.contains("spacecraft")
        || cls.contains("heritage")
        || cls.contains("artefact")
        || cls.contains("manufactured")
        || (!is_biosphere_org
            && (slug_norm.contains("1834")
                || slug_norm.contains("1842")
                || slug_norm.contains("1858")
                || slug_norm.contains("pontoon")
                || slug_norm.contains("camper")
                || slug_norm.contains("cubesat")
                || slug_norm.contains("wagon")
                || slug_norm.contains("parliament")))
    {
        return Ok(M64EntityDomain::MadeWorldShell);
    }

    if KNOWN_FLORA_PREFIXES.iter().any(|p| slug_norm.starts_with(p))
        || slug_norm == "australian-bush-soundscapes"
        || slug_norm.ends_with("-soundscapes")
        || cls.contains("flora")
        || cls.contains("plant")
        || cls.contains("tree")
        || cls.contains("shrub")
        || cls.contains("botanical")
        || cls.contains("fungi")
        || cls.contains("fungus")
        || cls.contains("mushroom")
        || cls.contains("mycelium")
        || cls.contains("sporocarp")
        || cls.contains("lichen")
        || cls.contains("bryophyte")
        || cls.contains("moss")
        || cls.contains("liverwort")
        || cls.contains("fern")
        || cls.contains("pteridophyte")
        || cls.contains("kelp")
        || cls.contains("algae")
        || cls.contains("macrophyte")
        || cls.contains("seagrass")
        || cls.contains("succulent")
        || cls.contains("cactus")
        || cls.contains("conifer")
        || cls.contains("gymnosperm")
        || cls.contains("monocot")
        || cls.contains("grass")
        || cls.contains("bamboo")
        || cls.contains("palm")
        || cls.contains("orchid")
        || cls.contains("herb")
    {
        return Ok(M64EntityDomain::Flora);
    }

    if org.contains("intenteco") || org.contains("eco-intent") || org == "biosphere" || org == "living-taxon" {
        // Non-plant, non-terrain, non-celestial taxa inside intenteco are fauna (e.g. macropus-giganteus,
        // trichoglossus-moluccanus, ornithorhynchus-anatinus, wombat, reptiles, birds, insects).
        if !slug_norm.is_empty() {
            return Ok(M64EntityDomain::FaunaAndClinicalAnatomy);
        }
        return Ok(M64EntityDomain::Flora);
    }

    Ok(M64EntityDomain::GeologicalTerrain)
}

/// Summary returned by [`validate_domain_m64_bytes`].
#[derive(Clone, Debug, PartialEq)]
pub struct M64DomainValidationSummary {
    pub chunk_count: usize,
    pub total_records: u64,
    pub chunk_record_mode: u8,
    pub record_crc_checked: u64,
    pub full_hash_chunks: usize,
    pub spatial_origin: [f32; 2],
    pub elevation_datum: [f32; 2],
}

/// Fail-closed structural, cryptographic, and domain-authenticity validator for `.m64` files.
///
/// Rejects:
/// - Corrupt headers, chunk directories, per-record `CRC-32C`, or missing `BLAKE3` seals on occupancy modes;
/// - Wrong-mode `Mode 0x02` (`16,512 B` dirt-patch boilerplate) on non-geological entities (`Flora`, `FaunaAndClinicalAnatomy`, `MadeWorldShell`, `CelestialGeodetic`);
/// - Subterranean `-300 m` datum corruption or zero-shear / zero-horizon strata on `GeologicalTerrain`;
/// - Constant/all-zero `sdf_harmonics` or `natural_freq_omega` on `Flora` (`Mode 0x01`);
/// - Empty tissue classes or zero shear modulus across `FaunaAndClinicalAnatomy` (`Mode 0x05`);
/// - Degenerate normals on `MadeWorldShell` (`Mode 0x04`).
pub fn validate_domain_m64_bytes(
    bytes: &[u8],
    expected_domain: Option<M64EntityDomain>,
) -> Result<M64DomainValidationSummary, String> {
    if !has_m64_magic(bytes) {
        return Err("M64 container missing 'm64\\0' (or 'e64\\0') magic".into());
    }
    let limits = M64ReadLimits {
        max_file_bytes: bytes.len().saturating_add(1024),
        max_chunks: 4096,
        max_records: (bytes.len() / 64 + 64) as u64,
    };
    let mut scratch = vec![M64PayloadInterval::default(); 256];
    let header_chunk_count = if bytes.len() >= 56 {
        usize::try_from(u64::from_le_bytes(bytes[48..56].try_into().unwrap_or([0; 8])))
            .unwrap_or(256)
            .min(4096)
    } else {
        1
    };
    if header_chunk_count > scratch.len() {
        scratch.resize(header_chunk_count, M64PayloadInterval::default());
    }

    let reader = M64Reader::parse(bytes, limits, &mut scratch)
        .map_err(|e| format!("M64Reader validation failed: {e}"))?;
    let ver = reader.verification();
    if ver.chunks == 0 {
        return Err("M64 container has zero spatial chunks".into());
    }
    let first_chunk = reader.chunk(0).ok_or("M64 chunk 0 missing")?;
    let mode = first_chunk.directory_entry().chunk_record_mode;

    for i in 0..ver.chunks {
        let ch = reader.chunk(i).ok_or("M64 chunk missing")?;
        let entry = ch.directory_entry();
        if matches!(entry.chunk_record_mode, M64_MODE_HOLO | M64_MODE_POINT)
            && entry.compression_flags != M64_CODEC_BLAKE3_FULL
        {
            return Err(format!(
                "M64 occupancy chunk {i} (mode {:#04x}) must carry M64_CODEC_BLAKE3_FULL trailer",
                entry.chunk_record_mode
            ));
        }
    }

    if let Some(domain) = expected_domain {
        let expected_mode = domain.expected_record_mode();
        if mode != expected_mode {
            return Err(format!(
                "Domain M64 mode mismatch for {domain:?}: expected mode {expected_mode:#04x} ({}), got {mode:#04x} (file_bytes={})",
                domain.mode_tag(),
                bytes.len()
            ));
        }
        match domain {
            M64EntityDomain::GeologicalTerrain => {
                if reader.header().elevation_datum[0] <= 0.0 {
                    return Err(format!(
                        "Subterranean or non-positive elevation_datum corruption detected: {} m",
                        reader.header().elevation_datum[0]
                    ));
                }
                if bytes.len() == 16_512 || ver.total_records <= 256 {
                    return Err(format!(
                        "Legacy 16,512 B / <=256-record Mode 0x02 dirt-stamp boilerplate detected (bytes={}, records={})",
                        bytes.len(),
                        ver.total_records
                    ));
                }
                let mut any_shear = false;
                let mut any_layers = false;
                let mut min_elev_mm = i32::MAX;
                for raw in first_chunk.payload().chunks_exact(64) {
                    let rec: M64StrataColumnRecord = bytemuck::pod_read_unaligned(raw);
                    min_elev_mm = min_elev_mm.min(rec.surface_elevation_mm);
                    if rec.bulk_shear_strength_kpa > 0 {
                        any_shear = true;
                    }
                    if rec.layer_thickness_mm.iter().any(|&t| t > 0) {
                        any_layers = true;
                    }
                }
                if !any_shear || !any_layers {
                    return Err(
                        "Geological Mode 0x02 strata chunk has zero layer_thickness_mm or zero bulk_shear_strength_kpa"
                            .into(),
                    );
                }
                if min_elev_mm <= 0 {
                    return Err(format!(
                        "Geological Mode 0x02 strata chunk has non-positive surface_elevation_mm: {min_elev_mm} mm"
                    ));
                }
            }
            M64EntityDomain::Flora => {
                let mut distinct_omega = std::collections::BTreeSet::new();
                let mut non_zero_harmonics = 0usize;
                for raw in first_chunk.payload().chunks_exact(64) {
                    let rec: M64HoloRecord = bytemuck::pod_read_unaligned(raw);
                    if rec.mass_amplitude > 0 {
                        distinct_omega.insert(rec.natural_freq_omega);
                        if rec.sdf_harmonics.iter().any(|&h| h != 0) {
                            non_zero_harmonics += 1;
                        }
                    }
                }
                if non_zero_harmonics == 0 || distinct_omega.is_empty() {
                    return Err(
                        "Flora Mode 0x01 M64HoloRecord lacks populated sdf_harmonics or natural_freq_omega"
                            .into(),
                    );
                }
            }
            M64EntityDomain::FaunaAndClinicalAnatomy => {
                let mut occupied_tissues = 0usize;
                let mut distinct_classes = std::collections::BTreeSet::new();
                for raw in first_chunk.payload().chunks_exact(64) {
                    let rec: M64BioTissueRecord = bytemuck::pod_read_unaligned(raw);
                    if rec.tissue_class_id != 0 && rec.shear_g12_mpa_f16 != 0 && rec.apparent_density_kg_m3 > 0 {
                        occupied_tissues += 1;
                        distinct_classes.insert(rec.tissue_class_id);
                    }
                }
                if occupied_tissues == 0 || distinct_classes.len() < 2 {
                    return Err(
                        "Fauna/Anatomy Mode 0x05 M64BioTissueRecord lacks multi-layer radial tissue classes and shear moduli"
                            .into(),
                    );
                }
            }
            M64EntityDomain::MadeWorldShell => {
                let mut valid_faces = 0usize;
                for raw in first_chunk.payload().chunks_exact(64) {
                    let rec: M64ShellRecord = bytemuck::pod_read_unaligned(raw);
                    let n2 = rec.normal[0] * rec.normal[0]
                        + rec.normal[1] * rec.normal[1]
                        + rec.normal[2] * rec.normal[2];
                    if (0.5..=1.5).contains(&n2) {
                        valid_faces += 1;
                    }
                }
                if valid_faces == 0 {
                    return Err("MadeWorld Mode 0x04 M64ShellRecord has zero valid B-Rep faces".into());
                }
            }
            M64EntityDomain::CelestialGeodetic => {}
        }
    }

    Ok(M64DomainValidationSummary {
        chunk_count: ver.chunks,
        total_records: ver.total_records,
        chunk_record_mode: mode,
        record_crc_checked: ver.record_crc_checked,
        full_hash_chunks: ver.full_hash_chunks,
        spatial_origin: reader.header().spatial_origin,
        elevation_datum: reader.header().elevation_datum,
    })
}

/// Deterministically regenerate a domain-authentic `.m64` container for `(domain, slug, org_hint)`
/// when `synth upgrade-assets` or `upgrade_hmc_bytes` encounters a wrong-mode `16,512 B` `Mode 0x02`
/// dirt-patch stamp or subterranean `-301.5 m` `catchment-600m.m64`.
pub fn regenerate_domain_m64_bytes(
    domain: M64EntityDomain,
    slug: &str,
    org_hint: Option<&str>,
    aabb_min: [f32; 3],
    aabb_max: [f32; 3],
) -> Result<Vec<u8>, String> {
    match domain {
        M64EntityDomain::GeologicalTerrain => {
            build_cotter_bend_catchment_m64(&CotterCatchmentM64Config::for_terrain_slug(slug))
        }
        M64EntityDomain::Flora => {
            let spec = FloraHoloSpec::for_species(slug, aabb_min, aabb_max);
            build_flora_holo_m64(&spec)
        }
        M64EntityDomain::FaunaAndClinicalAnatomy => {
            let spec = BioTissueSpec::for_entity(slug, org_hint, aabb_min, aabb_max);
            build_fauna_or_anatomy_bio_tissue_m64(&spec)
        }
        M64EntityDomain::MadeWorldShell => {
            let spec = MadeShellSpec::for_artefact(slug, aabb_min, aabb_max);
            build_made_world_shell_m64(&spec)
        }
        M64EntityDomain::CelestialGeodetic => {
            let spec = CelestialGeodeticSpec::for_body(slug);
            build_celestial_point_m64(&spec)
        }
    }
}
