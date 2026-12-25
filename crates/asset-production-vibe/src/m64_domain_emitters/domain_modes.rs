//! Domain-Authentic Non-Terrain `.m64` Builders (`WP-14`):
//! - Flora -> `Mode 0x01` (`M64HoloRecord`)
//! - Fauna & Clinical Anatomy -> `Mode 0x05` (`M64BioTissueRecord`)
//! - Made-World Vehicles, Campers, Buildings, Pontoons, 1834–1858 Heritage & Spacecraft -> `Mode 0x04` (`M64ShellRecord`)
//! - Celestial Bodies -> `Mode 0x00` (`M64PointRecord`)
//!
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

use qualia_core_db::q42::chunk_integrity::{blake3_trailer, BLAKE3_TRAILER_BYTES};
use qualia_core_db::q42::m64_matter::{
    brick_voxel_linear_index, encode_hilbert3d_u64, M64BioTissueRecord, M64ChunkDirectoryEntry,
    M64Header, M64HoloRecord, M64LocalMetricHeader, M64PointRecord, M64ShellRecord,
    COORD_FRAME_CARTESIAN_MICROMETER, COORD_FRAME_SPHERICAL_LOCAL, FLAG_REMODELING_INTACT,
    LRM3_BLOCK_BYTES, M64_BRICK3D_BYTES, M64_BRICK3D_RECORDS, M64_BRICK3D_SIDE,
    M64_CODEC_BLAKE3_FULL, M64_FLAG_3D_BRICK_16X16X16, M64_FLAG_LOCAL_METRIC_LRM3,
    M64_MODE_BIO_TISSUE, M64_MODE_HOLO, M64_MODE_POINT, M64_MODE_SHELL, M64_SRID_LOCAL_MICROMETER,
    TISSUE_CLASS_ADIPOSE, TISSUE_CLASS_CORTICAL_BONE, TISSUE_CLASS_CUTICULAR_SCLERITE,
    TISSUE_CLASS_EMPTY, TISSUE_CLASS_EPICARDIAL_FAT, TISSUE_CLASS_FASCIA_APONEUROSIS,
    TISSUE_CLASS_HYALINE_CARTILAGE, TISSUE_CLASS_LUMEN, TISSUE_CLASS_MYOCARDIUM,
    TISSUE_CLASS_SKELETAL_MUSCLE, TISSUE_CLASS_TRABECULAR_BONE,
};
use std::collections::BTreeMap;

use super::{validate_domain_m64_bytes, M64EntityDomain};

#[inline]
fn f16_bits(v: f32) -> u16 {
    let f = if v.is_finite() { v } else { 0.0 };
    let bits = f.to_bits();
    let sign = ((bits >> 16) & 0x8000) as u16;
    let exp = ((bits >> 23) & 0xff) as i32;
    let mant = bits & 0x7f_ffff;
    if exp == 0 {
        return sign;
    }
    if exp == 255 {
        return sign | 0x7c00;
    }
    let new_exp = exp - 127 + 15;
    if new_exp <= 0 {
        return sign;
    }
    if new_exp >= 31 {
        return sign | 0x7c00;
    }
    sign | ((new_exp as u16) << 10) | ((mant >> 13) as u16)
}

// ============================================================================
// 1. Flora (`intenteco/*` plants/trees) -> Mode 0x01 (`M64HoloRecord`)
// ============================================================================

/// Botanical biome / mechanical & chlorophyll parameter spec for [`build_flora_holo_m64`].
#[derive(Clone, Debug)]
pub struct FloraHoloSpec {
    pub slug: String,
    pub entity_iri: String,
    pub height_m: f32,
    pub canopy_radius_m: f32,
    pub trunk_radius_m: f32,
    /// Green wood longitudinal Young's modulus E_L in MPa (e.g. ~11,500 MPa for *Eucalyptus camaldulensis*).
    pub youngs_modulus_mpa: f32,
    /// Basic / green wood density in kg/m^3 (e.g. ~900 kg/m^3 for River Red Gum, ~760 for *Acacia*, ~420 for tussock grass).
    pub wood_density_kg_m3: f32,
    /// Leaf chlorophyll content index in ug/cm^2 (controls green reflectance peak, red absorption trough, and NIR plateau).
    pub chlorophyll_ug_cm2: f32,
}

const FUNGAL_SLUGS: &[&str] = &[
    "agaricus-", "amanita-", "armillaria-", "boletus-", "cantharellus-", "clathrus-",
    "coprinus-", "cordyceps-", "cortinarius-", "fomes-", "ganoderma-", "geastrum-",
    "hericium-", "hygrocybe-", "lactarius-", "laetiporus-", "lepiota-", "lycoperdon-",
    "macrolepiota-", "marasmius-", "morchella-", "mycena-", "omphalotus-", "panellus-",
    "peziza-", "phallus-", "piptoporus-", "pleurotus-", "polyporus-", "psilocybe-",
    "ramaria-", "russula-", "schizophyllum-", "scleroderma-", "suillus-", "trametes-",
    "tremella-", "tricholoma-", "tuber-", "xylaria-",
];

fn is_fungal_slug(s: &str) -> bool {
    FUNGAL_SLUGS.iter().any(|p| s.starts_with(p))
        || s.contains("fungi")
        || s.contains("fungus")
        || s.contains("mushroom")
        || s.contains("mycelium")
        || s.contains("sporocarp")
        || s.contains("toadstool")
        || s.contains("polypore")
        || s.contains("conk")
        || s.contains("bracket")
}

impl FloraHoloSpec {
    /// Derive realistic Australian and global biosphere parameters from species slug & bounding dimensions.
    pub fn for_species(slug: &str, aabb_min: [f32; 3], aabb_max: [f32; 3]) -> Self {
        let s = slug.to_ascii_lowercase();
        let height_m = (aabb_max[1] - aabb_min[1]).max(0.35);
        let canopy_radius_m = ((aabb_max[0] - aabb_min[0]).max(aabb_max[2] - aabb_min[2]) * 0.5).max(0.20);
        let (e_mpa, rho, chl, trunk_frac) = if s.starts_with("ganoderma-")
            || s.starts_with("trametes-")
            || s.starts_with("fomes-")
            || s.starts_with("piptoporus-")
            || s.starts_with("polyporus-")
            || s.starts_with("laetiporus-")
        {
            (420.0, 780.0, 0.0, 0.14)
        } else if is_fungal_slug(&s) {
            (28.0, 940.0, 0.0, 0.09)
        } else if s.starts_with("usnea-")
            || s.starts_with("xanthoria-")
            || s.starts_with("cladonia-")
            || s.starts_with("parmelia-")
            || s.starts_with("sphagnum-")
            || s.starts_with("dawsonia-")
            || s.starts_with("polytrichum-")
            || s.starts_with("bryum-")
            || s.starts_with("marchantia-")
            || s.starts_with("ceratodon-")
            || s.starts_with("funaria-")
        {
            (85.0, 540.0, 18.0, 0.08)
        } else if s.starts_with("macrocystis-")
            || s.starts_with("ecklonia-")
            || s.starts_with("durvillaea-")
            || s.starts_with("sargassum-")
            || s.starts_with("laminaria-")
            || s.starts_with("posidonia-")
            || s.starts_with("zostera-")
            || s.starts_with("halophila-")
            || s.starts_with("nymphaea-")
            || s.starts_with("nelumbo-")
            || s.starts_with("azolla-")
            || s.starts_with("lemna-")
            || s.starts_with("ulva-")
        {
            (45.0, 1025.0, 32.0, 0.04)
        } else if s.starts_with("carpobrotus-")
            || s.starts_with("aloe-")
            || s.starts_with("agave-")
            || s.starts_with("opuntia-")
            || s.starts_with("crassula-")
            || s.starts_with("euphorbia-")
            || s.starts_with("salicornia-")
        {
            (65.0, 960.0, 26.0, 0.09)
        } else if s.starts_with("wahlenbergia-")
            || s.starts_with("swainsona-")
            || s.starts_with("pterostylis-")
            || s.starts_with("bulbine-")
            || s.starts_with("taraxacum-")
            || s.starts_with("trifolium-")
            || s.starts_with("dichondra-")
            || s.starts_with("plantago-")
            || s.starts_with("microseris-")
            || s.starts_with("hypochaeris-")
            || s.starts_with("groundcover-")
        {
            (180.0, 880.0, 36.0, 0.05)
        } else if s.starts_with("eucalyptus-") || s.starts_with("corymbia-") {
            (12_400.0, 910.0, 48.0, 0.036)
        } else if s.starts_with("acacia-") || s.starts_with("allocasuarina-") || s.starts_with("casuarina-") {
            (10_200.0, 790.0, 44.0, 0.030)
        } else if s.starts_with("banksia-") || s.starts_with("callistemon-") || s.starts_with("melaleuca-") {
            (8_800.0, 710.0, 42.0, 0.032)
        } else if s.starts_with("lomandra-") || s.starts_with("poa-") || s.starts_with("themeda-") {
            (2_400.0, 430.0, 38.0, 0.060)
        } else if s.starts_with("dicksonia-") || s.starts_with("cyathea-") || s.starts_with("blechnum-") {
            (3_900.0, 520.0, 54.0, 0.050)
        } else {
            (9_500.0, 740.0, 45.0, 0.034)
        };
        Self {
            slug: slug.to_string(),
            entity_iri: format!("https://ecopunk.org/entity/taxa/{slug}"),
            height_m,
            canopy_radius_m,
            trunk_radius_m: (height_m * trunk_frac).max(0.015),
            youngs_modulus_mpa: e_mpa,
            wood_density_kg_m3: rho,
            chlorophyll_ug_cm2: chl,
        }
    }
}

/// Build a compact hierarchical `Mode 0x01` (`M64HoloRecord`) botanical container (`<= 4 KB`, 32 segments)
/// encoding trunk/branch Young's modulus, wood density, cantilever/branch/leaf modal sway frequencies
/// `natural_freq_omega`, and 6-band leaf chlorophyll + NIR red-edge spectral reflectance.
pub fn build_flora_holo_m64(spec: &FloraHoloSpec) -> Result<Vec<u8>, String> {
    let h = spec.height_m.max(0.25);
    let r_trunk = spec.trunk_radius_m.max(0.01);
    let r_canopy = spec.canopy_radius_m.max(0.15);
    let e_pa = (spec.youngs_modulus_mpa.max(12.0) as f64) * 1.0e6;
    let rho = (spec.wood_density_kg_m3.max(120.0)) as f64;

    // Euler-Bernoulli tapered cantilever fundamental sway frequency:
    // omega_0 ~ (3.516 / (2 * H^2)) * r_trunk * sqrt(E / rho)
    let c_wave = (e_pa / rho).sqrt();
    let omega_trunk = ((1.758 * (r_trunk as f64) / ((h as f64) * (h as f64))) * c_wave)
        .clamp(0.45, 18.0) as f32;
    let omega_branch = (omega_trunk * 2.65).clamp(1.2, 32.0);
    let omega_leaf_flutter = (omega_trunk * 7.40).clamp(4.5, 58.0);

    // Pack Young's modulus (GPa * 10 in 0..255) & wood density (kg/m^3 / 8 in 0..255) into hamiltonian_potential
    let e_q8 = ((spec.youngs_modulus_mpa / 100.0).round().clamp(1.0, 255.0)) as u8;
    let rho_q8 = ((spec.wood_density_kg_m3 / 8.0).round().clamp(1.0, 255.0)) as u8;
    let is_non_chlorophyll = spec.chlorophyll_ug_cm2 <= 0.5;
    let chl_q8 = if is_non_chlorophyll {
        0u8
    } else {
        ((spec.chlorophyll_ug_cm2 * 3.2).round().clamp(16.0, 255.0)) as u8
    };

    // 6-band spectral SPD: [450nm B, 500nm BG, 550nm G, 670nm R_abs, 720nm RedEdge, 850nm NIR]
    let slug_lower = spec.slug.to_ascii_lowercase();
    let is_biolum = slug_lower.starts_with("omphalotus-")
        || slug_lower.starts_with("panellus-")
        || slug_lower.contains("chlorophos")
        || slug_lower.contains("bioluminescent")
        || slug_lower.contains("luciferin");
    let (leaf_spd, bark_spd): ([u8; 6], [u8; 6]) = if is_non_chlorophyll {
        let cap_spd = if is_biolum {
            [64, 148, 196, 136, 148, 162]
        } else {
            [68, 86, 112, 142, 154, 168]
        };
        (cap_spd, [52, 64, 78, 96, 112, 126])
    } else {
        let chl_norm = (spec.chlorophyll_ug_cm2 / 65.0).clamp(0.2, 1.0);
        (
            [
                (24.0 * (1.1 - 0.3 * chl_norm)).round() as u8,
                (42.0 * (1.05 - 0.2 * chl_norm)).round() as u8,
                (88.0 + 36.0 * (1.0 - 0.35 * chl_norm)).round() as u8,
                (18.0 + 22.0 * (1.0 - chl_norm)).round() as u8,
                164,
                232,
            ],
            [56, 68, 82, 104, 128, 152],
        )
    };

    let did_hash = qualia_core_db::q_hash(&spec.entity_iri);
    let segment_count: usize = 32; // 1 root trunk + 7 scaffold limbs + 24 foliar crown clusters (`2,048 B` payload)
    let mut records = Vec::with_capacity(segment_count);

    for idx in 0..segment_count {
        let mut rec = M64HoloRecord::default();
        rec.metric_variety = 2; // Hyperbolic taxonomic botanical tree
        rec.semantic_node_idx = (idx.min(255)) as u8;
        rec.provenance_did_hash = did_hash;

        if idx == 0 {
            // Segment 0: Primary Basal Trunk
            rec.local_origin = [f16_bits(0.0), f16_bits(0.0), f16_bits(0.0)];
            rec.parent_joint_offset = 0;
            rec.scale_bounds = [f16_bits(0.45), f16_bits(1.85)];
            rec.topological_spin = 1375; // Golden-angle phyllotaxis ~137.5 deg
            rec.natural_freq_omega = [
                f16_bits(omega_trunk),
                f16_bits(omega_trunk * 0.35),
                f16_bits(omega_trunk * 1.04),
            ];
            rec.damping_decay = f16_bits(0.14);
            rec.mass_amplitude = f16_bits((spec.wood_density_kg_m3 * r_trunk * r_trunk * h).max(0.5));
            rec.phase_attractor_mask = 0x0003;
            rec.hamiltonian_potential = u32::from_le_bytes([e_q8, rho_q8, chl_q8, 1]);
            rec.sdf_harmonics = [48, -22, 16, 8, -12, 6, 4, -5, 3, 2, -2, 1];
            rec.tropism_sensitivity = [38, -96, 44, 24];
            rec.spectral_spd_base = bark_spd;
            rec.subsurface_roughness = [18, 212];
        } else if idx < 8 {
            // Segments 1..7: Primary Scaffold Branches
            let theta = (idx as f32) * 2.399_963_1; // Golden angle radians
            let y_b = h * (0.38 + 0.07 * (idx as f32));
            let r_b = r_canopy * (0.35 + 0.05 * ((idx % 4) as f32));
            rec.local_origin = [
                f16_bits(r_b * theta.cos()),
                f16_bits(y_b),
                f16_bits(r_b * theta.sin()),
            ];
            rec.parent_joint_offset = -(idx as i16);
            rec.scale_bounds = [f16_bits(0.55), f16_bits(1.65)];
            rec.topological_spin = ((idx as i32 * 2351) % 16384 - 8192) as i16;
            let branch_tune = 1.0 + 0.08 * (idx as f32);
            rec.natural_freq_omega = [
                f16_bits(omega_branch * branch_tune),
                f16_bits(omega_branch * 0.72 * branch_tune),
                f16_bits(omega_branch * 1.08 * branch_tune),
            ];
            rec.damping_decay = f16_bits(0.22);
            rec.mass_amplitude = f16_bits((spec.wood_density_kg_m3 * 0.04 * r_trunk * h).max(0.15));
            rec.phase_attractor_mask = 0x0007;
            rec.hamiltonian_potential = u32::from_le_bytes([e_q8, rho_q8, chl_q8, 2]);
            rec.sdf_harmonics = [
                32,
                -18 + (idx as i8),
                21,
                -9,
                14,
                -6,
                7,
                -4,
                3,
                -2,
                2,
                -1,
            ];
            rec.tropism_sensitivity = [72, -64, 36, 52];
            rec.spectral_spd_base = bark_spd;
            rec.subsurface_roughness = [26, 196];
        } else {
            // Segments 8..31: Chlorophyll Foliar Crown Clusters (Beer-Lambert translucent canopy)
            let parent = 1 + (idx % 7);
            let k = (idx - 8) as f32;
            let phi = k * 2.399_963_1;
            let crown_frac = (k + 0.5) / 24.0;
            let rad = r_canopy * (0.45 + 0.55 * (1.0 - (2.0 * crown_frac - 1.0).powi(2)).sqrt());
            let y_c = h * (0.48 + 0.50 * crown_frac);
            rec.local_origin = [
                f16_bits(rad * phi.cos()),
                f16_bits(y_c),
                f16_bits(rad * phi.sin()),
            ];
            rec.parent_joint_offset = (parent as i16) - (idx as i16);
            rec.scale_bounds = [f16_bits(0.65), f16_bits(1.45)];
            rec.topological_spin = ((k as i32 * 1949) % 24000 - 12000) as i16;
            let flutter = omega_leaf_flutter * (0.88 + 0.24 * crown_frac);
            rec.natural_freq_omega = [
                f16_bits(flutter),
                f16_bits(flutter * 1.18),
                f16_bits(flutter * 0.94),
            ];
            rec.damping_decay = f16_bits(0.36);
            rec.mass_amplitude = f16_bits(0.18 + 0.06 * (1.0 - crown_frac));
            rec.phase_attractor_mask = 0x000F;
            rec.hamiltonian_potential = u32::from_le_bytes([e_q8, rho_q8, chl_q8, 3]);
            let h0 = (26.0 + 18.0 * phi.sin()).round() as i8;
            let h1 = (19.0 * phi.cos()).round() as i8;
            rec.sdf_harmonics = [h0, h1, -14, 18, -11, 9, -7, 6, -4, 3, -2, 2];
            rec.tropism_sensitivity = [108, -28, 62, 94];
            rec.spectral_spd_base = leaf_spd;
            rec.subsurface_roughness = [178, 132]; // Strong backlit warm chlorophyll Beer-Lambert transmittance
        }
        records.push(rec);
    }

    let dir_off = 64 + LRM3_BLOCK_BYTES;
    let payload_off = dir_off + 64;
    let raw_payload_len = segment_count * 64;
    let stored_len = raw_payload_len + BLAKE3_TRAILER_BYTES;
    let total_file_size = payload_off + stored_len;

    let mut buffer = vec![0u8; total_file_size];

    let mut lrm3 = M64LocalMetricHeader::default();
    lrm3.scale_tier = 2;
    lrm3.coord_frame_kind = COORD_FRAME_CARTESIAN_MICROMETER;
    lrm3.anchor_did_hash = did_hash;
    lrm3.anisotropic_scale_um = [1000.0, 1000.0, 1000.0];
    let rx_mm = (r_canopy * 1000.0).round() as i32;
    let hy_mm = (h * 1000.0).round() as i32;
    lrm3.bbox_min_um = [-rx_mm, -(hy_mm / 3), -rx_mm];
    lrm3.bbox_max_um = [rx_mm, hy_mm, rx_mm];
    lrm3.update_crc();
    buffer[64..dir_off].copy_from_slice(bytemuck::bytes_of(&lrm3));

    for (i, rec) in records.iter().enumerate() {
        let off = payload_off + i * 64;
        buffer[off..off + 64].copy_from_slice(bytemuck::bytes_of(rec));
    }
    let trailer = blake3_trailer(&buffer[payload_off..payload_off + raw_payload_len]);
    buffer[payload_off + raw_payload_len..total_file_size].copy_from_slice(&trailer);

    let mut uuid = [0u8; 16];
    uuid.copy_from_slice(&trailer[..16]);

    let mut entry = M64ChunkDirectoryEntry {
        chunk_uuid: uuid,
        spatial_hilbert_index: encode_hilbert3d_u64(0, 0, 0, 4),
        byte_offset: payload_off as u64,
        byte_length: stored_len as u32,
        record_count: segment_count as u32,
        srid_geodetic_code: M64_SRID_LOCAL_MICROMETER,
        lut_bank_epoch_id: 1,
        chunk_record_mode: M64_MODE_HOLO,
        compression_flags: M64_CODEC_BLAKE3_FULL,
        bao_root_hash_prefix: [0u8; 12],
        entry_crc32c: 0,
    };
    entry.update_crc();
    buffer[dir_off..payload_off].copy_from_slice(bytemuck::bytes_of(&entry));

    let mut header = M64Header::default();
    header.total_file_size = total_file_size as u64;
    header.chunk_table_offset = dir_off as u64;
    header.chunk_count = 1;
    header.container_flags = M64_FLAG_LOCAL_METRIC_LRM3 as u32;
    header.update_crc();
    buffer[..64].copy_from_slice(bytemuck::bytes_of(&header));

    validate_domain_m64_bytes(&buffer, Some(M64EntityDomain::Flora))?;
    Ok(buffer)
}

// ============================================================================
// 2. Fauna & Clinical Anatomy -> Mode 0x05 (`M64BioTissueRecord`)
// ============================================================================

/// Constitutive anatomical profile for [`build_fauna_or_anatomy_bio_tissue_m64`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BioTissueProfileKind {
    /// Four-chamber cardiac organ (`anatomyAtlas-heart`): Lumen -> Helical Myocardium -> Epicardial Fat -> Pericardium.
    CardiacMyocardium,
    /// Visceral parenchymal / vascular organ (`anatomyAtlas-kidney`, `liver`, `lung`, `brain`).
    VisceralOrgan,
    /// Endoskeletal vertebrate (`homo-sapiens`, `macropus-giganteus`, birds, reptiles, mammals):
    /// radial depth `d in [0, 1]` from `periosteum_capsule [0, 0.08]` to `dermis_epidermis [0.92, 1.0]`.
    VertebrateSomatic,
    /// Exoskeletal / arthropod invertebrate (`cuticular_sclerite` outer shell over haemolymph & muscle).
    ArthropodExoskeletal,
}

/// Specification for [`build_fauna_or_anatomy_bio_tissue_m64`].
#[derive(Clone, Debug)]
pub struct BioTissueSpec {
    pub slug: String,
    pub entity_iri: String,
    pub profile: BioTissueProfileKind,
    pub half_extents_m: [f32; 3],
}

impl BioTissueSpec {
    pub fn for_entity(slug: &str, org: Option<&str>, aabb_min: [f32; 3], aabb_max: [f32; 3]) -> Self {
        let s = slug.to_ascii_lowercase();
        let o = org.unwrap_or("").to_ascii_lowercase();
        let profile = if s.contains("heart") || s.contains("cardiac") {
            BioTissueProfileKind::CardiacMyocardium
        } else if o.contains("humancentrichealth")
            || s.starts_with("anatomyatlas-")
            || s.contains("kidney")
            || s.contains("liver")
            || s.contains("lung")
            || s.contains("brain")
        {
            BioTissueProfileKind::VisceralOrgan
        } else if s.contains("apis-")
            || s.contains("papilio-")
            || s.contains("cherax-")
            || s.contains("invertebrate")
        {
            BioTissueProfileKind::ArthropodExoskeletal
        } else {
            BioTissueProfileKind::VertebrateSomatic
        };
        let hx = ((aabb_max[0] - aabb_min[0]) * 0.5).max(0.04);
        let hy = ((aabb_max[1] - aabb_min[1]) * 0.5).max(0.04);
        let hz = ((aabb_max[2] - aabb_min[2]) * 0.5).max(0.04);
        let iri = if o.contains("humancentrichealth") {
            format!("https://humancentrichealth.org/anatomy/{slug}")
        } else {
            format!("https://ecopunk.org/entity/taxa/{slug}")
        };
        Self {
            slug: slug.to_string(),
            entity_iri: iri,
            profile,
            half_extents_m: [hx, hy, hz],
        }
    }
}

/// Build a `16×16×16` `LRM3` Hilbert brick of `Mode 0x05` (`M64BioTissueRecord`) parameterized by
/// intrinsic radial tissue depth `d in [0, 1]`, orthotropic shear & Young's moduli, wet density,
/// acoustic impedance / radiodensity, helical/longitudinal fiber direction, and metabolic perfusion.
pub fn build_fauna_or_anatomy_bio_tissue_m64(spec: &BioTissueSpec) -> Result<Vec<u8>, String> {
    let dir_off = 64 + LRM3_BLOCK_BYTES;
    let payload_off = dir_off + 64;
    let total_file_size = payload_off + M64_BRICK3D_BYTES;
    let mut buffer = vec![0u8; total_file_size];

    let did_hash = qualia_core_db::q_hash(&spec.entity_iri);
    let [hx, hy, hz] = spec.half_extents_m;

    let mut lrm3 = M64LocalMetricHeader::default();
    lrm3.scale_tier = 1;
    lrm3.coord_frame_kind = COORD_FRAME_CARTESIAN_MICROMETER;
    lrm3.anchor_did_hash = did_hash;
    lrm3.origin_offset_m = [-hx as f64, 0.0, -hz as f64];
    lrm3.anisotropic_scale_um = [
        (2.0 * hx * 1_000_000.0) / 16.0,
        (2.0 * hy * 1_000_000.0) / 16.0,
        (2.0 * hz * 1_000_000.0) / 16.0,
    ];
    lrm3.bbox_min_um = [-(hx * 1_000_000.0) as i32, 0, -(hz * 1_000_000.0) as i32];
    lrm3.bbox_max_um = [
        (hx * 1_000_000.0) as i32,
        (2.0 * hy * 1_000_000.0) as i32,
        (hz * 1_000_000.0) as i32,
    ];
    lrm3.update_crc();
    buffer[64..dir_off].copy_from_slice(bytemuck::bytes_of(&lrm3));

    for lz in 0..M64_BRICK3D_SIDE as u8 {
        let nz = ((lz as f32 + 0.5) / 8.0) - 1.0;
        for ly in 0..M64_BRICK3D_SIDE as u8 {
            let ny = ((ly as f32 + 0.5) / 8.0) - 1.0;
            for lx in 0..M64_BRICK3D_SIDE as u8 {
                let nx = ((lx as f32 + 0.5) / 8.0) - 1.0;
                // Normalized ellipsoidal outer envelope and intrinsic radial tissue depth d in [0, 1]
                let r_cross = (nx * nx + nz * nz).sqrt();
                let (outer_env, intrinsic_d) = match spec.profile {
                    BioTissueProfileKind::VertebrateSomatic => {
                        let env = (nx * nx + nz * nz + 0.35 * ny * ny).sqrt();
                        let d = if r_cross <= 0.11 && ny.abs() <= 0.70 {
                            0.03
                        } else if r_cross <= 0.21 && ny.abs() <= 0.82 {
                            0.06
                        } else {
                            (0.09 + ((env - 0.21).max(0.0) / 0.79) * 0.91).clamp(0.09, 1.0)
                        };
                        (env, d)
                    }
                    BioTissueProfileKind::ArthropodExoskeletal => {
                        let env = (nx * nx + nz * nz + 0.35 * ny * ny).sqrt();
                        (env, env.clamp(0.0, 1.0))
                    }
                    _ => {
                        let env = (nx * nx + ny * ny + nz * nz).sqrt();
                        (env, env.clamp(0.0, 1.0))
                    }
                };

                let mut rec = M64BioTissueRecord::default();
                let d_q8 = ((intrinsic_d * 255.0).round() as u64) & 0xFF;
                rec.header = ((lx as u64) & 0xF)
                    | (((ly as u64) & 0xF) << 4)
                    | (((lz as u64) & 0xF) << 8)
                    | (d_q8 << 16);
                rec.ontogeny_pathology_flags = FLAG_REMODELING_INTACT;

                if outer_env <= 1.02 {
                    let d = intrinsic_d;
                    match spec.profile {
                        BioTissueProfileKind::CardiacMyocardium => {
                            if d < 0.30 {
                                // Ventricular / Atrial Blood Lumen (`TISSUE_CLASS_LUMEN = 10`)
                                rec.tissue_class_id = TISSUE_CLASS_LUMEN;
                                rec.apparent_density_kg_m3 = 1060; // Whole blood wet density
                                rec.set_porosity_bv_tv(1.0);
                                rec.set_elastic_moduli_mpa(0.01, 0.01, 0.01, 0.004);
                                rec.muscle_hu_q8 = 42; // Blood ~42 HU (acoustic Z_a ~ 1.67 MRayl)
                                rec.set_fascia_sdf_mm((d - 0.94) * 55.0);
                                rec.set_perfusion_metabolic(0.98);
                                rec.set_fiber_dir([0.0, 1.0, 0.0]);
                                rec.optical_lut_index = 101;
                            } else if d < 0.86 {
                                // Streeter transmural helical Myocardium (+60 deg endocardial -> -60 deg epicardial)
                                let wall_t = (d - 0.30) / 0.56;
                                let helix_rad = (1.0472 * (1.0 - 2.0 * wall_t)).clamp(-1.05, 1.05);
                                let azim = nz.atan2(nx);
                                let tx = -azim.sin() * helix_rad.cos();
                                let ty = helix_rad.sin();
                                let tz = azim.cos() * helix_rad.cos();
                                rec.tissue_class_id = TISSUE_CLASS_MYOCARDIUM;
                                rec.apparent_density_kg_m3 = 1055;
                                rec.set_porosity_bv_tv(0.14);
                                rec.set_elastic_moduli_mpa(0.42, 0.18, 0.16, 0.095); // Active/passive myocardial MPa
                                rec.muscle_hu_q8 = 54; // Acoustic Z_a ~ 1.71 MRayl
                                rec.set_imat_fraction(0.03);
                                rec.set_fascia_sdf_mm((d - 0.94) * 55.0);
                                rec.set_perfusion_metabolic(0.92);
                                rec.set_fiber_dir([tx, ty, tz]);
                                rec.optical_lut_index = 77;
                            } else if d < 0.94 {
                                rec.tissue_class_id = TISSUE_CLASS_EPICARDIAL_FAT;
                                rec.apparent_density_kg_m3 = 920;
                                rec.set_elastic_moduli_mpa(0.035, 0.035, 0.035, 0.012);
                                rec.muscle_hu_q8 = -85; // Adipose HU (acoustic Z_a ~ 1.34 MRayl)
                                rec.set_imat_fraction(0.88);
                                rec.set_fascia_sdf_mm((d - 0.94) * 55.0);
                                rec.set_perfusion_metabolic(0.28);
                                rec.set_fiber_dir([nx, 0.0, nz]);
                                rec.optical_lut_index = 112;
                            } else {
                                // Serous Pericardial Sac (`TISSUE_CLASS_FASCIA_APONEUROSIS = 8`)
                                rec.tissue_class_id = TISSUE_CLASS_FASCIA_APONEUROSIS;
                                rec.apparent_density_kg_m3 = 1120;
                                rec.set_elastic_moduli_mpa(28.0, 24.0, 8.0, 9.2);
                                rec.muscle_hu_q8 = 68;
                                rec.set_fascia_sdf_mm(0.0);
                                rec.set_perfusion_metabolic(0.35);
                                rec.set_fiber_dir([-nz, 0.2, nx]);
                                rec.optical_lut_index = 84;
                            }
                        }
                        BioTissueProfileKind::VisceralOrgan => {
                            if d < 0.22 {
                                rec.tissue_class_id = TISSUE_CLASS_LUMEN;
                                rec.apparent_density_kg_m3 = 1050;
                                rec.set_elastic_moduli_mpa(0.02, 0.02, 0.02, 0.006);
                                rec.muscle_hu_q8 = 36;
                                rec.set_perfusion_metabolic(0.95);
                                rec.set_fiber_dir([0.0, 1.0, 0.0]);
                                rec.optical_lut_index = 101;
                            } else if d < 0.90 {
                                rec.tissue_class_id = TISSUE_CLASS_SKELETAL_MUSCLE;
                                rec.apparent_density_kg_m3 = 1060;
                                rec.set_elastic_moduli_mpa(0.18, 0.14, 0.14, 0.055);
                                rec.muscle_hu_q8 = 48;
                                rec.set_fascia_sdf_mm((d - 0.90) * 40.0);
                                rec.set_perfusion_metabolic(0.84);
                                rec.set_fiber_dir([nx, ny, nz]);
                                rec.optical_lut_index = 68;
                            } else {
                                rec.tissue_class_id = TISSUE_CLASS_FASCIA_APONEUROSIS;
                                rec.apparent_density_kg_m3 = 1115;
                                rec.set_elastic_moduli_mpa(22.0, 18.0, 6.5, 7.4);
                                rec.muscle_hu_q8 = 64;
                                rec.set_fascia_sdf_mm(0.0);
                                rec.set_perfusion_metabolic(0.40);
                                rec.set_fiber_dir([-nz, 0.0, nx]);
                                rec.optical_lut_index = 84;
                            }
                        }
                        BioTissueProfileKind::ArthropodExoskeletal => {
                            if d < 0.78 {
                                rec.tissue_class_id = TISSUE_CLASS_SKELETAL_MUSCLE;
                                rec.apparent_density_kg_m3 = 1065;
                                rec.set_elastic_moduli_mpa(0.65, 0.25, 0.25, 0.18);
                                rec.muscle_hu_q8 = 46;
                                rec.set_perfusion_metabolic(0.66);
                                rec.set_fiber_dir([0.0, 1.0, 0.0]);
                                rec.optical_lut_index = 62;
                            } else {
                                rec.tissue_class_id = TISSUE_CLASS_CUTICULAR_SCLERITE;
                                rec.apparent_density_kg_m3 = 1280;
                                rec.set_mineralization_ratio(0.42);
                                rec.set_elastic_moduli_mpa(4_200.0, 2_800.0, 1_900.0, 1_350.0);
                                rec.muscle_hu_q8 = 112;
                                rec.set_perfusion_metabolic(0.12);
                                rec.set_fiber_dir([-nz, 0.2, nx]);
                                rec.optical_lut_index = 55;
                            }
                        }
                        BioTissueProfileKind::VertebrateSomatic => {
                            // Intrinsic radial tissue depth d in [0, 1]:
                            // [0.00, 0.08] periosteum_capsule / cortical+trabecular bone
                            // [0.08, 0.15] hyaline_cartilage / deep tendon enthesis
                            // [0.15, 0.75] skeletal_muscle
                            // [0.75, 0.92] subcutis_fascia + adipose
                            // [0.92, 1.00] dermis_epidermis
                            if d <= 0.08 {
                                rec.tissue_class_id = if d < 0.04 {
                                    TISSUE_CLASS_TRABECULAR_BONE
                                } else {
                                    TISSUE_CLASS_CORTICAL_BONE
                                };
                                rec.apparent_density_kg_m3 = if d < 0.04 { 1180 } else { 1880 };
                                rec.mineral_vbmd_mg_cm3 = if d < 0.04 { 320 } else { 1140 };
                                rec.set_porosity_bv_tv(if d < 0.04 { 0.34 } else { 0.93 });
                                rec.set_mineralization_ratio(0.68);
                                rec.set_elastic_moduli_mpa(17_800.0, 10_400.0, 10_100.0, 3_500.0);
                                rec.muscle_hu_q8 = 127; // Acoustic Z_a ~ 7.38 MRayl
                                rec.set_fascia_sdf_mm((d - 0.75) * 120.0);
                                rec.set_perfusion_metabolic(0.24);
                                rec.set_fiber_dir([0.0, 1.0, 0.0]);
                                rec.optical_lut_index = 12;
                            } else if d <= 0.15 {
                                rec.tissue_class_id = TISSUE_CLASS_HYALINE_CARTILAGE;
                                rec.apparent_density_kg_m3 = 1100;
                                rec.set_porosity_bv_tv(0.72);
                                rec.set_elastic_moduli_mpa(14.5, 9.2, 9.0, 4.1);
                                rec.muscle_hu_q8 = 74;
                                rec.set_fascia_sdf_mm((d - 0.75) * 120.0);
                                rec.set_perfusion_metabolic(0.15);
                                rec.set_fiber_dir([0.0, 1.0, 0.0]);
                                rec.optical_lut_index = 31;
                            } else if d <= 0.75 {
                                rec.tissue_class_id = TISSUE_CLASS_SKELETAL_MUSCLE;
                                rec.apparent_density_kg_m3 = 1060;
                                rec.set_porosity_bv_tv(0.16);
                                rec.set_elastic_moduli_mpa(0.85, 0.24, 0.22, 0.14);
                                rec.muscle_hu_q8 = 56; // Acoustic Z_a ~ 1.70 MRayl
                                rec.set_imat_fraction(0.045);
                                rec.set_fascia_sdf_mm((d - 0.75) * 120.0);
                                rec.set_perfusion_metabolic(0.72);
                                rec.set_fiber_dir([0.08 * nx, 0.98, 0.08 * nz]);
                                rec.optical_lut_index = 64;
                            } else if d <= 0.92 {
                                let is_fascia_plane = (d - 0.76).abs() < 0.035 || (d - 0.91).abs() < 0.02;
                                rec.tissue_class_id = if is_fascia_plane {
                                    TISSUE_CLASS_FASCIA_APONEUROSIS
                                } else {
                                    TISSUE_CLASS_ADIPOSE
                                };
                                rec.apparent_density_kg_m3 = if is_fascia_plane { 1125 } else { 925 };
                                if is_fascia_plane {
                                    rec.set_elastic_moduli_mpa(32.0, 26.0, 8.0, 10.5);
                                    rec.muscle_hu_q8 = 66;
                                } else {
                                    rec.set_elastic_moduli_mpa(0.028, 0.028, 0.028, 0.0095);
                                    rec.muscle_hu_q8 = -92; // Acoustic Z_a ~ 1.34 MRayl
                                    rec.set_imat_fraction(0.90);
                                }
                                rec.set_fascia_sdf_mm((d - 0.76) * 80.0);
                                rec.set_perfusion_metabolic(0.26);
                                rec.set_fiber_dir([-nz, 0.15, nx]);
                                rec.optical_lut_index = if is_fascia_plane { 84 } else { 93 };
                            } else {
                                // [0.92, 1.00] dermis_epidermis collagenous skin barrier
                                rec.tissue_class_id = TISSUE_CLASS_FASCIA_APONEUROSIS;
                                rec.apparent_density_kg_m3 = 1110;
                                rec.set_elastic_moduli_mpa(18.5, 16.0, 5.2, 6.4);
                                rec.muscle_hu_q8 = 62; // Acoustic Z_a ~ 1.78 MRayl
                                rec.set_fascia_sdf_mm((d - 0.92) * 80.0);
                                rec.set_perfusion_metabolic(0.48);
                                rec.set_fiber_dir([-nz, 0.25, nx]);
                                rec.optical_lut_index = 99;
                            }
                        }
                    }
                    // Acoustic impedance Z_a in 0.01 MRayl packed in lower bits of epistemic_method_packed alongside DID provenance
                    let c_sound_m_s: u64 = match rec.tissue_class_id {
                        TISSUE_CLASS_CORTICAL_BONE => 3950,
                        TISSUE_CLASS_TRABECULAR_BONE => 2450,
                        TISSUE_CLASS_CUTICULAR_SCLERITE => 2750,
                        TISSUE_CLASS_ADIPOSE | TISSUE_CLASS_EPICARDIAL_FAT => 1450,
                        TISSUE_CLASS_FASCIA_APONEUROSIS => 1620,
                        _ => 1585,
                    };
                    let z_acoustic_krayl =
                        ((rec.apparent_density_kg_m3 as u64) * c_sound_m_s) / 1000;
                    rec.epistemic_method_packed =
                        (did_hash & 0xFFFF_FFFF_0000_0000) | (z_acoustic_krayl & 0xFFFF_FFFF);
                } else {
                    rec.tissue_class_id = TISSUE_CLASS_EMPTY;
                }
                rec.update_crc();

                let idx = brick_voxel_linear_index(lx, ly, lz);
                let off = payload_off + idx * 64;
                buffer[off..off + 64].copy_from_slice(bytemuck::bytes_of(&rec));
            }
        }
    }

    let digest = blake3::hash(&buffer[payload_off..total_file_size]);
    let mut uuid = [0u8; 16];
    uuid.copy_from_slice(&digest.as_bytes()[..16]);

    let mut entry = M64ChunkDirectoryEntry {
        chunk_uuid: uuid,
        spatial_hilbert_index: encode_hilbert3d_u64(0, 0, 0, 4),
        byte_offset: payload_off as u64,
        byte_length: M64_BRICK3D_BYTES as u32,
        record_count: M64_BRICK3D_RECORDS as u32,
        srid_geodetic_code: M64_SRID_LOCAL_MICROMETER,
        lut_bank_epoch_id: 2,
        chunk_record_mode: M64_MODE_BIO_TISSUE,
        compression_flags: 0, // Per-record CRC-32C verified directly by M64Reader
        bao_root_hash_prefix: [0u8; 12],
        entry_crc32c: 0,
    };
    entry.update_crc();
    buffer[dir_off..payload_off].copy_from_slice(bytemuck::bytes_of(&entry));

    let mut header = M64Header::default();
    header.total_file_size = total_file_size as u64;
    header.chunk_table_offset = dir_off as u64;
    header.chunk_count = 1;
    header.container_flags =
        (M64_FLAG_3D_BRICK_16X16X16 as u32) | (M64_FLAG_LOCAL_METRIC_LRM3 as u32);
    header.update_crc();
    buffer[..64].copy_from_slice(bytemuck::bytes_of(&header));

    validate_domain_m64_bytes(&buffer, Some(M64EntityDomain::FaunaAndClinicalAnatomy))?;
    Ok(buffer)
}

// ============================================================================
// 3. Made-World Shells (`qualia-poiesis/*`) -> Mode 0x04 (`M64ShellRecord`)
// ============================================================================

/// Constitutive structural engineering material class for [`MadeShellSpec`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum MadeMaterialClass {
    AutomotiveSteelSheet = 1,
    MarinePontoonHdpeAluminium = 2,
    HeritageSeasonedSlabTimber = 3,
    HeritageForgedBrassIron = 4,
    ArchitecturalConcreteMasonry = 5,
    CamperCompositeSandwich = 6,
    SpacecraftAerospaceCfrp = 7,
}

/// Specification for [`build_made_world_shell_m64`].
#[derive(Clone, Debug)]
pub struct MadeShellSpec {
    pub slug: String,
    pub entity_iri: String,
    pub material_class: MadeMaterialClass,
    pub shell_thickness_mm: f32,
    pub youngs_modulus_gpa: f32,
    pub density_kg_m3: f32,
    pub thermal_conductivity_w_mk: f32,
    /// Enclosed buoyant displacement volume in m^3 (`> 0` for `river-pontoon`, boats, and wading vehicle lower hulls).
    pub buoyant_displacement_m3: f32,
    pub aabb_min: [f32; 3],
    pub aabb_max: [f32; 3],
    /// Optional authored triangle mesh (`(positions, triangles)`). When `None`, synthesizes a closed
    /// chamfered 2-manifold structural hull matching `aabb_min..aabb_max`.
    pub explicit_mesh: Option<(Vec<[f32; 3]>, Vec<[u32; 3]>)>,
}

impl MadeShellSpec {
    pub fn for_artefact(slug: &str, aabb_min: [f32; 3], aabb_max: [f32; 3]) -> Self {
        let s = slug.to_ascii_lowercase();
        let lx = (aabb_max[0] - aabb_min[0]).max(0.08);
        let ly = (aabb_max[1] - aabb_min[1]).max(0.08);
        let lz = (aabb_max[2] - aabb_min[2]).max(0.08);
        let box_vol = lx * ly * lz;

        let (mat, thick_mm, e_gpa, rho, k_th, buoy_m3) = if s.contains("pontoon") || s.contains("boat") || s.contains("kayak") {
            (MadeMaterialClass::MarinePontoonHdpeAluminium, 6.5, 69.0, 955.0, 0.48, (box_vol * 0.62).max(0.85))
        } else if s.contains("cubesat") || s.contains("orbital") || s.contains("satellite") || s.contains("starlink") {
            (MadeMaterialClass::SpacecraftAerospaceCfrp, 3.2, 135.0, 1580.0, 12.5, 0.0)
        } else if s.contains("pocket-watch") || s.contains("brass") {
            (MadeMaterialClass::HeritageForgedBrassIron, 1.8, 105.0, 8470.0, 109.0, 0.0)
        } else if s.contains("1834") || s.contains("1842") || s.contains("1858") || s.contains("slab-hut") || s.contains("log-gaol") || s.contains("cart") || s.contains("cottage") {
            (MadeMaterialClass::HeritageSeasonedSlabTimber, 48.0, 14.2, 860.0, 0.17, 0.0)
        } else if s.contains("camper") || s.contains("caravan") || s.contains("tent") {
            (MadeMaterialClass::CamperCompositeSandwich, 24.0, 28.0, 620.0, 0.065, (box_vol * 0.18).max(0.25))
        } else if s.contains("car") || s.contains("wagon") || s.contains("ute") || s.contains("vehicle") || s.contains("tram") {
            (MadeMaterialClass::AutomotiveSteelSheet, 1.6, 205.0, 7850.0, 45.0, (box_vol * 0.28).max(0.65))
        } else {
            (MadeMaterialClass::ArchitecturalConcreteMasonry, 180.0, 32.0, 2380.0, 1.45, 0.0)
        };

        Self {
            slug: slug.to_string(),
            entity_iri: format!("https://qualia.poiesis.org/entities/{slug}"),
            material_class: mat,
            shell_thickness_mm: thick_mm,
            youngs_modulus_gpa: e_gpa,
            density_kg_m3: rho,
            thermal_conductivity_w_mk: k_th,
            buoyant_displacement_m3: buoy_m3,
            aabb_min,
            aabb_max,
            explicit_mesh: None,
        }
    }
}

fn closed_structural_hull_mesh(min: [f32; 3], max: [f32; 3]) -> (Vec<[f32; 3]>, Vec<[u32; 3]>) {
    // Subdivided closed 2-manifold structural hull (16 vertices, 28 watertight outward triangles)
    let cx = 0.5 * (min[0] + max[0]);
    let cz = 0.5 * (min[2] + max[2]);
    let hx = ((max[0] - min[0]) * 0.5).max(0.04);
    let hz = ((max[2] - min[2]) * 0.5).max(0.04);
    let y0 = min[1];
    let y2 = max[1].max(y0 + 0.08);
    let y1 = 0.5 * (y0 + y2);
    // Slight mid-belt flare for positive enclosed volume and realistic hull crease angles
    let fx = hx * 1.04;
    let fz = hz * 1.04;
    let pos = vec![
        // Bottom ring 0..3
        [cx - hx, y0, cz - hz],
        [cx + hx, y0, cz - hz],
        [cx + hx, y0, cz + hz],
        [cx - hx, y0, cz + hz],
        // Mid chine ring 4..7
        [cx - fx, y1, cz - fz],
        [cx + fx, y1, cz - fz],
        [cx + fx, y1, cz + fz],
        [cx - fx, y1, cz + fz],
        // Deck ring 8..11
        [cx - hx, y2, cz - hz],
        [cx + hx, y2, cz - hz],
        [cx + hx, y2, cz + hz],
        [cx - hx, y2, cz + hz],
        // Keel & deck crown anchors 12..13
        [cx, y0, cz],
        [cx, y2, cz],
    ];
    let tris = vec![
        // Bottom keel fan (downward -Y outward normal)
        [12, 1, 0],
        [12, 2, 1],
        [12, 3, 2],
        [12, 0, 3],
        // Lower hull strakes
        [0, 1, 5],
        [0, 5, 4],
        [1, 2, 6],
        [1, 6, 5],
        [2, 3, 7],
        [2, 7, 6],
        [3, 0, 4],
        [3, 4, 7],
        // Upper hull / wall strakes
        [4, 5, 9],
        [4, 9, 8],
        [5, 6, 10],
        [5, 10, 9],
        [6, 7, 11],
        [6, 11, 10],
        [7, 4, 8],
        [7, 8, 11],
        // Top deck crown fan (upward +Y outward normal)
        [13, 8, 9],
        [13, 9, 10],
        [13, 10, 11],
        [13, 11, 8],
    ];
    (pos, tris)
}

/// Pack structural physical traits into `M64ShellRecord.flags`:
/// - bits `0..4`: [`MadeMaterialClass`] (`1..=7`)
/// - bits `4..14`: `shell_thickness_tenth_mm` (`0..1023` -> `0.0..102.3 mm`, clamped)
/// - bits `14..23`: `youngs_modulus_gpa_half` (`0..511` -> `0..255.5 GPa`)
/// - bits `23..31`: `buoyant_displacement_dm3_div16` (`0..255` -> up to `4.08 m^3`, or bit `31` high-displacement flag)
/// - bit `31`: watertight buoyant hull flag (`buoyant_displacement_m3 > 0.0`)
pub fn pack_shell_structural_flags(spec: &MadeShellSpec) -> u32 {
    let mat = (spec.material_class as u32) & 0x0F;
    let thick = ((spec.shell_thickness_mm * 10.0).round().clamp(1.0, 1023.0) as u32) & 0x3FF;
    let mod_half = ((spec.youngs_modulus_gpa * 2.0).round().clamp(1.0, 511.0) as u32) & 0x1FF;
    let buoy_units =
        ((spec.buoyant_displacement_m3 * 1000.0 / 16.0).round().clamp(0.0, 255.0) as u32) & 0xFF;
    let buoy_flag = if spec.buoyant_displacement_m3 > 0.0 {
        1u32 << 31
    } else {
        0
    };
    mat | (thick << 4) | (mod_half << 14) | (buoy_units << 23) | buoy_flag
}

/// Build a `Mode 0x04` (`M64ShellRecord`) B-Rep structural shell container verified with per-record `CRC-32C`.
pub fn build_made_world_shell_m64(spec: &MadeShellSpec) -> Result<Vec<u8>, String> {
    let (positions, mut triangles) = match &spec.explicit_mesh {
        Some((p, t)) if p.len() >= 3 && !t.is_empty() => (p.clone(), t.clone()),
        _ => closed_structural_hull_mesh(spec.aabb_min, spec.aabb_max),
    };
    // Cap B-Rep face count for compact streaming sidecars (`<= 4,096` faces = `<= 256 KB`)
    if triangles.len() > 4096 {
        triangles.truncate(4096);
    }

    let mut edge_ids: BTreeMap<(u32, u32), (u32, Vec<usize>)> = BTreeMap::new();
    let mut next_edge = 0u32;
    let mut face_normals = Vec::with_capacity(triangles.len());

    for (fi, tri) in triangles.iter().enumerate() {
        let p0 = positions.get(tri[0] as usize).copied().unwrap_or([0.0; 3]);
        let p1 = positions.get(tri[1] as usize).copied().unwrap_or([1.0, 0.0, 0.0]);
        let p2 = positions.get(tri[2] as usize).copied().unwrap_or([0.0, 1.0, 0.0]);
        let e1 = [p1[0] - p0[0], p1[1] - p0[1], p1[2] - p0[2]];
        let e2 = [p2[0] - p0[0], p2[1] - p0[1], p2[2] - p0[2]];
        let cx = e1[1] * e2[2] - e1[2] * e2[1];
        let cy = e1[2] * e2[0] - e1[0] * e2[2];
        let cz = e1[0] * e2[1] - e1[1] * e2[0];
        let len = (cx * cx + cy * cy + cz * cz).sqrt();
        let n = if len > 1e-8 {
            [cx / len, cy / len, cz / len]
        } else {
            [0.0, 1.0, 0.0]
        };
        face_normals.push(n);

        for (a, b) in [(tri[0], tri[1]), (tri[1], tri[2]), (tri[2], tri[0])] {
            let key = if a <= b { (a, b) } else { (b, a) };
            let slot = edge_ids.entry(key).or_insert_with(|| {
                let id = next_edge;
                next_edge += 1;
                (id, Vec::with_capacity(2))
            });
            slot.1.push(fi);
        }
    }

    let packed_flags = pack_shell_structural_flags(spec);
    let record_count = triangles.len();
    let dir_off = 64 + LRM3_BLOCK_BYTES;
    let payload_off = dir_off + 64;
    let payload_bytes = record_count * 64;
    let total_file_size = payload_off + payload_bytes;
    let mut buffer = vec![0u8; total_file_size];

    let mut lrm3 = M64LocalMetricHeader::default();
    lrm3.scale_tier = 2;
    lrm3.coord_frame_kind = COORD_FRAME_CARTESIAN_MICROMETER;
    lrm3.anchor_did_hash = qualia_core_db::q_hash(&spec.entity_iri);
    lrm3.anisotropic_scale_um = [1000.0, 1000.0, 1000.0];
    lrm3.bbox_min_um = [
        (spec.aabb_min[0] * 1000.0).round() as i32,
        (spec.aabb_min[1] * 1000.0).round() as i32,
        (spec.aabb_min[2] * 1000.0).round() as i32,
    ];
    lrm3.bbox_max_um = [
        (spec.aabb_max[0] * 1000.0).round() as i32,
        (spec.aabb_max[1] * 1000.0).round() as i32,
        (spec.aabb_max[2] * 1000.0).round() as i32,
    ];
    // Store density (kg/m^3 as f32), thermal conductivity (W/mK as f32), and buoyant displacement (m^3 as f32)
    // in LRM3's 32-byte expansion block (covered by LRM3 CRC-32C!) for zero-loss round-tripping.
    lrm3.reserved[0..4].copy_from_slice(&spec.density_kg_m3.to_le_bytes());
    lrm3.reserved[4..8].copy_from_slice(&spec.thermal_conductivity_w_mk.to_le_bytes());
    lrm3.reserved[8..12].copy_from_slice(&spec.buoyant_displacement_m3.to_le_bytes());
    lrm3.reserved[12..16].copy_from_slice(&spec.shell_thickness_mm.to_le_bytes());
    lrm3.reserved[16..20].copy_from_slice(&spec.youngs_modulus_gpa.to_le_bytes());
    lrm3.update_crc();
    buffer[64..dir_off].copy_from_slice(bytemuck::bytes_of(&lrm3));

    for (fi, tri) in triangles.iter().enumerate() {
        let p0 = positions.get(tri[0] as usize).copied().unwrap_or([0.0; 3]);
        let p1 = positions.get(tri[1] as usize).copied().unwrap_or([0.0; 3]);
        let p2 = positions.get(tri[2] as usize).copied().unwrap_or([0.0; 3]);
        let centroid = [
            (p0[0] + p1[0] + p2[0]) / 3.0,
            (p0[1] + p1[1] + p2[1]) / 3.0,
            (p0[2] + p1[2] + p2[2]) / 3.0,
        ];
        let n = face_normals[fi];
        let mut e_idx = [0u32; 3];
        let mut max_crease = 0.0f32;
        for (k, (a, b)) in [(tri[0], tri[1]), (tri[1], tri[2]), (tri[2], tri[0])]
            .into_iter()
            .enumerate()
        {
            let key = if a <= b { (a, b) } else { (b, a) };
            if let Some((eid, adj)) = edge_ids.get(&key) {
                e_idx[k] = *eid;
                for &other_f in adj {
                    if other_f != fi {
                        let on = face_normals[other_f];
                        let dot = (n[0] * on[0] + n[1] * on[1] + n[2] * on[2]).clamp(-1.0, 1.0);
                        max_crease = max_crease.max(dot.acos());
                    }
                }
            }
        }

        let mut rec = M64ShellRecord {
            face_id: fi as u32,
            vertex_indices: *tri,
            edge_indices: e_idx,
            normal: n,
            centroid,
            crease: max_crease,
            flags: packed_flags,
            record_crc32c: 0,
        };
        rec.update_crc();
        let off = payload_off + fi * 64;
        buffer[off..off + 64].copy_from_slice(bytemuck::bytes_of(&rec));
    }

    let digest = blake3::hash(&buffer[payload_off..total_file_size]);
    let mut uuid = [0u8; 16];
    uuid.copy_from_slice(&digest.as_bytes()[..16]);

    let mut entry = M64ChunkDirectoryEntry {
        chunk_uuid: uuid,
        spatial_hilbert_index: encode_hilbert3d_u64(0, 0, 0, 4),
        byte_offset: payload_off as u64,
        byte_length: payload_bytes as u32,
        record_count: record_count as u32,
        srid_geodetic_code: M64_SRID_LOCAL_MICROMETER,
        lut_bank_epoch_id: 3,
        chunk_record_mode: M64_MODE_SHELL,
        compression_flags: 0,
        bao_root_hash_prefix: [0u8; 12],
        entry_crc32c: 0,
    };
    entry.update_crc();
    buffer[dir_off..payload_off].copy_from_slice(bytemuck::bytes_of(&entry));

    let mut header = M64Header::default();
    header.total_file_size = total_file_size as u64;
    header.chunk_table_offset = dir_off as u64;
    header.chunk_count = 1;
    header.container_flags = M64_FLAG_LOCAL_METRIC_LRM3 as u32;
    header.update_crc();
    buffer[..64].copy_from_slice(bytemuck::bytes_of(&header));

    validate_domain_m64_bytes(&buffer, Some(M64EntityDomain::MadeWorldShell))?;
    Ok(buffer)
}

// ============================================================================
// 4. Celestial Bodies (`intenteco/celestial-*`) -> Mode 0x00 (`M64PointRecord`)
// ============================================================================

/// Specification for [`build_celestial_point_m64`].
#[derive(Clone, Debug)]
pub struct CelestialGeodeticSpec {
    pub slug: String,
    pub mean_radius_m: f32,
    pub spectral_sig: [u8; 8],
}

impl CelestialGeodeticSpec {
    pub fn for_body(slug: &str) -> Self {
        let s = slug.to_ascii_lowercase();
        let (r_m, sig) = if s.contains("mars") {
            (3_389_500.0, [42, 64, 96, 178, 198, 204, 188, 165])
        } else if s.contains("moon") || s.contains("luna") {
            (1_737_400.0, [84, 88, 92, 96, 102, 108, 114, 128])
        } else if s.contains("earth") {
            (6_371_000.0, [148, 136, 118, 96, 162, 154, 112, 190])
        } else {
            (2_439_700.0, [96, 98, 102, 108, 112, 118, 122, 140])
        };
        Self {
            slug: slug.to_string(),
            mean_radius_m: r_m,
            spectral_sig: sig,
        }
    }
}

/// Build a spherical Fibonacci-lattice geodetic `Mode 0x00` (`M64PointRecord`) container (`64` anchor points).
pub fn build_celestial_point_m64(spec: &CelestialGeodeticSpec) -> Result<Vec<u8>, String> {
    let count: usize = 64;
    let dir_off = 64 + LRM3_BLOCK_BYTES;
    let payload_off = dir_off + 64;
    let raw_len = count * 64;
    let stored_len = raw_len + BLAKE3_TRAILER_BYTES;
    let total_file_size = payload_off + stored_len;
    let mut buffer = vec![0u8; total_file_size];

    let mut lrm3 = M64LocalMetricHeader::default();
    lrm3.scale_tier = 7;
    lrm3.coord_frame_kind = COORD_FRAME_SPHERICAL_LOCAL;
    lrm3.anchor_did_hash = qualia_core_db::q_hash(&format!("https://ecopunk.org/entity/cosmos/{}", spec.slug));
    lrm3.anisotropic_scale_um = [1_000_000.0, 1_000_000.0, 1_000_000.0];
    lrm3.update_crc();
    buffer[64..dir_off].copy_from_slice(bytemuck::bytes_of(&lrm3));

    let golden = 2.399_963_1f32;
    for i in 0..count {
        let y = 1.0 - ((i as f32 + 0.5) / count as f32) * 2.0;
        let rad = (1.0 - y * y).max(0.0).sqrt();
        let theta = golden * (i as f32);
        let nx = rad * theta.cos();
        let nz = rad * theta.sin();
        let alt_relief = 1.0 + 0.0015 * (3.0 * theta).sin() * y;
        let mut rec = M64PointRecord::default();
        rec.x = nx * spec.mean_radius_m * alt_relief;
        rec.y = y * spec.mean_radius_m * alt_relief;
        rec.z = nz * spec.mean_radius_m * alt_relief;
        rec.intensity = 0.85;
        rec.classification = 2;
        rec.spectral_sig = spec.spectral_sig;
        rec.pack_normal([nx, y, nz]);
        let off = payload_off + i * 64;
        buffer[off..off + 64].copy_from_slice(bytemuck::bytes_of(&rec));
    }
    let trailer = blake3_trailer(&buffer[payload_off..payload_off + raw_len]);
    buffer[payload_off + raw_len..total_file_size].copy_from_slice(&trailer);

    let mut uuid = [0u8; 16];
    uuid.copy_from_slice(&trailer[..16]);

    let mut entry = M64ChunkDirectoryEntry {
        chunk_uuid: uuid,
        spatial_hilbert_index: encode_hilbert3d_u64(0, 0, 0, 4),
        byte_offset: payload_off as u64,
        byte_length: stored_len as u32,
        record_count: count as u32,
        srid_geodetic_code: M64_SRID_LOCAL_MICROMETER,
        lut_bank_epoch_id: 4,
        chunk_record_mode: M64_MODE_POINT,
        compression_flags: M64_CODEC_BLAKE3_FULL,
        bao_root_hash_prefix: [0u8; 12],
        entry_crc32c: 0,
    };
    entry.update_crc();
    buffer[dir_off..payload_off].copy_from_slice(bytemuck::bytes_of(&entry));

    let mut header = M64Header::default();
    header.total_file_size = total_file_size as u64;
    header.chunk_table_offset = dir_off as u64;
    header.chunk_count = 1;
    header.container_flags = M64_FLAG_LOCAL_METRIC_LRM3 as u32;
    header.update_crc();
    buffer[..64].copy_from_slice(bytemuck::bytes_of(&header));

    validate_domain_m64_bytes(&buffer, Some(M64EntityDomain::CelestialGeodetic))?;
    Ok(buffer)
}
