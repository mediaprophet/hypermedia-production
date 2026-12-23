//! Hardware-only native offscreen scene rendering with retained 10D admission.
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

use crate::{Args, AssetHost, Value};

#[cfg(all(feature = "gpu-vbd-contact", not(target_arch = "wasm32")))]
use crate::{
    artifact::{FieldLattice, HmcWorkspaceView, LatticeSamples, RadianceLattice},
    fields, integer, list, number, record, required, text, vector, TypedArtifact,
};

impl AssetHost<'_> {
    pub(crate) fn render_gpu_hybrid(&mut self, args: &Args) -> Result<Value, String> {
        render(self, args)
    }
}

#[cfg(not(all(feature = "gpu-vbd-contact", not(target_arch = "wasm32"))))]
fn render(_host: &mut AssetHost<'_>, _args: &Args) -> Result<Value, String> {
    Err(
        "CapabilityUnavailable: native hardware rendering requires the gpu-vbd-contact feature"
            .into(),
    )
}

#[cfg(all(feature = "gpu-vbd-contact", not(target_arch = "wasm32")))]
fn render(host: &mut AssetHost<'_>, args: &Args) -> Result<Value, String> {
    use qualia_core_db::bundle::{BundleReadLimits, BundleReader};
    use qualia_core_db::render::{
        gpu::PortalGpu,
        portal_load_10d::{
            assembly_residency_digest, decode_hmc_leaf_assembly, decode_load_10d,
            upload_load_10d_to_gpu, Load10dGpuBuffers, LoadAssemblyGpuBuffers,
        },
        telemetry::SystemTelemetry,
    };
    use std::sync::Arc;

    use crate::hmc_pack_and_diff::encoded_resource;

    enum Drawing {
        Standalone(Load10dGpuBuffers),
        Assembly(LoadAssemblyGpuBuffers),
    }

    fields(
        args,
        &[
            "source",
            "entry",
            "resolution",
            "quality_profile",
            "camera",
            "clear_linear_rgba",
        ],
    )?;
    let [w, h] = list(required(args, "resolution")?)? else {
        return Err("GPU hybrid resolution must be [width,height]".into());
    };
    let (w, h) = (integer(w, "width")?, integer(h, "height")?);
    let profile = args
        .get("quality_profile")
        .map(text)
        .transpose()?
        .unwrap_or("preview");
    let maximum = match profile {
        "preview" => 1024,
        "production16" => 4096,
        _ => return Err("Quality profile must be preview or production16".into()),
    };
    if !(1..=maximum).contains(&w) || !(1..=maximum).contains(&h) {
        return Err(format!(
            "GPU hybrid resolution must be within 1..={maximum}"
        ));
    }
    let pixel_count = w * h;
    if pixel_count * 4 > host.limits.resource_bytes {
        return Err("GPU hybrid RGBA8 output exceeds the resource budget".into());
    }
    let camera = record(required(args, "camera")?)?;
    fields(camera, &["yaw_rad", "pitch_rad", "zoom", "target"])?;
    let yaw = number(camera, "yaw_rad", 0.0)?;
    let pitch = number(camera, "pitch_rad", 0.25)?;
    let zoom = number(camera, "zoom", 3.5)?;
    let target = camera
        .get("target")
        .map(vector::<3>)
        .transpose()?
        .unwrap_or([0.0; 3]);
    if yaw.abs() > std::f64::consts::TAU
        || !(-1.45..=1.45).contains(&pitch)
        || !(0.05..=5000.0).contains(&zoom)
        || target.iter().any(|p| !(-10_000.0..=10_000.0).contains(p))
    {
        return Err("GPU hybrid camera is outside the admitted native orbit range".into());
    }
    let clear = args
        .get("clear_linear_rgba")
        .map(vector::<4>)
        .transpose()?
        .unwrap_or([0.0, 0.0, 0.0, 1.0]);
    if clear.iter().any(|p| !(0.0..=1.0).contains(p)) {
        return Err("Clear color must be finite linear RGBA in [0,1]".into());
    }
    host.charge(pixel_count * 24, pixel_count * 8)?;
    let source = required(args, "source")?;
    let entry = args.get("entry").map(text).transpose()?;
    let (kind, source_bytes) = match host.workspace.typed(source) {
        Ok(TypedArtifact::SceneGraph10d(_)) => {
            return Err(
                "A typed scene graph requires its sealed HMC to resolve retained leaf dependencies"
                    .into(),
            );
        }
        Ok(TypedArtifact::HmcBundle(bundle)) => match bundle.as_ref() {
            HmcWorkspaceView::Sealed(bytes) => ("hmc", bytes.as_ref()),
            HmcWorkspaceView::Staged(_) => {
                return Err("GPU hybrid rendering requires a sealed HMC".into())
            }
        },
        Ok(TypedArtifact::FieldLattice(field)) => match field.as_ref() {
            FieldLattice::TenD(fields) => ("10d", fields.as_10d_bytes()),
            _ => return Err("GPU hybrid rendering requires a 10D field lattice".into()),
        },
        _ => {
            let resource = encoded_resource(host, source)?;
            (resource.kind.as_str(), resource.bytes.as_slice())
        }
    };
    if source_bytes.len() > host.limits.resource_bytes || source_bytes.len() > 128 * 1024 * 1024 {
        return Err("GPU hybrid source exceeds the admitted cold resource budget".into());
    }
    let (drawing, source_frame, resolved_textures) = match (kind, entry) {
        ("10d", None) => {
            require_standalone(source_bytes)?;
            let mesh = decode_load_10d(source_bytes)?;
            if mesh.governance_refused {
                return Err("GPU hybrid source is governance-refused".into());
            }
            let textures = resolve_hybrid_textures(host, source, None, &mesh.materials)?;
            (Drawing::Standalone(mesh), "portal_orbit", textures)
        }
        ("hmc", Some(key)) => {
            let bundle = BundleReader::parse_with_limits(
                source_bytes,
                BundleReadLimits {
                    file_bytes: host.limits.resource_bytes,
                    entries: host.limits.resources,
                    ..BundleReadLimits::default()
                },
            )
            .map_err(|e| format!("GPU hybrid HMC admission: {e}"))?;
            let metadata = bundle
                .entry(key)
                .filter(|entry| entry.kind == "10d")
                .ok_or("GPU hybrid HMC entry must identify a 10D asset")?;
            if !bundle.verify_entry(key) {
                return Err("GPU hybrid HMC entry digest mismatch".into());
            }
            let data = bundle
                .get(key)
                .ok_or("GPU hybrid HMC entry is missing its bytes")?;
            let entry_sha256: [u8; 32] = metadata
                .sha256
                .as_slice()
                .try_into()
                .map_err(|_| "GPU hybrid HMC entry sha256 must be 32 bytes")?;
            if assembly_residency_digest(&bundle, data, entry_sha256)?.is_some() {
                let assembly = decode_hmc_leaf_assembly(&bundle, key)?;
                let textures =
                    resolve_hybrid_textures(host, source, Some(&bundle), &assembly.materials)?;
                (Drawing::Assembly(assembly), "authored_assembly", textures)
            } else {
                let mesh = decode_load_10d(data)?;
                if mesh.governance_refused {
                    return Err("GPU hybrid source is governance-refused".into());
                }
                let textures =
                    resolve_hybrid_textures(host, source, Some(&bundle), &mesh.materials)?;
                (Drawing::Standalone(mesh), "portal_orbit", textures)
            }
        }
        _ => return Err(
            "GPU hybrid source must be a standalone retained 10d or an HMC with its 10d entry key"
                .into(),
        ),
    };
    let (materials, triangles) = match &drawing {
        Drawing::Standalone(mesh) => (&mesh.materials, mesh.triangle_count),
        Drawing::Assembly(mesh) => (&mesh.materials, mesh.triangle_count),
    };
    if triangles == 0 {
        return Err("GPU hybrid source has no renderable triangles".into());
    }
    let texture_bytes: usize = resolved_textures
        .iter()
        .try_fold(0usize, |acc, tex| acc.checked_add(tex.rgba8.len()))
        .ok_or("GPU hybrid decoded texture size overflow")?;
    host.charge(
        (triangles as usize)
            .saturating_mul(60)
            .saturating_add(texture_bytes / 4),
        (triangles as usize)
            .saturating_mul(160)
            .saturating_add(pixel_count * 8)
            .saturating_add(texture_bytes),
    )?;
    let mut renderer = PortalGpu::new_offscreen_shared_hardware(w as u32, h as u32)?;
    let [r, g, b, a] = clear;
    renderer.set_clear_color(r, g, b, a);
    let [x, y, z] = target.map(|v| v as f32);
    renderer.set_camera_target(yaw as f32, pitch as f32, zoom as f32, x, y, z);
    for decoded in &resolved_textures {
        qualia_core_db::render::portal_load_textures::upload_portal_texture_rgba8(
            &mut renderer,
            materials,
            decoded,
        )?;
    }
    match &drawing {
        Drawing::Standalone(mesh) => {
            if upload_load_10d_to_gpu(&mut renderer, mesh)? == 0 {
                return Err("GPU hybrid renderer did not admit the mesh".into());
            }
        }
        Drawing::Assembly(mesh) => mesh.upload(&mut renderer)?,
    }
    renderer.render(0.0, &SystemTelemetry::default())?;
    let mut pixels = vec![0_u8; pixel_count * 4];
    if renderer.read_rgba8_into(&mut pixels)? != pixels.len() || renderer.is_device_lost() {
        return Err("GPU hybrid device did not provide a complete RGBA8 frame".into());
    }
    let adapter = renderer
        .gpu_timing_adapter_info()
        .ok_or("Missing GPU hybrid adapter receipt")?;
    let adapter_name = adapter.name.clone();
    let backend = format!("{:?}", adapter.backend);
    let resolved_texture_count = resolved_textures.len() as u64;
    let image = host.admit_artifact(TypedArtifact::RadianceLattice(Arc::new(RadianceLattice {
        width: w as u32,
        height: h as u32,
        channels: 4,
        primaries_iri: "urn:qualia:color:primaries:rec709".into(),
        transfer_iri: "urn:qualia:color:transfer:linear".into(),
        samples: LatticeSamples::U8(pixels),
    })))?;
    Ok(Value::Record(Args::from([
        ("radiance".into(), image),
        ("adapter".into(), Value::String(adapter_name)),
        ("backend".into(), Value::String(backend)),
        ("source_frame".into(), Value::String(source_frame.into())),
        ("triangle_count".into(), Value::U64(u64::from(triangles))),
        (
            "resolved_texture_count".into(),
            Value::U64(resolved_texture_count),
        ),
    ])))
}

#[cfg(all(feature = "gpu-vbd-contact", not(target_arch = "wasm32")))]
fn require_standalone(bytes: &[u8]) -> Result<(), String> {
    use qualia_core_db::container_10d::{
        TypedFieldRecord, TypedPayloadResolver, FIELD_KIND_ARCHETYPE_REF,
        FIELD_KIND_INSTANCE_BATCH, FIELD_KIND_INSTANCE_OVERRIDES, MANIFOLD_IDENTITY_V2_MAX_FIELDS,
    };

    let mut scratch = [TypedFieldRecord::default(); MANIFOLD_IDENTITY_V2_MAX_FIELDS];
    let mut fields = scratch;
    let view = TypedPayloadResolver::new(bytes, &[], &mut scratch, &mut fields)
        .map_err(|error| error.to_string())?;
    let count = view.payloads_of_kind(FIELD_KIND_ARCHETYPE_REF).count();
    let has = |kind| view.payloads_of_kind(kind).next().is_some();
    if count > 1
        || (count == 1 && has(FIELD_KIND_INSTANCE_BATCH) && has(FIELD_KIND_INSTANCE_OVERRIDES))
    {
        return Err(
            "External leaf assemblies require the sealed HMC containing their dependencies".into(),
        );
    }
    Ok(())
}

#[allow(dead_code)]
pub(crate) fn collect_required_material_texture_digests(
    materials: &[qualia_core_db::container_10d::MaterialRecord],
) -> Vec<[u8; 32]> {
    let mut digests = std::collections::BTreeSet::new();
    for m in materials {
        for hash in [
            m.base_color_texture,
            m.normal_texture,
            m.metallic_roughness_texture,
            m.occlusion_texture,
            m.emissive_texture,
            m.stylized_ramp_texture,
        ] {
            if hash != [0u8; 32] {
                digests.insert(hash);
            }
        }
    }
    digests.into_iter().collect()
}

#[allow(dead_code)]
fn decode_hybrid_texture(
    digest: [u8; 32],
    mime_type: Option<&str>,
    bytes: &[u8],
    max_decoded_bytes: usize,
) -> Result<qualia_core_db::render::portal_load_textures::DecodedPortalRgba8, String> {
    use qualia_core_db::render::{
        asset_package::HmcTextureResource,
        portal_load_textures::{
            detect_texture_mime, ingest_portal_texture, DecodedPortalRgba8, PortalTextureError,
            PortalTextureIngest,
        },
        texture_decode::{decode_hmc_texture_rgba8, TextureDecodeError, TextureDecodeLimits},
    };
    let digest_hex: String = digest.iter().map(|b| format!("{b:02x}")).collect();
    match ingest_portal_texture(mime_type, bytes) {
        Ok(PortalTextureIngest::Rgba8(decoded)) => {
            if decoded.rgba8.len() > max_decoded_bytes {
                return Err(format!(
                    "GPU hybrid texture {digest_hex} decoded size exceeds budget"
                ));
            }
            Ok(decoded)
        }
        Ok(PortalTextureIngest::SkippedTranscode | PortalTextureIngest::CompressedKtx2(_)) => {
            Err(format!(
                "GPU hybrid texture {digest_hex} requires KTX2 GPU transcoding (not yet decoded to RGBA8)"
            ))
        }
        Err(PortalTextureError::Decode(
            TextureDecodeError::EncodedInputTooLarge | TextureDecodeError::DecodedImageExceedsLimit,
        )) if max_decoded_bytes > 4 * 1024 * 1024 =>
        {
            let resolved_mime = mime_type
                .filter(|m| !m.is_empty())
                .or_else(|| detect_texture_mime(bytes))
                .ok_or_else(|| format!("GPU hybrid texture {digest_hex}: unknown MIME type"))?;
            let resource = HmcTextureResource {
                digest,
                mime_type: resolved_mime,
                bytes,
            };
            let limits = TextureDecodeLimits {
                max_encoded_bytes: max_decoded_bytes.min(64 * 1024 * 1024),
                max_width: 4096,
                max_height: 4096,
                max_decoded_bytes: max_decoded_bytes.min(64 * 1024 * 1024),
            };
            let (rgba8, info) = decode_hmc_texture_rgba8(&resource, limits)
                .map_err(|e| format!("GPU hybrid texture decode for {digest_hex}: {e}"))?;
            Ok(DecodedPortalRgba8 {
                digest,
                width: info.width,
                height: info.height,
                color_space: info.color_space,
                rgba8,
            })
        }
        Err(err) => Err(format!("GPU hybrid texture decode for {digest_hex}: {err}")),
    }
}

#[allow(dead_code)]
pub(crate) fn resolve_hybrid_textures(
    host: &AssetHost<'_>,
    source: &Value,
    bundle: Option<&qualia_core_db::bundle::BundleReader<'_>>,
    materials: &[qualia_core_db::container_10d::MaterialRecord],
) -> Result<Vec<qualia_core_db::render::portal_load_textures::DecodedPortalRgba8>, String> {
    use sha2::{Digest, Sha256};

    let required_digests = collect_required_material_texture_digests(materials);
    if required_digests.is_empty() {
        return Ok(Vec::new());
    }

    // Index any textures attached directly to the source Value handle.
    let mut handle_textures: std::collections::BTreeMap<[u8; 32], (&str, &[u8])> =
        std::collections::BTreeMap::new();
    if let Some(Value::List(entries)) = crate::extract_textures(source) {
        for entry in entries {
            let rec = crate::record(entry)?;
            let digest_str = crate::text(crate::required(rec, "digest")?)?;
            let mime_type = crate::text(crate::required(rec, "mime_type")?)?;
            let res_handle = crate::required(rec, "resource")?;
            let resource = host.workspace.encoded(res_handle)?;
            let actual: [u8; 32] = Sha256::digest(&resource.bytes).into();
            let actual_hex: String = actual.iter().map(|b| format!("{b:02x}")).collect();
            if actual_hex != digest_str {
                return Err(format!(
                    "GPU hybrid source texture digest mismatch: expected {digest_str}, got {actual_hex}"
                ));
            }
            handle_textures.insert(actual, (mime_type, resource.bytes.as_slice()));
        }
    }

    let max_decoded_bytes = host.limits.resource_bytes.min(64 * 1024 * 1024);
    let mut decoded_all = Vec::with_capacity(required_digests.len());
    for digest in required_digests {
        let digest_hex: String = digest.iter().map(|b| format!("{b:02x}")).collect();
        let (mime_type, raw_bytes) = if let Some(reader) = bundle {
            match qualia_core_db::render::asset_package::resolve_hmc_texture_resource(
                reader, &digest,
            ) {
                Ok(res) => (Some(res.mime_type), res.bytes),
                Err(_) => match handle_textures.get(&digest) {
                    Some((mime, bytes)) => (Some(*mime), *bytes),
                    None => {
                        return Err(format!(
                            "GPU hybrid missing texture dependency in HMC for digest {digest_hex}"
                        ));
                    }
                },
            }
        } else if let Some((mime, bytes)) = handle_textures.get(&digest) {
            (Some(*mime), *bytes)
        } else {
            return Err(format!(
                "GPU hybrid missing texture dependency on standalone .10d for digest {digest_hex}"
            ));
        };
        decoded_all.push(decode_hybrid_texture(
            digest,
            mime_type,
            raw_bytes,
            max_decoded_bytes,
        )?);
    }
    Ok(decoded_all)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{AssetWorkspace, ToolLimits};
    use qualia_core_db::{
        bundle::{BundleReader, BundleWriter},
        container_10d::MaterialRecord,
        render::asset_package::texture_hmc_key,
    };
    use sha2::{Digest, Sha256};
    use std::collections::BTreeMap;
    use std::sync::atomic::AtomicBool;

    fn solid_png_2x2(rgba: [u8; 4]) -> Vec<u8> {
        let mut bytes = Vec::new();
        {
            let mut enc = png::Encoder::new(&mut bytes, 2, 2);
            enc.set_color(png::ColorType::Rgba);
            enc.set_depth(png::BitDepth::Eight);
            let mut writer = enc.write_header().unwrap();
            let pixels = [rgba; 4].concat();
            writer.write_image_data(&pixels).unwrap();
        }
        bytes
    }

    #[test]
    fn hybrid_resolves_textured_standalone_and_hmc_materials_and_fails_closed_on_missing() {
        let limits = ToolLimits::default();
        let cancel = AtomicBool::new(false);
        let mut host = AssetHost {
            workspace: AssetWorkspace::default(),
            inputs: &[],
            limits: &limits,
            cancel: &cancel,
            work: 0,
        };
        let png_bytes = solid_png_2x2([42, 180, 96, 255]);
        let digest: [u8; 32] = Sha256::digest(&png_bytes).into();
        let digest_hex: String = digest.iter().map(|b| format!("{b:02x}")).collect();
        let tex_handle = host.admit_encoded("png", png_bytes.clone()).unwrap();

        let mut mat = MaterialRecord::legacy_default();
        mat.base_color_texture = digest;

        // 1. Standalone .10d handle carrying "textures" resolves cleanly.
        let mut source_handle = host.admit_encoded("10d", vec![1, 2, 3, 4]).unwrap();
        if let Value::Record(ref mut rec) = source_handle {
            rec.insert(
                "textures".into(),
                Value::List(vec![Value::Record(BTreeMap::from([
                    ("digest".into(), Value::String(digest_hex.clone())),
                    ("mime_type".into(), Value::String("image/png".into())),
                    ("resource".into(), tex_handle),
                ]))]),
            );
        }
        let resolved =
            resolve_hybrid_textures(&host, &source_handle, None, &[mat]).expect("standalone tex");
        assert_eq!(resolved.len(), 1);
        assert_eq!(resolved[0].digest, digest);
        assert_eq!(resolved[0].width, 2);
        assert_eq!(resolved[0].height, 2);
        assert_eq!(&resolved[0].rgba8[..4], &[42, 180, 96, 255]);

        // 2. Sealed HMC carrying textures/sha256/<digest> resolves cleanly.
        let mut writer = BundleWriter::new();
        writer
            .add_file(texture_hmc_key(&digest), "image/png", png_bytes, None)
            .unwrap();
        let hmc_bytes = writer.build().unwrap();
        let reader = BundleReader::parse(&hmc_bytes).unwrap();
        let bare_handle = host.admit_encoded("hmc", hmc_bytes.clone()).unwrap();
        let resolved_hmc =
            resolve_hybrid_textures(&host, &bare_handle, Some(&reader), &[mat]).expect("hmc tex");
        assert_eq!(resolved_hmc.len(), 1);
        assert_eq!(resolved_hmc[0].digest, digest);

        // 3. Missing texture digest fails closed.
        let err = resolve_hybrid_textures(&host, &bare_handle, None, &[mat]).unwrap_err();
        assert!(
            err.contains("missing texture dependency"),
            "unexpected error: {err}"
        );
    }
}

