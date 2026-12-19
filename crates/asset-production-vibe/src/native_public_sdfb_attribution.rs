//! Public creation-anchor marking for SDFB assets (fixed synthetic fixture and caller meshes).
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

use std::collections::BTreeMap;

use provenance_stego_physical::{decode_anchor, encode_anchor, CreationTreeAnchor, CODEWORD_BYTES};
use qualia_core_db::bundle::semantic_model::SemanticModelBuilder;
use qualia_core_db::container_10d::integrity::check_whole_file_crc32c;
use qualia_core_db::container_10d::sdf_brick_section::{
    encode_sdfb_into, encode_sdfb_with_openvdb_active_masks_into, read_container_sdfb,
    read_container_sdfb_with_iris, sdfb_encoded_len, sdfb_openvdb_encoded_len, seal_10d_with_sdfb,
    OpenVdbActiveMask, SdfBrickGrid, SdfBrickKey, SdfBrickRecord, SdfSampleEncoding,
    SDFB_OCCUPANCY_BYTES, SDFB_SAMPLES,
};
use qualia_core_db::container_10d::{
    replace_known_section_bytes_preserving_layout, OpaquePreservationBudget, SectionType,
    MAX_SECTION_COUNT,
};
use qualia_core_db::q_hash;
use qualia_core_db::render::compile_10d::{
    compile_mesh_to_10d, upgrade_legacy_10d_to_holographic_v2,
};
use qualia_core_db::specialized_libs::computational_geometry::authoring::uv_sphere;
use sha2::{Digest, Sha256};

use crate::hmc_pack_and_diff::encoded_resource;
use crate::qualia_symbolic_and_network_ops::ReceiptGraph;
use crate::{fields, integer, list, record, required, text, Args, AssetHost, Value};

const REGISTERED_PROFILE: &str = "public_synthetic_sphere_sdfb_rs_v1";
const CALLER_REGISTERED_PROFILE: &str = "caller_sdfb_rs_v1";
const ROOT: &str = "urn:qualia:synthetic-sphere:public-attribution-fixture:v1";
const MARKED_ROOT: &str = "urn:qualia:synthetic-sphere:public-attribution:rs64-32:v1:";
const CALLER_MARKED_ROOT: &str = "urn:qualia:caller-sdfb-attribution:rs64-32:v1:";
const WALL: &str = "urn:qualia:synthetic-sphere:surface:v1";
const LUMEN: &str = "urn:qualia:synthetic-sphere:interior:v1";
const ATTR: &str = "https://qualiadb.org/ontology/provenance#";
const RDF_TYPE: &str = "http://www.w3.org/1999/02/22-rdf-syntax-ns#type";
const BRICKS: usize = 4;
const SIDE: usize = BRICKS * 8;
const SPACING_M: f32 = 1.0 / 1024.0;
const QUANTUM_M: f32 = 1.0 / 1_048_576.0;
const RADIUS_M: f32 = 12.0 * SPACING_M;
const ORIGIN_M: f32 = -15.5 * SPACING_M;
const SLOT_COUNT: usize = CODEWORD_BYTES * 8;
const CARRIER_S1: u8 = 1;
const ASSET_LIMIT: usize = 256 * 1024;
const CALLER_ASSET_LIMIT: usize = 128 * 1024 * 1024;

#[derive(Clone, Copy, PartialEq, Eq)]
struct Sample {
    brick: usize,
    within: usize,
}

struct Fixture {
    grid: SdfBrickGrid,
    records: Vec<SdfBrickRecord>,
    slots: Vec<Sample>,
}

struct Recovery {
    anchor: CreationTreeAnchor,
    changed_samples: usize,
    erased_symbols: usize,
    zero_surface_cells: usize,
}

impl AssetHost<'_> {
    pub(crate) fn embed_digital_mesh_stego(&mut self, args: &Args) -> Result<Value, String> {
        let mode = text(required(args, "mode")?)?;
        match mode {
            "prepare_public_sdfb_fixture" => fields(args, &["mode"])?,
            "embed_public_sdfb_anchor" => fields(args, &[
                "mode", "asset", "creation_graph", "anchor", "trusted_anchor_sha256",
            ])?,
            "verify_public_sdfb_anchor" => fields(args, &[
                "mode", "asset", "creation_graph", "anchor", "trusted_anchor_sha256", "watermarked_asset",
            ])?,
            "embed_caller_sdfb_anchor" => {
                fields(args, &[
                    "mode",
                    "asset",
                    "creation_graph",
                    "root_iri",
                    "anchor",
                    "trusted_anchor_sha256",
                    "protected_brick_indices",
                ])?;
                return self.caller_sdfb_attribution(false, args);
            }
            "verify_caller_sdfb_anchor" => {
                fields(args, &[
                    "mode",
                    "asset",
                    "creation_graph",
                    "root_iri",
                    "anchor",
                    "trusted_anchor_sha256",
                    "watermarked_asset",
                    "protected_brick_indices",
                ])?;
                return self.caller_sdfb_attribution(true, args);
            }
            _ => return Err("Select prepare_public_sdfb_fixture, embed_public_sdfb_anchor, verify_public_sdfb_anchor, embed_caller_sdfb_anchor or verify_caller_sdfb_anchor".into()),
        }
        self.charge(12_000_000, 4 * ASSET_LIMIT)?;
        let fixture = Fixture::new()?;
        let limit = self.limits.resource_bytes.min(ASSET_LIMIT);
        let (baseline, baseline_field) = fixture.seal(&fixture.records, ROOT, limit)?;
        if mode == "prepare_public_sdfb_fixture" {
            let mut creation_graph =
                ReceiptGraph::new("urn:qualia:synthetic-sphere:creation-graph:v1");
            creation_graph.fact(
                ROOT,
                RDF_TYPE,
                &format!("{ATTR}PublicSyntheticAttributionFixture"),
            )?;
            creation_graph.fact(ROOT, &format!("{ATTR}carrierProfile"), &profile_iri())?;
            let graph = creation_graph.seal(self.limits.resource_bytes)?;
            let asset = self.admit_encoded("10d", baseline)?;
            let field = self.admit_encoded("sdfb", baseline_field)?;
            let creation_graph = self.admit_encoded("q42", graph)?;
            return Ok(Value::Record(Args::from([
                ("asset".into(), asset),
                ("field".into(), field),
                ("creation_graph".into(), creation_graph),
                ("root_iri".into(), Value::String(ROOT.into())),
            ])));
        }
        let source = required(args, "asset")?;
        let original = encoded_resource(self, source)?;
        if original.kind != "10d" || original.bytes != baseline {
            return Err(
                "SDFB attribution accepts the exact generated public synthetic sphere fixture"
                    .into(),
            );
        }
        let detached = required(args, "anchor")?;
        let lineage = self.decode_stego_and_verify_lineage(&Args::from([
            (
                "mode".into(),
                Value::String("verify_detached_creation_anchor".into()),
            ),
            ("asset".into(), source.clone()),
            (
                "creation_graph".into(),
                required(args, "creation_graph")?.clone(),
            ),
            ("root_iri".into(), Value::String(ROOT.into())),
            ("anchor".into(), detached.clone()),
            (
                "trusted_anchor_sha256".into(),
                required(args, "trusted_anchor_sha256")?.clone(),
            ),
        ]))?;
        let lineage_receipt = required(record(&lineage)?, "receipt")?.clone();
        let pin: [u8; 32] = Sha256::digest(&encoded_resource(self, detached)?.bytes).into();
        let mut marker_digest = [0; 16];
        marker_digest.copy_from_slice(&pin[..16]);
        let anchor = CreationTreeAnchor {
            carrier: CARRIER_S1,
            digest_128: marker_digest,
            bom_slot: 0,
            governance_flags: 0,
        };
        let marker_hex = hex(&marker_digest);
        let marked_root = format!("{MARKED_ROOT}{marker_hex}");
        let (candidate, encoded_field) = if mode == "embed_public_sdfb_anchor" {
            let packet =
                encode_anchor(anchor).map_err(|error| format!("Native RS encode: {error:?}"))?;
            let marked = fixture.mark(&packet);
            let (asset, field) = fixture.seal(&marked, &marked_root, limit)?;
            (asset, Some(field))
        } else {
            let handle = required(args, "watermarked_asset")?;
            let resource = encoded_resource(self, handle)?;
            if resource.kind != "10d" || resource.bytes.len() > limit {
                return Err(
                    "Public attribution recovery requires a bounded sealed synthetic SDFB asset"
                        .into(),
                );
            }
            (resource.bytes.clone(), None)
        };
        let recovery = fixture.recover(&candidate, &marked_root, limit)?;
        if recovery.anchor != anchor {
            return Err(
                "The recovered S1 anchor differs from the verified public detached anchor".into(),
            );
        }
        let receipt = attribution_receipt(
            &baseline,
            &candidate,
            &pin,
            &marker_hex,
            &marked_root,
            self.limits.resource_bytes,
        )?;
        let mut output = Args::from([
            ("verified".into(), Value::Bool(true)),
            ("receipt".into(), self.admit_encoded("q42", receipt)?),
            ("lineage_receipt".into(), lineage_receipt),
            ("marker_digest_128".into(), Value::String(marker_hex)),
            ("carrier".into(), Value::String(REGISTERED_PROFILE.into())),
            (
                "changed_samples".into(),
                Value::U64(recovery.changed_samples as u64),
            ),
            (
                "erased_symbols".into(),
                Value::U64(recovery.erased_symbols as u64),
            ),
            (
                "verified_zero_surface_cells".into(),
                Value::U64(recovery.zero_surface_cells as u64),
            ),
            ("max_delta_m".into(), Value::F64(f64::from(QUANTUM_M))),
        ]);
        if let Some(field) = encoded_field {
            let mut marked_asset = self.admit_encoded("10d", candidate)?;
            crate::propagate_textures(source, &mut marked_asset);
            output.insert("asset".into(), marked_asset);
            output.insert("field".into(), self.admit_encoded("sdfb", field)?);
        }
        Ok(Value::Record(output))
    }
}

impl Fixture {
    fn new() -> Result<Self, String> {
        let grid = SdfBrickGrid {
            origin_m: [ORIGIN_M; 3],
            voxel_spacing_m: [SPACING_M; 3],
            base_bricks: [BRICKS as u32; 3],
            encoding: SdfSampleEncoding::ScaledI16,
            meters_per_i16: QUANTUM_M,
        };
        let mut records = Vec::with_capacity(BRICKS.pow(3));
        let mut eligible = Vec::new();
        for x in 0..BRICKS {
            for y in 0..BRICKS {
                for z in 0..BRICKS {
                    let mut record = SdfBrickRecord {
                        key: SdfBrickKey {
                            refinement_level: 0,
                            coordinate: [x as u32, y as u32, z as u32],
                        },
                        wall_semantic_id: q_hash(WALL),
                        lumen_semantic_id: q_hash(LUMEN),
                        samples: [0; SDFB_SAMPLES],
                        occupancy: [0; SDFB_OCCUPANCY_BYTES],
                    };
                    for within in 0..SDFB_SAMPLES {
                        let coordinates = [
                            8 * x + within % 8,
                            8 * y + within / 8 % 8,
                            8 * z + within / 64,
                        ];
                        let sample = baseline_sample(coordinates);
                        record.samples[within] = sample as u16;
                        if sample < 0 {
                            record.occupancy[within / 8] |= 1 << (within % 8);
                        }
                        if exterior_sample_is_clear(coordinates, sample) {
                            eligible.push(Sample {
                                brick: records.len(),
                                within,
                            });
                        }
                    }
                    records.push(record);
                }
            }
        }
        if eligible.len() < SLOT_COUNT {
            return Err(
                "Synthetic fixture does not contain enough exterior attribution samples".into(),
            );
        }
        let slots = (0..SLOT_COUNT)
            .map(|i| eligible[i * eligible.len() / SLOT_COUNT])
            .collect();
        Ok(Self {
            grid,
            records,
            slots,
        })
    }

    fn mark(&self, packet: &[u8; CODEWORD_BYTES]) -> Vec<SdfBrickRecord> {
        let mut modified = self.records.clone();
        for (offset, &position) in self.slots.iter().enumerate() {
            let slot = &mut modified[position.brick].samples[position.within];
            let delta = if packet[offset / 8] & (1 << (offset % 8)) != 0 {
                1
            } else {
                -1
            };
            *slot = (*slot as i16 + delta) as u16;
        }
        modified
    }

    fn seal(
        &self,
        records: &[SdfBrickRecord],
        root: &str,
        limit: usize,
    ) -> Result<(Vec<u8>, Vec<u8>), String> {
        let bytes = sdfb_encoded_len(records.len()).map_err(|error| error.to_string())?;
        if bytes > limit {
            return Err("Synthetic SDFB fixture exceeds the retained resource budget".into());
        }
        let mut field = vec![0; bytes];
        encode_sdfb_into(self.grid, records, &mut field).map_err(|error| error.to_string())?;
        let sphere =
            uv_sphere(RADIUS_M, 12, 24).map_err(|error| format!("Synthetic sphere: {error:?}"))?;
        let mesh = compile_mesh_to_10d(&sphere)
            .map_err(|error| format!("Synthetic sphere .10d: {error:?}"))?;
        let base = upgrade_legacy_10d_to_holographic_v2(
            &mesh,
            root,
            1,
            [0.0, 3.0, 2.0, 0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 0.5],
        )
        .map_err(|error| format!("Synthetic sphere HOLO: {error:?}"))?;
        let asset = seal_10d_with_sdfb(&base, &field, WALL, LUMEN)?;
        if asset.len() > limit {
            return Err("Synthetic sphere exceeds the retained .10d resource budget".into());
        }
        let (_, meta) = SemanticModelBuilder::new(limit)
            .merge_10d(&asset)
            .map_err(|error| error.to_string())?;
        if !meta
            .is_some_and(|identity| identity.root_entity_iri == root && identity.stratum_mask != 0)
        {
            return Err("Synthetic sphere lost its addressed HOLO/MSTR root".into());
        }
        Ok((asset, field))
    }

    fn recover(&self, asset: &[u8], marked_root: &str, limit: usize) -> Result<Recovery, String> {
        let view = read_container_sdfb(asset)?
            .ok_or("Synthetic asset has no locally addressed SDFB field")?;
        if view.grid() != self.grid
            || view.has_openvdb_active_masks()
            || view.bricks().len() != self.records.len()
        {
            return Err("Recovery requires the native fixed-grid SDFB synthetic fixture".into());
        }
        let mut marked = self.records.clone();
        let mut packet = [Some(0); CODEWORD_BYTES];
        let mut carrier = 0;
        let mut changed_samples = 0;
        for (brick, (baseline, output)) in self.records.iter().zip(&mut marked).enumerate() {
            let input = view
                .brick(baseline.key)
                .ok_or("Synthetic attribution lost a fixture brick")?;
            if input.wall_semantic_id() != baseline.wall_semantic_id
                || input.lumen_semantic_id() != baseline.lumen_semantic_id
            {
                return Err("Synthetic attribution changed a protected semantic binding".into());
            }
            for within in 0..SDFB_SAMPLES {
                let occupied = baseline.occupancy[within / 8] & (1 << (within % 8)) != 0;
                if input.occupied(within) != Some(occupied) {
                    return Err("Synthetic attribution changed a protected occupancy bit".into());
                }
                let sample = input
                    .distance_m(within)
                    .ok_or("Synthetic attribution is missing a distance sample")?;
                let code = (sample / QUANTUM_M) as i16;
                if f32::from(code) * QUANTUM_M != sample {
                    return Err(
                        "Synthetic attribution requires the canonical signed-distance quantizer"
                            .into(),
                    );
                }
                let reference = baseline.samples[within] as i16;
                let delta = i32::from(code) - i32::from(reference);
                if self.slots.get(carrier) != Some(&Sample { brick, within }) {
                    if delta != 0 {
                        return Err("Synthetic attribution changed a protected SDF sample".into());
                    }
                    continue;
                }
                let symbol = &mut packet[carrier / 8];
                match delta {
                    1 => { if let Some(value) = symbol { *value |= 1 << (carrier % 8); } }
                    -1 => {},
                    0 => *symbol = None,
                    _ => return Err("Synthetic attribution exceeds the declared one-quantum sample displacement".into()),
                }
                if delta != 0 {
                    changed_samples += 1;
                }
                output.samples[within] = code as u16;
                carrier += 1;
            }
        }
        if carrier != SLOT_COUNT {
            return Err(
                "Synthetic attribution did not traverse its declared carrier layout".into(),
            );
        }
        let zero_surface_cells = verify_zero_surface_cells(&self.records, &marked)?;
        let (canonical, _) = self.seal(&marked, marked_root, limit)?;
        if canonical != asset {
            return Err(
                "Synthetic attribution changed protected container sections or public disclosure"
                    .into(),
            );
        }
        let anchor =
            decode_anchor(&packet).map_err(|error| format!("Native RS recovery: {error:?}"))?;
        Ok(Recovery {
            anchor,
            changed_samples,
            erased_symbols: packet.iter().filter(|symbol| symbol.is_none()).count(),
            zero_surface_cells,
        })
    }
}

fn verify_zero_surface_cells(
    pristine: &[SdfBrickRecord],
    marked: &[SdfBrickRecord],
) -> Result<usize, String> {
    let sample = |set: &[SdfBrickRecord], x: usize, y: usize, z: usize| {
        let brick = (x / 8 * BRICKS + y / 8) * BRICKS + z / 8;
        set[brick].samples[x % 8 + 8 * (y % 8 + 8 * (z % 8))] as i16
    };
    let mut verified = 0;
    for x in 0..SIDE - 1 {
        for y in 0..SIDE - 1 {
            for z in 0..SIDE - 1 {
                let baseline = std::array::from_fn::<_, 8, _>(|i| {
                    sample(pristine, x + (i & 1), y + ((i >> 1) & 1), z + (i >> 2))
                });
                let output = std::array::from_fn::<_, 8, _>(|i| {
                    sample(marked, x + (i & 1), y + ((i >> 1) & 1), z + (i >> 2))
                });
                let crosses_zero =
                    |cell: [i16; 8]| cell.iter().any(|&v| v <= 0) && cell.iter().any(|&v| v >= 0);
                if crosses_zero(baseline) || crosses_zero(output) {
                    if baseline != output {
                        return Err("Public attribution changed a zero-surface cell corner".into());
                    }
                    verified += 1;
                }
            }
        }
    }
    if verified == 0 {
        return Err("Synthetic attribution validation found no zero-surface cells".into());
    }
    Ok(verified)
}

fn baseline_sample(coordinates: [usize; 3]) -> i16 {
    let point = coordinates.map(|index| f64::from(ORIGIN_M) + index as f64 * f64::from(SPACING_M));
    let radial = point.iter().map(|x| x * x).sum::<f64>().sqrt();
    ((radial - f64::from(RADIUS_M)) / f64::from(QUANTUM_M)).round() as i16
}

fn exterior_sample_is_clear(p: [usize; 3], sample: i16) -> bool {
    let delta = f32::from(sample) * QUANTUM_M;
    if !(1.5 * SPACING_M..=3.0 * SPACING_M).contains(&delta)
        || p.iter().any(|&index| index == 0 || index + 1 == SIDE)
    {
        return false;
    }
    // Every incident trilinear cell stays strictly positive even if all of its
    // vertices that belong to the public marker move down by one quantum.
    for x in p[0] - 1..=p[0] + 1 {
        for y in p[1] - 1..=p[1] + 1 {
            for z in p[2] - 1..=p[2] + 1 {
                if baseline_sample([x, y, z]) <= 1 {
                    return false;
                }
            }
        }
    }
    true
}

fn attribution_receipt(
    pristine: &[u8],
    marked: &[u8],
    pin: &[u8; 32],
    digest: &str,
    marked_root: &str,
    limit: usize,
) -> Result<Vec<u8>, String> {
    let pristine_iri = format!("urn:sha256:{:x}", Sha256::digest(pristine));
    let marked_iri = format!("urn:sha256:{:x}", Sha256::digest(marked));
    let anchor_iri = format!("urn:sha256:{}", hex(pin));
    let digest_iri = format!("urn:qualia:disclosed-anchor-digest-128:{digest}");
    let mut graph = ReceiptGraph::new("urn:qualia:public-sdfb-attribution:receipt:v1");
    graph.fact(
        marked_root,
        RDF_TYPE,
        &format!("{ATTR}PublicCreatorAttribution"),
    )?;
    graph.fact(
        marked_root,
        &format!("{ATTR}carrierProfile"),
        &profile_iri(),
    )?;
    graph.fact(marked_root, &format!("{ATTR}assetDigest"), &marked_iri)?;
    graph.fact(
        marked_root,
        &format!("{ATTR}syntheticFixtureDigest"),
        &pristine_iri,
    )?;
    graph.fact(
        marked_root,
        &format!("{ATTR}publicDetachedAnchor"),
        &anchor_iri,
    )?;
    graph.fact(marked_root, &format!("{ATTR}markerDigest"), &digest_iri)?;
    graph.fact(
        marked_root,
        &format!("{ATTR}preservesProtectedData"),
        &format!("{ATTR}ByteExactZeroCellSamplesAndOccupancy"),
    )?;
    graph.seal(limit)
}

fn profile_iri() -> String {
    format!("urn:qualia:attribution-profile:{REGISTERED_PROFILE}")
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

type BrickMap = BTreeMap<(u8, [u32; 3]), usize>;

struct CallerRecovery {
    anchor: CreationTreeAnchor,
    changed_samples: usize,
    erased_symbols: usize,
    zero_surface_cells: usize,
}

impl AssetHost<'_> {
    fn caller_sdfb_attribution(&mut self, verifying: bool, args: &Args) -> Result<Value, String> {
        let source = required(args, "asset")?;
        let creation_graph = required(args, "creation_graph")?;
        let root_iri = text(required(args, "root_iri")?)?.to_owned();
        let detached = required(args, "anchor")?;
        let trusted_sha = required(args, "trusted_anchor_sha256")?;
        let limit = self.limits.resource_bytes.min(CALLER_ASSET_LIMIT);

        let original_bytes = {
            let resource = encoded_resource(self, source)?;
            if resource.kind != "10d" || resource.bytes.is_empty() || resource.bytes.len() > limit {
                return Err(
                    "Caller SDFB attribution requires a bounded nonempty .10d asset".into(),
                );
            }
            resource.bytes.clone()
        };
        let watermarked_bytes = if verifying {
            let handle = required(args, "watermarked_asset")?;
            let resource = encoded_resource(self, handle)?;
            if resource.kind != "10d" || resource.bytes.is_empty() || resource.bytes.len() > limit {
                return Err(
                    "Caller SDFB recovery requires a bounded nonempty watermarked .10d asset"
                        .into(),
                );
            }
            Some(resource.bytes.clone())
        } else {
            None
        };

        let total_payload =
            original_bytes.len().saturating_add(watermarked_bytes.as_ref().map_or(0, Vec::len));
        self.charge(
            total_payload.saturating_mul(16).saturating_add(1_000_000),
            total_payload.saturating_add(256 * 1024),
        )?;

        let lineage = self.decode_stego_and_verify_lineage(&Args::from([
            (
                "mode".into(),
                Value::String("verify_detached_creation_anchor".into()),
            ),
            ("asset".into(), source.clone()),
            ("creation_graph".into(), creation_graph.clone()),
            ("root_iri".into(), Value::String(root_iri.clone())),
            ("anchor".into(), detached.clone()),
            ("trusted_anchor_sha256".into(), trusted_sha.clone()),
        ]))?;
        let lineage_receipt = required(record(&lineage)?, "receipt")?.clone();

        let pin: [u8; 32] = Sha256::digest(&encoded_resource(self, detached)?.bytes).into();
        let mut marker_digest = [0u8; 16];
        marker_digest.copy_from_slice(&pin[..16]);
        let expected_anchor = CreationTreeAnchor {
            carrier: CARRIER_S1,
            digest_128: marker_digest,
            bom_slot: 0,
            governance_flags: 0,
        };
        let marker_hex = hex(&marker_digest);
        let marked_root = format!("{CALLER_MARKED_ROOT}{marker_hex}");

        check_whole_file_crc32c(&original_bytes)
            .map_err(|error| format!("Caller .10d integrity check failed: {error}"))?;
        SemanticModelBuilder::new(limit)
            .merge_10d(&original_bytes)
            .map_err(|error| format!("Caller .10d semantic validation failed: {error}"))?;
        let (orig_view, _) = read_container_sdfb_with_iris(&original_bytes)?
            .ok_or("Caller .10d asset does not contain an SDFB section")?;
        let grid = orig_view.grid();
        if grid.encoding != SdfSampleEncoding::ScaledI16 {
            return Err("Caller SDFB attribution requires ScaledI16 distance encoding".into());
        }
        let (orig_records, orig_masks) = extract_sdfb_records(orig_view)?;
        let (protected_bricks, protected_count) =
            parse_protected_bricks(args, orig_records.len())?;
        let brick_map = build_brick_map(&orig_records);
        let eligible = collect_eligible_exterior_slots(&orig_records, &brick_map, &protected_bricks);
        if eligible.len() < SLOT_COUNT {
            return Err(format!(
                "Caller SDFB asset has only {} eligible exterior attribution samples; {} required",
                eligible.len(),
                SLOT_COUNT
            ));
        }
        let slots: Vec<Sample> = (0..SLOT_COUNT)
            .map(|i| eligible[i * eligible.len() / SLOT_COUNT])
            .collect();

        let (candidate, encoded_field) = if let Some(watermarked) = watermarked_bytes {
            (watermarked, None)
        } else {
            let packet = encode_anchor(expected_anchor)
                .map_err(|error| format!("Native RS encode: {error:?}"))?;
            let marked = mark_caller_records(&orig_records, &slots, &packet);
            let field = encode_caller_sdfb(grid, &marked, orig_masks.as_deref())?;
            let sealed = replace_sdfb_section(&original_bytes, &field, limit)?;
            (sealed, Some(field))
        };

        let recovery = recover_caller_sdfb(
            &original_bytes,
            &candidate,
            grid,
            &orig_records,
            orig_masks.as_deref(),
            &brick_map,
            &protected_bricks,
            &slots,
            limit,
        )?;
        if recovery.anchor != expected_anchor {
            return Err(
                "The recovered S1 anchor differs from the verified caller detached anchor".into(),
            );
        }

        let receipt = caller_attribution_receipt(
            &original_bytes,
            &candidate,
            &pin,
            &marker_hex,
            &root_iri,
            &marked_root,
            recovery.anchor.shard_id(),
            self.limits.resource_bytes,
        )?;
        let mut output = Args::from([
            ("verified".into(), Value::Bool(true)),
            ("receipt".into(), self.admit_encoded("q42", receipt)?),
            ("lineage_receipt".into(), lineage_receipt),
            ("marker_digest_128".into(), Value::String(marker_hex)),
            (
                "shard_id".into(),
                Value::U64(u64::from(recovery.anchor.shard_id())),
            ),
            (
                "carrier".into(),
                Value::String(CALLER_REGISTERED_PROFILE.into()),
            ),
            (
                "changed_samples".into(),
                Value::U64(recovery.changed_samples as u64),
            ),
            (
                "erased_symbols".into(),
                Value::U64(recovery.erased_symbols as u64),
            ),
            (
                "verified_zero_surface_cells".into(),
                Value::U64(recovery.zero_surface_cells as u64),
            ),
            (
                "protected_bricks".into(),
                Value::U64(protected_count as u64),
            ),
            ("max_protected_deviation_m".into(), Value::F64(0.0)),
            (
                "max_delta_m".into(),
                Value::F64(f64::from(grid.meters_per_i16)),
            ),
            ("eligible_slots".into(), Value::U64(eligible.len() as u64)),
        ]);
        if let Some(field) = encoded_field {
            let mut marked_asset = self.admit_encoded("10d", candidate)?;
            crate::propagate_textures(source, &mut marked_asset);
            output.insert("asset".into(), marked_asset);
            output.insert("field".into(), self.admit_encoded("sdfb", field)?);
        }
        Ok(Value::Record(output))
    }
}

fn decode_i16_sample(sample: f32, quantum: f32) -> Result<i16, String> {
    if !sample.is_finite() || !quantum.is_finite() || quantum <= 0.0 {
        return Err(
            "Caller SDFB attribution requires a finite positive signed-distance quantum".into(),
        );
    }
    let scaled = (sample / quantum).round();
    if !scaled.is_finite() || scaled < f32::from(i16::MIN) || scaled > f32::from(i16::MAX) {
        return Err("Caller SDFB sample exceeds i16 quantizer range".into());
    }
    let code = scaled as i16;
    if f32::from(code) * quantum != sample {
        return Err("Caller SDFB attribution requires the canonical signed-distance quantizer".into());
    }
    Ok(code)
}

fn extract_sdfb_records(
    view: qualia_core_db::container_10d::sdf_brick_section::SdfBrickView<'_>,
) -> Result<(Vec<SdfBrickRecord>, Option<Vec<OpenVdbActiveMask>>), String> {
    let grid = view.grid();
    let has_masks = view.has_openvdb_active_masks();
    let mut records = Vec::with_capacity(view.bricks().len());
    let mut masks = has_masks.then(|| Vec::with_capacity(view.bricks().len()));
    for brick in view.bricks() {
        let mut samples = [0u16; SDFB_SAMPLES];
        let mut occupancy = [0u8; SDFB_OCCUPANCY_BYTES];
        for within in 0..SDFB_SAMPLES {
            let distance = brick
                .distance_m(within)
                .ok_or("Caller SDFB brick is missing a distance sample")?;
            let code = decode_i16_sample(distance, grid.meters_per_i16)?;
            samples[within] = code as u16;
            let occupied = brick
                .occupied(within)
                .ok_or("Caller SDFB brick is missing an occupancy bit")?;
            if occupied {
                occupancy[within / 8] |= 1 << (within % 8);
            }
        }
        records.push(SdfBrickRecord {
            key: brick.key(),
            wall_semantic_id: brick.wall_semantic_id(),
            lumen_semantic_id: brick.lumen_semantic_id(),
            samples,
            occupancy,
        });
        if let Some(ref mut mask_list) = masks {
            let mask = *brick
                .openvdb_active_mask()
                .ok_or("Caller SDFB brick is missing an OpenVDB active mask")?;
            mask_list.push(mask);
        }
    }
    Ok((records, masks))
}

fn parse_protected_bricks(args: &Args, brick_count: usize) -> Result<(Vec<bool>, usize), String> {
    let mut mask = vec![false; brick_count];
    let Some(raw) = args.get("protected_brick_indices") else {
        return Ok((mask, 0));
    };
    let entries = list(raw)?;
    for entry in entries {
        let idx = integer(entry, "protected_brick_indices")?;
        if idx >= brick_count {
            return Err(format!(
                "protected_brick_indices entry {idx} is out of range for {brick_count} bricks"
            ));
        }
        mask[idx] = true;
    }
    let count = mask.iter().filter(|&&on| on).count();
    Ok((mask, count))
}

fn build_brick_map(records: &[SdfBrickRecord]) -> BrickMap {
    records
        .iter()
        .enumerate()
        .map(|(idx, record)| ((record.key.refinement_level, record.key.coordinate), idx))
        .collect()
}

fn sample_code_and_occ(record: &SdfBrickRecord, within: usize) -> (i16, bool) {
    let code = record.samples[within] as i16;
    let occ = record.occupancy[within / 8] & (1 << (within % 8)) != 0;
    (code, occ)
}

fn neighbor_bricks_3x3x3(
    brick_map: &BrickMap,
    level: u8,
    coord: [u32; 3],
) -> [Option<usize>; 27] {
    let mut nbrs = [None; 27];
    for dz in -1i64..=1 {
        let Some(nz) = u32::try_from(i64::from(coord[2]) + dz).ok() else {
            continue;
        };
        for dy in -1i64..=1 {
            let Some(ny) = u32::try_from(i64::from(coord[1]) + dy).ok() else {
                continue;
            };
            for dx in -1i64..=1 {
                let Some(nx) = u32::try_from(i64::from(coord[0]) + dx).ok() else {
                    continue;
                };
                let slot = (dx + 1) as usize + 3 * ((dy + 1) as usize + 3 * (dz + 1) as usize);
                nbrs[slot] = brick_map.get(&(level, [nx, ny, nz])).copied();
            }
        }
    }
    nbrs
}

fn collect_eligible_exterior_slots(
    records: &[SdfBrickRecord],
    brick_map: &BrickMap,
    protected_bricks: &[bool],
) -> Vec<Sample> {
    let mut has_finer_child = vec![false; records.len()];
    for record in records {
        let level = record.key.refinement_level;
        if level > 0 {
            for anc_level in 0..level {
                let shift = level - anc_level;
                let anc_coord = record.key.coordinate.map(|c| c >> shift);
                if let Some(&anc_idx) = brick_map.get(&(anc_level, anc_coord)) {
                    has_finer_child[anc_idx] = true;
                }
            }
        }
    }

    let mut eligible = Vec::new();
    for (brick_idx, record) in records.iter().enumerate() {
        if protected_bricks[brick_idx] || has_finer_child[brick_idx] {
            continue;
        }
        let nbrs = neighbor_bricks_3x3x3(brick_map, record.key.refinement_level, record.key.coordinate);
        for within in 0..SDFB_SAMPLES {
            let (code, occ) = sample_code_and_occ(record, within);
            if occ || code < 2 || code >= i16::MAX {
                continue;
            }
            let lx = (within % 8) as isize;
            let ly = ((within / 8) % 8) as isize;
            let lz = (within / 64) as isize;
            let mut clear = true;
            'nbr: for dz in -1isize..=1 {
                let az = lz + dz;
                let (bdz, nlz) = if az < 0 {
                    (-1isize, 7usize)
                } else if az >= 8 {
                    (1, 0)
                } else {
                    (0, az as usize)
                };
                for dy in -1isize..=1 {
                    let ay = ly + dy;
                    let (bdy, nly) = if ay < 0 {
                        (-1isize, 7usize)
                    } else if ay >= 8 {
                        (1, 0)
                    } else {
                        (0, ay as usize)
                    };
                    for dx in -1isize..=1 {
                        let ax = lx + dx;
                        let (bdx, nlx) = if ax < 0 {
                            (-1isize, 7usize)
                        } else if ax >= 8 {
                            (1, 0)
                        } else {
                            (0, ax as usize)
                        };
                        let slot = (bdx + 1) as usize + 3 * ((bdy + 1) as usize + 3 * (bdz + 1) as usize);
                        let Some(nbr_idx) = nbrs[slot] else {
                            clear = false;
                            break 'nbr;
                        };
                        let nwithin = nlx + 8 * (nly + 8 * nlz);
                        let (ncode, nocc) = sample_code_and_occ(&records[nbr_idx], nwithin);
                        if nocc || ncode < 2 {
                            clear = false;
                            break 'nbr;
                        }
                    }
                }
            }
            if clear {
                eligible.push(Sample {
                    brick: brick_idx,
                    within,
                });
            }
        }
    }
    eligible
}

fn mark_caller_records(
    records: &[SdfBrickRecord],
    slots: &[Sample],
    packet: &[u8; CODEWORD_BYTES],
) -> Vec<SdfBrickRecord> {
    let mut modified = records.to_vec();
    for (offset, &position) in slots.iter().enumerate() {
        let slot = &mut modified[position.brick].samples[position.within];
        let delta = if packet[offset / 8] & (1 << (offset % 8)) != 0 {
            1
        } else {
            -1
        };
        *slot = (*slot as i16 + delta) as u16;
    }
    modified
}

fn encode_caller_sdfb(
    grid: SdfBrickGrid,
    records: &[SdfBrickRecord],
    masks: Option<&[OpenVdbActiveMask]>,
) -> Result<Vec<u8>, String> {
    if let Some(masks) = masks {
        let len = sdfb_openvdb_encoded_len(records.len()).map_err(|e| e.to_string())?;
        let mut field = vec![0u8; len];
        encode_sdfb_with_openvdb_active_masks_into(grid, records, masks, &mut field)
            .map_err(|e| e.to_string())?;
        Ok(field)
    } else {
        let len = sdfb_encoded_len(records.len()).map_err(|e| e.to_string())?;
        let mut field = vec![0u8; len];
        encode_sdfb_into(grid, records, &mut field).map_err(|e| e.to_string())?;
        Ok(field)
    }
}

fn replace_sdfb_section(original_10d: &[u8], sdfb: &[u8], limit: usize) -> Result<Vec<u8>, String> {
    let budget = OpaquePreservationBudget {
        max_bytes: limit,
        max_sections: MAX_SECTION_COUNT as usize,
    };
    let mut out = vec![0u8; original_10d.len()];
    let written = replace_known_section_bytes_preserving_layout(
        original_10d,
        SectionType::SignedDistanceBrick,
        sdfb,
        budget,
        &mut out,
    )
    .map_err(|error| format!("Caller SDFB section replacement failed: {error}"))?;
    out.truncate(written);
    Ok(out)
}

#[allow(clippy::too_many_arguments)]
fn recover_caller_sdfb(
    original_10d: &[u8],
    candidate_10d: &[u8],
    grid: SdfBrickGrid,
    orig_records: &[SdfBrickRecord],
    orig_masks: Option<&[OpenVdbActiveMask]>,
    brick_map: &BrickMap,
    protected_bricks: &[bool],
    slots: &[Sample],
    limit: usize,
) -> Result<CallerRecovery, String> {
    check_whole_file_crc32c(candidate_10d)
        .map_err(|error| format!("Watermarked caller .10d integrity check failed: {error}"))?;
    SemanticModelBuilder::new(limit)
        .merge_10d(candidate_10d)
        .map_err(|error| format!("Watermarked caller .10d semantic validation failed: {error}"))?;
    let view = read_container_sdfb(candidate_10d)?
        .ok_or("Watermarked caller asset has no locally addressed SDFB field")?;
    if view.grid() != grid
        || view.has_openvdb_active_masks() != orig_masks.is_some()
        || view.bricks().len() != orig_records.len()
    {
        return Err("Caller attribution altered the SDFB grid, version, or brick count".into());
    }

    let mut marked = orig_records.to_vec();
    let mut packet = [Some(0u8); CODEWORD_BYTES];
    let mut carrier = 0usize;
    let mut changed_samples = 0usize;

    for (brick_idx, (baseline, output)) in orig_records.iter().zip(&mut marked).enumerate() {
        let input = view
            .brick(baseline.key)
            .ok_or("Caller attribution lost a source SDFB brick")?;
        if input.wall_semantic_id() != baseline.wall_semantic_id
            || input.lumen_semantic_id() != baseline.lumen_semantic_id
        {
            return Err("Caller attribution changed a protected semantic binding".into());
        }
        if let Some(expected_masks) = orig_masks {
            if input.openvdb_active_mask() != Some(&expected_masks[brick_idx]) {
                return Err("Caller attribution altered a protected OpenVDB active mask".into());
            }
        }
        for within in 0..SDFB_SAMPLES {
            let occupied = baseline.occupancy[within / 8] & (1 << (within % 8)) != 0;
            if input.occupied(within) != Some(occupied) {
                return Err("Caller attribution changed a protected occupancy bit".into());
            }
            let sample = input
                .distance_m(within)
                .ok_or("Caller attribution is missing a distance sample")?;
            let code = decode_i16_sample(sample, grid.meters_per_i16)?;
            let reference = baseline.samples[within] as i16;
            let delta = i32::from(code) - i32::from(reference);
            if protected_bricks[brick_idx] && delta != 0 {
                return Err("Caller SDFB attribution violated a protected brick sample".into());
            }
            if slots.get(carrier) != Some(&Sample { brick: brick_idx, within }) {
                if delta != 0 {
                    return Err("Caller attribution changed a protected non-carrier SDF sample".into());
                }
                continue;
            }
            let symbol = &mut packet[carrier / 8];
            match delta {
                1 => {
                    if let Some(value) = symbol {
                        *value |= 1 << (carrier % 8);
                    }
                }
                -1 => {}
                0 => *symbol = None,
                _ => {
                    return Err(
                        "Caller attribution exceeds the declared one-quantum sample displacement"
                            .into(),
                    );
                }
            }
            if delta != 0 {
                changed_samples += 1;
            }
            output.samples[within] = code as u16;
            carrier += 1;
        }
    }

    if carrier != SLOT_COUNT {
        return Err("Caller attribution did not traverse its declared carrier layout".into());
    }
    let zero_surface_cells = verify_caller_zero_surface_cells(orig_records, &marked, brick_map)?;
    let reconstructed_field = encode_caller_sdfb(grid, &marked, orig_masks)?;
    let canonical = replace_sdfb_section(original_10d, &reconstructed_field, limit)?;
    if canonical != candidate_10d {
        return Err(
            "Caller attribution changed protected container sections or outer layout".into(),
        );
    }
    let anchor =
        decode_anchor(&packet).map_err(|error| format!("Native RS recovery: {error:?}"))?;
    Ok(CallerRecovery {
        anchor,
        changed_samples,
        erased_symbols: packet.iter().filter(|symbol| symbol.is_none()).count(),
        zero_surface_cells,
    })
}

fn verify_caller_zero_surface_cells(
    pristine: &[SdfBrickRecord],
    marked: &[SdfBrickRecord],
    brick_map: &BrickMap,
) -> Result<usize, String> {
    let mut verified = 0usize;
    for record in pristine {
        let level = record.key.refinement_level;
        let [bx, by, bz] = record.key.coordinate;
        let mut corners_2x2x2 = [None; 8];
        for dz in 0..=1u32 {
            for dy in 0..=1u32 {
                for dx in 0..=1u32 {
                    corners_2x2x2[(dx + 2 * dy + 4 * dz) as usize] =
                        brick_map.get(&(level, [bx + dx, by + dy, bz + dz])).copied();
                }
            }
        }
        for lz in 0..8usize {
            for ly in 0..8usize {
                for lx in 0..8usize {
                    let mut baseline = [0i16; 8];
                    let mut output = [0i16; 8];
                    let mut complete = true;
                    for i in 0..8usize {
                        let cx = lx + (i & 1);
                        let cy = ly + ((i >> 1) & 1);
                        let cz = lz + (i >> 2);
                        let bidx = ((cx >> 3) + 2 * (cy >> 3) + 4 * (cz >> 3)) as usize;
                        let Some(brick_idx) = corners_2x2x2[bidx] else {
                            complete = false;
                            break;
                        };
                        let within = (cx & 7) + 8 * ((cy & 7) + 8 * (cz & 7));
                        baseline[i] = pristine[brick_idx].samples[within] as i16;
                        output[i] = marked[brick_idx].samples[within] as i16;
                    }
                    if !complete {
                        continue;
                    }
                    let crosses_zero =
                        |cell: [i16; 8]| cell.iter().any(|&v| v <= 0) && cell.iter().any(|&v| v >= 0);
                    if crosses_zero(baseline) || crosses_zero(output) {
                        if baseline != output {
                            return Err(
                                "Caller attribution changed a zero-surface cell corner".into(),
                            );
                        }
                        verified += 1;
                    }
                }
            }
        }
    }
    if verified == 0 {
        return Err("Caller attribution validation found no zero-surface cells".into());
    }
    Ok(verified)
}

#[allow(clippy::too_many_arguments)]
fn caller_attribution_receipt(
    pristine: &[u8],
    marked: &[u8],
    pin: &[u8; 32],
    digest: &str,
    root_iri: &str,
    marked_root: &str,
    shard_id: u16,
    limit: usize,
) -> Result<Vec<u8>, String> {
    let pristine_iri = format!("urn:sha256:{:x}", Sha256::digest(pristine));
    let marked_iri = format!("urn:sha256:{:x}", Sha256::digest(marked));
    let anchor_iri = format!("urn:sha256:{}", hex(pin));
    let digest_iri = format!("urn:qualia:disclosed-anchor-digest-128:{digest}");
    let shard_iri = format!("urn:qualia:kanon-shard:{shard_id:03x}");
    let profile_iri = format!("urn:qualia:attribution-profile:{CALLER_REGISTERED_PROFILE}");
    let mut graph = ReceiptGraph::new("urn:qualia:caller-sdfb-attribution:receipt:v1");
    graph.fact(
        marked_root,
        RDF_TYPE,
        &format!("{ATTR}PublicCreatorAttribution"),
    )?;
    graph.fact(marked_root, &format!("{ATTR}carrierProfile"), &profile_iri)?;
    graph.fact(marked_root, &format!("{ATTR}creationRoot"), root_iri)?;
    graph.fact(marked_root, &format!("{ATTR}assetDigest"), &marked_iri)?;
    graph.fact(
        marked_root,
        &format!("{ATTR}sourceAssetDigest"),
        &pristine_iri,
    )?;
    graph.fact(
        marked_root,
        &format!("{ATTR}publicDetachedAnchor"),
        &anchor_iri,
    )?;
    graph.fact(marked_root, &format!("{ATTR}markerDigest"), &digest_iri)?;
    graph.fact(marked_root, &format!("{ATTR}shardId"), &shard_iri)?;
    graph.fact(
        marked_root,
        &format!("{ATTR}maxProtectedDeviationM"),
        "urn:qualia:metre:0",
    )?;
    graph.fact(
        marked_root,
        &format!("{ATTR}preservesProtectedData"),
        &format!("{ATTR}ByteExactZeroCellAndProtectedBrickSamples"),
    )?;
    graph.seal(limit)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{AssetWorkspace, Resource, ToolLimits};
    use qualia_core_db::container_10d::sdf_brick_section::encode_sdfb_with_openvdb_active_masks_into;
    use qualia_core_db::specialized_libs::computational_geometry::authoring::{
        box_mesh, cylinder,
    };
    use std::sync::atomic::AtomicBool;

    fn test_host<'a>(
        limits: &'a ToolLimits,
        cancel: &'a AtomicBool,
        inputs: &'a [Resource],
    ) -> AssetHost<'a> {
        AssetHost {
            workspace: AssetWorkspace::default(),
            inputs,
            limits,
            cancel,
            work: 0,
        }
    }

    fn seal_creation_binding(
        host: &mut AssetHost<'_>,
        asset: &Value,
        root_iri: &str,
    ) -> (Value, Value, Value) {
        let mut graph = ReceiptGraph::new("urn:qualia:test:creation-graph:v1");
        graph
            .fact(root_iri, RDF_TYPE, &format!("{ATTR}CallerSdfbArtifact"))
            .unwrap();
        graph
            .fact(
                root_iri,
                &format!("{ATTR}carrierProfile"),
                &format!("urn:qualia:attribution-profile:{CALLER_REGISTERED_PROFILE}"),
            )
            .unwrap();
        let graph_bytes = graph.seal(host.limits.resource_bytes).unwrap();
        let creation_graph = host.admit_encoded("q42", graph_bytes).unwrap();
        let sealed = host
            .encode_creation_tree_payload(&Args::from([
                (
                    "mode".into(),
                    Value::String("seal_detached_creation_anchor".into()),
                ),
                ("asset".into(), asset.clone()),
                ("creation_graph".into(), creation_graph.clone()),
                ("root_iri".into(), Value::String(root_iri.into())),
            ]))
            .unwrap();
        let rec = record(&sealed).unwrap();
        (
            creation_graph,
            rec["anchor"].clone(),
            rec["anchor_sha256"].clone(),
        )
    }

    fn build_caller_cylinder_openvdb_10d(
        host: &mut AssetHost<'_>,
        entity_iri: &str,
        bricks_per_axis: usize,
        radius_m: f32,
        height_m: f32,
        include_openvdb_masks: bool,
    ) -> Value {
        let mesh = cylinder(radius_m, height_m, 20).unwrap();
        let base_mesh = compile_mesh_to_10d(&mesh).unwrap();
        let base_holo = upgrade_legacy_10d_to_holographic_v2(
            &base_mesh,
            entity_iri,
            1,
            [0.0, 3.0, 2.0, 0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 0.5],
        )
        .unwrap();

        let side = bricks_per_axis * 8;
        let spacing = 0.004f32;
        let quantum = spacing / 1024.0;
        let origin = -0.5 * ((side - 1) as f32) * spacing;
        let grid = SdfBrickGrid {
            origin_m: [origin; 3],
            voxel_spacing_m: [spacing; 3],
            base_bricks: [bricks_per_axis as u32; 3],
            encoding: SdfSampleEncoding::ScaledI16,
            meters_per_i16: quantum,
        };
        let wall_iri = format!("{entity_iri}#wall");
        let lumen_iri = format!("{entity_iri}#lumen");
        let wall_id = q_hash(&wall_iri);
        let lumen_id = q_hash(&lumen_iri);
        let half_h = height_m * 0.5;

        let mut records = Vec::with_capacity(bricks_per_axis.pow(3));
        let mut masks = Vec::with_capacity(bricks_per_axis.pow(3));
        for bx in 0..bricks_per_axis {
            for by in 0..bricks_per_axis {
                for bz in 0..bricks_per_axis {
                    let mut samples = [0u16; SDFB_SAMPLES];
                    let mut occupancy = [0u8; SDFB_OCCUPANCY_BYTES];
                    let mut mask = [0u8; SDFB_OCCUPANCY_BYTES];
                    for within in 0..SDFB_SAMPLES {
                        let lx = within % 8;
                        let ly = (within / 8) % 8;
                        let lz = within / 64;
                        let px = origin + (bx * 8 + lx) as f32 * spacing;
                        let py = origin + (by * 8 + ly) as f32 * spacing;
                        let pz = origin + (bz * 8 + lz) as f32 * spacing;
                        let dr = (px * px + pz * pz).sqrt() - radius_m;
                        let dy = py.abs() - half_h;
                        let outside = dr.max(0.0).hypot(dy.max(0.0));
                        let inside = dr.max(dy).min(0.0);
                        let dist = outside + inside;
                        let q = (dist / quantum)
                            .round()
                            .clamp(f32::from(i16::MIN + 1), f32::from(i16::MAX - 1))
                            as i16;
                        samples[within] = q as u16;
                        if q < 0 {
                            occupancy[within / 8] |= 1 << (within % 8);
                        }
                        if q.abs() <= 4096 {
                            let z_bit = lz + 8 * ly + 64 * lx;
                            mask[z_bit / 8] |= 1 << (z_bit % 8);
                        }
                    }
                    records.push(SdfBrickRecord {
                        key: SdfBrickKey {
                            refinement_level: 0,
                            coordinate: [bx as u32, by as u32, bz as u32],
                        },
                        wall_semantic_id: wall_id,
                        lumen_semantic_id: lumen_id,
                        samples,
                        occupancy,
                    });
                    masks.push(mask);
                }
            }
        }
        let field = if include_openvdb_masks {
            let mut buf = vec![0u8; sdfb_openvdb_encoded_len(records.len()).unwrap()];
            encode_sdfb_with_openvdb_active_masks_into(grid, &records, &masks, &mut buf).unwrap();
            buf
        } else {
            let mut buf = vec![0u8; sdfb_encoded_len(records.len()).unwrap()];
            encode_sdfb_into(grid, &records, &mut buf).unwrap();
            buf
        };
        let sealed = seal_10d_with_sdfb(&base_holo, &field, &wall_iri, &lumen_iri).unwrap();
        host.admit_encoded("10d", sealed).unwrap()
    }

    #[test]
    fn fixture_public_sdfb_round_trip_remains_backward_compatible() {
        let limits = ToolLimits::default();
        let cancel = AtomicBool::new(false);
        let mut host = test_host(&limits, &cancel, &[]);

        let prepared = host
            .embed_digital_mesh_stego(&Args::from([(
                "mode".into(),
                Value::String("prepare_public_sdfb_fixture".into()),
            )]))
            .unwrap();
        let prep = record(&prepared).unwrap();
        let asset = prep["asset"].clone();
        let creation_graph = prep["creation_graph"].clone();
        let root_iri = prep["root_iri"].clone();

        let anchor_rec = host
            .encode_creation_tree_payload(&Args::from([
                (
                    "mode".into(),
                    Value::String("seal_detached_creation_anchor".into()),
                ),
                ("asset".into(), asset.clone()),
                ("creation_graph".into(), creation_graph.clone()),
                ("root_iri".into(), root_iri),
            ]))
            .unwrap();
        let anchor_rec = record(&anchor_rec).unwrap();
        let anchor = anchor_rec["anchor"].clone();
        let trusted_sha = anchor_rec["anchor_sha256"].clone();

        let embedded = host
            .embed_digital_mesh_stego(&Args::from([
                (
                    "mode".into(),
                    Value::String("embed_public_sdfb_anchor".into()),
                ),
                ("asset".into(), asset.clone()),
                ("creation_graph".into(), creation_graph.clone()),
                ("anchor".into(), anchor.clone()),
                ("trusted_anchor_sha256".into(), trusted_sha.clone()),
            ]))
            .unwrap();
        let emb = record(&embedded).unwrap();
        assert_eq!(emb.get("verified"), Some(&Value::Bool(true)));
        let watermarked = emb["asset"].clone();

        let verified = host
            .embed_digital_mesh_stego(&Args::from([
                (
                    "mode".into(),
                    Value::String("verify_public_sdfb_anchor".into()),
                ),
                ("asset".into(), asset),
                ("creation_graph".into(), creation_graph),
                ("anchor".into(), anchor),
                ("trusted_anchor_sha256".into(), trusted_sha),
                ("watermarked_asset".into(), watermarked),
            ]))
            .unwrap();
        let ver = record(&verified).unwrap();
        assert_eq!(ver.get("verified"), Some(&Value::Bool(true)));
        assert_eq!(
            ver.get("carrier"),
            Some(&Value::String(REGISTERED_PROFILE.into()))
        );
    }

    #[test]
    fn caller_sdfb_round_trips_non_fixture_box_and_openvdb_cylinder() {
        let limits = ToolLimits::default();
        let cancel = AtomicBool::new(false);
        let mut host = test_host(&limits, &cancel, &[]);

        // 1. Non-fixture box baked via hypermedia.manifold.seal_sdf_brick_10d.
        let box_g = box_mesh(0.24, 0.18, 0.20).unwrap();
        let mesh_h = host
            .store_mesh_positions(box_g.positions, box_g.triangles)
            .unwrap();
        let baked = host
            .manifold_fields_sdf_op(
                "hypermedia.manifold.seal_sdf_brick_10d",
                &Args::from([
                    ("mesh".into(), mesh_h),
                    ("resolution".into(), Value::U64(32)),
                    ("padding".into(), Value::F64(0.05)),
                    ("narrow_band_voxels".into(), Value::F64(5.0)),
                    (
                        "entity_iri".into(),
                        Value::String("urn:qualia:caller:box-mesh:v1".into()),
                    ),
                    (
                        "wall_iri".into(),
                        Value::String("urn:qualia:caller:box-mesh:wall:v1".into()),
                    ),
                    (
                        "lumen_iri".into(),
                        Value::String("urn:qualia:caller:box-mesh:lumen:v1".into()),
                    ),
                ]),
            )
            .unwrap();
        let box_asset = record(&baked).unwrap()["asset"].clone();
        let box_root = "urn:qualia:caller:box-mesh:v1";
        let (box_graph, box_anchor, box_sha) = seal_creation_binding(&mut host, &box_asset, box_root);

        let protected = Value::List(vec![Value::U64(0), Value::U64(1)]);
        let embedded = host
            .embed_digital_mesh_stego(&Args::from([
                (
                    "mode".into(),
                    Value::String("embed_caller_sdfb_anchor".into()),
                ),
                ("asset".into(), box_asset.clone()),
                ("creation_graph".into(), box_graph.clone()),
                ("root_iri".into(), Value::String(box_root.into())),
                ("anchor".into(), box_anchor.clone()),
                ("trusted_anchor_sha256".into(), box_sha.clone()),
                ("protected_brick_indices".into(), protected.clone()),
            ]))
            .unwrap();
        let emb = record(&embedded).unwrap();
        assert_eq!(emb.get("verified"), Some(&Value::Bool(true)));
        assert_eq!(emb.get("max_protected_deviation_m"), Some(&Value::F64(0.0)));
        assert_eq!(emb.get("protected_bricks"), Some(&Value::U64(2)));
        let wm_box = emb["asset"].clone();

        let pin: [u8; 32] =
            Sha256::digest(&encoded_resource(&host, &box_anchor).unwrap().bytes).into();
        let mut digest_128 = [0u8; 16];
        digest_128.copy_from_slice(&pin[..16]);
        let expected_shard = CreationTreeAnchor {
            carrier: CARRIER_S1,
            digest_128,
            bom_slot: 0,
            governance_flags: 0,
        }
        .shard_id();
        assert_eq!(emb.get("shard_id"), Some(&Value::U64(u64::from(expected_shard))));

        let verified = host
            .embed_digital_mesh_stego(&Args::from([
                (
                    "mode".into(),
                    Value::String("verify_caller_sdfb_anchor".into()),
                ),
                ("asset".into(), box_asset.clone()),
                ("creation_graph".into(), box_graph),
                ("root_iri".into(), Value::String(box_root.into())),
                ("anchor".into(), box_anchor),
                ("trusted_anchor_sha256".into(), box_sha),
                ("watermarked_asset".into(), wm_box.clone()),
                ("protected_brick_indices".into(), protected),
            ]))
            .unwrap();
        let ver = record(&verified).unwrap();
        assert_eq!(ver.get("verified"), Some(&Value::Bool(true)));
        assert_eq!(ver.get("shard_id"), Some(&Value::U64(u64::from(expected_shard))));
        assert_eq!(ver.get("max_protected_deviation_m"), Some(&Value::F64(0.0)));
        assert!(record(&ver["receipt"]).is_ok());

        // Protected bricks 0 and 1 must be byte-exact between original and watermarked SDFB.
        let orig_view =
            read_container_sdfb(&encoded_resource(&host, &box_asset).unwrap().bytes)
                .unwrap()
                .unwrap();
        let wm_view =
            read_container_sdfb(&encoded_resource(&host, &wm_box).unwrap().bytes)
                .unwrap()
                .unwrap();
        for (idx, (ob, wb)) in orig_view.bricks().zip(wm_view.bricks()).enumerate() {
            if idx < 2 {
                for within in 0..SDFB_SAMPLES {
                    assert_eq!(ob.distance_m(within), wb.distance_m(within));
                }
            }
        }

        // 2. Non-fixture OpenVDB v3 cylinder asset.
        let cyl_root = "urn:qualia:caller:cylinder-v3:v1";
        let cyl_asset =
            build_caller_cylinder_openvdb_10d(&mut host, cyl_root, 4, 0.036, 0.064, true);
        let (cyl_graph, cyl_anchor, cyl_sha) =
            seal_creation_binding(&mut host, &cyl_asset, cyl_root);
        let cyl_emb = host
            .embed_digital_mesh_stego(&Args::from([
                (
                    "mode".into(),
                    Value::String("embed_caller_sdfb_anchor".into()),
                ),
                ("asset".into(), cyl_asset.clone()),
                ("creation_graph".into(), cyl_graph.clone()),
                ("root_iri".into(), Value::String(cyl_root.into())),
                ("anchor".into(), cyl_anchor.clone()),
                ("trusted_anchor_sha256".into(), cyl_sha.clone()),
                ("protected_brick_indices".into(), Value::List(vec![Value::U64(0)])),
            ]))
            .unwrap();
        let cyl_wm = record(&cyl_emb).unwrap()["asset"].clone();
        let cyl_ver = host
            .embed_digital_mesh_stego(&Args::from([
                (
                    "mode".into(),
                    Value::String("verify_caller_sdfb_anchor".into()),
                ),
                ("asset".into(), cyl_asset),
                ("creation_graph".into(), cyl_graph),
                ("root_iri".into(), Value::String(cyl_root.into())),
                ("anchor".into(), cyl_anchor),
                ("trusted_anchor_sha256".into(), cyl_sha),
                ("watermarked_asset".into(), cyl_wm),
                ("protected_brick_indices".into(), Value::List(vec![Value::U64(0)])),
            ]))
            .unwrap();
        assert_eq!(
            record(&cyl_ver).unwrap().get("verified"),
            Some(&Value::Bool(true))
        );
    }

    #[test]
    fn caller_sdfb_rejects_mutated_protected_brick_zero_cell_and_insufficient_slots() {
        let limits = ToolLimits::default();
        let cancel = AtomicBool::new(false);
        let mut host = test_host(&limits, &cancel, &[]);

        let root_iri = "urn:qualia:caller:protected-test:v1";
        let asset = build_caller_cylinder_openvdb_10d(&mut host, root_iri, 4, 0.036, 0.064, false);
        let (creation_graph, anchor, anchor_sha) =
            seal_creation_binding(&mut host, &asset, root_iri);

        // Insufficient eligible slots when almost all bricks are protected.
        let too_many_protected = Value::List((0..63u64).map(Value::U64).collect());
        let err = host
            .embed_digital_mesh_stego(&Args::from([
                (
                    "mode".into(),
                    Value::String("embed_caller_sdfb_anchor".into()),
                ),
                ("asset".into(), asset.clone()),
                ("creation_graph".into(), creation_graph.clone()),
                ("root_iri".into(), Value::String(root_iri.into())),
                ("anchor".into(), anchor.clone()),
                ("trusted_anchor_sha256".into(), anchor_sha.clone()),
                ("protected_brick_indices".into(), too_many_protected),
            ]))
            .unwrap_err();
        assert!(err.contains("eligible exterior attribution samples"), "got {err}");

        // Embed cleanly with brick 0 protected.
        let embedded = host
            .embed_digital_mesh_stego(&Args::from([
                (
                    "mode".into(),
                    Value::String("embed_caller_sdfb_anchor".into()),
                ),
                ("asset".into(), asset.clone()),
                ("creation_graph".into(), creation_graph.clone()),
                ("root_iri".into(), Value::String(root_iri.into())),
                ("anchor".into(), anchor.clone()),
                ("trusted_anchor_sha256".into(), anchor_sha.clone()),
                ("protected_brick_indices".into(), Value::List(vec![Value::U64(0)])),
            ]))
            .unwrap();
        let wm_handle = record(&embedded).unwrap()["asset"].clone();
        let wm_bytes = encoded_resource(&host, &wm_handle).unwrap().bytes.clone();
        let wm_view = read_container_sdfb(&wm_bytes).unwrap().unwrap();
        let grid = wm_view.grid();
        let (mut wm_records, _) = extract_sdfb_records(wm_view).unwrap();
        let orig_view = read_container_sdfb(&encoded_resource(&host, &asset).unwrap().bytes)
            .unwrap()
            .unwrap();
        let (orig_records, _) = extract_sdfb_records(orig_view).unwrap();

        // 1. Mutate a sample in protected brick 0 -> verify_caller_sdfb_anchor must reject.
        let mut tampered_protected = wm_records.clone();
        tampered_protected[0].samples[0] = (tampered_protected[0].samples[0] as i16 + 1) as u16;
        let bad_field = encode_caller_sdfb(grid, &tampered_protected, None).unwrap();
        let bad_10d = replace_sdfb_section(&wm_bytes, &bad_field, limits.resource_bytes).unwrap();
        let bad_handle = host.admit_encoded("10d", bad_10d).unwrap();
        let err = host
            .embed_digital_mesh_stego(&Args::from([
                (
                    "mode".into(),
                    Value::String("verify_caller_sdfb_anchor".into()),
                ),
                ("asset".into(), asset.clone()),
                ("creation_graph".into(), creation_graph.clone()),
                ("root_iri".into(), Value::String(root_iri.into())),
                ("anchor".into(), anchor.clone()),
                ("trusted_anchor_sha256".into(), anchor_sha.clone()),
                ("watermarked_asset".into(), bad_handle),
                ("protected_brick_indices".into(), Value::List(vec![Value::U64(0)])),
            ]))
            .unwrap_err();
        assert!(err.contains("protected brick sample"), "got {err}");

        // 2. Declare a brick that received watermark deltas as protected during verify -> must reject.
        let modified_brick = (0..wm_records.len())
            .find(|&b| wm_records[b].samples != orig_records[b].samples)
            .expect("at least one brick holds watermark slots");
        let err = host
            .embed_digital_mesh_stego(&Args::from([
                (
                    "mode".into(),
                    Value::String("verify_caller_sdfb_anchor".into()),
                ),
                ("asset".into(), asset.clone()),
                ("creation_graph".into(), creation_graph.clone()),
                ("root_iri".into(), Value::String(root_iri.into())),
                ("anchor".into(), anchor.clone()),
                ("trusted_anchor_sha256".into(), anchor_sha.clone()),
                ("watermarked_asset".into(), wm_handle.clone()),
                (
                    "protected_brick_indices".into(),
                    Value::List(vec![Value::U64(modified_brick as u64)]),
                ),
            ]))
            .unwrap_err();
        assert!(err.contains("protected brick sample"), "got {err}");

        // 3. Mutate a zero-surface crossing cell corner outside protected brick 0 -> must reject.
        let mut target_zero_corner = None;
        'outer: for (b_idx, brick) in wm_records.iter().enumerate().skip(1) {
            for lz in 1..7usize {
                for ly in 1..7usize {
                    for lx in 1..7usize {
                        let within = lx + 8 * (ly + 8 * lz);
                        let val = brick.samples[within] as i16;
                        if val <= 0 || val >= i16::MAX {
                            continue;
                        }
                        let has_nonpos_neighbor = (-1isize..=1).any(|dz| {
                            (-1isize..=1).any(|dy| {
                                (-1isize..=1).any(|dx| {
                                    let nw = (lx as isize + dx) as usize
                                        + 8 * ((ly as isize + dy) as usize
                                            + 8 * (lz as isize + dz) as usize);
                                    (brick.samples[nw] as i16) <= 0
                                })
                            })
                        });
                        if has_nonpos_neighbor {
                            target_zero_corner = Some((b_idx, within));
                            break 'outer;
                        }
                    }
                }
            }
        }
        let (zb, zw) = target_zero_corner.expect("zero-surface cell corner in caller cylinder");
        wm_records[zb].samples[zw] = (wm_records[zb].samples[zw] as i16 + 1) as u16;
        let bad_zero_field = encode_caller_sdfb(grid, &wm_records, None).unwrap();
        let bad_zero_10d =
            replace_sdfb_section(&wm_bytes, &bad_zero_field, limits.resource_bytes).unwrap();
        let bad_zero_handle = host.admit_encoded("10d", bad_zero_10d).unwrap();
        let err = host
            .embed_digital_mesh_stego(&Args::from([
                (
                    "mode".into(),
                    Value::String("verify_caller_sdfb_anchor".into()),
                ),
                ("asset".into(), asset.clone()),
                ("creation_graph".into(), creation_graph.clone()),
                ("root_iri".into(), Value::String(root_iri.into())),
                ("anchor".into(), anchor.clone()),
                ("trusted_anchor_sha256".into(), anchor_sha.clone()),
                ("watermarked_asset".into(), bad_zero_handle),
                ("protected_brick_indices".into(), Value::List(vec![Value::U64(0)])),
            ]))
            .unwrap_err();
        assert!(
            err.contains("protected non-carrier SDF sample") || err.contains("zero-surface"),
            "got {err}"
        );

        // 4. Wrong root_iri must fail closed against caller creation lineage.
        host.embed_digital_mesh_stego(&Args::from([
            (
                "mode".into(),
                Value::String("verify_caller_sdfb_anchor".into()),
            ),
            ("asset".into(), asset),
            ("creation_graph".into(), creation_graph),
            (
                "root_iri".into(),
                Value::String("urn:qualia:caller:wrong-root:v1".into()),
            ),
            ("anchor".into(), anchor),
            ("trusted_anchor_sha256".into(), anchor_sha),
            ("watermarked_asset".into(), wm_handle),
            ("protected_brick_indices".into(), Value::List(vec![Value::U64(0)])),
        ]))
        .unwrap_err();
    }
}
