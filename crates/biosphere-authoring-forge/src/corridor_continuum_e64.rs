//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.
//!
//! 64-byte `.e64`/`.m64` binary records, 2D Hilbert corridor continuum streaming with
//! hysteresis LOD promotion/demotion, and interactive multi-mode continuum exploration
//! with a 5-scale anatomical specimen loupe (`corridor_continuum_e64.rs`).

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Magic identifier for `.e64` point-tensor/continuum files: ASCII `e64\0`.
pub const E64_MAGIC: [u8; 4] = *b"e64\0";
/// Magic identifier for `.m64` matter container files: ASCII `m64\0`.
pub const M64_MAGIC: [u8; 4] = *b"m64\0";
/// Current `.e64` header format version.
pub const E64_VERSION: u32 = 1;
/// Mode `0x00`: LiDAR / Geodetic point record.
pub const E64_MODE_POINT: u8 = 0x00;
/// Mode `0x01`: Holographic phase-space entity record.
pub const E64_MODE_HOLO: u8 = 0x01;
/// Mode `0x02`: Multi-layer subsurface strata column record.
pub const E64_MODE_STRATA: u8 = 0x02;

/// Castagnoli reflected CRC-32C (`poly = 0x82F6_3B78`, init `0xFFFF_FFFF`, final XOR `0xFFFF_FFFF`).
#[inline]
pub fn crc32c_castagnoli(data: &[u8]) -> u32 {
    !crc32c_castagnoli_update(0xFFFF_FFFF, data)
}

/// Incremental Castagnoli CRC-32C state update (unfinalized state).
#[inline]
pub fn crc32c_castagnoli_update(mut crc: u32, data: &[u8]) -> u32 {
    for &byte in data {
        crc ^= u32::from(byte);
        for _ in 0..8 {
            let mask = 0u32.wrapping_sub(crc & 1);
            crc = (crc >> 1) ^ (0x82F6_3B78 & mask);
        }
    }
    crc
}

#[inline]
fn read_u16_le(bytes: &[u8], off: usize) -> u16 {
    u16::from_le_bytes([bytes[off], bytes[off + 1]])
}

#[inline]
fn read_i16_le(bytes: &[u8], off: usize) -> i16 {
    i16::from_le_bytes([bytes[off], bytes[off + 1]])
}

#[inline]
fn read_u32_le(bytes: &[u8], off: usize) -> u32 {
    u32::from_le_bytes([bytes[off], bytes[off + 1], bytes[off + 2], bytes[off + 3]])
}

#[inline]
fn read_f32_le(bytes: &[u8], off: usize) -> f32 {
    f32::from_le_bytes([bytes[off], bytes[off + 1], bytes[off + 2], bytes[off + 3]])
}

#[inline]
fn read_u64_le(bytes: &[u8], off: usize) -> u64 {
    u64::from_le_bytes([
        bytes[off],
        bytes[off + 1],
        bytes[off + 2],
        bytes[off + 3],
        bytes[off + 4],
        bytes[off + 5],
        bytes[off + 6],
        bytes[off + 7],
    ])
}

// ============================================================================
// 1. 64-Byte Exact Binary Records (Safe Little-Endian Serialization)
// ============================================================================

/// Fixed 64-byte `.e64` / `.m64` container header (cache-line aligned).
#[repr(C, align(64))]
#[derive(Debug, Copy, Clone, PartialEq, Serialize, Deserialize)]
pub struct E64Header {
    /// 0x00..0x04: Magic identifier (`e64\0` or `m64\0`).
    pub magic: [u8; 4],
    /// 0x04..0x08: Format version (`1`, `2`, or `3`).
    pub version: u32,
    /// 0x08..0x10: Fixed header byte size (`64` for v1/v2; `192` for v3 georaster).
    pub header_size: u64,
    /// 0x10..0x18: Total container size in bytes.
    pub total_file_size: u64,
    /// 0x18..0x20: WGS84 reference origin `[latitude_deg, longitude_deg]`.
    pub spatial_origin: [f32; 2],
    /// 0x20..0x28: Elevation datum `[base_altitude_m, vertical_scale_factor]`.
    pub elevation_datum: [f32; 2],
    /// 0x28..0x30: Byte offset to spatial chunk directory table.
    pub chunk_table_offset: u64,
    /// 0x30..0x38: Number of spatial chunk partitions.
    pub chunk_count: u64,
    /// 0x38..0x3C: CRC-32C checksum excluding this 4-byte field.
    pub header_crc32c: u32,
    /// 0x3C..0x40: Container flags covered by `header_crc32c`.
    pub container_flags: u32,
}

const _: () = assert!(core::mem::size_of::<E64Header>() == 64);
const _: () = assert!(core::mem::align_of::<E64Header>() == 64);

impl Default for E64Header {
    fn default() -> Self {
        Self {
            magic: E64_MAGIC,
            version: E64_VERSION,
            header_size: 64,
            total_file_size: 64,
            spatial_origin: [0.0, 0.0],
            elevation_datum: [0.0, 1.0],
            chunk_table_offset: 64,
            chunk_count: 0,
            header_crc32c: 0,
            container_flags: 0,
        }
    }
}

impl E64Header {
    /// Serializes this 64-byte header into canonical little-endian bytes.
    pub fn to_le_bytes(&self) -> [u8; 64] {
        let mut out = [0u8; 64];
        out[0..4].copy_from_slice(&self.magic);
        out[4..8].copy_from_slice(&self.version.to_le_bytes());
        out[8..16].copy_from_slice(&self.header_size.to_le_bytes());
        out[16..24].copy_from_slice(&self.total_file_size.to_le_bytes());
        out[24..28].copy_from_slice(&self.spatial_origin[0].to_le_bytes());
        out[28..32].copy_from_slice(&self.spatial_origin[1].to_le_bytes());
        out[32..36].copy_from_slice(&self.elevation_datum[0].to_le_bytes());
        out[36..40].copy_from_slice(&self.elevation_datum[1].to_le_bytes());
        out[40..48].copy_from_slice(&self.chunk_table_offset.to_le_bytes());
        out[48..56].copy_from_slice(&self.chunk_count.to_le_bytes());
        out[56..60].copy_from_slice(&self.header_crc32c.to_le_bytes());
        out[60..64].copy_from_slice(&self.container_flags.to_le_bytes());
        out
    }

    /// Safely decodes a 64-byte little-endian buffer into an [`E64Header`].
    pub fn from_le_bytes(bytes: &[u8; 64]) -> Result<Self, &'static str> {
        let magic = [bytes[0], bytes[1], bytes[2], bytes[3]];
        if magic != E64_MAGIC && magic != M64_MAGIC {
            return Err("Invalid .e64 / .m64 magic identifier");
        }
        let version = read_u32_le(bytes, 4);
        if !matches!(version, 1 | 2 | 3) {
            return Err("Unsupported .e64 / .m64 container version");
        }
        let header_size = read_u64_le(bytes, 8);
        let required_size = if version == 3 { 192 } else { 64 };
        if header_size != required_size {
            return Err("Corrupted .e64 header size");
        }
        let spatial_origin = [read_f32_le(bytes, 24), read_f32_le(bytes, 28)];
        let elevation_datum = [read_f32_le(bytes, 32), read_f32_le(bytes, 36)];
        if !spatial_origin[0].is_finite()
            || !spatial_origin[1].is_finite()
            || !elevation_datum[0].is_finite()
            || !elevation_datum[1].is_finite()
        {
            return Err("Non-finite .e64 spatial origin or elevation datum");
        }

        let header = Self {
            magic,
            version,
            header_size,
            total_file_size: read_u64_le(bytes, 16),
            spatial_origin,
            elevation_datum,
            chunk_table_offset: read_u64_le(bytes, 40),
            chunk_count: read_u64_le(bytes, 48),
            header_crc32c: read_u32_le(bytes, 56),
            container_flags: read_u32_le(bytes, 60),
        };
        if header.header_crc32c != 0 {
            let covering = header.compute_crc32c();
            let raw = header.to_le_bytes();
            let legacy_56 = crc32c_castagnoli(&raw[..56]);
            if header.header_crc32c != covering && header.header_crc32c != legacy_56 {
                return Err("Header CRC-32C checksum mismatch");
            }
        }
        Ok(header)
    }

    /// Computes the Castagnoli CRC-32C covering bytes `0x00..0x38` and `0x3C..0x40`.
    pub fn compute_crc32c(&self) -> u32 {
        let bytes = self.to_le_bytes();
        let mut crc = crc32c_castagnoli_update(0xFFFF_FFFF, &bytes[..56]);
        crc = crc32c_castagnoli_update(crc, &bytes[60..64]);
        !crc
    }

    /// Recomputes and stores `header_crc32c`.
    pub fn update_crc(&mut self) {
        self.header_crc32c = self.compute_crc32c();
    }

    /// Validates magic, version, header size, finite bounds, and CRC-32C checksum.
    pub fn validate(&self) -> Result<(), &'static str> {
        if self.magic != E64_MAGIC && self.magic != M64_MAGIC {
            return Err("Invalid .e64 / .m64 magic identifier");
        }
        if !matches!(self.version, 1 | 2 | 3) {
            return Err("Unsupported .e64 / .m64 container version");
        }
        let required_size = if self.version == 3 { 192 } else { 64 };
        if self.header_size != required_size {
            return Err("Corrupted .e64 header size");
        }
        if !self.spatial_origin[0].is_finite()
            || !self.spatial_origin[1].is_finite()
            || !self.elevation_datum[0].is_finite()
            || !self.elevation_datum[1].is_finite()
        {
            return Err("Non-finite .e64 spatial origin or elevation datum");
        }
        let covering = self.compute_crc32c();
        let bytes = self.to_le_bytes();
        let legacy_56 = crc32c_castagnoli(&bytes[..56]);
        if self.header_crc32c == covering || self.header_crc32c == legacy_56 {
            Ok(())
        } else {
            Err("Header CRC-32C checksum mismatch")
        }
    }
}

/// 64-byte aligned holographic phase-space entity record (`.e64` Mode `0x01`).
#[repr(C, align(64))]
#[derive(Debug, Copy, Clone, PartialEq, Serialize, Deserialize)]
pub struct E64HoloRecord {
    /// Parent-relative local anchor `(x, y, z)` as IEEE 754 `f16` bit patterns.
    pub local_origin: [u16; 3],
    /// Metric variety `v`-axis (`0 = Euclidean`, `1 = Cyclic`, `2 = Hyperbolic Tree`).
    pub metric_variety: u8,
    /// Ontological node index inside the companion `.q42` volume.
    pub semantic_node_idx: u8,
    /// Relative offset to parent record in hierarchical tree (`0` = root).
    pub parent_joint_offset: i16,
    /// Allometric growth bounds `[min_scale, max_scale]` as `f16` bits.
    pub scale_bounds: [u16; 2],
    /// Quantized phyllotaxis curl / chirality spin `[-32768..32767]`.
    pub topological_spin: i16,
    /// 3-axis natural eigenfrequencies `(omega_x, omega_y, omega_z)` as `f16` bits.
    pub natural_freq_omega: [u16; 3],
    /// Damping and energy dissipation coefficient as `f16` bits.
    pub damping_decay: u16,
    /// Invariant mass / structural rigidity (`alpha`-axis) as `f16` bits.
    pub mass_amplitude: u16,
    /// Bitmask of permissible simulation attractor branches `q`.
    pub phase_attractor_mask: u16,
    /// Packed 4x8-bit Hamiltonian potential well parameters.
    pub hamiltonian_potential: u32,
    /// Quantized spherical harmonic / Bessel surface deformation weights.
    pub sdf_harmonics: [i8; 12],
    /// Tropism sensitivities: `[Phototropism, Gravitropism, Hydrotropism, Wind]`.
    pub tropism_sensitivity: [i8; 4],
    /// 6-band EMF reflectance spectrum (visible through near-IR).
    pub spectral_spd_base: [u8; 6],
    /// Physical optical traits: `[subsurface_scattering, microfacet_roughness]`.
    pub subsurface_roughness: [u8; 2],
    /// FNV-1a hash of `.q42` provenance DID or seed authority.
    pub provenance_did_hash: u64,
}

const _: () = assert!(core::mem::size_of::<E64HoloRecord>() == 64);
const _: () = assert!(core::mem::align_of::<E64HoloRecord>() == 64);

impl Default for E64HoloRecord {
    fn default() -> Self {
        Self {
            local_origin: [0, 0, 0],
            metric_variety: 2,
            semantic_node_idx: 0,
            parent_joint_offset: 0,
            scale_bounds: [0x3800, 0x4400],
            topological_spin: 0,
            natural_freq_omega: [0x3c00, 0x3c00, 0x3c00],
            damping_decay: 0x3800,
            mass_amplitude: 0x3c00,
            phase_attractor_mask: 0x0001,
            hamiltonian_potential: 0,
            sdf_harmonics: [0; 12],
            tropism_sensitivity: [64, -64, 32, 16],
            spectral_spd_base: [200, 180, 160, 220, 240, 210],
            subsurface_roughness: [30, 80],
            provenance_did_hash: 0,
        }
    }
}

impl E64HoloRecord {
    /// Serializes this 64-byte holographic record into canonical little-endian bytes.
    pub fn to_le_bytes(&self) -> [u8; 64] {
        let mut out = [0u8; 64];
        out[0..2].copy_from_slice(&self.local_origin[0].to_le_bytes());
        out[2..4].copy_from_slice(&self.local_origin[1].to_le_bytes());
        out[4..6].copy_from_slice(&self.local_origin[2].to_le_bytes());
        out[6] = self.metric_variety;
        out[7] = self.semantic_node_idx;
        out[8..10].copy_from_slice(&self.parent_joint_offset.to_le_bytes());
        out[10..12].copy_from_slice(&self.scale_bounds[0].to_le_bytes());
        out[12..14].copy_from_slice(&self.scale_bounds[1].to_le_bytes());
        out[14..16].copy_from_slice(&self.topological_spin.to_le_bytes());
        out[16..18].copy_from_slice(&self.natural_freq_omega[0].to_le_bytes());
        out[18..20].copy_from_slice(&self.natural_freq_omega[1].to_le_bytes());
        out[20..22].copy_from_slice(&self.natural_freq_omega[2].to_le_bytes());
        out[22..24].copy_from_slice(&self.damping_decay.to_le_bytes());
        out[24..26].copy_from_slice(&self.mass_amplitude.to_le_bytes());
        out[26..28].copy_from_slice(&self.phase_attractor_mask.to_le_bytes());
        out[28..32].copy_from_slice(&self.hamiltonian_potential.to_le_bytes());
        for (i, &val) in self.sdf_harmonics.iter().enumerate() {
            out[32 + i] = val as u8;
        }
        for (i, &val) in self.tropism_sensitivity.iter().enumerate() {
            out[44 + i] = val as u8;
        }
        out[48..54].copy_from_slice(&self.spectral_spd_base);
        out[54..56].copy_from_slice(&self.subsurface_roughness);
        out[56..64].copy_from_slice(&self.provenance_did_hash.to_le_bytes());
        out
    }

    /// Safely decodes a 64-byte little-endian buffer into an [`E64HoloRecord`].
    pub fn from_le_bytes(bytes: &[u8; 64]) -> Result<Self, &'static str> {
        let metric_variety = bytes[6];
        if metric_variety > 3 {
            return Err("Invalid E64HoloRecord metric variety (> 3)");
        }
        let mut sdf_harmonics = [0i8; 12];
        for (i, dst) in sdf_harmonics.iter_mut().enumerate() {
            *dst = bytes[32 + i] as i8;
        }
        let mut tropism_sensitivity = [0i8; 4];
        for (i, dst) in tropism_sensitivity.iter_mut().enumerate() {
            *dst = bytes[44 + i] as i8;
        }
        let mut spectral_spd_base = [0u8; 6];
        spectral_spd_base.copy_from_slice(&bytes[48..54]);

        Ok(Self {
            local_origin: [
                read_u16_le(bytes, 0),
                read_u16_le(bytes, 2),
                read_u16_le(bytes, 4),
            ],
            metric_variety,
            semantic_node_idx: bytes[7],
            parent_joint_offset: read_i16_le(bytes, 8),
            scale_bounds: [read_u16_le(bytes, 10), read_u16_le(bytes, 12)],
            topological_spin: read_i16_le(bytes, 14),
            natural_freq_omega: [
                read_u16_le(bytes, 16),
                read_u16_le(bytes, 18),
                read_u16_le(bytes, 20),
            ],
            damping_decay: read_u16_le(bytes, 22),
            mass_amplitude: read_u16_le(bytes, 24),
            phase_attractor_mask: read_u16_le(bytes, 26),
            hamiltonian_potential: read_u32_le(bytes, 28),
            sdf_harmonics,
            tropism_sensitivity,
            spectral_spd_base,
            subsurface_roughness: [bytes[54], bytes[55]],
            provenance_did_hash: read_u64_le(bytes, 56),
        })
    }
}

/// Fixed 64-byte constituent material / species property LUT entry compiled from `.q42` NQuins.
#[repr(C, align(64))]
#[derive(Debug, Copy, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct E64LutEntry {
    /// 0x00..0x06: Diffuse linear RGB albedo (`f16` bits).
    pub albedo_rgb_f16: [u16; 3],
    /// 0x06..0x08: Surface microfacet roughness (`f16` bits).
    pub roughness_f16: u16,
    /// 0x08..0x0C: Kubelka–Munk absorption `K` and scattering `S` (`f16` bits).
    pub kubelka_munk_k_s: [u16; 2],
    /// 0x0C..0x0E: Real refractive index * 100 (e.g., `154` = `1.54`).
    pub refractive_index_x100: u16,
    /// 0x0E..0x10: Solid grain density in kg/m^3.
    pub bulk_density_kg_m3: u16,
    /// 0x10..0x11: Porosity percentage (`0..=100`).
    pub porosity_pct: u8,
    /// 0x11..0x12: Internal friction angle in degrees.
    pub friction_angle_deg: u8,
    /// 0x12..0x14: Mohr–Coulomb cohesion in kPa.
    pub cohesion_kpa: u16,
    /// 0x14..0x16: Young's modulus in MPa.
    pub youngs_modulus_mpa: u16,
    /// 0x16..0x17: Poisson's ratio * 100.
    pub poissons_ratio_x100: u8,
    /// 0x17..0x18: Explicit alignment byte.
    pub _pad0: u8,
    /// 0x18..0x1A: Hydraulic permeability in 0.01 Darcy.
    pub permeability_darcy_x100: u16,
    /// 0x1A..0x1C: Capillary suction head in mm.
    pub suction_head_mm: u16,
    /// 0x1C..0x1E: van Genuchten empirical exponent * 100.
    pub van_genuchten_n_x100: u16,
    /// 0x1E..0x20: Real relative dielectric permittivity * 100.
    pub dielectric_permittivity_x100: u16,
    /// 0x20..0x22: Electrical conductivity in mS/m.
    pub electrical_conductivity_ms_m: u16,
    /// 0x22..0x24: Biot poroelastic P-wave velocity in m/s.
    pub acoustic_p_wave_m_s: u16,
    /// 0x24..0x28: Biocultural / custodial permissions mask.
    pub ceremonial_permission_mask: u32,
    /// 0x28..0x30: Canonical FNV-1a hash of material IRI.
    pub canonical_q42_material_hash: u64,
    /// 0x30..0x38: FNV-1a hash of provenance DID / custodian.
    pub provenance_did_hash: u64,
    /// 0x38..0x3C: Reserved zero padding.
    pub _reserved: [u8; 4],
    /// 0x3C..0x40: CRC-32C checksum over bytes `0..60`.
    pub entry_crc32c: u32,
}

const _: () = assert!(core::mem::size_of::<E64LutEntry>() == 64);
const _: () = assert!(core::mem::align_of::<E64LutEntry>() == 64);

impl Default for E64LutEntry {
    fn default() -> Self {
        Self {
            albedo_rgb_f16: [0x3800, 0x3800, 0x3800],
            roughness_f16: 0x3800,
            kubelka_munk_k_s: [0x3000, 0x3800],
            refractive_index_x100: 150,
            bulk_density_kg_m3: 2650,
            porosity_pct: 35,
            friction_angle_deg: 32,
            cohesion_kpa: 10,
            youngs_modulus_mpa: 25_000,
            poissons_ratio_x100: 25,
            _pad0: 0,
            permeability_darcy_x100: 100,
            suction_head_mm: 100,
            van_genuchten_n_x100: 180,
            dielectric_permittivity_x100: 450,
            electrical_conductivity_ms_m: 5,
            acoustic_p_wave_m_s: 2200,
            ceremonial_permission_mask: 0,
            canonical_q42_material_hash: 0,
            provenance_did_hash: 0,
            _reserved: [0; 4],
            entry_crc32c: 0,
        }
    }
}

impl E64LutEntry {
    /// Serializes this 64-byte LUT record into canonical little-endian bytes.
    pub fn to_le_bytes(&self) -> [u8; 64] {
        let mut out = [0u8; 64];
        out[0..2].copy_from_slice(&self.albedo_rgb_f16[0].to_le_bytes());
        out[2..4].copy_from_slice(&self.albedo_rgb_f16[1].to_le_bytes());
        out[4..6].copy_from_slice(&self.albedo_rgb_f16[2].to_le_bytes());
        out[6..8].copy_from_slice(&self.roughness_f16.to_le_bytes());
        out[8..10].copy_from_slice(&self.kubelka_munk_k_s[0].to_le_bytes());
        out[10..12].copy_from_slice(&self.kubelka_munk_k_s[1].to_le_bytes());
        out[12..14].copy_from_slice(&self.refractive_index_x100.to_le_bytes());
        out[14..16].copy_from_slice(&self.bulk_density_kg_m3.to_le_bytes());
        out[16] = self.porosity_pct;
        out[17] = self.friction_angle_deg;
        out[18..20].copy_from_slice(&self.cohesion_kpa.to_le_bytes());
        out[20..22].copy_from_slice(&self.youngs_modulus_mpa.to_le_bytes());
        out[22] = self.poissons_ratio_x100;
        out[23] = self._pad0;
        out[24..26].copy_from_slice(&self.permeability_darcy_x100.to_le_bytes());
        out[26..28].copy_from_slice(&self.suction_head_mm.to_le_bytes());
        out[28..30].copy_from_slice(&self.van_genuchten_n_x100.to_le_bytes());
        out[30..32].copy_from_slice(&self.dielectric_permittivity_x100.to_le_bytes());
        out[32..34].copy_from_slice(&self.electrical_conductivity_ms_m.to_le_bytes());
        out[34..36].copy_from_slice(&self.acoustic_p_wave_m_s.to_le_bytes());
        out[36..40].copy_from_slice(&self.ceremonial_permission_mask.to_le_bytes());
        out[40..48].copy_from_slice(&self.canonical_q42_material_hash.to_le_bytes());
        out[48..56].copy_from_slice(&self.provenance_did_hash.to_le_bytes());
        out[56..60].copy_from_slice(&self._reserved);
        out[60..64].copy_from_slice(&self.entry_crc32c.to_le_bytes());
        out
    }

    /// Safely decodes a 64-byte little-endian buffer into an [`E64LutEntry`].
    pub fn from_le_bytes(bytes: &[u8; 64]) -> Result<Self, &'static str> {
        let porosity_pct = bytes[16];
        if porosity_pct > 100 {
            return Err("E64LutEntry porosity_pct exceeds 100%");
        }
        let mut reserved = [0u8; 4];
        reserved.copy_from_slice(&bytes[56..60]);
        let entry = Self {
            albedo_rgb_f16: [
                read_u16_le(bytes, 0),
                read_u16_le(bytes, 2),
                read_u16_le(bytes, 4),
            ],
            roughness_f16: read_u16_le(bytes, 6),
            kubelka_munk_k_s: [read_u16_le(bytes, 8), read_u16_le(bytes, 10)],
            refractive_index_x100: read_u16_le(bytes, 12),
            bulk_density_kg_m3: read_u16_le(bytes, 14),
            porosity_pct,
            friction_angle_deg: bytes[17],
            cohesion_kpa: read_u16_le(bytes, 18),
            youngs_modulus_mpa: read_u16_le(bytes, 20),
            poissons_ratio_x100: bytes[22],
            _pad0: bytes[23],
            permeability_darcy_x100: read_u16_le(bytes, 24),
            suction_head_mm: read_u16_le(bytes, 26),
            van_genuchten_n_x100: read_u16_le(bytes, 28),
            dielectric_permittivity_x100: read_u16_le(bytes, 30),
            electrical_conductivity_ms_m: read_u16_le(bytes, 32),
            acoustic_p_wave_m_s: read_u16_le(bytes, 34),
            ceremonial_permission_mask: read_u32_le(bytes, 36),
            canonical_q42_material_hash: read_u64_le(bytes, 40),
            provenance_did_hash: read_u64_le(bytes, 48),
            _reserved: reserved,
            entry_crc32c: read_u32_le(bytes, 60),
        };
        if entry.entry_crc32c != 0 && entry.entry_crc32c != entry.compute_crc32c() {
            return Err("E64LutEntry CRC-32C checksum mismatch");
        }
        Ok(entry)
    }

    /// Computes CRC-32C over bytes `0..60`.
    pub fn compute_crc32c(&self) -> u32 {
        let bytes = self.to_le_bytes();
        crc32c_castagnoli(&bytes[..60])
    }

    /// Updates `entry_crc32c` with the computed CRC-32C.
    pub fn update_crc(&mut self) {
        self.entry_crc32c = self.compute_crc32c();
    }

    /// Validates porosity bounds and CRC-32C checksum.
    pub fn validate(&self) -> Result<(), &'static str> {
        if self.porosity_pct > 100 {
            return Err("E64LutEntry porosity_pct exceeds 100%");
        }
        if self.entry_crc32c != self.compute_crc32c() {
            return Err("E64LutEntry CRC-32C checksum mismatch");
        }
        Ok(())
    }
}

/// 64-byte aligned point-tensor record (`.e64` Mode `0x00`) for LiDAR and geological strata points.
#[repr(C, align(64))]
#[derive(Debug, Copy, Clone, PartialEq, Serialize, Deserialize)]
pub struct E64PointRecord {
    /// Local X offset in metres from chunk origin.
    pub x: f32,
    /// Local Y offset in metres from chunk origin.
    pub y: f32,
    /// Elevation Z in metres relative to datum.
    pub z: f32,
    /// Return intensity or sensor signal strength.
    pub intensity: f32,
    /// Quantized unit surface normal `[-32767..32767]`.
    pub normal: [i16; 3],
    /// ASPRS LiDAR classification (`2 = Ground`, `3 = Low Veg`, `5 = High Veg`, `9 = Water`).
    pub classification: u8,
    /// Pulse return index.
    pub return_number: u8,
    /// 8-band spectral reflectance signature (visible + NIR + SWIR).
    pub spectral_sig: [u8; 8],
    /// Packed physical attributes `[density, hardness, hydraulic_porosity, flags]`.
    pub physical_props: u32,
    /// UNIX survey timestamp in seconds.
    pub timestamp: u32,
    /// FNV-1a hash of sensor or survey provenance DID.
    pub provenance_did_hash: u64,
    /// Alignment padding to exact 64 bytes.
    pub _reserved: [u8; 16],
}

const _: () = assert!(core::mem::size_of::<E64PointRecord>() == 64);
const _: () = assert!(core::mem::align_of::<E64PointRecord>() == 64);

impl Default for E64PointRecord {
    fn default() -> Self {
        Self {
            x: 0.0,
            y: 0.0,
            z: 0.0,
            intensity: 1.0,
            normal: [0, 0, 32767],
            classification: 2,
            return_number: 1,
            spectral_sig: [180, 160, 140, 200, 210, 190, 170, 150],
            physical_props: 0x01_02_03_00,
            timestamp: 0,
            provenance_did_hash: 0,
            _reserved: [0; 16],
        }
    }
}

impl E64PointRecord {
    /// Unpacks the quantized surface normal vector as `[f32; 3]`.
    #[inline]
    pub fn unpack_normal(&self) -> [f32; 3] {
        const SCALE: f32 = 1.0 / 32767.0;
        [
            self.normal[0] as f32 * SCALE,
            self.normal[1] as f32 * SCALE,
            self.normal[2] as f32 * SCALE,
        ]
    }

    /// Quantizes and stores a surface normal vector `[f32; 3]`.
    #[inline]
    pub fn pack_normal(&mut self, n: [f32; 3]) {
        self.normal = [
            (n[0].clamp(-1.0, 1.0) * 32767.0) as i16,
            (n[1].clamp(-1.0, 1.0) * 32767.0) as i16,
            (n[2].clamp(-1.0, 1.0) * 32767.0) as i16,
        ];
    }

    /// Serializes this 64-byte point record into canonical little-endian bytes.
    pub fn to_le_bytes(&self) -> [u8; 64] {
        let mut out = [0u8; 64];
        out[0..4].copy_from_slice(&self.x.to_le_bytes());
        out[4..8].copy_from_slice(&self.y.to_le_bytes());
        out[8..12].copy_from_slice(&self.z.to_le_bytes());
        out[12..16].copy_from_slice(&self.intensity.to_le_bytes());
        out[16..18].copy_from_slice(&self.normal[0].to_le_bytes());
        out[18..20].copy_from_slice(&self.normal[1].to_le_bytes());
        out[20..22].copy_from_slice(&self.normal[2].to_le_bytes());
        out[22] = self.classification;
        out[23] = self.return_number;
        out[24..32].copy_from_slice(&self.spectral_sig);
        out[32..36].copy_from_slice(&self.physical_props.to_le_bytes());
        out[36..40].copy_from_slice(&self.timestamp.to_le_bytes());
        out[40..48].copy_from_slice(&self.provenance_did_hash.to_le_bytes());
        out[48..64].copy_from_slice(&self._reserved);
        out
    }

    /// Safely decodes a 64-byte little-endian buffer into an [`E64PointRecord`].
    pub fn from_le_bytes(bytes: &[u8; 64]) -> Result<Self, &'static str> {
        let x = read_f32_le(bytes, 0);
        let y = read_f32_le(bytes, 4);
        let z = read_f32_le(bytes, 8);
        let intensity = read_f32_le(bytes, 12);
        if !x.is_finite() || !y.is_finite() || !z.is_finite() || !intensity.is_finite() {
            return Err("E64PointRecord contains non-finite coordinate or intensity");
        }
        let mut spectral_sig = [0u8; 8];
        spectral_sig.copy_from_slice(&bytes[24..32]);
        let mut reserved = [0u8; 16];
        reserved.copy_from_slice(&bytes[48..64]);

        Ok(Self {
            x,
            y,
            z,
            intensity,
            normal: [
                read_i16_le(bytes, 16),
                read_i16_le(bytes, 18),
                read_i16_le(bytes, 20),
            ],
            classification: bytes[22],
            return_number: bytes[23],
            spectral_sig,
            physical_props: read_u32_le(bytes, 32),
            timestamp: read_u32_le(bytes, 36),
            provenance_did_hash: read_u64_le(bytes, 40),
            _reserved: reserved,
        })
    }
}

/// 64-byte spatial chunk directory entry indexing an `.e64` / `.m64` partition.
#[repr(C, align(64))]
#[derive(Debug, Copy, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct E64ChunkDirectoryEntry {
    pub chunk_uuid: [u8; 16],
    pub spatial_hilbert_index: u64,
    pub byte_offset: u64,
    pub byte_length: u32,
    pub record_count: u32,
    pub srid_geodetic_code: u32,
    pub lut_bank_epoch_id: u16,
    pub chunk_record_mode: u8,
    pub compression_flags: u8,
    pub bao_root_hash_prefix: [u8; 12],
    pub entry_crc32c: u32,
}

const _: () = assert!(core::mem::size_of::<E64ChunkDirectoryEntry>() == 64);
const _: () = assert!(core::mem::align_of::<E64ChunkDirectoryEntry>() == 64);

impl Default for E64ChunkDirectoryEntry {
    fn default() -> Self {
        Self {
            chunk_uuid: [0; 16],
            spatial_hilbert_index: 0,
            byte_offset: 0,
            byte_length: 0,
            record_count: 0,
            srid_geodetic_code: 7844,
            lut_bank_epoch_id: 1,
            chunk_record_mode: E64_MODE_STRATA,
            compression_flags: 0,
            bao_root_hash_prefix: [0; 12],
            entry_crc32c: 0,
        }
    }
}

impl E64ChunkDirectoryEntry {
    /// Serializes this 64-byte chunk directory entry into canonical little-endian bytes.
    pub fn to_le_bytes(&self) -> [u8; 64] {
        let mut out = [0u8; 64];
        out[0..16].copy_from_slice(&self.chunk_uuid);
        out[16..24].copy_from_slice(&self.spatial_hilbert_index.to_le_bytes());
        out[24..32].copy_from_slice(&self.byte_offset.to_le_bytes());
        out[32..36].copy_from_slice(&self.byte_length.to_le_bytes());
        out[36..40].copy_from_slice(&self.record_count.to_le_bytes());
        out[40..44].copy_from_slice(&self.srid_geodetic_code.to_le_bytes());
        out[44..46].copy_from_slice(&self.lut_bank_epoch_id.to_le_bytes());
        out[46] = self.chunk_record_mode;
        out[47] = self.compression_flags;
        out[48..60].copy_from_slice(&self.bao_root_hash_prefix);
        out[60..64].copy_from_slice(&self.entry_crc32c.to_le_bytes());
        out
    }

    /// Safely decodes a 64-byte little-endian buffer into an [`E64ChunkDirectoryEntry`].
    pub fn from_le_bytes(bytes: &[u8; 64]) -> Result<Self, &'static str> {
        let mut chunk_uuid = [0u8; 16];
        chunk_uuid.copy_from_slice(&bytes[0..16]);
        let mut prefix = [0u8; 12];
        prefix.copy_from_slice(&bytes[48..60]);
        let entry = Self {
            chunk_uuid,
            spatial_hilbert_index: read_u64_le(bytes, 16),
            byte_offset: read_u64_le(bytes, 24),
            byte_length: read_u32_le(bytes, 32),
            record_count: read_u32_le(bytes, 36),
            srid_geodetic_code: read_u32_le(bytes, 40),
            lut_bank_epoch_id: read_u16_le(bytes, 44),
            chunk_record_mode: bytes[46],
            compression_flags: bytes[47],
            bao_root_hash_prefix: prefix,
            entry_crc32c: read_u32_le(bytes, 60),
        };
        if entry.entry_crc32c != 0 && entry.entry_crc32c != entry.compute_crc32c() {
            return Err("Chunk directory entry CRC-32C checksum mismatch");
        }
        Ok(entry)
    }

    /// Computes CRC-32C over bytes `0..60`.
    pub fn compute_crc32c(&self) -> u32 {
        let bytes = self.to_le_bytes();
        crc32c_castagnoli(&bytes[..60])
    }

    /// Updates `entry_crc32c`.
    pub fn update_crc(&mut self) {
        self.entry_crc32c = self.compute_crc32c();
    }

    /// Validates the entry CRC-32C checksum.
    pub fn validate(&self) -> Result<(), &'static str> {
        if self.entry_crc32c == self.compute_crc32c() {
            Ok(())
        } else {
            Err("Chunk directory entry CRC-32C checksum mismatch")
        }
    }
}

// ============================================================================
// 2. 2D Hilbert Space-Filling Curve Mapping
// ============================================================================

#[inline]
fn hilbert_rot(n: u32, x: &mut u32, y: &mut u32, rx: u32, ry: u32) {
    if ry == 0 {
        if rx == 1 {
            *x = (n - 1).wrapping_sub(*x);
            *y = (n - 1).wrapping_sub(*y);
        }
        core::mem::swap(x, y);
    }
}

/// Converts 2D chunk grid coordinates `(x, y)` to a 1D Hilbert index of `order` bits per axis (`1..=31`).
pub fn xy_to_hilbert(mut x: u32, mut y: u32, order: usize) -> u64 {
    if order == 0 || order > 31 {
        return 0;
    }
    let mut d = 0u64;
    let mut s = 1u32 << (order - 1);
    while s > 0 {
        let rx = u32::from((x & s) > 0);
        let ry = u32::from((y & s) > 0);
        d += u64::from(s) * u64::from(s) * u64::from((3 * rx) ^ ry);
        hilbert_rot(s, &mut x, &mut y, rx, ry);
        s >>= 1;
    }
    d
}

/// Converts a 1D Hilbert index `d` back to 2D grid coordinates `(x, y)` for `order` in `1..=31`.
pub fn hilbert_to_xy(mut d: u64, order: usize) -> (u32, u32) {
    if order == 0 || order > 31 {
        return (0, 0);
    }
    let mut x = 0u32;
    let mut y = 0u32;
    let mut s = 1u32;
    let limit = 1u32 << order;
    while s < limit {
        let rx = 1 & ((d / 2) as u32);
        let ry = 1 & ((d as u32) ^ rx);
        hilbert_rot(s, &mut x, &mut y, rx, ry);
        x += s * rx;
        y += s * ry;
        d /= 4;
        s <<= 1;
    }
    (x, y)
}

// ============================================================================
// 3. Terrain Materials, Soil Stratigraphy, Data-Driven Sites & Hysteresis LOD
// ============================================================================

/// 4-tier hybrid Level-of-Detail classification for terrain and organism streaming.
#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum TerrainLod {
    LOD0 = 0,
    LOD1 = 1,
    LOD2 = 2,
    LOD3 = 3,
}

/// Surface material classification for traction, acoustic scattering, and germination.
#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum SurfaceMaterialKind {
    RoadTarmac = 0,
    FireTrailGravel = 1,
    AlluvialLoam = 2,
    RiverPebble = 3,
    GraniteBedrock = 4,
    LimestoneKarst = 5,
    ForestHumusLoam = 6,
    SubalpinePeatBog = 7,
    SandstoneLedge = 8,
    CoastalBasalt = 9,
}

impl SurfaceMaterialKind {
    /// Friction coefficient against rubber tires.
    #[inline]
    pub const fn tire_friction(&self) -> f32 {
        match self {
            Self::RoadTarmac => 0.95,
            Self::FireTrailGravel => 0.75,
            Self::AlluvialLoam => 0.65,
            Self::RiverPebble => 0.60,
            Self::GraniteBedrock => 0.88,
            Self::LimestoneKarst => 0.82,
            Self::ForestHumusLoam => 0.70,
            Self::SubalpinePeatBog => 0.45,
            Self::SandstoneLedge => 0.85,
            Self::CoastalBasalt => 0.80,
        }
    }

    /// Rolling resistance coefficient.
    #[inline]
    pub const fn rolling_resistance(&self) -> f32 {
        match self {
            Self::RoadTarmac => 0.015,
            Self::FireTrailGravel => 0.028,
            Self::AlluvialLoam => 0.038,
            Self::RiverPebble => 0.045,
            Self::GraniteBedrock => 0.018,
            Self::LimestoneKarst => 0.020,
            Self::ForestHumusLoam => 0.035,
            Self::SubalpinePeatBog => 0.075,
            Self::SandstoneLedge => 0.022,
            Self::CoastalBasalt => 0.025,
        }
    }

    /// Infers surface material from a lithology / biome descriptor string.
    pub fn infer_from_lithology(lithology: &str, biome_class: &str) -> Self {
        let lith = lithology.to_ascii_lowercase();
        let biome = biome_class.to_ascii_lowercase();
        if lith.contains("karst") || lith.contains("limestone") {
            Self::LimestoneKarst
        } else if lith.contains("granite") || lith.contains("granodiorite") {
            Self::GraniteBedrock
        } else if lith.contains("sandstone") || lith.contains("quartzose") {
            Self::SandstoneLedge
        } else if lith.contains("basalt") || lith.contains("volcanic") {
            Self::CoastalBasalt
        } else if biome.contains("peat") || biome.contains("bog") || biome.contains("sphagnum") {
            Self::SubalpinePeatBog
        } else if lith.contains("cobble") || lith.contains("gravel") || lith.contains("pebble") {
            Self::RiverPebble
        } else if lith.contains("alluv") || lith.contains("silt") {
            Self::AlluvialLoam
        } else {
            Self::ForestHumusLoam
        }
    }
}

/// Mechanical and hydrological parameters for one soil stratigraphic horizon.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct SoilLayerParameters {
    pub cohesion_kpa: f32,
    pub friction_angle_deg: f32,
    pub bulk_density_kg_m3: f32,
    pub porosity_01: f32,
    pub hydraulic_conductivity_m_s: f32,
    pub organic_fraction_01: f32,
}

impl SoilLayerParameters {
    pub const fn humic_root_mat() -> Self {
        Self {
            cohesion_kpa: 12.0,
            friction_angle_deg: 28.0,
            bulk_density_kg_m3: 1050.0,
            porosity_01: 0.58,
            hydraulic_conductivity_m_s: 2.5e-4,
            organic_fraction_01: 0.42,
        }
    }

    pub const fn loam() -> Self {
        Self {
            cohesion_kpa: 18.0,
            friction_angle_deg: 31.0,
            bulk_density_kg_m3: 1420.0,
            porosity_01: 0.44,
            hydraulic_conductivity_m_s: 4.0e-5,
            organic_fraction_01: 0.10,
        }
    }

    pub const fn illuvial_clay() -> Self {
        Self {
            cohesion_kpa: 36.0,
            friction_angle_deg: 24.0,
            bulk_density_kg_m3: 1680.0,
            porosity_01: 0.38,
            hydraulic_conductivity_m_s: 1.5e-6,
            organic_fraction_01: 0.03,
        }
    }

    pub const fn saprolite() -> Self {
        Self {
            cohesion_kpa: 28.0,
            friction_angle_deg: 38.0,
            bulk_density_kg_m3: 1950.0,
            porosity_01: 0.28,
            hydraulic_conductivity_m_s: 3.0e-5,
            organic_fraction_01: 0.01,
        }
    }

    pub const fn bedrock() -> Self {
        Self {
            cohesion_kpa: 450.0,
            friction_angle_deg: 46.0,
            bulk_density_kg_m3: 2650.0,
            porosity_01: 0.04,
            hydraulic_conductivity_m_s: 1.0e-9,
            organic_fraction_01: 0.0,
        }
    }
}

/// 6-layer subsurface stratigraphic soil profile (`0-5 cm` down to `100-200 cm`).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct SoilProfile {
    pub layers: [SoilLayerParameters; 6],
}

impl Default for SoilProfile {
    fn default() -> Self {
        Self::standard_stratigraphy(SoilLayerParameters::loam())
    }
}

impl SoilProfile {
    /// Constructs a 6-layer profile around a dominant surface horizon.
    pub fn standard_stratigraphy(dominant: SoilLayerParameters) -> Self {
        Self {
            layers: [
                SoilLayerParameters::humic_root_mat(),
                dominant,
                SoilLayerParameters::loam(),
                SoilLayerParameters::illuvial_clay(),
                SoilLayerParameters::saprolite(),
                SoilLayerParameters::bedrock(),
            ],
        }
    }

    /// Returns the surface epipedon layer (`0-5 cm`).
    #[inline]
    pub fn surface(&self) -> &SoilLayerParameters {
        &self.layers[0]
    }
}

/// Caller-supplied descriptor for an ecological study site along a corridor.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StudySiteDescriptor {
    pub site_slug: String,
    pub display_name: String,
    pub lat_deg: f64,
    pub lon_deg: f64,
    pub elevation_range_m: [f32; 2],
    pub mean_annual_rainfall_mm: f32,
    pub lithology: String,
    pub biome_class: String,
}

impl StudySiteDescriptor {
    /// Validates site coordinates, elevation bounds, rainfall, and non-empty labels.
    pub fn validate(&self) -> Result<(), String> {
        if self.site_slug.trim().is_empty() || self.display_name.trim().is_empty() {
            return Err("Study site requires non-empty site_slug and display_name".into());
        }
        if !self.lat_deg.is_finite() || !(-90.0..=90.0).contains(&self.lat_deg) {
            return Err(format!("Invalid latitude for site `{}`", self.site_slug));
        }
        if !self.lon_deg.is_finite() || !(-180.0..=180.0).contains(&self.lon_deg) {
            return Err(format!("Invalid longitude for site `{}`", self.site_slug));
        }
        if !self.elevation_range_m[0].is_finite()
            || !self.elevation_range_m[1].is_finite()
            || self.elevation_range_m[0] > self.elevation_range_m[1]
            || self.elevation_range_m[0] < -12_000.0
            || self.elevation_range_m[1] > 9_500.0
        {
            return Err(format!(
                "Invalid elevation range for site `{}`",
                self.site_slug
            ));
        }
        if !self.mean_annual_rainfall_mm.is_finite() || self.mean_annual_rainfall_mm < 0.0 {
            return Err(format!("Invalid rainfall for site `{}`", self.site_slug));
        }
        if self.lithology.trim().is_empty() || self.biome_class.trim().is_empty() {
            return Err(format!(
                "Site `{}` requires non-empty lithology and biome_class",
                self.site_slug
            ));
        }
        Ok(())
    }

    /// Nominal mid-point elevation in metres.
    #[inline]
    pub fn nominal_elevation_m(&self) -> f32 {
        0.5 * (self.elevation_range_m[0] + self.elevation_range_m[1])
    }
}

/// Active streaming chunk slot in the 2D Hilbert spatial cache.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct StreamingChunkSlot {
    pub hilbert_index: u64,
    pub chunk_coord: [i32; 2],
    pub world_center_xz: [f32; 2],
    pub distance_m: f32,
    pub lod: TerrainLod,
    pub dir_entry: E64ChunkDirectoryEntry,
}

/// Projected runtime site state derived from [`StudySiteDescriptor`].
#[derive(Debug, Clone, PartialEq)]
pub struct CorridorSiteNode {
    pub descriptor: StudySiteDescriptor,
    pub world_pos_xz_m: [f32; 2],
    pub surface_material: SurfaceMaterialKind,
    pub soil_profile: SoilProfile,
}

/// Data-driven regional corridor terrain and 2D Hilbert chunk resident streamer.
#[derive(Debug, Clone)]
pub struct RegionalCorridorWorld {
    pub origin_lat_lon_deg: [f64; 2],
    pub sites: Vec<CorridorSiteNode>,
    pub chunk_size_m: f32,
    pub hilbert_order: usize,
    pub hysteresis_margin_m: f32,
    pub active_resident_ring: Vec<StreamingChunkSlot>,
}

impl RegionalCorridorWorld {
    pub const DEFAULT_CHUNK_SIZE_M: f32 = 64.0;
    pub const DEFAULT_HILBERT_ORDER: usize = 16;
    pub const DEFAULT_HYSTERESIS_MARGIN_M: f32 = 8.0;
    pub const LOD0_THRESHOLD_M: f32 = 50.0;
    pub const LOD1_THRESHOLD_M: f32 = 110.0;
    pub const LOD2_THRESHOLD_M: f32 = 250.0;

    /// Constructs a corridor world from caller-supplied [`StudySiteDescriptor`] records.
    pub fn from_sites(sites: &[StudySiteDescriptor]) -> Result<Self, String> {
        if sites.is_empty() {
            return Err("RegionalCorridorWorld requires at least one StudySiteDescriptor".into());
        }
        let mut seen_slugs = std::collections::BTreeSet::new();
        for site in sites {
            site.validate()?;
            if !seen_slugs.insert(site.site_slug.clone()) {
                return Err(format!("Duplicate site_slug `{}`", site.site_slug));
            }
        }

        let origin_lat = sites[0].lat_deg;
        let origin_lon = sites[0].lon_deg;
        const EARTH_RADIUS_M: f64 = 6_371_000.0;
        let cos_origin = origin_lat.to_radians().cos().max(1e-4);

        let mut projected = Vec::with_capacity(sites.len());
        for site in sites {
            let d_lat = (site.lat_deg - origin_lat).to_radians();
            let d_lon = (site.lon_deg - origin_lon).to_radians();
            let east_m = (d_lon * cos_origin * EARTH_RADIUS_M) as f32;
            let north_m = (d_lat * EARTH_RADIUS_M) as f32;
            let mat = SurfaceMaterialKind::infer_from_lithology(&site.lithology, &site.biome_class);
            let dominant_soil = match mat {
                SurfaceMaterialKind::SubalpinePeatBog => SoilLayerParameters::humic_root_mat(),
                SurfaceMaterialKind::LimestoneKarst => SoilLayerParameters::illuvial_clay(),
                SurfaceMaterialKind::GraniteBedrock
                | SurfaceMaterialKind::SandstoneLedge
                | SurfaceMaterialKind::CoastalBasalt => SoilLayerParameters::saprolite(),
                _ => SoilLayerParameters::loam(),
            };
            projected.push(CorridorSiteNode {
                descriptor: site.clone(),
                world_pos_xz_m: [east_m, north_m],
                surface_material: mat,
                soil_profile: SoilProfile::standard_stratigraphy(dominant_soil),
            });
        }

        Ok(Self {
            origin_lat_lon_deg: [origin_lat, origin_lon],
            sites: projected,
            chunk_size_m: Self::DEFAULT_CHUNK_SIZE_M,
            hilbert_order: Self::DEFAULT_HILBERT_ORDER,
            hysteresis_margin_m: Self::DEFAULT_HYSTERESIS_MARGIN_M,
            active_resident_ring: Vec::new(),
        })
    }

    /// Parses UTF-8 JSON (array of [`StudySiteDescriptor`] or `{"sites": [...]}`) into a world.
    pub fn from_sites_json(json_str: &str) -> Result<Self, String> {
        let value: serde_json::Value =
            serde_json::from_str(json_str).map_err(|e| format!("Invalid site JSON: {e}"))?;
        let sites: Vec<StudySiteDescriptor> = if value.is_array() {
            serde_json::from_value(value).map_err(|e| format!("Site array decode error: {e}"))?
        } else if let Some(arr) = value.get("sites") {
            serde_json::from_value(arr.clone())
                .map_err(|e| format!("Site `sites` decode error: {e}"))?
        } else {
            return Err("Site JSON must be an array or an object with a `sites` array".into());
        };
        Self::from_sites(&sites)
    }

    /// Evaluates LOD assignment with hysteresis promotion/demotion thresholds.
    pub fn assign_lod_with_hysteresis(
        &self,
        prev_lod: Option<TerrainLod>,
        distance_m: f32,
    ) -> TerrainLod {
        let m = self.hysteresis_margin_m.max(0.0);
        match prev_lod {
            None => {
                if distance_m < Self::LOD0_THRESHOLD_M {
                    TerrainLod::LOD0
                } else if distance_m < Self::LOD1_THRESHOLD_M {
                    TerrainLod::LOD1
                } else if distance_m < Self::LOD2_THRESHOLD_M {
                    TerrainLod::LOD2
                } else {
                    TerrainLod::LOD3
                }
            }
            Some(TerrainLod::LOD0) => {
                if distance_m > Self::LOD2_THRESHOLD_M + m {
                    TerrainLod::LOD3
                } else if distance_m > Self::LOD1_THRESHOLD_M + m {
                    TerrainLod::LOD2
                } else if distance_m > Self::LOD0_THRESHOLD_M + m {
                    TerrainLod::LOD1
                } else {
                    TerrainLod::LOD0
                }
            }
            Some(TerrainLod::LOD1) => {
                if distance_m < Self::LOD0_THRESHOLD_M - m {
                    TerrainLod::LOD0
                } else if distance_m > Self::LOD2_THRESHOLD_M + m {
                    TerrainLod::LOD3
                } else if distance_m > Self::LOD1_THRESHOLD_M + m {
                    TerrainLod::LOD2
                } else {
                    TerrainLod::LOD1
                }
            }
            Some(TerrainLod::LOD2) => {
                if distance_m < Self::LOD0_THRESHOLD_M - m {
                    TerrainLod::LOD0
                } else if distance_m < Self::LOD1_THRESHOLD_M - m {
                    TerrainLod::LOD1
                } else if distance_m > Self::LOD2_THRESHOLD_M + m {
                    TerrainLod::LOD3
                } else {
                    TerrainLod::LOD2
                }
            }
            Some(TerrainLod::LOD3) => {
                if distance_m < Self::LOD0_THRESHOLD_M - m {
                    TerrainLod::LOD0
                } else if distance_m < Self::LOD1_THRESHOLD_M - m {
                    TerrainLod::LOD1
                } else if distance_m < Self::LOD2_THRESHOLD_M - m {
                    TerrainLod::LOD2
                } else {
                    TerrainLod::LOD3
                }
            }
        }
    }

    /// Maps signed chunk grid coordinates to 2D Hilbert index using a biased grid offset.
    #[inline]
    pub fn chunk_coord_to_hilbert(&self, cx: i32, cz: i32) -> u64 {
        let half = 1i32 << (self.hilbert_order.min(16) - 1);
        let gx = (cx + half).max(0) as u32;
        let gy = (cz + half).max(0) as u32;
        xy_to_hilbert(gx, gy, self.hilbert_order)
    }

    /// Maps a 2D Hilbert index back to signed chunk grid coordinates `[cx, cz]`.
    #[inline]
    pub fn hilbert_to_chunk_coord(&self, hilbert_index: u64) -> [i32; 2] {
        let half = 1i32 << (self.hilbert_order.min(16) - 1);
        let (gx, gy) = hilbert_to_xy(hilbert_index, self.hilbert_order);
        [gx as i32 - half, gy as i32 - half]
    }

    /// Updates `active_resident_ring` around `(observer_x_m, observer_z_m)` with hysteresis LODs.
    pub fn update_active_resident_ring(
        &mut self,
        observer_x_m: f32,
        observer_z_m: f32,
        view_radius_m: f32,
    ) -> &[StreamingChunkSlot] {
        let mut prev_lods: BTreeMap<[i32; 2], TerrainLod> = BTreeMap::new();
        for slot in &self.active_resident_ring {
            prev_lods.insert(slot.chunk_coord, slot.lod);
        }

        let chunk_sz = self.chunk_size_m.max(1.0);
        let radius = view_radius_m.max(chunk_sz);
        let center_cx = (observer_x_m / chunk_sz).floor() as i32;
        let center_cz = (observer_z_m / chunk_sz).floor() as i32;
        let r_chunks = (radius / chunk_sz).ceil() as i32;

        let mut next_ring = Vec::new();
        for cz in (center_cz - r_chunks)..=(center_cz + r_chunks) {
            for cx in (center_cx - r_chunks)..=(center_cx + r_chunks) {
                let wx = cx as f32 * chunk_sz + chunk_sz * 0.5;
                let wz = cz as f32 * chunk_sz + chunk_sz * 0.5;
                let dx = wx - observer_x_m;
                let dz = wz - observer_z_m;
                let dist = (dx * dx + dz * dz).sqrt();
                if dist > radius {
                    continue;
                }
                let prev = prev_lods.get(&[cx, cz]).copied();
                let lod = self.assign_lod_with_hysteresis(prev, dist);
                let h_idx = self.chunk_coord_to_hilbert(cx, cz);

                let mut dir_entry = E64ChunkDirectoryEntry {
                    chunk_uuid: [0; 16],
                    spatial_hilbert_index: h_idx,
                    byte_offset: 4096 + (h_idx % 256) * 262_144,
                    byte_length: 262_144,
                    record_count: 4096,
                    srid_geodetic_code: 7844,
                    lut_bank_epoch_id: 1,
                    chunk_record_mode: E64_MODE_STRATA,
                    compression_flags: 0,
                    bao_root_hash_prefix: [0; 12],
                    entry_crc32c: 0,
                };
                let h_bytes = h_idx.to_le_bytes();
                dir_entry.chunk_uuid[..8].copy_from_slice(&h_bytes);
                dir_entry.chunk_uuid[8..16].copy_from_slice(&h_bytes);
                dir_entry.update_crc();

                next_ring.push(StreamingChunkSlot {
                    hilbert_index: h_idx,
                    chunk_coord: [cx, cz],
                    world_center_xz: [wx, wz],
                    distance_m: dist,
                    lod,
                    dir_entry,
                });
            }
        }

        next_ring.sort_by(|a, b| {
            a.lod
                .cmp(&b.lod)
                .then_with(|| a.distance_m.total_cmp(&b.distance_m))
                .then_with(|| a.hilbert_index.cmp(&b.hilbert_index))
        });

        self.active_resident_ring = next_ring;
        &self.active_resident_ring
    }

    /// Evaluates smooth corridor elevation, surface normal, and material at `(wx_m, wz_m)`.
    pub fn sample_elevation_and_material(
        &self,
        wx_m: f32,
        wz_m: f32,
    ) -> (f32, [f32; 3], SurfaceMaterialKind) {
        let (elev, mat) = self.sample_elevation_scalar(wx_m, wz_m);
        const EPS: f32 = 0.25;
        let (e_xp, _) = self.sample_elevation_scalar(wx_m + EPS, wz_m);
        let (e_xm, _) = self.sample_elevation_scalar(wx_m - EPS, wz_m);
        let (e_zp, _) = self.sample_elevation_scalar(wx_m, wz_m + EPS);
        let (e_zm, _) = self.sample_elevation_scalar(wx_m, wz_m - EPS);
        let dx = (e_xp - e_xm) / (2.0 * EPS);
        let dz = (e_zp - e_zm) / (2.0 * EPS);
        let nx = -dx;
        let ny = 1.0_f32;
        let nz = -dz;
        let len = (nx * nx + ny * ny + nz * nz).sqrt().max(1e-4);
        (elev, [nx / len, ny / len, nz / len], mat)
    }

    fn sample_elevation_scalar(&self, wx_m: f32, wz_m: f32) -> (f32, SurfaceMaterialKind) {
        let mut total_w = 1e-4_f32;
        let mut weighted_elev = 0.0_f32;
        let mut nearest_idx = 0usize;
        let mut min_dist = f32::MAX;

        for (idx, site) in self.sites.iter().enumerate() {
            let dx = wx_m - site.world_pos_xz_m[0];
            let dz = wz_m - site.world_pos_xz_m[1];
            let dist = (dx * dx + dz * dz).sqrt().max(1.0);
            if dist < min_dist {
                min_dist = dist;
                nearest_idx = idx;
            }
            let w = 1.0 / (dist * dist);
            weighted_elev += site.descriptor.nominal_elevation_m() * w;
            total_w += w;
        }

        let base = weighted_elev / total_w;
        let ridge = (wx_m * 0.002 + wz_m * 0.0013).sin() * 14.0
            + (wx_m * 0.006 - wz_m * 0.0045).cos() * 4.5;
        let mat = self
            .sites
            .get(nearest_idx)
            .map(|s| s.surface_material)
            .unwrap_or(SurfaceMaterialKind::ForestHumusLoam);
        (base + ridge, mat)
    }

    /// Finds the nearest study site and Euclidean distance in metres.
    pub fn locate_nearest_site(&self, wx_m: f32, wz_m: f32) -> Option<(&CorridorSiteNode, f32)> {
        let mut best: Option<(&CorridorSiteNode, f32)> = None;
        for site in &self.sites {
            let dx = wx_m - site.world_pos_xz_m[0];
            let dz = wz_m - site.world_pos_xz_m[1];
            let d = (dx * dx + dz * dz).sqrt();
            if best.is_none_or(|(_, cur)| d < cur) {
                best = Some((site, d));
            }
        }
        best
    }
}

// ============================================================================
// 4. Interactive Exploration Session & Specimen Loupe Dissection
// ============================================================================

/// Four-mode seamless exploration state machine.
#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum ExplorationMode {
    RoverDriving = 0,
    OnFootExploration = 1,
    FieldStudySiteInspection = 2,
    Interactive3dSpecimenLoupe = 3,
}

/// Pursuit and inspection camera modes.
#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum ExplorationCameraMode {
    RoverChaseCam = 0,
    RoverCabFirstPerson = 1,
    WalkerThirdPerson = 2,
    WalkerFirstPersonFieldOptics = 3,
    LoupeOrbitalMicroscope = 4,
}

/// Dynamic anatomical dissection, tissue peel, and phenological state in the 3D Specimen Loupe.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LoupeDissectionState {
    pub active_scale: u8,
    pub explode_layers_01: f32,
    pub cutaway_plane_01: f32,
    pub phenology_month: u8,
    pub ontogenetic_progress_01: f32,
    pub osteology_vis_01: f32,
    pub myology_vis_01: f32,
    pub integument_vis_01: f32,
    pub selected_ontology_curie: String,
}

impl Default for LoupeDissectionState {
    fn default() -> Self {
        Self {
            active_scale: 1,
            explode_layers_01: 0.0,
            cutaway_plane_01: 0.0,
            phenology_month: 1,
            ontogenetic_progress_01: 0.65,
            osteology_vis_01: 1.0,
            myology_vis_01: 1.0,
            integument_vis_01: 1.0,
            selected_ontology_curie: "po:0009010".to_string(),
        }
    }
}

/// Organ sub-part entry in [`SpecimenLoupeDissection`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SpecimenOrganPart {
    pub organ_slug: String,
    pub ontology_curie: String,
    pub layer_depth: u8,
    pub peel_offset_01: f32,
    pub visible: bool,
    pub is_high_detail_study: bool,
}

/// Multi-organ peel, focus, and 5-scale dissection controller for a caller-specified taxon.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SpecimenLoupeDissection {
    pub taxon_slug: String,
    pub organs: Vec<SpecimenOrganPart>,
    pub focused_organ_slug: Option<String>,
    pub state: LoupeDissectionState,
}

impl SpecimenLoupeDissection {
    /// Creates a specimen loupe dissection session for `taxon_slug` with caller-supplied organs.
    pub fn new(taxon_slug: impl Into<String>, organs: Vec<SpecimenOrganPart>) -> Self {
        Self {
            taxon_slug: taxon_slug.into(),
            organs,
            focused_organ_slug: None,
            state: LoupeDissectionState::default(),
        }
    }

    /// Focuses an organ by slug and selects its ontology CURIE.
    pub fn focus_organ(&mut self, organ_slug: &str) -> Result<&SpecimenOrganPart, &'static str> {
        let idx = self
            .organs
            .iter()
            .position(|o| o.organ_slug == organ_slug)
            .ok_or("Organ slug not registered in SpecimenLoupeDissection")?;
        self.focused_organ_slug = Some(self.organs[idx].organ_slug.clone());
        self.state.selected_ontology_curie = self.organs[idx].ontology_curie.clone();
        Ok(&self.organs[idx])
    }

    /// Applies an anatomical peel offset `[0.0, 1.0]` to an organ part.
    pub fn set_organ_peel(&mut self, organ_slug: &str, peel_01: f32) -> Result<f32, &'static str> {
        if !peel_01.is_finite() {
            return Err("Non-finite peel offset");
        }
        let clamped = peel_01.clamp(0.0, 1.0);
        let organ = self
            .organs
            .iter_mut()
            .find(|o| o.organ_slug == organ_slug)
            .ok_or("Organ slug not registered in SpecimenLoupeDissection")?;
        organ.peel_offset_01 = clamped;
        Ok(clamped)
    }

    /// Toggles visibility of a named organ layer.
    pub fn toggle_organ_visibility(&mut self, organ_slug: &str) -> Result<bool, &'static str> {
        let organ = self
            .organs
            .iter_mut()
            .find(|o| o.organ_slug == organ_slug)
            .ok_or("Organ slug not registered in SpecimenLoupeDissection")?;
        organ.visible = !organ.visible;
        Ok(organ.visible)
    }

    /// Switches biological magnification scale (`1..=5`) and updates default layer visibility.
    pub fn set_scale(&mut self, scale: u8) {
        let s = scale.clamp(1, 5);
        self.state.active_scale = s;
        if s == 5 {
            self.state.integument_vis_01 = 0.35;
        } else {
            self.state.integument_vis_01 = 1.0;
        }
    }
}

/// Deterministic exploration tick input.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct ExplorationTickInput {
    pub throttle: f32,
    pub steer: f32,
    pub brake: f32,
    pub wish_dir: [f32; 2],
    pub look_delta_yaw: f32,
    pub look_delta_pitch: f32,
    pub toggle_dismount: bool,
    pub toggle_loupe: bool,
    pub cycle_camera: bool,
    pub loupe_scale_change: Option<u8>,
    pub loupe_cutaway_delta: f32,
    pub loupe_explode_delta: f32,
}

/// Snapshot produced by each simulation tick of [`ContinuumExplorationSession`].
#[derive(Debug, Clone, PartialEq)]
pub struct ExplorationTelemetrySnapshot {
    pub mode: ExplorationMode,
    pub camera_mode: ExplorationCameraMode,
    pub observer_pos_m: [f32; 3],
    pub camera_eye_m: [f32; 3],
    pub camera_target_m: [f32; 3],
    pub rover_speed_kmh: f32,
    pub odometer_km: f32,
    pub soil_sinkage_mm: f32,
    pub ground_material: SurfaceMaterialKind,
    pub nearest_site_slug: Option<String>,
    pub nearest_site_distance_m: f32,
    pub resident_chunk_count: usize,
    pub active_scale: u8,
    pub focused_organ_slug: Option<String>,
}

/// Unified interactive exploration controller coupling rover, walking, resident Hilbert ring,
/// and 5-scale [`SpecimenLoupeDissection`].
#[derive(Debug, Clone)]
pub struct ContinuumExplorationSession {
    pub world: RegionalCorridorWorld,
    pub mode: ExplorationMode,
    pub camera_mode: ExplorationCameraMode,
    pub rover_pos_m: [f32; 3],
    pub rover_speed_mps: f32,
    pub rover_heading_rad: f32,
    pub walker_pos_m: [f32; 3],
    pub parked_rover_pos_m: Option<[f32; 3]>,
    pub yaw_rad: f32,
    pub pitch_rad: f32,
    pub odometer_km: f32,
    pub soil_sinkage_mm: f32,
    pub view_radius_m: f32,
    pub loupe: SpecimenLoupeDissection,
}

impl ContinuumExplorationSession {
    /// Initializes an exploration session at the first site of `world`.
    pub fn new(world: RegionalCorridorWorld, loupe: SpecimenLoupeDissection) -> Self {
        let start_xz = world
            .sites
            .first()
            .map(|s| s.world_pos_xz_m)
            .unwrap_or([0.0, 0.0]);
        let (elev, _, _) = world.sample_elevation_and_material(start_xz[0], start_xz[1]);
        let start_pos = [start_xz[0], elev + 0.6, start_xz[1]];

        Self {
            world,
            mode: ExplorationMode::RoverDriving,
            camera_mode: ExplorationCameraMode::RoverChaseCam,
            rover_pos_m: start_pos,
            rover_speed_mps: 0.0,
            rover_heading_rad: 0.0,
            walker_pos_m: [start_pos[0] + 2.2, elev, start_pos[2]],
            parked_rover_pos_m: None,
            yaw_rad: 0.0,
            pitch_rad: 0.2,
            odometer_km: 0.0,
            soil_sinkage_mm: 1.2,
            view_radius_m: 260.0,
            loupe,
        }
    }

    /// Advances the exploration session by `dt_s` seconds and refreshes the resident Hilbert ring.
    pub fn step_tick(
        &mut self,
        input: &ExplorationTickInput,
        dt_s: f32,
    ) -> ExplorationTelemetrySnapshot {
        let dt = dt_s.clamp(0.0, 0.25);
        self.yaw_rad += input.look_delta_yaw;
        self.pitch_rad = (self.pitch_rad + input.look_delta_pitch).clamp(-1.3, 1.3);

        match self.mode {
            ExplorationMode::RoverDriving => {
                let accel =
                    input.throttle.clamp(-1.0, 1.0) * 8.0 - input.brake.clamp(0.0, 1.0) * 14.0;
                self.rover_speed_mps = (self.rover_speed_mps + accel * dt).clamp(-6.0, 28.0);
                if input.throttle.abs() < 0.01 && input.brake < 0.01 {
                    self.rover_speed_mps *= (1.0 - 1.5 * dt).max(0.0);
                }
                self.rover_heading_rad += input.steer.clamp(-1.0, 1.0)
                    * 0.9
                    * dt
                    * (self.rover_speed_mps.abs() / 6.0).min(1.0);
                let dx = self.rover_heading_rad.sin() * self.rover_speed_mps * dt;
                let dz = self.rover_heading_rad.cos() * self.rover_speed_mps * dt;
                self.rover_pos_m[0] += dx;
                self.rover_pos_m[2] += dz;
                self.odometer_km += (dx * dx + dz * dz).sqrt() * 0.001;
                let (elev, _, mat) = self
                    .world
                    .sample_elevation_and_material(self.rover_pos_m[0], self.rover_pos_m[2]);
                self.rover_pos_m[1] = elev + 0.6;
                self.soil_sinkage_mm = match mat {
                    SurfaceMaterialKind::RoadTarmac => 1.2,
                    SurfaceMaterialKind::GraniteBedrock | SurfaceMaterialKind::CoastalBasalt => 1.5,
                    SurfaceMaterialKind::SubalpinePeatBog => 32.0,
                    _ => 7.5,
                };
                if input.cycle_camera {
                    self.camera_mode = match self.camera_mode {
                        ExplorationCameraMode::RoverChaseCam => {
                            ExplorationCameraMode::RoverCabFirstPerson
                        }
                        _ => ExplorationCameraMode::RoverChaseCam,
                    };
                }
                if input.toggle_dismount && self.rover_speed_mps.abs() < 2.0 {
                    self.parked_rover_pos_m = Some(self.rover_pos_m);
                    let right = [self.rover_heading_rad.cos(), -self.rover_heading_rad.sin()];
                    let wx = self.rover_pos_m[0] + right[0] * 2.2;
                    let wz = self.rover_pos_m[2] + right[1] * 2.2;
                    let (wy, _, _) = self.world.sample_elevation_and_material(wx, wz);
                    self.walker_pos_m = [wx, wy, wz];
                    self.mode = ExplorationMode::OnFootExploration;
                    self.camera_mode = ExplorationCameraMode::WalkerThirdPerson;
                }
            }
            ExplorationMode::OnFootExploration | ExplorationMode::FieldStudySiteInspection => {
                let speed = 4.2_f32;
                let sin_y = self.yaw_rad.sin();
                let cos_y = self.yaw_rad.cos();
                let fwd = input.wish_dir[0].clamp(-1.0, 1.0);
                let strafe = input.wish_dir[1].clamp(-1.0, 1.0);
                self.walker_pos_m[0] += (sin_y * fwd + cos_y * strafe) * speed * dt;
                self.walker_pos_m[2] += (cos_y * fwd - sin_y * strafe) * speed * dt;
                let (wy, _, _) = self
                    .world
                    .sample_elevation_and_material(self.walker_pos_m[0], self.walker_pos_m[2]);
                self.walker_pos_m[1] = wy;

                let near_dist = self
                    .world
                    .locate_nearest_site(self.walker_pos_m[0], self.walker_pos_m[2])
                    .map(|(_, d)| d)
                    .unwrap_or(f32::MAX);
                self.mode = if near_dist <= 25.0 {
                    ExplorationMode::FieldStudySiteInspection
                } else {
                    ExplorationMode::OnFootExploration
                };
                if input.cycle_camera {
                    self.camera_mode = match self.camera_mode {
                        ExplorationCameraMode::WalkerThirdPerson => {
                            ExplorationCameraMode::WalkerFirstPersonFieldOptics
                        }
                        _ => ExplorationCameraMode::WalkerThirdPerson,
                    };
                }
                if input.toggle_dismount {
                    if let Some(parked) = self.parked_rover_pos_m {
                        let dx = self.walker_pos_m[0] - parked[0];
                        let dz = self.walker_pos_m[2] - parked[2];
                        if (dx * dx + dz * dz).sqrt() <= 3.5 {
                            self.rover_pos_m = parked;
                            self.parked_rover_pos_m = None;
                            self.mode = ExplorationMode::RoverDriving;
                            self.camera_mode = ExplorationCameraMode::RoverChaseCam;
                        }
                    }
                }
                if input.toggle_loupe {
                    self.mode = ExplorationMode::Interactive3dSpecimenLoupe;
                    self.camera_mode = ExplorationCameraMode::LoupeOrbitalMicroscope;
                }
            }
            ExplorationMode::Interactive3dSpecimenLoupe => {
                if let Some(scale) = input.loupe_scale_change {
                    self.loupe.set_scale(scale);
                }
                self.loupe.state.cutaway_plane_01 =
                    (self.loupe.state.cutaway_plane_01 + input.loupe_cutaway_delta).clamp(0.0, 1.0);
                self.loupe.state.explode_layers_01 = (self.loupe.state.explode_layers_01
                    + input.loupe_explode_delta)
                    .clamp(0.0, 1.0);
                if input.toggle_loupe {
                    self.mode = ExplorationMode::OnFootExploration;
                    self.camera_mode = ExplorationCameraMode::WalkerThirdPerson;
                }
            }
        }

        let active_pos = match self.mode {
            ExplorationMode::RoverDriving => self.rover_pos_m,
            _ => self.walker_pos_m,
        };
        let (_, _, ground_material) = self
            .world
            .sample_elevation_and_material(active_pos[0], active_pos[2]);
        let resident_count = self
            .world
            .update_active_resident_ring(active_pos[0], active_pos[2], self.view_radius_m)
            .len();
        let (nearest_site_slug, nearest_site_distance_m) = self
            .world
            .locate_nearest_site(active_pos[0], active_pos[2])
            .map(|(s, d)| (Some(s.descriptor.site_slug.clone()), d))
            .unwrap_or((None, f32::MAX));

        let (camera_eye_m, camera_target_m) = match self.camera_mode {
            ExplorationCameraMode::RoverChaseCam => {
                let f = [self.rover_heading_rad.sin(), self.rover_heading_rad.cos()];
                (
                    [
                        active_pos[0] - f[0] * 7.5,
                        active_pos[1] + 2.8,
                        active_pos[2] - f[1] * 7.5,
                    ],
                    [active_pos[0], active_pos[1] + 1.2, active_pos[2]],
                )
            }
            ExplorationCameraMode::RoverCabFirstPerson => {
                let f = [self.rover_heading_rad.sin(), self.rover_heading_rad.cos()];
                let eye = [active_pos[0], active_pos[1] + 1.35, active_pos[2]];
                (eye, [eye[0] + f[0] * 12.0, eye[1], eye[2] + f[1] * 12.0])
            }
            ExplorationCameraMode::WalkerThirdPerson => {
                let f = [self.yaw_rad.sin(), self.yaw_rad.cos()];
                (
                    [
                        active_pos[0] - f[0] * 3.2,
                        active_pos[1] + 2.0,
                        active_pos[2] - f[1] * 3.2,
                    ],
                    [active_pos[0], active_pos[1] + 1.5, active_pos[2]],
                )
            }
            ExplorationCameraMode::WalkerFirstPersonFieldOptics => {
                let eye = [active_pos[0], active_pos[1] + 1.65, active_pos[2]];
                let f = [
                    self.yaw_rad.sin() * self.pitch_rad.cos(),
                    -self.pitch_rad.sin(),
                    self.yaw_rad.cos() * self.pitch_rad.cos(),
                ];
                (
                    eye,
                    [
                        eye[0] + f[0] * 15.0,
                        eye[1] + f[1] * 15.0,
                        eye[2] + f[2] * 15.0,
                    ],
                )
            }
            ExplorationCameraMode::LoupeOrbitalMicroscope => {
                let focus = [active_pos[0], active_pos[1] + 1.2, active_pos[2]];
                let radius = match self.loupe.state.active_scale {
                    1 => 10.0,
                    2 => 2.4,
                    3 => 0.55,
                    4 => 0.075,
                    _ => 1.8,
                };
                let eye = [
                    focus[0] + radius * self.yaw_rad.cos() * self.pitch_rad.cos(),
                    focus[1] + radius * self.pitch_rad.sin(),
                    focus[2] + radius * self.yaw_rad.sin() * self.pitch_rad.cos(),
                ];
                (eye, focus)
            }
        };

        ExplorationTelemetrySnapshot {
            mode: self.mode,
            camera_mode: self.camera_mode,
            observer_pos_m: active_pos,
            camera_eye_m,
            camera_target_m,
            rover_speed_kmh: self.rover_speed_mps * 3.6,
            odometer_km: self.odometer_km,
            soil_sinkage_mm: self.soil_sinkage_mm,
            ground_material,
            nearest_site_slug,
            nearest_site_distance_m,
            resident_chunk_count: resident_count,
            active_scale: self.loupe.state.active_scale,
            focused_organ_slug: self.loupe.focused_organ_slug.clone(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_sites() -> Vec<StudySiteDescriptor> {
        vec![
            StudySiteDescriptor {
                site_slug: "montane-valley".into(),
                display_name: "Montane Granite Valley".into(),
                lat_deg: -35.5880,
                lon_deg: 148.3180,
                elevation_range_m: [400.0, 440.0],
                mean_annual_rainfall_mm: 980.0,
                lithology: "Devonian granodiorite".into(),
                biome_class: "Wet sclerophyll".into(),
            },
            StudySiteDescriptor {
                site_slug: "karst-gorge".into(),
                display_name: "Karst Limestone Gorge".into(),
                lat_deg: -35.7200,
                lon_deg: 148.4900,
                elevation_range_m: [920.0, 960.0],
                mean_annual_rainfall_mm: 1120.0,
                lithology: "Silurian karst limestone".into(),
                biome_class: "Montane gorge".into(),
            },
        ]
    }

    #[test]
    fn binary_64_byte_records_roundtrip_and_detect_corruption() {
        assert_eq!(crc32c_castagnoli(b"123456789"), 0xE306_9283);

        let mut hdr = E64Header {
            spatial_origin: [-35.588, 148.318],
            elevation_datum: [410.0, 1.0],
            chunk_count: 4,
            total_file_size: 4096,
            ..Default::default()
        };
        hdr.update_crc();
        let hdr_bytes = hdr.to_le_bytes();
        let hdr_dec = E64Header::from_le_bytes(&hdr_bytes).unwrap();
        assert_eq!(hdr_dec, hdr);
        assert!(hdr_dec.validate().is_ok());

        let mut bad_hdr = hdr_bytes;
        bad_hdr[25] ^= 0x01;
        assert!(E64Header::from_le_bytes(&bad_hdr).is_err());

        let holo = E64HoloRecord {
            local_origin: [0x3C00, 0x4000, 0x4200],
            topological_spin: -1234,
            provenance_did_hash: 0xDEAD_BEEF_CAFE_BABE,
            ..Default::default()
        };
        let holo_dec = E64HoloRecord::from_le_bytes(&holo.to_le_bytes()).unwrap();
        assert_eq!(holo_dec, holo);

        let mut lut = E64LutEntry {
            bulk_density_kg_m3: 2710,
            porosity_pct: 22,
            canonical_q42_material_hash: 0x1234_5678_9ABC_DEF0,
            ..Default::default()
        };
        lut.update_crc();
        let lut_bytes = lut.to_le_bytes();
        let lut_dec = E64LutEntry::from_le_bytes(&lut_bytes).unwrap();
        assert_eq!(lut_dec, lut);
        assert!(lut_dec.validate().is_ok());

        let mut pt = E64PointRecord {
            x: 12.5,
            y: -4.25,
            z: 942.125,
            intensity: 0.85,
            timestamp: 1_750_000_000,
            ..Default::default()
        };
        pt.pack_normal([0.0, 1.0, 0.0]);
        let pt_dec = E64PointRecord::from_le_bytes(&pt.to_le_bytes()).unwrap();
        assert_eq!(pt_dec, pt);
    }

    #[test]
    fn hilbert_bijection_and_hysteresis_lod_behave_deterministically() {
        for order in [4usize, 8, 16] {
            for &(x, y) in &[(0u32, 0u32), (1, 0), (3, 5), (7, 11), (12, 9)] {
                let d = xy_to_hilbert(x, y, order);
                assert_eq!(hilbert_to_xy(d, order), (x, y));
            }
        }

        let json_payload = serde_json::to_string(&sample_sites()).unwrap();
        let mut world = RegionalCorridorWorld::from_sites_json(&json_payload).unwrap();

        // Verify hysteresis at the 50m LOD0/LOD1 boundary with 8m margin.
        assert_eq!(
            world.assign_lod_with_hysteresis(None, 49.0),
            TerrainLod::LOD0
        );
        assert_eq!(
            world.assign_lod_with_hysteresis(Some(TerrainLod::LOD0), 55.0),
            TerrainLod::LOD0
        );
        assert_eq!(
            world.assign_lod_with_hysteresis(Some(TerrainLod::LOD0), 59.0),
            TerrainLod::LOD1
        );
        assert_eq!(
            world.assign_lod_with_hysteresis(Some(TerrainLod::LOD1), 45.0),
            TerrainLod::LOD1
        );
        assert_eq!(
            world.assign_lod_with_hysteresis(Some(TerrainLod::LOD1), 41.0),
            TerrainLod::LOD0
        );

        let ring = world.update_active_resident_ring(0.0, 0.0, 180.0);
        assert!(!ring.is_empty());
        assert!(ring.iter().any(|c| c.lod == TerrainLod::LOD0));
        assert!(ring.iter().all(|c| c.dir_entry.validate().is_ok()));
    }

    #[test]
    fn continuum_exploration_session_dismount_and_loupe_organ_peel() {
        let world = RegionalCorridorWorld::from_sites(&sample_sites()).unwrap();
        let organs = vec![
            SpecimenOrganPart {
                organ_slug: "outer-bark".into(),
                ontology_curie: "po:0004708".into(),
                layer_depth: 0,
                peel_offset_01: 0.0,
                visible: true,
                is_high_detail_study: false,
            },
            SpecimenOrganPart {
                organ_slug: "leaf-lamina".into(),
                ontology_curie: "po:0000032".into(),
                layer_depth: 1,
                peel_offset_01: 0.0,
                visible: true,
                is_high_detail_study: true,
            },
        ];
        let loupe = SpecimenLoupeDissection::new("sample-tree", organs);
        let mut session = ContinuumExplorationSession::new(world, loupe);

        // Drive forward briefly, then halt and dismount.
        let drive = ExplorationTickInput {
            throttle: 0.5,
            ..Default::default()
        };
        let snap0 = session.step_tick(&drive, 0.015625);
        assert_eq!(snap0.mode, ExplorationMode::RoverDriving);

        session.rover_speed_mps = 0.0;
        let dismount = ExplorationTickInput {
            toggle_dismount: true,
            ..Default::default()
        };
        let snap1 = session.step_tick(&dismount, 0.015625);
        assert!(matches!(
            snap1.mode,
            ExplorationMode::OnFootExploration | ExplorationMode::FieldStudySiteInspection
        ));

        // Enter specimen loupe and peel/focus an organ.
        let enter_loupe = ExplorationTickInput {
            toggle_loupe: true,
            ..Default::default()
        };
        let snap2 = session.step_tick(&enter_loupe, 0.015625);
        assert_eq!(snap2.mode, ExplorationMode::Interactive3dSpecimenLoupe);

        session.loupe.focus_organ("leaf-lamina").unwrap();
        let peel = session.loupe.set_organ_peel("outer-bark", 0.75).unwrap();
        assert!((peel - 0.75).abs() < 1e-6);
        assert!(!session.loupe.toggle_organ_visibility("outer-bark").unwrap());
    }
}
