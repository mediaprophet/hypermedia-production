//! Explicit, machine-independent attribution profiles for fixed synthetic and caller 3MF prints.
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

use crate::hmc_pack_and_diff::encoded_resource;
use crate::qualia_symbolic_and_network_ops::ReceiptGraph;
use crate::{fields, integer, list, record, required, text, Args, AssetHost, Value};
use provenance_stego_physical::{decode_anchor, encode_anchor, CreationTreeAnchor, CODEWORD_BYTES};
use qualia_core_db::{
    bundle::semantic_model::SemanticModelBuilder,
    container_10d::{integrity::check_whole_file_crc32c, VertexTetBinding},
    render::{
        assets::Mesh,
        compile_10d::{compile_mesh_to_10d, decode_10d_mesh, upgrade_legacy_10d_to_holographic_v2},
    },
    specialized_libs::computer_vision::spatial::{export_3mf::mesh_ir_to_3mf, geometry_ir::MeshIR},
};
use serde_json::{json, Value as Json};
use sha2::{Digest, Sha256};

const ROOT: &str = "urn:qualia:synthetic-coupon:public-print-attribution-fixture:v1";
const REGISTERED_PROFILE: &str = "public_3mf_directional_finish_rs_v1";
const CALLER_REGISTERED_PROFILE: &str = "caller_3mf_directional_finish_rs_v1";
const RECEIPT_CONTEXT: &str = "urn:qualia:contexts:public-coupon-attribution-v1";
const CALLER_RECEIPT_CONTEXT: &str = "urn:qualia:contexts:caller-print-attribution-v1";
const PROVENANCE: &str = "https://qualiadb.org/ontology/provenance#";
const RDF_TYPE: &str = "http://www.w3.org/1999/02/22-rdf-syntax-ns#type";
const REST_BINDING_MODEL: &str = "synthetic_unloaded_tetrahedral_reference";
const STRESS_WITNESS: &str = "synthetic_declared_coupon_zones";
const CALLER_STRESS_WITNESS: &str = "caller_declared_layer_vm_yield_permille";
const EXCLUDED_VM_YIELD_PERMILLE: usize = 250;
const CARRIER_S2: u8 = 2;
const LAYERS: usize = 64;
const LAYER_HEIGHT_UM: usize = 200;
const DATUM_LAYERS: usize = 9; // Inclusive layer indices 0 through 8.
const SLOT_COUNT: usize = CODEWORD_BYTES * 8;
const BEZEL_FIRST_LAYER: usize = 32;
const EDGE_SEGMENTS: usize = 4;
const RING_VERTICES: usize = 4 * EDGE_SEGMENTS;
const WIDTH_UM: usize = 16_000;
const HEIGHT_UM: usize = LAYERS * LAYER_HEIGHT_UM;
const ASSET_LIMIT: usize = 512 * 1024;
const PROFILE_LIMIT: usize = 128 * 1024;
const CALLER_ASSET_LIMIT: usize = 128 * 1024 * 1024;
const CALLER_PROFILE_LIMIT: usize = 16 * 1024 * 1024;
const MAX_CALLER_LAYERS: usize = 65_536;
const MAX_CALLER_SEGMENTS: usize = 65_536;
const MINUS: [i32; 2] = [0, -10];
const PLUS: [i32; 2] = [90, 10];
const ANGLE_TOLERANCE: f64 = 5.0;
const STEP_TOLERANCE: f64 = 2.0;

struct Coupon {
    print_archive: Vec<u8>,
    asset: Vec<u8>,
    layout: Json,
    protected_faces: usize,
}

struct Recovery {
    anchor: CreationTreeAnchor,
    corrected_symbols: usize,
    erased_symbols: usize,
}

impl AssetHost<'_> {
    pub(crate) fn embed_physical_print_stego(&mut self, args: &Args) -> Result<Value, String> {
        let mode = text(required(args, "mode")?)?;
        match mode {
            "prepare_public_print_fixture" => fields(args, &["mode"])?,
            "embed_public_print_anchor" => fields(
                args,
                &["mode", "asset", "creation_graph", "anchor", "trusted_anchor_sha256"],
            )?,
            "verify_public_print_anchor" => fields(
                args,
                &[
                    "mode", "asset", "creation_graph", "anchor", "trusted_anchor_sha256",
                    "print_archive", "finish_profile",
                ],
            )?,
            "embed_caller_print_anchor" => {
                fields(
                    args,
                    &[
                        "mode",
                        "asset",
                        "print_archive",
                        "creation_graph",
                        "root_iri",
                        "anchor",
                        "trusted_anchor_sha256",
                        "layer_count",
                        "protected_layers",
                        "segments_per_layer",
                        "layer_vm_yield_permille",
                    ],
                )?;
                return self.caller_print_attribution(false, args);
            }
            "verify_caller_print_anchor" => {
                fields(
                    args,
                    &[
                        "mode",
                        "asset",
                        "print_archive",
                        "creation_graph",
                        "root_iri",
                        "anchor",
                        "trusted_anchor_sha256",
                        "layer_count",
                        "protected_layers",
                        "segments_per_layer",
                        "layer_vm_yield_permille",
                        "finish_profile",
                    ],
                )?;
                return self.caller_print_attribution(true, args);
            }
            _ => return Err("Select prepare_public_print_fixture, embed_public_print_anchor, verify_public_print_anchor, embed_caller_print_anchor or verify_caller_print_anchor".into()),
        }
        self.charge(32_000_000, 6 * ASSET_LIMIT + 3 * PROFILE_LIMIT)?;
        let limit = self.limits.resource_bytes.min(ASSET_LIMIT);
        let coupon = Coupon::new(limit)?;
        let profile_iri = format!("urn:qualia:print-profile:{REGISTERED_PROFILE}");
        if mode == "prepare_public_print_fixture" {
            let mut creation = ReceiptGraph::new(RECEIPT_CONTEXT);
            creation.fact(
                ROOT,
                RDF_TYPE,
                &format!("{PROVENANCE}PublicSyntheticAttributionFixture"),
            )?;
            creation.fact(ROOT, &format!("{PROVENANCE}carrierProfile"), &profile_iri)?;
            creation.fact(
                ROOT,
                "http://www.w3.org/ns/prov#hadPrimarySource",
                &digest_iri(&coupon.print_archive),
            )?;
            let graph = creation.seal(limit)?;
            let nominal = coupon.profile(None, None)?;
            return Ok(Value::Record(Args::from([
                ("asset".into(), self.admit_encoded("10d", coupon.asset)?),
                (
                    "print_archive".into(),
                    self.admit_encoded("3mf", coupon.print_archive)?,
                ),
                (
                    "finish_profile".into(),
                    self.admit_encoded("json", nominal)?,
                ),
                ("creation_graph".into(), self.admit_encoded("q42", graph)?),
                ("root_iri".into(), Value::String(ROOT.into())),
            ])));
        }

        let source = required(args, "asset")?;
        let asset = encoded_resource(self, source)?;
        if asset.kind != "10d" || asset.bytes != coupon.asset {
            return Err(
                "Print attribution accepts the exact generated public synthetic coupon".into(),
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
        let mut marker = [0; 16];
        marker.copy_from_slice(&pin[..16]);
        let expected = CreationTreeAnchor {
            carrier: CARRIER_S2,
            digest_128: marker,
            bom_slot: 0,
            governance_flags: 0,
        };
        let sidecar = if mode == "embed_public_print_anchor" {
            let packet = encode_anchor(expected)
                .map_err(|e| format!("Native print anchor encoding: {e:?}"))?;
            coupon.profile(Some(&pin), Some(&packet))?
        } else {
            let archive = encoded_resource(self, required(args, "print_archive")?)?;
            if archive.kind != "3mf" || archive.bytes != coupon.print_archive {
                return Err("Print verification requires the exact fixture archive, including every protected facet".into());
            }
            let profile = encoded_resource(self, required(args, "finish_profile")?)?;
            if profile.kind != "json" || profile.bytes.len() > PROFILE_LIMIT {
                return Err("Print verification requires a bounded JSON finish profile".into());
            }
            profile.bytes.clone()
        };
        let recovery = coupon.recover(&sidecar, &pin)?;
        if recovery.anchor != expected {
            return Err(
                "The recovered print-profile anchor differs from the verified detached anchor"
                    .into(),
            );
        }
        let marker_hex = hex(&marker);
        let receipt = coupon.receipt(&sidecar, &pin, &profile_iri, &recovery, limit)?;
        Ok(Value::Record(Args::from([
            ("verified".into(), Value::Bool(true)),
            (
                "print_archive".into(),
                self.admit_encoded("3mf", coupon.print_archive)?,
            ),
            (
                "finish_profile".into(),
                self.admit_encoded("json", sidecar)?,
            ),
            ("receipt".into(), self.admit_encoded("q42", receipt)?),
            ("lineage_receipt".into(), lineage_receipt),
            ("carrier".into(), Value::String(REGISTERED_PROFILE.into())),
            ("marker_digest_128".into(), Value::String(marker_hex)),
            (
                "corrected_symbols".into(),
                Value::U64(recovery.corrected_symbols as u64),
            ),
            (
                "erased_symbols".into(),
                Value::U64(recovery.erased_symbols as u64),
            ),
            ("protected_layers".into(), Value::U64(DATUM_LAYERS as u64)),
            (
                "protected_faces".into(),
                Value::U64(coupon.protected_faces as u64),
            ),
            ("max_protected_deviation_um".into(), Value::U64(0)),
        ])))
    }
}

impl Coupon {
    fn new(limit: usize) -> Result<Self, String> {
        let mesh = coupon_mesh();
        let mut protected = vec![false; mesh.triangles.len()];
        protected[..DATUM_LAYERS * RING_VERTICES * 2].fill(true);
        let first_cap = LAYERS * RING_VERTICES * 2;
        protected[first_cap..first_cap + RING_VERTICES].fill(true);
        let face_mask: Vec<_> = protected
            .iter()
            .enumerate()
            .filter_map(|(i, on)| on.then_some(i))
            .collect();
        let protected_faces = face_mask.len();
        // An authored witness exercises the threshold gate. These values label
        // fictional zones and do not report a stress computation or measurement.
        let stress_zones: [usize; LAYERS] =
            std::array::from_fn(|layer| if layer < DATUM_LAYERS { 300 } else { 0 });
        let mut slots = Vec::with_capacity(SLOT_COUNT);
        for index in 0..SLOT_COUNT {
            let layer = BEZEL_FIRST_LAYER + index / RING_VERTICES;
            let segment = index % RING_VERTICES;
            let first = (layer * RING_VERTICES + segment) * 2;
            if layer >= LAYERS || layer < DATUM_LAYERS || protected[first] || protected[first + 1] {
                return Err("Attribution cell intersects a protected coupon facet".into());
            }
            if stress_zones[layer] >= EXCLUDED_VM_YIELD_PERMILLE {
                return Err(
                    "Attribution cell intersects the synthetic excluded-stress zone".into(),
                );
            }
            check_unloaded_face(&mesh, first)?;
            check_unloaded_face(&mesh, first + 1)?;
            slots.push([layer, first, first + 1]);
        }

        let mut print_mesh = MeshIR::empty();
        print_mesh.positions = mesh
            .positions
            .iter()
            .map(|p| p.map(|v| v * 1000.0))
            .collect();
        print_mesh.indices = mesh.triangles.iter().flatten().copied().collect();
        print_mesh.recompute_bounds_and_hash();
        let mut print_archive = vec![0; limit];
        let size = mesh_ir_to_3mf(&print_mesh, &mut print_archive)
            .map_err(|e| format!("Public coupon native 3MF: {e:?}"))?;
        print_archive.truncate(size);

        let legacy =
            compile_mesh_to_10d(&mesh).map_err(|e| format!("Public coupon .10d: {e:?}"))?;
        let asset = upgrade_legacy_10d_to_holographic_v2(
            &legacy,
            ROOT,
            1,
            [0.0, 3.0, 2.0, 0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 0.5],
        )
        .map_err(|e| format!("Public coupon HOLO: {e:?}"))?;
        if asset.len() > limit {
            return Err("Public coupon exceeds the fixed resource budget".into());
        }
        let (_, identity) = SemanticModelBuilder::new(limit)
            .merge_10d(&asset)
            .map_err(|e| e.to_string())?;
        if !identity.is_some_and(|meta| meta.root_entity_iri == ROOT && meta.stratum_mask != 0) {
            return Err("Public coupon lost its addressed HOLO/MSTR identity".into());
        }
        let nominal_layers: Vec<_> = (0..LAYERS)
            .map(|i| {
                json!({
                    "layer": i, "nominal_height_um": LAYER_HEIGHT_UM,
                    "direction_deg": 0, "delta_um": 0, "protected": i < DATUM_LAYERS
                })
            })
            .collect();
        let layout = json!({
            "schema": REGISTERED_PROFILE,
            "disclosure": "Public creator attribution; offline finish-profile observations only",
            "fixture_root_iri": ROOT,
            "asset_10d_sha256": hex(&Sha256::digest(&asset)),
            "print_archive_3mf_sha256": hex(&Sha256::digest(&print_archive)),
            "nominal_layers": nominal_layers,
            "protected_face_mask": face_mask,
            "slot_layout": slots,
            "slot_columns": ["layer", "face_index_0", "face_index_1"],
            "observation_columns": ["direction_deg", "layer_step_um"],
            "calibration": {
                "reference_0": MINUS, "reference_1": PLUS,
                "angle_tolerance_deg": ANGLE_TOLERANCE, "step_tolerance_um": STEP_TOLERANCE
            },
            "stress_witness": {
                "domain": STRESS_WITNESS,
                "reference_vm_yield_permille_by_layer": stress_zones.as_slice(),
                "excluded_vm_yield_permille": EXCLUDED_VM_YIELD_PERMILLE,
            },
            "femc_rest_binding_model": REST_BINDING_MODEL,
        });
        Ok(Self {
            print_archive,
            asset,
            layout,
            protected_faces,
        })
    }

    fn profile(
        &self,
        pin: Option<&[u8; 32]>,
        packet: Option<&[u8; CODEWORD_BYTES]>,
    ) -> Result<Vec<u8>, String> {
        let marks: Vec<_> = match packet {
            Some(packet) => (0..SLOT_COUNT)
                .map(|i| {
                    if packet[i / 8] & (1 << (7 - i % 8)) == 0 {
                        MINUS
                    } else {
                        PLUS
                    }
                })
                .collect(),
            None => vec![[0, 0]; SLOT_COUNT],
        };
        let bytes = serde_json::to_vec(&json!({
            "layout": &self.layout,
            "trusted_anchor_sha256": pin.map(|value| hex(value)),
            "observations": marks,
        }))
        .map_err(|e| e.to_string())?;
        if bytes.len() > PROFILE_LIMIT {
            return Err("Generated finish profile exceeds the fixed byte budget".into());
        }
        Ok(bytes)
    }

    fn recover(&self, bytes: &[u8], pin: &[u8; 32]) -> Result<Recovery, String> {
        let profile: Json =
            serde_json::from_slice(bytes).map_err(|e| format!("Finish profile: {e}"))?;
        let object = profile
            .as_object()
            .ok_or("Finish profile must be a JSON object")?;
        if object.len() != 3 || object.get("layout") != Some(&self.layout) {
            return Err(
                "Finish profile modifies the trusted layout, datum settings or calibration".into(),
            );
        }
        let trusted = hex(pin);
        if object.get("trusted_anchor_sha256").and_then(Json::as_str) != Some(trusted.as_str()) {
            return Err("Finish profile is bound to a different detached anchor".into());
        }
        let observations = object
            .get("observations")
            .and_then(Json::as_array)
            .ok_or("Finish profile requires 512 ordered observations")?;
        decode_observations_packet(observations)
    }

    fn receipt(
        &self,
        sidecar: &[u8],
        pin: &[u8; 32],
        profile_iri: &str,
        recovery: &Recovery,
        limit: usize,
    ) -> Result<Vec<u8>, String> {
        let profile = digest_iri(sidecar);
        let mut graph = ReceiptGraph::new(RECEIPT_CONTEXT);
        graph.fact(
            &profile,
            RDF_TYPE,
            &format!("{PROVENANCE}VerifiedPublicPrintAttribution"),
        )?;
        for (predicate, object) in [
            ("carrierProfile", profile_iri.to_owned()),
            ("fixture", ROOT.to_owned()),
            ("source10dDigest", digest_iri(&self.asset)),
            ("printArchiveDigest", digest_iri(&self.print_archive)),
            ("trustedAnchorDigest", format!("urn:sha256:{}", hex(pin))),
            (
                "markerDigest128",
                format!(
                    "urn:qualia:anchor-digest-128:{}",
                    hex(&recovery.anchor.digest_128)
                ),
            ),
            (
                "stressWitness",
                format!("urn:qualia:print-stress-domain:{STRESS_WITNESS}"),
            ),
            (
                "restBindingModel",
                format!("urn:qualia:print-rest-binding:{REST_BINDING_MODEL}"),
            ),
            ("protectedDeviation", "urn:qualia:micrometre:0".into()),
            (
                "protectedLayerCount",
                format!("urn:qualia:integer:{DATUM_LAYERS}"),
            ),
            (
                "protectedFaceCount",
                format!("urn:qualia:integer:{}", self.protected_faces),
            ),
            (
                "correctedSymbolCount",
                format!("urn:qualia:integer:{}", recovery.corrected_symbols),
            ),
            (
                "erasedSymbolCount",
                format!("urn:qualia:integer:{}", recovery.erased_symbols),
            ),
        ] {
            graph.fact(&profile, &format!("{PROVENANCE}{predicate}"), &object)?;
        }
        graph.seal(limit)
    }
}

fn classify(row: &Json) -> Result<Option<u8>, String> {
    if row.is_null() {
        return Ok(None);
    }
    let [direction, delta] = row
        .as_array()
        .map(Vec::as_slice)
        .ok_or("Expected a directional finish observation or null")?
    else {
        return Err("Directional finish observations require an angle and a step".into());
    };
    let (Some(direction), Some(delta)) = (direction.as_f64(), delta.as_f64()) else {
        return Err("Directional finish observations must contain numeric measurements".into());
    };
    Ok([MINUS, PLUS]
        .into_iter()
        .position(|reference| {
            (direction - f64::from(reference[0])).abs() <= ANGLE_TOLERANCE
                && (delta - f64::from(reference[1])).abs() <= STEP_TOLERANCE
        })
        .map(|index| index as u8))
}

fn coupon_mesh() -> Mesh {
    let metres = |um| (um as f64 * 1e-6) as f32;
    let mut positions = Vec::with_capacity((LAYERS + 1) * RING_VERTICES + 2);
    for layer in 0..=LAYERS {
        for i in 0..RING_VERTICES {
            let offset = i % EDGE_SEGMENTS * (WIDTH_UM / EDGE_SEGMENTS);
            let [x, y] = match i / EDGE_SEGMENTS {
                0 => [offset, 0],
                1 => [WIDTH_UM, offset],
                2 => [WIDTH_UM - offset, WIDTH_UM],
                _ => [0, WIDTH_UM - offset],
            };
            positions.push([metres(x), metres(y), metres(layer * LAYER_HEIGHT_UM)]);
        }
    }
    let bottom = positions.len() as u32;
    let top = bottom + 1;
    let center = metres(WIDTH_UM / 2);
    positions.extend([[center, center, 0.0], [center, center, metres(HEIGHT_UM)]]);

    let mut triangles = Vec::with_capacity((LAYERS + 1) * RING_VERTICES * 2);
    for layer in 0..LAYERS {
        for segment in 0..RING_VERTICES {
            let a = (layer * RING_VERTICES + segment) as u32;
            let b = (layer * RING_VERTICES + (segment + 1) % RING_VERTICES) as u32;
            let step = RING_VERTICES as u32;
            triangles.extend([[a, b, b + step], [a, b + step, a + step]]);
        }
    }
    let last = (LAYERS * RING_VERTICES) as u32;
    for segment in 0..RING_VERTICES as u32 {
        triangles.push([bottom, (segment + 1) % RING_VERTICES as u32, segment]);
    }
    for segment in 0..RING_VERTICES as u32 {
        triangles.push([
            top,
            last + segment,
            last + (segment + 1) % RING_VERTICES as u32,
        ]);
    }
    Mesh {
        positions,
        triangles,
        min: [0.0; 3],
        max: [metres(WIDTH_UM), metres(WIDTH_UM), metres(HEIGHT_UM)],
    }
}

fn check_unloaded_face(mesh: &Mesh, face: usize) -> Result<(), String> {
    let [a, b, c] = mesh.triangles[face].map(|index| mesh.positions[index as usize]);
    let interior = mesh.max.map(|axis| axis * 0.5);
    let difference = |p: [f32; 3], q: [f32; 3]| {
        [
            f64::from(p[0]) - f64::from(q[0]),
            f64::from(p[1]) - f64::from(q[1]),
            f64::from(p[2]) - f64::from(q[2]),
        ]
    };
    let [ux, uy, uz] = difference(b, a);
    let [vx, vy, vz] = difference(c, a);
    let [wx, wy, wz] = difference(a, interior);
    let normal = [uy * vz - uz * vy, uz * vx - ux * vz, ux * vy - uy * vx];
    let determinant = normal[0] * wx + normal[1] * wy + normal[2] * wz;
    if determinant <= 0.0 || !determinant.is_finite() {
        return Err("Print coupon has an invalid outward-facing tetrahedral correspondence".into());
    }
    let rest = [a, b, c, interior];
    for vertex in 0..3 {
        let mut weights = [0.0; 4];
        weights[vertex] = 1.0;
        let bound =
            VertexTetBinding::from_barycentric(face as u32, weights, normal.map(|v| v as f32));
        if bound.interpolate_deformed_vertex(rest).map(f32::to_bits)
            != rest[vertex].map(f32::to_bits)
        {
            return Err("Unloaded FEMC correspondence moves a coupon bezel vertex".into());
        }
    }
    Ok(())
}

fn digest_iri(bytes: &[u8]) -> String {
    format!("urn:sha256:{}", hex(&Sha256::digest(bytes)))
}

fn hex(bytes: &[u8]) -> String {
    use std::fmt::Write;
    let mut out = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        let _ = write!(out, "{byte:02x}");
    }
    out
}

fn decode_observations_packet(observations: &[Json]) -> Result<Recovery, String> {
    if observations.len() != SLOT_COUNT {
        return Err("Finish profile requires 512 ordered observations".into());
    }
    let mut packet = [None; CODEWORD_BYTES];
    for (symbol, rows) in observations.chunks_exact(8).enumerate() {
        let mut measured = 0u8;
        let mut erased = false;
        for row in rows {
            measured <<= 1;
            match classify(row)? {
                Some(bit) => measured |= bit,
                None => erased = true,
            }
        }
        if !erased {
            packet[symbol] = Some(measured);
        }
    }
    let anchor = decode_anchor(&packet)
        .map_err(|e| format!("Calibrated finish-profile recovery: {e:?}"))?;
    let canonical =
        encode_anchor(anchor).map_err(|e| format!("Recovered print anchor framing: {e:?}"))?;
    let corrected_symbols = packet
        .iter()
        .zip(canonical)
        .filter(|(seen, expected)| seen.is_some_and(|observed| observed != *expected))
        .count();
    let erased_symbols = packet.iter().filter(|sample| sample.is_none()).count();
    if 2 * corrected_symbols + erased_symbols > 32 {
        return Err("Finish profile exceeds the RS(64,32) error and erasure budget".into());
    }
    Ok(Recovery {
        anchor,
        corrected_symbols,
        erased_symbols,
    })
}

struct CallerPrintSpec {
    layer_count: usize,
    segments_per_layer: usize,
    protected_layers: Vec<usize>,
    is_protected: Vec<bool>,
    vm_yield_permille: Vec<usize>,
    slots: Vec<[usize; 2]>,
    total_eligible: usize,
}

impl CallerPrintSpec {
    fn from_args(args: &Args) -> Result<Self, String> {
        let layer_count = integer(required(args, "layer_count")?, "layer_count")?;
        if layer_count == 0 || layer_count > MAX_CALLER_LAYERS {
            return Err(format!(
                "layer_count must be in 1..={MAX_CALLER_LAYERS}"
            ));
        }
        let segments_per_layer =
            integer(required(args, "segments_per_layer")?, "segments_per_layer")?;
        if segments_per_layer == 0 || segments_per_layer > MAX_CALLER_SEGMENTS {
            return Err(format!(
                "segments_per_layer must be in 1..={MAX_CALLER_SEGMENTS}"
            ));
        }

        let protected_raw = list(required(args, "protected_layers")?)?;
        let mut is_protected = vec![false; layer_count];
        for item in protected_raw {
            let layer = integer(item, "protected_layers")?;
            if layer >= layer_count {
                return Err(format!(
                    "protected_layers index {layer} exceeds layer_count {layer_count}"
                ));
            }
            is_protected[layer] = true;
        }
        let protected_layers: Vec<usize> = is_protected
            .iter()
            .enumerate()
            .filter_map(|(layer, on)| on.then_some(layer))
            .collect();

        let yield_raw = list(required(args, "layer_vm_yield_permille")?)?;
        if yield_raw.len() != layer_count {
            return Err(format!(
                "layer_vm_yield_permille length {} must match layer_count {layer_count}",
                yield_raw.len()
            ));
        }
        let mut vm_yield_permille = Vec::with_capacity(layer_count);
        for item in yield_raw {
            vm_yield_permille.push(integer(item, "layer_vm_yield_permille")?);
        }

        let eligible_layers: Vec<usize> = (0..layer_count)
            .filter(|&layer| {
                !is_protected[layer] && vm_yield_permille[layer] < EXCLUDED_VM_YIELD_PERMILLE
            })
            .collect();
        let total_eligible = eligible_layers
            .len()
            .checked_mul(segments_per_layer)
            .ok_or("Caller print slot count overflows")?;
        if total_eligible < SLOT_COUNT {
            return Err(format!(
                "Caller print job has only {total_eligible} eligible low-stress, non-protected slots; {SLOT_COUNT} required"
            ));
        }
        let slots: Vec<[usize; 2]> = (0..SLOT_COUNT)
            .map(|i| {
                let idx = ((i as u128 * total_eligible as u128) / SLOT_COUNT as u128) as usize;
                [
                    eligible_layers[idx / segments_per_layer],
                    idx % segments_per_layer,
                ]
            })
            .collect();

        Ok(Self {
            layer_count,
            segments_per_layer,
            protected_layers,
            is_protected,
            vm_yield_permille,
            slots,
            total_eligible,
        })
    }

    fn layout_json(&self, root_iri: &str, asset_bytes: &[u8], archive_bytes: &[u8]) -> Json {
        let nominal_layers: Vec<_> = (0..self.layer_count)
            .map(|layer| {
                json!({
                    "layer": layer,
                    "direction_deg": 0,
                    "delta_um": 0,
                    "protected": self.is_protected[layer],
                })
            })
            .collect();
        json!({
            "schema": CALLER_REGISTERED_PROFILE,
            "disclosure": "Public creator attribution; offline finish-profile observations only",
            "root_iri": root_iri,
            "asset_10d_sha256": hex(&Sha256::digest(asset_bytes)),
            "print_archive_3mf_sha256": hex(&Sha256::digest(archive_bytes)),
            "layer_count": self.layer_count,
            "segments_per_layer": self.segments_per_layer,
            "protected_layers": self.protected_layers,
            "nominal_layers": nominal_layers,
            "slot_layout": self.slots,
            "slot_columns": ["layer", "segment"],
            "observation_columns": ["direction_deg", "layer_step_um"],
            "calibration": {
                "reference_0": MINUS,
                "reference_1": PLUS,
                "angle_tolerance_deg": ANGLE_TOLERANCE,
                "step_tolerance_um": STEP_TOLERANCE,
            },
            "stress_witness": {
                "domain": CALLER_STRESS_WITNESS,
                "reference_vm_yield_permille_by_layer": self.vm_yield_permille.as_slice(),
                "excluded_vm_yield_permille": EXCLUDED_VM_YIELD_PERMILLE,
            },
        })
    }

    fn encode_profile(
        &self,
        root_iri: &str,
        asset_bytes: &[u8],
        archive_bytes: &[u8],
        pin: &[u8; 32],
        packet: &[u8; CODEWORD_BYTES],
        profile_limit: usize,
    ) -> Result<Vec<u8>, String> {
        let marks: Vec<_> = (0..SLOT_COUNT)
            .map(|i| {
                if packet[i / 8] & (1 << (7 - i % 8)) == 0 {
                    MINUS
                } else {
                    PLUS
                }
            })
            .collect();
        let bytes = serde_json::to_vec(&json!({
            "layout": self.layout_json(root_iri, asset_bytes, archive_bytes),
            "trusted_anchor_sha256": hex(pin),
            "observations": marks,
        }))
        .map_err(|e| e.to_string())?;
        if bytes.len() > profile_limit {
            return Err("Generated caller finish profile exceeds the bounded resource budget".into());
        }
        Ok(bytes)
    }

    fn verify_profile(
        &self,
        bytes: &[u8],
        root_iri: &str,
        asset_bytes: &[u8],
        archive_bytes: &[u8],
        pin: &[u8; 32],
    ) -> Result<Recovery, String> {
        let profile: Json =
            serde_json::from_slice(bytes).map_err(|e| format!("Finish profile: {e}"))?;
        let object = profile
            .as_object()
            .ok_or("Finish profile must be a JSON object")?;
        let layout_val = object
            .get("layout")
            .ok_or("Finish profile is missing layout")?;
        let layout_obj = layout_val
            .as_object()
            .ok_or("Finish profile layout must be a JSON object")?;

        let nominal_layers = layout_obj
            .get("nominal_layers")
            .and_then(Json::as_array)
            .ok_or("Finish profile layout requires nominal_layers")?;
        if nominal_layers.len() != self.layer_count {
            return Err("Finish profile nominal_layers length disagrees with layer_count".into());
        }
        for &protected_layer in &self.protected_layers {
            let entry = nominal_layers[protected_layer]
                .as_object()
                .ok_or("Nominal layer entry must be a JSON object")?;
            let is_marked_protected = entry.get("protected").and_then(Json::as_bool) == Some(true);
            let delta_um = entry.get("delta_um").and_then(Json::as_f64);
            let direction_deg = entry.get("direction_deg").and_then(Json::as_f64);
            if !is_marked_protected || delta_um != Some(0.0) || direction_deg != Some(0.0) {
                return Err(
                    "Caller print attribution violated a protected layer (non-zero delta_um or orientation)"
                        .into(),
                );
            }
        }

        let slot_layout = layout_obj
            .get("slot_layout")
            .and_then(Json::as_array)
            .ok_or("Finish profile layout requires slot_layout")?;
        if slot_layout.len() != SLOT_COUNT {
            return Err("Finish profile slot_layout requires 512 entries".into());
        }
        for row in slot_layout {
            let pair = row
                .as_array()
                .ok_or("Finish profile slot entry must be [layer, segment]")?;
            if pair.len() != 2 {
                return Err("Finish profile slot entry requires [layer, segment]".into());
            }
            let layer = pair[0]
                .as_u64()
                .and_then(|v| usize::try_from(v).ok())
                .ok_or("Finish profile slot layer must be a non-negative integer")?;
            let segment = pair[1]
                .as_u64()
                .and_then(|v| usize::try_from(v).ok())
                .ok_or("Finish profile slot segment must be a non-negative integer")?;
            if layer >= self.layer_count || segment >= self.segments_per_layer {
                return Err("Finish profile slot falls outside declared layer/segment bounds".into());
            }
            if self.is_protected[layer] {
                return Err("Attribution slot intersects a protected print layer".into());
            }
            if self.vm_yield_permille[layer] >= EXCLUDED_VM_YIELD_PERMILLE {
                return Err(
                    "Attribution slot intersects an excluded von Mises yield stress zone (>= 250 permille)"
                        .into(),
                );
            }
        }

        let expected_layout = self.layout_json(root_iri, asset_bytes, archive_bytes);
        if object.len() != 3 || layout_val != &expected_layout {
            return Err(
                "Finish profile modifies the trusted caller layout, datum settings or calibration"
                    .into(),
            );
        }
        let trusted = hex(pin);
        if object.get("trusted_anchor_sha256").and_then(Json::as_str) != Some(trusted.as_str()) {
            return Err("Finish profile is bound to a different detached anchor".into());
        }
        let observations = object
            .get("observations")
            .and_then(Json::as_array)
            .ok_or("Finish profile requires 512 ordered observations")?;
        decode_observations_packet(observations)
    }
}

impl AssetHost<'_> {
    fn caller_print_attribution(&mut self, verifying: bool, args: &Args) -> Result<Value, String> {
        let source = required(args, "asset")?;
        let archive_handle = required(args, "print_archive")?;
        let creation_graph = required(args, "creation_graph")?;
        let root_iri = text(required(args, "root_iri")?)?.to_owned();
        let detached = required(args, "anchor")?;
        let trusted_sha = required(args, "trusted_anchor_sha256")?;
        let spec = CallerPrintSpec::from_args(args)?;

        let asset_limit = self.limits.resource_bytes.min(CALLER_ASSET_LIMIT);
        let profile_limit = self.limits.resource_bytes.min(CALLER_PROFILE_LIMIT);
        let asset_bytes = {
            let resource = encoded_resource(self, source)?;
            if resource.kind != "10d"
                || resource.bytes.is_empty()
                || resource.bytes.len() > asset_limit
            {
                return Err(
                    "Caller print attribution requires a bounded nonempty .10d asset".into(),
                );
            }
            resource.bytes.clone()
        };
        let archive_bytes = {
            let resource = encoded_resource(self, archive_handle)?;
            if resource.kind != "3mf"
                || resource.bytes.is_empty()
                || resource.bytes.len() > asset_limit
            {
                return Err(
                    "Caller print attribution requires a bounded nonempty .3mf print_archive"
                        .into(),
                );
            }
            resource.bytes.clone()
        };
        let sidecar_input = if verifying {
            let handle = required(args, "finish_profile")?;
            let resource = encoded_resource(self, handle)?;
            if resource.kind != "json"
                || resource.bytes.is_empty()
                || resource.bytes.len() > profile_limit
            {
                return Err(
                    "Caller print verification requires a bounded JSON finish_profile".into(),
                );
            }
            Some(resource.bytes.clone())
        } else {
            None
        };

        let payload_total = asset_bytes
            .len()
            .saturating_add(archive_bytes.len())
            .saturating_add(sidecar_input.as_ref().map_or(0, Vec::len));
        self.charge(
            payload_total
                .saturating_mul(16)
                .saturating_add(spec.layer_count.saturating_mul(64))
                .saturating_add(1_000_000),
            payload_total.saturating_add(512 * 1024),
        )?;

        check_whole_file_crc32c(&asset_bytes)
            .map_err(|error| format!("Caller .10d integrity check failed: {error}"))?;
        SemanticModelBuilder::new(asset_limit)
            .merge_10d(&asset_bytes)
            .map_err(|error| format!("Caller .10d semantic validation failed: {error}"))?;
        let mesh = decode_10d_mesh(&asset_bytes)
            .map_err(|error| format!("Caller .10d mesh decode failed: {error}"))?;
        if mesh.vertex_count() < 3
            || mesh.triangle_count() == 0
            || mesh.positions.iter().flatten().any(|coord| !coord.is_finite())
        {
            return Err(
                "Caller .10d mesh must contain finite vertices and non-empty triangles".into(),
            );
        }
        validate_3mf_archive(&archive_bytes)?;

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
        let mut marker = [0u8; 16];
        marker.copy_from_slice(&pin[..16]);
        let expected_anchor = CreationTreeAnchor {
            carrier: CARRIER_S2,
            digest_128: marker,
            bom_slot: 0,
            governance_flags: 0,
        };

        let sidecar = if let Some(existing) = sidecar_input {
            existing
        } else {
            let packet = encode_anchor(expected_anchor)
                .map_err(|e| format!("Native print anchor encoding: {e:?}"))?;
            spec.encode_profile(
                &root_iri,
                &asset_bytes,
                &archive_bytes,
                &pin,
                &packet,
                profile_limit,
            )?
        };

        let recovery =
            spec.verify_profile(&sidecar, &root_iri, &asset_bytes, &archive_bytes, &pin)?;
        if recovery.anchor != expected_anchor {
            return Err(
                "The recovered caller print-profile anchor differs from the verified detached anchor"
                    .into(),
            );
        }

        let profile_iri = format!("urn:qualia:print-profile:{CALLER_REGISTERED_PROFILE}");
        let receipt = caller_print_receipt(
            &sidecar,
            &root_iri,
            &asset_bytes,
            &archive_bytes,
            &pin,
            &profile_iri,
            &spec,
            &recovery,
            self.limits.resource_bytes,
        )?;
        let marker_hex = hex(&marker);
        Ok(Value::Record(Args::from([
            ("verified".into(), Value::Bool(true)),
            (
                "print_archive".into(),
                self.admit_encoded("3mf", archive_bytes)?,
            ),
            ("finish_profile".into(), self.admit_encoded("json", sidecar)?),
            ("receipt".into(), self.admit_encoded("q42", receipt)?),
            ("lineage_receipt".into(), lineage_receipt),
            (
                "carrier".into(),
                Value::String(CALLER_REGISTERED_PROFILE.into()),
            ),
            ("marker_digest_128".into(), Value::String(marker_hex)),
            (
                "shard_id".into(),
                Value::U64(u64::from(recovery.anchor.shard_id())),
            ),
            (
                "corrected_symbols".into(),
                Value::U64(recovery.corrected_symbols as u64),
            ),
            (
                "erased_symbols".into(),
                Value::U64(recovery.erased_symbols as u64),
            ),
            (
                "protected_layers".into(),
                Value::U64(spec.protected_layers.len() as u64),
            ),
            ("max_protected_deviation_um".into(), Value::U64(0)),
            (
                "eligible_slots".into(),
                Value::U64(spec.total_eligible as u64),
            ),
            ("layer_count".into(), Value::U64(spec.layer_count as u64)),
            (
                "segments_per_layer".into(),
                Value::U64(spec.segments_per_layer as u64),
            ),
        ])))
    }
}

fn validate_3mf_archive(bytes: &[u8]) -> Result<(), String> {
    const LOCAL_SIG: u32 = 0x0403_4b50;
    const CD_SIG: u32 = 0x0201_4b50;
    const EOCD_SIG: u32 = 0x0605_4b50;

    let read_u16 = |offset: usize| -> Result<u16, String> {
        let slice = bytes
            .get(offset..offset + 2)
            .ok_or("Truncated 3MF ZIP header")?;
        Ok(u16::from_le_bytes([slice[0], slice[1]]))
    };
    let read_u32 = |offset: usize| -> Result<u32, String> {
        let slice = bytes
            .get(offset..offset + 4)
            .ok_or("Truncated 3MF ZIP header")?;
        Ok(u32::from_le_bytes([slice[0], slice[1], slice[2], slice[3]]))
    };

    if bytes.len() < 22 || !bytes.starts_with(b"PK\x03\x04") {
        return Err("Print archive must be a valid 3MF ZIP package".into());
    }
    let min_pos = bytes.len().saturating_sub(65_536 + 22);
    let eocd_pos = (min_pos..=bytes.len() - 22)
        .rev()
        .find(|&pos| {
            read_u32(pos) == Ok(EOCD_SIG)
                && read_u16(pos + 20)
                    .ok()
                    .is_some_and(|comment| pos + 22 + usize::from(comment) == bytes.len())
        })
        .ok_or("3MF print archive is missing a valid ZIP end-of-central-directory record")?;

    let disk = read_u16(eocd_pos + 4)?;
    let cd_disk = read_u16(eocd_pos + 6)?;
    let entries_disk = read_u16(eocd_pos + 8)?;
    let total_entries = read_u16(eocd_pos + 10)?;
    let cd_size = read_u32(eocd_pos + 12)? as usize;
    let cd_offset = read_u32(eocd_pos + 16)? as usize;
    if disk != 0 || cd_disk != 0 || entries_disk != total_entries || total_entries == 0 {
        return Err("3MF print archive must be a non-empty single-disk ZIP".into());
    }
    let cd_end = cd_offset
        .checked_add(cd_size)
        .filter(|&end| end <= eocd_pos)
        .ok_or("3MF print archive has an out-of-bounds ZIP central directory")?;

    let mut cd_cur = cd_offset;
    let mut has_content_types = false;
    let mut has_rels = false;
    let mut has_model = false;

    for _ in 0..total_entries {
        if cd_cur + 46 > cd_end || read_u32(cd_cur)? != CD_SIG {
            return Err("3MF print archive contains a malformed ZIP central directory record".into());
        }
        let comp_method = read_u16(cd_cur + 10)?;
        let expected_crc = read_u32(cd_cur + 16)?;
        let comp_size = read_u32(cd_cur + 20)? as usize;
        let uncomp_size = read_u32(cd_cur + 24)? as usize;
        let name_len = read_u16(cd_cur + 28)? as usize;
        let extra_len = read_u16(cd_cur + 30)? as usize;
        let comment_len = read_u16(cd_cur + 32)? as usize;
        let local_offset = read_u32(cd_cur + 42)? as usize;

        let name_start = cd_cur + 46;
        let name_end = name_start + name_len;
        let record_end = name_end + extra_len + comment_len;
        if record_end > cd_end {
            return Err("3MF print archive central directory entry overflows table".into());
        }
        let name_bytes = bytes
            .get(name_start..name_end)
            .ok_or("3MF ZIP entry name out of bounds")?;
        let name = std::str::from_utf8(name_bytes)
            .map_err(|_| "3MF ZIP entry name must be valid UTF-8")?
            .trim_start_matches('/');
        cd_cur = record_end;

        if local_offset + 30 > cd_offset || read_u32(local_offset)? != LOCAL_SIG {
            return Err("3MF print archive has an invalid ZIP local file header".into());
        }
        let loc_name_len = read_u16(local_offset + 26)? as usize;
        let loc_extra_len = read_u16(local_offset + 28)? as usize;
        let data_offset = local_offset + 30 + loc_name_len + loc_extra_len;
        let payload_len = if comp_method == 0 {
            if comp_size != uncomp_size {
                return Err("3MF STORED ZIP entry size mismatch".into());
            }
            uncomp_size
        } else {
            comp_size
        };
        let data_end = data_offset
            .checked_add(payload_len)
            .filter(|&end| end <= cd_offset)
            .ok_or("3MF ZIP entry payload overflows archive bounds")?;
        let entry_data = &bytes[data_offset..data_end];
        if comp_method == 0 && chronicle_office_codecs::zip::crc32(entry_data) != expected_crc {
            return Err("3MF print archive failed ZIP CRC-32 integrity check".into());
        }

        if name == "[Content_Types].xml" {
            has_content_types = true;
        } else if name == "_rels/.rels" {
            has_rels = true;
        } else if name == "3D/3dmodel.model" || (name.starts_with("3D/") && name.ends_with(".model")) {
            if comp_method == 0 {
                let model_xml = std::str::from_utf8(entry_data)
                    .map_err(|_| "3MF model XML must be UTF-8")?;
                if !model_xml.contains("<model")
                    || !model_xml.contains("<mesh")
                    || !model_xml.contains("<vertices")
                    || !model_xml.contains("<triangles")
                {
                    return Err("3MF model part is missing required <model>/<mesh> geometry".into());
                }
            }
            has_model = true;
        }
    }

    if cd_cur != cd_end || !has_content_types || !has_rels || !has_model {
        return Err(
            "3MF print archive is missing required OPC parts ([Content_Types].xml, _rels/.rels, 3D/*.model)"
                .into(),
        );
    }
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn caller_print_receipt(
    sidecar: &[u8],
    root_iri: &str,
    asset_bytes: &[u8],
    archive_bytes: &[u8],
    pin: &[u8; 32],
    profile_iri: &str,
    spec: &CallerPrintSpec,
    recovery: &Recovery,
    limit: usize,
) -> Result<Vec<u8>, String> {
    let profile = digest_iri(sidecar);
    let mut graph = ReceiptGraph::new(CALLER_RECEIPT_CONTEXT);
    graph.fact(
        &profile,
        RDF_TYPE,
        &format!("{PROVENANCE}VerifiedCallerPrintAttribution"),
    )?;
    for (predicate, object) in [
        ("carrierProfile", profile_iri.to_owned()),
        ("creationRoot", root_iri.to_owned()),
        ("source10dDigest", digest_iri(asset_bytes)),
        ("printArchiveDigest", digest_iri(archive_bytes)),
        ("trustedAnchorDigest", format!("urn:sha256:{}", hex(pin))),
        (
            "markerDigest128",
            format!(
                "urn:qualia:anchor-digest-128:{}",
                hex(&recovery.anchor.digest_128)
            ),
        ),
        (
            "shardId",
            format!("urn:qualia:kanon-shard:{:03x}", recovery.anchor.shard_id()),
        ),
        (
            "stressWitness",
            format!("urn:qualia:print-stress-domain:{CALLER_STRESS_WITNESS}"),
        ),
        ("protectedDeviation", "urn:qualia:micrometre:0".into()),
        (
            "protectedLayerCount",
            format!("urn:qualia:integer:{}", spec.protected_layers.len()),
        ),
        (
            "layerCount",
            format!("urn:qualia:integer:{}", spec.layer_count),
        ),
        (
            "segmentsPerLayer",
            format!("urn:qualia:integer:{}", spec.segments_per_layer),
        ),
        (
            "correctedSymbolCount",
            format!("urn:qualia:integer:{}", recovery.corrected_symbols),
        ),
        (
            "erasedSymbolCount",
            format!("urn:qualia:integer:{}", recovery.erased_symbols),
        ),
    ] {
        graph.fact(&profile, &format!("{PROVENANCE}{predicate}"), &object)?;
    }
    graph.seal(limit)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{AssetWorkspace, Resource, ToolLimits};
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

    fn build_caller_print_inputs(
        host: &mut AssetHost<'_>,
        mesh: &Mesh,
        root_iri: &str,
    ) -> (Value, Value, Value, Value, Value) {
        let legacy = compile_mesh_to_10d(mesh).unwrap();
        let holo = upgrade_legacy_10d_to_holographic_v2(
            &legacy,
            root_iri,
            1,
            [0.0, 3.0, 2.0, 0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 0.5],
        )
        .unwrap();
        let asset = host.admit_encoded("10d", holo).unwrap();

        let mut print_mesh = MeshIR::empty();
        print_mesh.positions = mesh.positions.iter().map(|p| p.map(|v| v * 1000.0)).collect();
        print_mesh.indices = mesh.triangles.iter().flatten().copied().collect();
        print_mesh.recompute_bounds_and_hash();
        let mut archive_buf = vec![0u8; 512 * 1024];
        let written = mesh_ir_to_3mf(&print_mesh, &mut archive_buf).unwrap();
        archive_buf.truncate(written);
        let print_archive = host.admit_encoded("3mf", archive_buf).unwrap();

        let mut graph = ReceiptGraph::new("urn:qualia:test:print-creation-graph:v1");
        graph
            .fact(root_iri, RDF_TYPE, &format!("{PROVENANCE}CallerPrintArtifact"))
            .unwrap();
        graph
            .fact(
                root_iri,
                &format!("{PROVENANCE}carrierProfile"),
                &format!("urn:qualia:print-profile:{CALLER_REGISTERED_PROFILE}"),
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
        let sealed_rec = record(&sealed).unwrap();
        (
            asset,
            print_archive,
            creation_graph,
            sealed_rec["anchor"].clone(),
            sealed_rec["anchor_sha256"].clone(),
        )
    }

    #[test]
    fn fixture_public_print_round_trip_remains_backward_compatible() {
        let limits = ToolLimits::default();
        let cancel = AtomicBool::new(false);

        let mut prep_host = test_host(&limits, &cancel, &[]);
        let prepared = prep_host
            .embed_physical_print_stego(&Args::from([(
                "mode".into(),
                Value::String("prepare_public_print_fixture".into()),
            )]))
            .unwrap();
        let prep = record(&prepared).unwrap();
        let asset_bytes = encoded_resource(&prep_host, &prep["asset"]).unwrap().bytes.clone();
        let archive_bytes = encoded_resource(&prep_host, &prep["print_archive"])
            .unwrap()
            .bytes
            .clone();
        let graph_bytes = encoded_resource(&prep_host, &prep["creation_graph"])
            .unwrap()
            .bytes
            .clone();
        let root_iri = prep["root_iri"].clone();

        let anchor_rec = prep_host
            .encode_creation_tree_payload(&Args::from([
                (
                    "mode".into(),
                    Value::String("seal_detached_creation_anchor".into()),
                ),
                ("asset".into(), prep["asset"].clone()),
                ("creation_graph".into(), prep["creation_graph"].clone()),
                ("root_iri".into(), root_iri),
            ]))
            .unwrap();
        let anchor_rec = record(&anchor_rec).unwrap();
        let anchor_bytes = encoded_resource(&prep_host, &anchor_rec["anchor"])
            .unwrap()
            .bytes
            .clone();
        let trusted_sha = anchor_rec["anchor_sha256"].clone();

        let mut embed_host = test_host(&limits, &cancel, &[]);
        let asset_e = embed_host.admit_encoded("10d", asset_bytes.clone()).unwrap();
        let graph_e = embed_host.admit_encoded("q42", graph_bytes.clone()).unwrap();
        let anchor_e = embed_host.admit_encoded("q42", anchor_bytes.clone()).unwrap();
        let embedded = embed_host
            .embed_physical_print_stego(&Args::from([
                (
                    "mode".into(),
                    Value::String("embed_public_print_anchor".into()),
                ),
                ("asset".into(), asset_e),
                ("creation_graph".into(), graph_e),
                ("anchor".into(), anchor_e),
                ("trusted_anchor_sha256".into(), trusted_sha.clone()),
            ]))
            .unwrap();
        let emb = record(&embedded).unwrap();
        assert_eq!(emb.get("verified"), Some(&Value::Bool(true)));
        assert_eq!(emb.get("max_protected_deviation_um"), Some(&Value::U64(0)));
        let profile_bytes = encoded_resource(&embed_host, &emb["finish_profile"])
            .unwrap()
            .bytes
            .clone();

        let mut verify_host = test_host(&limits, &cancel, &[]);
        let asset_v = verify_host.admit_encoded("10d", asset_bytes).unwrap();
        let graph_v = verify_host.admit_encoded("q42", graph_bytes).unwrap();
        let anchor_v = verify_host.admit_encoded("q42", anchor_bytes).unwrap();
        let archive_v = verify_host.admit_encoded("3mf", archive_bytes).unwrap();
        let profile_v = verify_host.admit_encoded("json", profile_bytes).unwrap();
        let verified = verify_host
            .embed_physical_print_stego(&Args::from([
                (
                    "mode".into(),
                    Value::String("verify_public_print_anchor".into()),
                ),
                ("asset".into(), asset_v),
                ("creation_graph".into(), graph_v),
                ("anchor".into(), anchor_v),
                ("trusted_anchor_sha256".into(), trusted_sha),
                ("print_archive".into(), archive_v),
                ("finish_profile".into(), profile_v),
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
    fn caller_print_round_trips_non_fixture_cylinder_and_box_respecting_protected_and_stress_gates()
    {
        let limits = ToolLimits::default();
        let cancel = AtomicBool::new(false);
        let mut host = test_host(&limits, &cancel, &[]);

        // Non-fixture cylinder geometry.
        let cyl = cylinder(0.02, 0.03, 24).unwrap();
        let root_iri = "urn:qualia:caller:cylinder-print:v1";
        let (asset, print_archive, creation_graph, anchor, trusted_sha) =
            build_caller_print_inputs(&mut host, &cyl, root_iri);

        let layer_count = 80usize;
        let segments_per_layer = 16usize;
        let protected_layers = Value::List(vec![
            Value::U64(0),
            Value::U64(1),
            Value::U64(2),
            Value::U64(79),
        ]);
        let vm_yield: Vec<Value> = (0..layer_count)
            .map(|layer| {
                if (3..=12).contains(&layer) {
                    Value::U64(280) // >= 250 -> excluded
                } else {
                    Value::U64(120)
                }
            })
            .collect();

        let embedded = host
            .embed_physical_print_stego(&Args::from([
                (
                    "mode".into(),
                    Value::String("embed_caller_print_anchor".into()),
                ),
                ("asset".into(), asset.clone()),
                ("print_archive".into(), print_archive.clone()),
                ("creation_graph".into(), creation_graph.clone()),
                ("root_iri".into(), Value::String(root_iri.into())),
                ("anchor".into(), anchor.clone()),
                ("trusted_anchor_sha256".into(), trusted_sha.clone()),
                ("layer_count".into(), Value::U64(layer_count as u64)),
                ("protected_layers".into(), protected_layers.clone()),
                (
                    "segments_per_layer".into(),
                    Value::U64(segments_per_layer as u64),
                ),
                (
                    "layer_vm_yield_permille".into(),
                    Value::List(vm_yield.clone()),
                ),
            ]))
            .unwrap();
        let emb = record(&embedded).unwrap();
        assert_eq!(emb.get("verified"), Some(&Value::Bool(true)));
        assert_eq!(emb.get("max_protected_deviation_um"), Some(&Value::U64(0)));
        assert_eq!(emb.get("protected_layers"), Some(&Value::U64(4)));

        let pin: [u8; 32] =
            Sha256::digest(&encoded_resource(&host, &anchor).unwrap().bytes).into();
        let mut digest_128 = [0u8; 16];
        digest_128.copy_from_slice(&pin[..16]);
        let expected_shard = CreationTreeAnchor {
            carrier: CARRIER_S2,
            digest_128,
            bom_slot: 0,
            governance_flags: 0,
        }
        .shard_id();
        assert_eq!(emb.get("shard_id"), Some(&Value::U64(u64::from(expected_shard))));

        let finish_profile = emb["finish_profile"].clone();
        let profile_json: Json =
            serde_json::from_slice(&encoded_resource(&host, &finish_profile).unwrap().bytes)
                .unwrap();
        let slot_layout = profile_json["layout"]["slot_layout"].as_array().unwrap();
        assert_eq!(slot_layout.len(), SLOT_COUNT);
        for row in slot_layout {
            let layer = row[0].as_u64().unwrap() as usize;
            assert!(!matches!(layer, 0 | 1 | 2 | 79));
            assert!(!(3..=12).contains(&layer));
        }

        // Verify with slight measurement noise and erasures inside RS(64,32) budget.
        let mut noisy_profile = profile_json;
        let obs = noisy_profile["observations"].as_array_mut().unwrap();
        // Flip 2 bits (2 symbol errors) and erase 4 symbols (4 * 2 + 4 = 12 <= 32).
        for idx in [0usize, 8] {
            let cur = obs[idx].as_array().unwrap();
            let dir = cur[0].as_i64().unwrap();
            obs[idx] = if dir == 0 {
                json!([90, 10])
            } else {
                json!([0, -10])
            };
        }
        for sym in 16..20 {
            obs[sym * 8] = Json::Null;
        }
        let noisy_bytes = serde_json::to_vec(&noisy_profile).unwrap();
        let noisy_handle = host.admit_encoded("json", noisy_bytes).unwrap();

        let verified = host
            .embed_physical_print_stego(&Args::from([
                (
                    "mode".into(),
                    Value::String("verify_caller_print_anchor".into()),
                ),
                ("asset".into(), asset),
                ("print_archive".into(), print_archive),
                ("creation_graph".into(), creation_graph),
                ("root_iri".into(), Value::String(root_iri.into())),
                ("anchor".into(), anchor),
                ("trusted_anchor_sha256".into(), trusted_sha),
                ("layer_count".into(), Value::U64(layer_count as u64)),
                ("protected_layers".into(), protected_layers),
                (
                    "segments_per_layer".into(),
                    Value::U64(segments_per_layer as u64),
                ),
                ("layer_vm_yield_permille".into(), Value::List(vm_yield)),
                ("finish_profile".into(), noisy_handle),
            ]))
            .unwrap();
        let ver = record(&verified).unwrap();
        assert_eq!(ver.get("verified"), Some(&Value::Bool(true)));
        assert_eq!(ver.get("shard_id"), Some(&Value::U64(u64::from(expected_shard))));
        assert_eq!(ver.get("max_protected_deviation_um"), Some(&Value::U64(0)));
        assert_eq!(ver.get("corrected_symbols"), Some(&Value::U64(2)));
        assert_eq!(ver.get("erased_symbols"), Some(&Value::U64(4)));
        assert!(record(&ver["receipt"]).is_ok());

        // Second non-fixture geometry: box_mesh round-trip.
        let box_g = box_mesh(0.04, 0.03, 0.025).unwrap();
        let box_root = "urn:qualia:caller:box-print:v1";
        let (box_asset, box_3mf, box_graph, box_anchor, box_sha) =
            build_caller_print_inputs(&mut host, &box_g, box_root);
        let box_layers = 40usize;
        let box_segments = 16usize;
        let box_yield = Value::List(vec![Value::U64(50); box_layers]);
        let box_emb = host
            .embed_physical_print_stego(&Args::from([
                (
                    "mode".into(),
                    Value::String("embed_caller_print_anchor".into()),
                ),
                ("asset".into(), box_asset.clone()),
                ("print_archive".into(), box_3mf.clone()),
                ("creation_graph".into(), box_graph.clone()),
                ("root_iri".into(), Value::String(box_root.into())),
                ("anchor".into(), box_anchor.clone()),
                ("trusted_anchor_sha256".into(), box_sha.clone()),
                ("layer_count".into(), Value::U64(box_layers as u64)),
                ("protected_layers".into(), Value::List(vec![Value::U64(0)])),
                ("segments_per_layer".into(), Value::U64(box_segments as u64)),
                ("layer_vm_yield_permille".into(), box_yield.clone()),
            ]))
            .unwrap();
        let box_fp = record(&box_emb).unwrap()["finish_profile"].clone();
        let box_ver = host
            .embed_physical_print_stego(&Args::from([
                (
                    "mode".into(),
                    Value::String("verify_caller_print_anchor".into()),
                ),
                ("asset".into(), box_asset),
                ("print_archive".into(), box_3mf),
                ("creation_graph".into(), box_graph),
                ("root_iri".into(), Value::String(box_root.into())),
                ("anchor".into(), box_anchor),
                ("trusted_anchor_sha256".into(), box_sha),
                ("layer_count".into(), Value::U64(box_layers as u64)),
                ("protected_layers".into(), Value::List(vec![Value::U64(0)])),
                ("segments_per_layer".into(), Value::U64(box_segments as u64)),
                ("layer_vm_yield_permille".into(), box_yield),
                ("finish_profile".into(), box_fp),
            ]))
            .unwrap();
        assert_eq!(record(&box_ver).unwrap().get("verified"), Some(&Value::Bool(true)));
    }

    #[test]
    fn caller_print_rejects_mutated_protected_layers_yield_gate_and_insufficient_slots() {
        let limits = ToolLimits::default();
        let cancel = AtomicBool::new(false);
        let mut host = test_host(&limits, &cancel, &[]);

        let box_g = box_mesh(0.03, 0.03, 0.02).unwrap();
        let root_iri = "urn:qualia:caller:stress-test:v1";
        let (asset, print_archive, creation_graph, anchor, trusted_sha) =
            build_caller_print_inputs(&mut host, &box_g, root_iri);

        let layer_count = 40usize;
        let segments_per_layer = 16usize;
        let protected_layers = Value::List(vec![Value::U64(0), Value::U64(1)]);

        // 1. vm_yield_permille >= 250 leaves insufficient slots (27 * 16 = 432 < 512).
        let starved_yield = Value::List(
            (0..layer_count)
                .map(|l| Value::U64(if (2..=12).contains(&l) { 250 } else { 100 }))
                .collect(),
        );
        let err = host
            .embed_physical_print_stego(&Args::from([
                (
                    "mode".into(),
                    Value::String("embed_caller_print_anchor".into()),
                ),
                ("asset".into(), asset.clone()),
                ("print_archive".into(), print_archive.clone()),
                ("creation_graph".into(), creation_graph.clone()),
                ("root_iri".into(), Value::String(root_iri.into())),
                ("anchor".into(), anchor.clone()),
                ("trusted_anchor_sha256".into(), trusted_sha.clone()),
                ("layer_count".into(), Value::U64(layer_count as u64)),
                ("protected_layers".into(), protected_layers.clone()),
                (
                    "segments_per_layer".into(),
                    Value::U64(segments_per_layer as u64),
                ),
                ("layer_vm_yield_permille".into(), starved_yield),
            ]))
            .unwrap_err();
        assert!(err.contains("eligible low-stress, non-protected slots"), "got {err}");

        // 2. Embed with sufficient low-stress layers.
        let ok_yield: Vec<Value> = (0..layer_count).map(|_| Value::U64(80)).collect();
        let embedded = host
            .embed_physical_print_stego(&Args::from([
                (
                    "mode".into(),
                    Value::String("embed_caller_print_anchor".into()),
                ),
                ("asset".into(), asset.clone()),
                ("print_archive".into(), print_archive.clone()),
                ("creation_graph".into(), creation_graph.clone()),
                ("root_iri".into(), Value::String(root_iri.into())),
                ("anchor".into(), anchor.clone()),
                ("trusted_anchor_sha256".into(), trusted_sha.clone()),
                ("layer_count".into(), Value::U64(layer_count as u64)),
                ("protected_layers".into(), protected_layers.clone()),
                (
                    "segments_per_layer".into(),
                    Value::U64(segments_per_layer as u64),
                ),
                (
                    "layer_vm_yield_permille".into(),
                    Value::List(ok_yield.clone()),
                ),
            ]))
            .unwrap();
        let finish_profile = record(&embedded).unwrap()["finish_profile"].clone();
        let base_json: Json =
            serde_json::from_slice(&encoded_resource(&host, &finish_profile).unwrap().bytes)
                .unwrap();

        // 3. Mutate a protected layer's delta_um in finish_profile -> must fail closed.
        let mut mutated_delta = base_json.clone();
        mutated_delta["layout"]["nominal_layers"][0]["delta_um"] = json!(5.0);
        let mutated_delta_h = host
            .admit_encoded("json", serde_json::to_vec(&mutated_delta).unwrap())
            .unwrap();
        let err = host
            .embed_physical_print_stego(&Args::from([
                (
                    "mode".into(),
                    Value::String("verify_caller_print_anchor".into()),
                ),
                ("asset".into(), asset.clone()),
                ("print_archive".into(), print_archive.clone()),
                ("creation_graph".into(), creation_graph.clone()),
                ("root_iri".into(), Value::String(root_iri.into())),
                ("anchor".into(), anchor.clone()),
                ("trusted_anchor_sha256".into(), trusted_sha.clone()),
                ("layer_count".into(), Value::U64(layer_count as u64)),
                ("protected_layers".into(), protected_layers.clone()),
                (
                    "segments_per_layer".into(),
                    Value::U64(segments_per_layer as u64),
                ),
                (
                    "layer_vm_yield_permille".into(),
                    Value::List(ok_yield.clone()),
                ),
                ("finish_profile".into(), mutated_delta_h),
            ]))
            .unwrap_err();
        assert!(err.contains("violated a protected layer"), "got {err}");

        // 4. Move an attribution slot onto a protected layer -> must fail closed.
        let mut mutated_slot = base_json.clone();
        mutated_slot["layout"]["slot_layout"][0][0] = json!(0);
        let mutated_slot_h = host
            .admit_encoded("json", serde_json::to_vec(&mutated_slot).unwrap())
            .unwrap();
        let err = host
            .embed_physical_print_stego(&Args::from([
                (
                    "mode".into(),
                    Value::String("verify_caller_print_anchor".into()),
                ),
                ("asset".into(), asset.clone()),
                ("print_archive".into(), print_archive.clone()),
                ("creation_graph".into(), creation_graph.clone()),
                ("root_iri".into(), Value::String(root_iri.into())),
                ("anchor".into(), anchor.clone()),
                ("trusted_anchor_sha256".into(), trusted_sha.clone()),
                ("layer_count".into(), Value::U64(layer_count as u64)),
                ("protected_layers".into(), protected_layers.clone()),
                (
                    "segments_per_layer".into(),
                    Value::U64(segments_per_layer as u64),
                ),
                (
                    "layer_vm_yield_permille".into(),
                    Value::List(ok_yield.clone()),
                ),
                ("finish_profile".into(), mutated_slot_h),
            ]))
            .unwrap_err();
        assert!(err.contains("intersects a protected print layer"), "got {err}");

        // 5. Verify with an updated vm_yield where a layer holding a slot hits 250 -> must fail closed.
        let used_layer = base_json["layout"]["slot_layout"][0][0].as_u64().unwrap() as usize;
        let mut bumped_yield = ok_yield;
        bumped_yield[used_layer] = Value::U64(EXCLUDED_VM_YIELD_PERMILLE as u64);
        let err = host
            .embed_physical_print_stego(&Args::from([
                (
                    "mode".into(),
                    Value::String("verify_caller_print_anchor".into()),
                ),
                ("asset".into(), asset),
                ("print_archive".into(), print_archive),
                ("creation_graph".into(), creation_graph),
                ("root_iri".into(), Value::String(root_iri.into())),
                ("anchor".into(), anchor),
                ("trusted_anchor_sha256".into(), trusted_sha),
                ("layer_count".into(), Value::U64(layer_count as u64)),
                ("protected_layers".into(), protected_layers),
                (
                    "segments_per_layer".into(),
                    Value::U64(segments_per_layer as u64),
                ),
                ("layer_vm_yield_permille".into(), Value::List(bumped_yield)),
                ("finish_profile".into(), finish_profile),
            ]))
            .unwrap_err();
        assert!(err.contains("von Mises yield"), "got {err}");

        // 6. Malformed .3mf print archive must fail closed without panicking.
        let bad_3mf = host.admit_encoded("3mf", b"PK\x03\x04corrupt".to_vec()).unwrap();
        let bad_asset = box_asset_err_check(&mut host);
        let dummy_graph = host.admit_encoded("q42", vec![0u8; 8]).unwrap();
        let dummy_anchor = host.admit_encoded("q42", vec![0u8; 8]).unwrap();
        let err = host
            .embed_physical_print_stego(&Args::from([
                (
                    "mode".into(),
                    Value::String("embed_caller_print_anchor".into()),
                ),
                ("asset".into(), bad_asset),
                ("print_archive".into(), bad_3mf),
                ("creation_graph".into(), dummy_graph),
                ("root_iri".into(), Value::String(root_iri.into())),
                ("anchor".into(), dummy_anchor),
                ("trusted_anchor_sha256".into(), Value::String("0".repeat(64))),
                ("layer_count".into(), Value::U64(layer_count as u64)),
                ("protected_layers".into(), Value::List(vec![Value::U64(0)])),
                ("segments_per_layer".into(), Value::U64(segments_per_layer as u64)),
                (
                    "layer_vm_yield_permille".into(),
                    Value::List((0..layer_count).map(|_| Value::U64(10)).collect()),
                ),
            ]))
            .unwrap_err();
        assert!(err.contains("3MF"), "got {err}");
    }

    fn box_asset_err_check(host: &mut AssetHost<'_>) -> Value {
        let g = box_mesh(0.02, 0.02, 0.02).unwrap();
        let legacy = compile_mesh_to_10d(&g).unwrap();
        let holo = upgrade_legacy_10d_to_holographic_v2(
            &legacy,
            "urn:qualia:caller:corrupt-3mf-check:v1",
            1,
            [0.0, 3.0, 2.0, 0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 0.5],
        )
        .unwrap();
        host.admit_encoded("10d", holo).unwrap()
    }
}
