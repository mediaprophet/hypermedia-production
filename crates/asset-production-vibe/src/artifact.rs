//! Typed artifact handle payloads and byte-size accounting.
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

use crate::*;

pub enum Artifact {
    Profile(Vec<[f64; 2]>),
    Mesh(Mesh),
    Image(Raster),
    Rgba(graphics::Rgba),
    Rgba16(radiance_precision::Rgba16),
    Audio { rate: u32, samples: Vec<f32> },
    Encoded(Resource),
}
impl Artifact {
    pub(crate) fn kind(&self) -> &str {
        match self {
            Self::Profile(_) => "profile",
            Self::Mesh(_) => "mesh",
            Self::Image(_) => "image",
            Self::Rgba(_) => "rgba",
            Self::Rgba16(_) => "rgba16",
            Self::Audio { .. } => "audio",
            Self::Encoded(r) => &r.kind,
        }
    }
    pub(crate) fn bytes(&self) -> usize {
        match self {
            Self::Profile(p) => p.len() * 16,
            Self::Mesh(m) => (m.positions.len() + m.triangles.len()) * 12,
            Self::Image(r) => r.rgb.len(),
            Self::Rgba(r) => r.pixels.len() * 4,
            Self::Rgba16(r) => r.pixels.len() * 8,
            Self::Audio { samples, .. } => samples.len() * 4,
            Self::Encoded(r) => r.bytes.len(),
        }
    }
}

/// Typed artifacts shared across workspace revisions. Edit a cloned payload
/// with `Arc::make_mut` and admit it as a new handle.
pub mod artifact {
    use std::{collections::BTreeMap, io, mem::size_of_val, ops::Range, sync::Arc};

    use qualia_core_db::{
        bundle::{BundleError, BundleReader},
        container_10d::{
            decode_container_manifold_identity, Container10dHeader, TypedFieldRecord,
            FIELD_KIND_ARCHETYPE_REF, FIELD_KIND_HOLOGRAPHIC_PHASE_SPACE,
            FIELD_KIND_INSTANCE_BATCH, MANIFOLD_IDENTITY_V2_MAX_FIELDS,
        },
        render::{
            assets::ImportedMesh,
            skeletal::{Key, SkinWeight, Track},
        },
    };

    pub use acoustics_daw_session::codecs::AudioBuffer;
    pub use chronicle_tabular_engine::Workbook as TabularFrame;
    pub use layout_nodegraph_compiler::ProtoNetwork as BsdfShaderIr;
    pub use qualia_core_db::container_10d::skeletal_section::SkeletalSectionPayload as Skl2Rig;

    use super::Resource;

    const MAX_10D_BYTES: usize = 128 * 1024 * 1024;

    #[derive(Clone)]
    pub enum Artifact {
        AttributedMesh(Arc<AttributedMesh>),
        SceneGraph10d(Arc<SceneGraph10d>),
        BranchGraph10d(Arc<BranchGraph10d>),
        SkeletalRig(Arc<Skl2Rig>),
        AnimationClip(Arc<AnimClip>),
        FieldLattice(Arc<FieldLattice>),
        MaterialGraph(Arc<BsdfShaderIr>),
        RadianceLattice(Arc<RadianceLattice>),
        AovBundle(Arc<AovBundle>),
        CurveGroomBundle(Arc<CurveGroomBundle>),
        ParticleSet(Arc<ParticleSet>),
        AudioMultiChannel(Arc<AudioBuffer>),
        HmcBundle(Arc<HmcWorkspaceView>),
        ComputeCartridge {
            kind: CartridgeKind,
            bytes: Arc<[u8]>,
        },
        TabularCube(Arc<TabularFrame>),
        StegoPayloadPacket(Arc<StegoBitPacket>),
    }

    #[derive(Clone)]
    pub struct AttributedMesh {
        pub surface: ImportedMesh,
        pub uv1: Vec<[f32; 2]>,
        pub vertex_colors: Vec<[f32; 4]>,
        pub skin_weights: Vec<SkinWeight>,
        pub morph_targets: Arc<[u8]>,
        /// Face-aligned mask for datum and articular surfaces.
        pub protected_faces: Vec<u8>,
    }

    impl AttributedMesh {
        fn bytes(&self) -> usize {
            let surface = &self.surface;
            let image_bytes = surface
                .texture_dependencies
                .iter()
                .fold(0usize, |size, texture| {
                    size.saturating_add(texture.bytes.len())
                        .saturating_add(texture.mime_type.len())
                });
            [
                size_of_val(surface.mesh.positions.as_slice()),
                size_of_val(surface.mesh.triangles.as_slice()),
                size_of_val(surface.normals.as_deref().unwrap_or_default()),
                size_of_val(surface.tangents.as_deref().unwrap_or_default()),
                size_of_val(surface.texture_coordinates_0.as_deref().unwrap_or_default()),
                size_of_val(surface.materials.as_slice()),
                size_of_val(surface.submeshes.as_slice()),
                size_of_val(surface.texture_dependencies.as_slice()),
                image_bytes,
                size_of_val(self.uv1.as_slice()),
                size_of_val(self.vertex_colors.as_slice()),
                size_of_val(self.skin_weights.as_slice()),
                self.morph_targets.len(),
                self.protected_faces.len(),
            ]
            .into_iter()
            .fold(0, usize::saturating_add)
        }
    }

    /// Validated ranges backed by the original shared .10d bytes.
    #[derive(Clone)]
    pub struct TenDFields {
        bytes: Arc<[u8]>,
        fields: Vec<((u16, u64), Range<usize>)>,
    }

    impl TenDFields {
        pub(crate) fn as_10d_bytes(&self) -> &[u8] {
            &self.bytes
        }

        pub fn parse(bytes: Arc<[u8]>) -> Result<Self, String> {
            if bytes.len() > MAX_10D_BYTES {
                return Err("10d field backing exceeds the 128 MiB ring budget".into());
            }
            let header = Container10dHeader::parse(&bytes)
                .map_err(|error| format!("Invalid 10d header: {error:?}"))?;
            let empty = TypedFieldRecord::default();
            let mut scratch = [empty; MANIFOLD_IDENTITY_V2_MAX_FIELDS];
            let mut records = [empty; MANIFOLD_IDENTITY_V2_MAX_FIELDS];
            let (_, count) =
                decode_container_manifold_identity(&bytes, &header, &[], &mut scratch, &mut records)
                    .map_err(|error| format!("Invalid 10d manifold identity: {error:?}"))?;
            let sections = qualia_core_db::container_10d::parse_section_table(&bytes, &header)
                .map_err(|error| format!("Invalid 10d section table: {error:?}"))?;
            let fields = records[..count]
                .iter()
                .filter_map(|record| {
                    let section = sections.iter().find(|section| {
                        u32::from(section.section_type) == record.payload_section_id
                    })?;
                    let start = section.byte_offset as usize + record.payload_offset as usize;
                    let end = start + record.payload_length as usize;
                    Some(((record.kind, record.field_id), start..end))
                })
                .collect();
            let view = Self { bytes, fields };
            if !view
                .fields(FIELD_KIND_HOLOGRAPHIC_PHASE_SPACE)
                .any(|(_, payload)| payload.starts_with(b"HOLO"))
            {
                return Err("10d field backing requires a HOLO field".into());
            }
            Ok(view)
        }

        pub fn fields(&self, kind: u16) -> impl Iterator<Item = (u64, &[u8])> + '_ {
            self.fields
                .iter()
                .filter(move |((field_kind, _), _)| *field_kind == kind)
                .map(|((_, field_id), range)| (*field_id, &self.bytes[range.clone()]))
        }

        fn bytes(&self) -> usize {
            self.bytes.len().saturating_add(size_of_val(self.fields.as_slice()))
        }
    }

    #[derive(Clone)]
    pub struct SceneGraph10d {
        fields: TenDFields,
    }

    impl SceneGraph10d {
        pub fn from_fields(fields: TenDFields) -> Result<Self, String> {
            if fields.fields(FIELD_KIND_ARCHETYPE_REF).next().is_none()
                || fields.fields(FIELD_KIND_INSTANCE_BATCH).next().is_none()
            {
                return Err("10d scene graph requires AREF and INST fields".into());
            }
            Ok(Self { fields })
        }

        pub fn fields(&self) -> &TenDFields {
            &self.fields
        }
    }

    #[derive(Clone)]
    pub struct BranchGraph10d {
        pub nodes: Vec<[f64; 3]>,
        pub edges: Vec<BranchEdge>,
    }

    #[derive(Clone)]
    pub struct BranchEdge {
        pub nodes: [u32; 2],
        pub radius_m: f64,
        pub allometric_exponent: f64,
        pub water_potential_pa: f64,
        pub hydraulic_conductance: f64,
        pub metabolite_concentration: f64,
        pub defense_signal: f64,
    }

    #[derive(Clone)]
    pub struct AnimClip {
        pub duration_seconds: f64,
        pub looping: bool,
        pub tracks: Vec<Track>,
        pub motor_keys: Vec<Key>,
        pub morph_keys: Vec<MorphKey>,
    }

    #[derive(Clone)]
    pub struct MorphKey {
        pub time_seconds: f64,
        pub target_id: u64,
        pub weight: f32,
    }

    #[derive(Clone)]
    pub enum FieldLattice {
        TenD(TenDFields),
        DenseF32 {
            axes: Vec<u32>,
            samples: Vec<f32>,
        },
        M64(Arc<[u8]>),
        Emf(Arc<[u8]>),
    }

    #[derive(Clone)]
    pub struct RadianceLattice {
        pub width: u32,
        pub height: u32,
        pub channels: u8,
        pub primaries_iri: String,
        pub transfer_iri: String,
        pub samples: LatticeSamples,
    }

    #[derive(Clone)]
    pub enum LatticeSamples {
        U8(Vec<u8>),
        U16(Vec<u16>),
        F16Bits(Vec<u16>),
        F32(Vec<f32>),
    }

    impl RadianceLattice {
        fn bytes(&self) -> usize {
            let sample_bytes = match &self.samples {
                LatticeSamples::U8(samples) => samples.len(),
                LatticeSamples::U16(samples) | LatticeSamples::F16Bits(samples) => {
                    size_of_val(samples.as_slice())
                }
                LatticeSamples::F32(samples) => size_of_val(samples.as_slice()),
            };
            sample_bytes
                .saturating_add(self.primaries_iri.len())
                .saturating_add(self.transfer_iri.len())
        }
    }

    #[derive(Clone)]
    pub struct AovBundle {
        pub planes: BTreeMap<String, AovPlane>,
    }

    #[derive(Clone)]
    pub enum AovPlane {
        Planar(Arc<RadianceLattice>),
        /// Per-pixel offsets into a deep sample stream, including its end offset.
        Deep {
            sample_offsets: Vec<u32>,
            samples: Arc<RadianceLattice>,
        },
    }

    #[derive(Clone)]
    pub struct CurveGroomBundle {
        pub strands: Vec<CurveStrand>,
    }

    #[derive(Clone)]
    pub struct CurveStrand {
        pub root_uv: Option<[f32; 2]>,
        pub positions: Vec<[f32; 3]>,
    }

    #[derive(Clone)]
    pub struct ParticleSet {
        pub positions: Vec<[f32; 3]>,
        pub velocities: Vec<[f32; 3]>,
        pub mass_kg: Vec<f32>,
        pub radii_m: Vec<f32>,
    }

    #[derive(Clone)]
    pub enum HmcWorkspaceView {
        Staged(Vec<Resource>),
        Sealed(Arc<[u8]>),
    }

    impl HmcWorkspaceView {
        pub fn reader(&self) -> Option<Result<BundleReader<'_>, BundleError>> {
            match self {
                Self::Staged(_) => None,
                Self::Sealed(bytes) => Some(BundleReader::parse(bytes)),
            }
        }
    }

    #[derive(Clone, Copy)]
    pub enum CartridgeKind {
        P64,
        Np64,
    }

    #[derive(Clone)]
    pub struct StegoBitPacket {
        pub bytes: Arc<[u8]>,
        pub bit_len: usize,
    }

    struct CountBytes {
        bytes: usize,
        limit: usize,
    }

    impl io::Write for CountBytes {
        fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
            self.bytes = self
                .bytes
                .checked_add(bytes.len())
                .filter(|&size| size <= self.limit)
                .ok_or_else(|| io::Error::other("Artifact exceeds byte budget"))?;
            Ok(bytes.len())
        }

        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    impl Artifact {
        pub fn kind(&self) -> &'static str {
            match self {
                Self::AttributedMesh(_) => "attributed_mesh",
                Self::SceneGraph10d(_) => "scene_graph_10d",
                Self::BranchGraph10d(_) => "branch_graph_10d",
                Self::SkeletalRig(_) => "skeletal_rig",
                Self::AnimationClip(_) => "animation_clip",
                Self::FieldLattice(_) => "field_lattice",
                Self::MaterialGraph(_) => "material_graph",
                Self::RadianceLattice(_) => "radiance_lattice",
                Self::AovBundle(_) => "aov_bundle",
                Self::CurveGroomBundle(_) => "curve_groom_bundle",
                Self::ParticleSet(_) => "particle_set",
                Self::AudioMultiChannel(_) => "audio_multichannel",
                Self::HmcBundle(_) => "hmc_bundle",
                Self::ComputeCartridge { .. } => "compute_cartridge",
                Self::TabularCube(_) => "tabular_cube",
                Self::StegoPayloadPacket(_) => "stego_payload_packet",
            }
        }

        pub(crate) fn bytes(&self, limit: usize) -> Result<usize, String> {
            let mut encoded = CountBytes { bytes: 0, limit };
            let bytes = match self {
                Self::AttributedMesh(mesh) => mesh.bytes(),
                Self::SceneGraph10d(scene) => scene.fields.bytes(),
                Self::BranchGraph10d(graph) => size_of_val(graph.nodes.as_slice())
                    .saturating_add(size_of_val(graph.edges.as_slice())),
                Self::SkeletalRig(rig) => [
                    size_of_val(rig.joints.as_slice()), size_of_val(rig.loop_closures.as_slice()),
                    size_of_val(rig.landmarks.as_slice()), size_of_val(rig.actuation_pathways.as_slice()),
                    size_of_val(rig.ssm_headers.as_slice()), size_of_val(rig.ssm_modes.as_slice()),
                ].into_iter().fold(0, usize::saturating_add),
                Self::AnimationClip(clip) => size_of_val(clip.tracks.as_slice())
                    .saturating_add(size_of_val(clip.motor_keys.as_slice()))
                    .saturating_add(size_of_val(clip.morph_keys.as_slice())),
                Self::FieldLattice(lattice) => match lattice.as_ref() {
                    FieldLattice::TenD(fields) => fields.bytes(),
                    FieldLattice::DenseF32 { axes, samples } => size_of_val(axes.as_slice())
                        .saturating_add(size_of_val(samples.as_slice())),
                    FieldLattice::M64(bytes) | FieldLattice::Emf(bytes) => bytes.len(),
                },
                Self::MaterialGraph(graph) => {
                    ciborium::into_writer(graph.as_ref(), &mut encoded).map_err(|e| e.to_string())?;
                    encoded.bytes
                }
                Self::RadianceLattice(lattice) => lattice.bytes(),
                Self::AovBundle(bundle) => bundle.planes.iter().fold(0usize, |size, (iri, plane)| {
                    let plane_bytes = match plane {
                        AovPlane::Planar(lattice) => lattice.bytes(),
                        AovPlane::Deep { sample_offsets, samples } =>
                            size_of_val(sample_offsets.as_slice()).saturating_add(samples.bytes()),
                    };
                    size.saturating_add(iri.len()).saturating_add(plane_bytes)
                }),
                Self::CurveGroomBundle(bundle) => bundle.strands.iter().fold(
                    size_of_val(bundle.strands.as_slice()),
                    |size, strand| size.saturating_add(size_of_val(strand.positions.as_slice())),
                ),
                Self::ParticleSet(particles) => [
                    size_of_val(particles.positions.as_slice()), size_of_val(particles.velocities.as_slice()),
                    size_of_val(particles.mass_kg.as_slice()), size_of_val(particles.radii_m.as_slice()),
                ].into_iter().fold(0, usize::saturating_add),
                Self::AudioMultiChannel(audio) => audio.channels.iter().fold(
                    size_of_val(audio.channels.as_slice()),
                    |size, channel| size.saturating_add(size_of_val(channel.as_slice())),
                ),
                Self::HmcBundle(bundle) => match bundle.as_ref() {
                    HmcWorkspaceView::Staged(resources) => resources.iter().fold(
                        size_of_val(resources.as_slice()),
                        |size, resource| size.saturating_add(resource.key.len())
                            .saturating_add(resource.kind.len()).saturating_add(resource.bytes.len()),
                    ),
                    HmcWorkspaceView::Sealed(bytes) => bytes.len(),
                },
                Self::ComputeCartridge { bytes, .. } => bytes.len(),
                Self::TabularCube(frame) => {
                    ciborium::into_writer(frame.as_ref(), &mut encoded).map_err(|e| e.to_string())?;
                    encoded.bytes
                }
                Self::StegoPayloadPacket(packet) => {
                    if packet.bit_len.div_ceil(8) != packet.bytes.len() {
                        return Err("Steganographic packet bit length does not match its bytes".into());
                    }
                    packet.bytes.len()
                }
            };
            Ok(bytes)
        }
    }
}

pub use artifact::Artifact as TypedArtifact;
pub use artifact::{
    AnimClip, AovPlane, AttributedMesh, AudioBuffer, BranchEdge, BranchGraph10d,
    CartridgeKind, CurveGroomBundle, CurveStrand, FieldLattice, HmcWorkspaceView, LatticeSamples,
    ParticleSet, RadianceLattice, SceneGraph10d, TenDFields,
};
