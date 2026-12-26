//! Wave 15 Atomic Geodesy, EMF, Quantum, Crypto, Container & Science Primitives (22 morphisms, `#1,279–#1,300`).
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

use super::{check_fields, finish, opt_f64, opt_i64, opt_str};
use crate::workspace_bridge::{
    audio_media::wb_heightfield_mesh,
    scientific::{wb_emf_q42_frame, wb_fastcdc_rs_bao, wb_gdsii_stream, wb_iec_st_block, wb_openqasm3_circuit, wb_rdfc10_nquads},
};
use crate::{Args, Artifact, AssetHost};
use std::collections::BTreeMap;
use std::f64::consts::PI;
use vibe::Value;

impl AssetHost<'_> {
    pub(super) fn try_w15_geodesy_science(
        &mut self,
        id: &str,
        args: &Args,
    ) -> Option<Result<Value, String>> {
        match id {
            "hypermedia.geodesy.generate_heightfield" => Some(self.w15_heightfield(args)),
            "hypermedia.geodesy.erode_hydraulic" => Some(self.w15_erode(args)),
            "hypermedia.geodesy.compute_haversine_km" => Some(self.w15_haversine(args)),
            "hypermedia.geodesy.compute_slope_deg" => Some(self.w15_slope(args)),
            "hypermedia.geodesy.compute_geoid_radius" => Some(self.w15_geoid(args)),
            "hypermedia.electromagnetics.seal_q42emf64_v4" => Some(self.w15_seal_emf(args)),
            "hypermedia.electromagnetics.verify_q42emf64_v4" => Some(self.w15_verify_emf(args)),
            "hypermedia.electromagnetics.compute_mie_phase" => Some(self.w15_mie(args)),
            "hypermedia.electromagnetics.compute_rayleigh_phase" => Some(self.w15_rayleigh(args)),
            "hypermedia.electromagnetics.compute_fresnel_reflect" => Some(self.w15_fresnel(args)),
            "hypermedia.electromagnetics.compute_snell_refract" => Some(self.w15_snell(args)),
            "hypermedia.electromagnetics.compute_thin_lens" => Some(self.w15_thin_lens(args)),
            "qualia.quantum.emit_openqasm3" => Some(self.w15_qasm3(args)),
            "qualia.quantum.compute_photon_energy_ev" => Some(self.w15_photon_ev(args)),
            "qualia.interchange.emit_gdsii_stream" => Some(self.w15_gdsii(args)),
            "qualia.interchange.emit_iec_st_pid" => Some(self.w15_iec_st(args)),
            "qualia.interchange.emit_rdfc10_nquad" => Some(self.w15_rdfc10(args)),
            "qualia.interchange.compile_yaml_ld_q42" => Some(self.w15_yaml_ld(args)),
            "qualia.container.encode_rs_bao_parity" => Some(self.w15_rs_bao(args)),
            "qualia.crypto.digest_blake3_hex" => Some(self.w15_blake3(args)),
            "qualia.crypto.digest_sha256_hex" => Some(self.w15_sha256(args)),
            "qualia.q42.compute_hash64" => Some(self.w15_qhash64(args)),
            _ => None,
        }
    }

    fn w15_heightfield(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["nx", "nz", "span_m", "amp_m"])?;
        let nx = opt_i64(args, "nx", 32, 2, 512)? as usize;
        let nz = opt_i64(args, "nz", 32, 2, 512)? as usize;
        let sp = opt_f64(args, "span_m", 100.0, 1.0, 10_000.0)?;
        let amp = opt_f64(args, "amp_m", 12.0, 0.05, 2000.0)?;
        let mesh = wb_heightfield_mesh(nx, nz, sp, amp);
        let (hm, h10, d) = self.wb_commit_mesh_and_10d(mesh, "https://ns.civics.au/hypermedia/geodesy/heightfield", "w15_hf", 1.0)?;
        let mut out = BTreeMap::new();
        out.insert("mesh_handle".into(), hm);
        out.insert("grid_x".into(), Value::I64(nx as i64));
        finish(out, h10, d)
    }

    fn w15_erode(&mut self, args: &Args) -> Result<Value, String> {
        use terrain_erosion_solvers::{hydraulic_erosion, HydraulicConfig};
        check_fields(args, &["size", "droplets"])?;
        let sz = opt_i64(args, "size", 32, 8, 256)? as usize;
        let drops = opt_i64(args, "droplets", 200, 1, 50_000)? as usize;
        let mut hmap: Vec<f32> = (0..sz * sz)
            .map(|idx| {
                let u = (idx % sz) as f32 / sz as f32;
                let v = (idx / sz) as f32 / sz as f32;
                (PI as f32 * u).sin() * (PI as f32 * v).sin()
            })
            .collect();
        let cfg = HydraulicConfig { droplet_count: drops, seed: 42, ..HydraulicConfig::default() };
        let res = hydraulic_erosion(&mut hmap, sz, sz, &cfg);
        let total_eroded: f64 = res.wear.iter().map(|&v| v as f64).sum();
        let (h, d) = self.wb_commit_cborld_q42("w15_erode", "https://ns.civics.au/hypermedia/geodesy/erode", &[("total_eroded", serde_json::json!(total_eroded))])?;
        let mut out = BTreeMap::new();
        out.insert("droplets".into(), Value::I64(drops as i64));
        out.insert("total_eroded".into(), Value::F64(total_eroded));
        finish(out, h, d)
    }

    fn w15_haversine(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["lat1", "lon1", "lat2", "lon2"])?;
        let lat1 = opt_f64(args, "lat1", -35.3242, -90.0, 90.0)?.to_radians();
        let lon1 = opt_f64(args, "lon1", 148.9408, -180.0, 180.0)?.to_radians();
        let lat2 = opt_f64(args, "lat2", -35.2809, -90.0, 90.0)?.to_radians();
        let lon2 = opt_f64(args, "lon2", 149.1300, -180.0, 180.0)?.to_radians();
        let dlat = lat2 - lat1;
        let dlon = lon2 - lon1;
        let a = (dlat * 0.5).sin().powi(2) + lat1.cos() * lat2.cos() * (dlon * 0.5).sin().powi(2);
        let km = 2.0 * 6371.0088 * a.sqrt().min(1.0).asin();
        let (h, d) = self.wb_commit_cborld_q42("w15_hav", "https://ns.civics.au/hypermedia/geodesy/haversine", &[("km", serde_json::json!(km))])?;
        let mut out = BTreeMap::new();
        out.insert("distance_km".into(), Value::F64(km));
        finish(out, h, d)
    }

    fn w15_slope(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["dz_dx", "dz_dy"])?;
        let gx = opt_f64(args, "dz_dx", 0.25, -100.0, 100.0)?;
        let gy = opt_f64(args, "dz_dy", 0.15, -100.0, 100.0)?;
        let deg = (gx * gx + gy * gy).sqrt().atan().to_degrees();
        let (h, d) = self.wb_commit_cborld_q42("w15_slope", "https://ns.civics.au/hypermedia/geodesy/slope", &[("slope_deg", serde_json::json!(deg))])?;
        let mut out = BTreeMap::new();
        out.insert("slope_deg".into(), Value::F64(deg));
        finish(out, h, d)
    }

    fn w15_geoid(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["lat_deg"])?;
        let lat = opt_f64(args, "lat_deg", -35.3242, -90.0, 90.0)?.to_radians();
        let a = 6_378_137.0_f64;
        let b = 6_356_752.314_245_f64;
        let (c, s) = (lat.cos(), lat.sin());
        let r = (((a * a * c).powi(2) + (b * b * s).powi(2)) / ((a * c).powi(2) + (b * s).powi(2))).sqrt();
        let (h, d) = self.wb_commit_cborld_q42("w15_geoid", "https://ns.civics.au/hypermedia/geodesy/radius", &[("radius_m", serde_json::json!(r))])?;
        let mut out = BTreeMap::new();
        out.insert("radius_m".into(), Value::F64(r));
        finish(out, h, d)
    }

    fn w15_seal_emf(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["bands", "flux_w"])?;
        let bands = opt_i64(args, "bands", 16, 1, 256)? as usize;
        let flux = opt_f64(args, "flux_w", 1.0, 1e-6, 1.0e9)?;
        let emf = wb_emf_q42_frame(bands, flux);
        let mut out = BTreeMap::new();
        out.insert("magic".into(), Value::String("Q42EMF64".into()));
        out.insert("bytes".into(), Value::I64(emf.len() as i64));
        let (h, d) = self.wb_store_binary("w15_emf", "emf", "emf", emf)?;
        finish(out, h, d)
    }

    fn w15_verify_emf(&mut self, args: &Args) -> Result<Value, String> {
        use qualia_core_db::q42::field_envelope::{Family, Limits, StructuralView};
        check_fields(args, &["source"])?;
        let bytes = if let Some(s) = args.get("source") {
            match self.workspace.get(s)? {
                Artifact::Encoded(r) => r.bytes.clone(),
                _ => return Err("source must be an encoded Q42EMF64 .emf resource".into()),
            }
        } else {
            wb_emf_q42_frame(16, 1.0)
        };
        let view = StructuralView::open(&bytes, Family::EmfV4Candidate, Limits::default())
            .map_err(|e| format!("Q42EMF64 StructuralView validation failed: {e:?}"))?;
        let entries = view.entry_count() as i64;
        let mut out = BTreeMap::new();
        out.insert("entry_count".into(), Value::I64(entries));
        out.insert("magic_verified".into(), Value::Bool(&bytes[..8] == b"Q42EMF64"));
        let (h, d) = self.wb_store_binary("w15_vemf", "emf", "emf", bytes)?;
        finish(out, h, d)
    }

    fn w15_mie(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["cos_theta", "asymmetry_g"])?;
        let mu = opt_f64(args, "cos_theta", 0.5, -1.0, 1.0)?;
        let g = opt_f64(args, "asymmetry_g", 0.76, -0.99, 0.99)?;
        let phase = (1.0 - g * g) / (4.0 * PI * (1.0 + g * g - 2.0 * g * mu).powf(1.5));
        let (h, d) = self.wb_commit_cborld_q42("w15_mie", "https://ns.civics.au/hypermedia/em/mie", &[("phase", serde_json::json!(phase))])?;
        let mut out = BTreeMap::new();
        out.insert("phase_hg".into(), Value::F64(phase));
        finish(out, h, d)
    }

    fn w15_rayleigh(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["cos_theta"])?;
        let mu = opt_f64(args, "cos_theta", 0.5, -1.0, 1.0)?;
        let phase = (3.0 / (16.0 * PI)) * (1.0 + mu * mu);
        let (h, d) = self.wb_commit_cborld_q42("w15_ray", "https://ns.civics.au/hypermedia/em/rayleigh", &[("phase", serde_json::json!(phase))])?;
        let mut out = BTreeMap::new();
        out.insert("phase_rayleigh".into(), Value::F64(phase));
        finish(out, h, d)
    }

    fn w15_fresnel(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["cos_theta", "ior_1", "ior_2"])?;
        let c = opt_f64(args, "cos_theta", 0.7, 0.0, 1.0)?;
        let n1 = opt_f64(args, "ior_1", 1.0, 1.0, 5.0)?;
        let n2 = opt_f64(args, "ior_2", 1.5, 1.0, 5.0)?;
        let f0 = ((n1 - n2) / (n1 + n2)).powi(2);
        let r = f0 + (1.0 - f0) * (1.0 - c).powi(5);
        let (h, d) = self.wb_commit_cborld_q42("w15_fres", "https://ns.civics.au/hypermedia/em/fresnel", &[("reflectance", serde_json::json!(r))])?;
        let mut out = BTreeMap::new();
        out.insert("reflectance".into(), Value::F64(r));
        finish(out, h, d)
    }

    fn w15_snell(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["theta_i_deg", "ior_1", "ior_2"])?;
        let ti = opt_f64(args, "theta_i_deg", 30.0, 0.0, 89.9)?.to_radians();
        let n1 = opt_f64(args, "ior_1", 1.0, 1.0, 5.0)?;
        let n2 = opt_f64(args, "ior_2", 1.5, 1.0, 5.0)?;
        let sin_t = (n1 / n2) * ti.sin();
        let tir = sin_t.abs() > 1.0;
        let out_deg = if tir { 90.0 } else { sin_t.asin().to_degrees() };
        let (h, d) = self.wb_commit_cborld_q42("w15_snell", "https://ns.civics.au/hypermedia/em/snell", &[("theta_t_deg", serde_json::json!(out_deg)), ("tir", serde_json::json!(tir))])?;
        let mut out = BTreeMap::new();
        out.insert("theta_t_deg".into(), Value::F64(out_deg));
        out.insert("total_internal_reflection".into(), Value::Bool(tir));
        finish(out, h, d)
    }

    fn w15_thin_lens(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["focal_mm", "object_mm"])?;
        let f = opt_f64(args, "focal_mm", 50.0, 1.0, 2000.0)?;
        let do_ = opt_f64(args, "object_mm", 500.0, f + 0.1, 1.0e7)?;
        let di = 1.0 / (1.0 / f - 1.0 / do_);
        let mag = -di / do_;
        let (h, d) = self.wb_commit_cborld_q42("w15_lens", "https://ns.civics.au/hypermedia/em/thin_lens", &[("image_mm", serde_json::json!(di))])?;
        let mut out = BTreeMap::new();
        out.insert("image_distance_mm".into(), Value::F64(di));
        out.insert("magnification".into(), Value::F64(mag));
        finish(out, h, d)
    }

    fn w15_qasm3(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["qubits", "depth"])?;
        let q = opt_i64(args, "qubits", 8, 1, 128)? as usize;
        let dep = opt_i64(args, "depth", 4, 1, 512)? as usize;
        let src = wb_openqasm3_circuit(q, dep);
        let mut out = BTreeMap::new();
        out.insert("qubits".into(), Value::I64(q as i64));
        let (h, d) = self.wb_store_binary("w15_qasm", "qasm", "qasm", src.into_bytes())?;
        finish(out, h, d)
    }

    fn w15_photon_ev(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["wavelength_nm"])?;
        let nm = opt_f64(args, "wavelength_nm", 550.0, 0.01, 1.0e9)?;
        let ev = 1239.841_984_332_002_6 / nm;
        let (h, d) = self.wb_commit_cborld_q42("w15_photon", "https://ns.civics.au/qualiadb/quantum/photon_ev", &[("energy_ev", serde_json::json!(ev))])?;
        let mut out = BTreeMap::new();
        out.insert("energy_ev".into(), Value::F64(ev));
        finish(out, h, d)
    }

    fn w15_gdsii(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["cell_name"])?;
        let name = opt_str(args, "cell_name", "CELL_A")?;
        let bytes = wb_gdsii_stream(&name);
        let mut out = BTreeMap::new();
        out.insert("bytes".into(), Value::I64(bytes.len() as i64));
        let (h, d) = self.wb_store_binary("w15_gdsii", "gds", "gds", bytes)?;
        finish(out, h, d)
    }

    fn w15_iec_st(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["name", "kp", "ki"])?;
        let name = opt_str(args, "name", "ThermalLoop")?;
        let kp = opt_f64(args, "kp", 1.2, 0.0, 1000.0)?;
        let ki = opt_f64(args, "ki", 0.35, 0.0, 1000.0)?;
        let st = wb_iec_st_block(&name, kp, ki);
        let mut out = BTreeMap::new();
        out.insert("bytes".into(), Value::I64(st.len() as i64));
        let (h, d) = self.wb_store_binary("w15_st", "st", "st", st.into_bytes())?;
        finish(out, h, d)
    }

    fn w15_rdfc10(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["subject", "predicate", "literal"])?;
        let s = opt_str(args, "subject", "https://ns.civics.au/qualiadb/item/1")?;
        let p = opt_str(args, "predicate", "http://purl.org/dc/terms/title")?;
        let l = opt_str(args, "literal", "Verified Atom")?;
        let nq = wb_rdfc10_nquads(&s, &p, &l);
        let mut out = BTreeMap::new();
        out.insert("bytes".into(), Value::I64(nq.len() as i64));
        let (h, d) = self.wb_store_binary("w15_nq", "nq", "nq", nq.into_bytes())?;
        finish(out, h, d)
    }

    fn w15_yaml_ld(&mut self, args: &Args) -> Result<Value, String> {
        use qualia_core_db::q42::yaml_ld_q42::compile_yaml_ld_q42_auto;
        check_fields(args, &["yaml_text"])?;
        let def = "\"@context\":\n  q42: \"https://ns.civics.au/qualiadb/core#\"\n\"@id\": \"https://ns.civics.au/asset/w15\"\n\"@type\": \"HypermediaAssetManifest\"\ndid: \"did:q42:asset:w15\"\nname: \"w15\"\n";
        let yaml = opt_str(args, "yaml_text", def)?;
        let (quins, _lex, variant) = compile_yaml_ld_q42_auto(yaml.as_bytes(), 1, 1)?;
        let mut out = BTreeMap::new();
        out.insert("variant".into(), Value::String(variant.into()));
        out.insert("quin_count".into(), Value::I64(quins.len() as i64));
        let (h, d) = self.wb_commit_cborld_q42("w15_yld", "https://ns.civics.au/qualiadb/interchange/yaml_ld", &[("quin_count", serde_json::json!(quins.len()))])?;
        finish(out, h, d)
    }

    fn w15_rs_bao(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["payload", "data_shards", "parity_shards"])?;
        let payload = opt_str(args, "payload", "Webizen Reed-Solomon Bao payload")?;
        let k = opt_i64(args, "data_shards", 4, 2, 16)? as usize;
        let m = opt_i64(args, "parity_shards", 2, 1, 8)? as usize;
        let (parity, chunks, bao_hex) = wb_fastcdc_rs_bao(payload.as_bytes(), k, m);
        let mut out = BTreeMap::new();
        out.insert("chunk_count".into(), Value::I64(chunks as i64));
        out.insert("bao_blake3".into(), Value::String(bao_hex));
        let (h, d) = self.wb_store_binary("w15_rs", "rs", "rs", parity)?;
        finish(out, h, d)
    }

    fn w15_blake3(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["text"])?;
        let txt = opt_str(args, "text", "webizen")?;
        let hex = blake3::hash(txt.as_bytes()).to_hex().to_string();
        let (h, d) = self.wb_commit_cborld_q42("w15_b3", "https://ns.civics.au/qualiadb/crypto/blake3", &[("digest", serde_json::json!(hex))])?;
        let mut out = BTreeMap::new();
        out.insert("blake3_hex".into(), Value::String(hex));
        finish(out, h, d)
    }

    fn w15_sha256(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["text"])?;
        let txt = opt_str(args, "text", "webizen")?;
        let hex = crate::workspace_bridge::wb_sha256_hex(txt.as_bytes());
        let (h, d) = self.wb_commit_cborld_q42("w15_sha", "https://ns.civics.au/qualiadb/crypto/sha256", &[("digest", serde_json::json!(hex))])?;
        let mut out = BTreeMap::new();
        out.insert("sha256_hex".into(), Value::String(hex));
        finish(out, h, d)
    }

    fn w15_qhash64(&mut self, args: &Args) -> Result<Value, String> {
        check_fields(args, &["text"])?;
        let txt = opt_str(args, "text", "https://ns.civics.au/qualiadb/core#Entity")?;
        let qh = qualia_core_db::q_hash(&txt);
        let (h, d) = self.wb_commit_cborld_q42("w15_qh", "https://ns.civics.au/qualiadb/q42/hash64", &[("q_hash_hex", serde_json::json!(format!("{qh:016x}")))])?;
        let mut out = BTreeMap::new();
        out.insert("q_hash_u64".into(), Value::U64(qh));
        finish(out, h, d)
    }
}
