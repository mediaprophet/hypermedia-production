//! Canonical resolution-independent Procedural Material DAG Master recipe
//! (`materials/dag/<sha256>.json`) and `H0`..`H6` hardware density tiers for WP-SOTA-13.
//!
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

use serde_json::{Map, Value as JsonValue};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use vibe::Value;

/// Canonical schema URI for lossless resolution-independent Material DAG Masters.
pub const MATERIAL_DAG_SCHEMA_V1: &str = "qualia.material_dag/v1";

/// Hard upper bounds preventing crafted DAG JSON from causing stack overflow or OOM.
pub const MAX_DAG_NODES: usize = 256;
pub const MAX_NODE_INPUTS: usize = 16;

/// Supported procedural DAG node op names.
pub const SUPPORTED_DAG_OPS: &[&str] = &[
    "uniform", "uniform_color", "input_bitmap", "bitmap", "noise_perlin", "perlin", "fbm",
    "noise_voronoi", "voronoi", "cells", "brick", "bricks", "checker", "blend", "levels",
    "hsl", "blur", "directional_blur", "warp", "directional_warp", "gradient_map",
    "grayscale", "grayscale_conversion", "normal", "channels_shuffle", "output", "dot",
];

/// Device density tier (`H0`–`H6`) determining native on-demand SVT cook resolution.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum HardwareDensityTier { H0, H1, H2, H3, H4, H5, H6 }

impl HardwareDensityTier {
    pub fn parse(s: &str) -> Result<Self, String> {
        match s.trim().to_ascii_uppercase().as_str() {
            "H0" => Ok(Self::H0), "H1" => Ok(Self::H1), "H2" => Ok(Self::H2),
            "H3" => Ok(Self::H3), "H4" => Ok(Self::H4), "H5" => Ok(Self::H5),
            "H6" => Ok(Self::H6),
            other => Err(format!("Unknown hardware density tier '{other}' (expected H0..H6)")),
        }
    }
    pub fn as_str(self) -> &'static str {
        match self {
            Self::H0 => "H0", Self::H1 => "H1", Self::H2 => "H2", Self::H3 => "H3",
            Self::H4 => "H4", Self::H5 => "H5", Self::H6 => "H6",
        }
    }
    pub fn target_resolution(self) -> u32 {
        match self {
            Self::H0 => 512, Self::H1 => 1024, Self::H2 => 2048,
            Self::H3 => 4096, Self::H4 => 8192, Self::H5 | Self::H6 => 16_384,
        }
    }
    pub fn default_tile_size(self) -> u32 { 128 }
    pub fn tier_profile(self) -> &'static str {
        match self {
            Self::H0 => "H0:RGBA8", Self::H1 => "H1:ASTC", Self::H2 => "H2:BC7",
            Self::H3 => "H3:BC7", Self::H4 => "H4:UASTC", Self::H5 => "H5:UASTC",
            Self::H6 => "H6:UASTC_UDIM",
        }
    }
}

/// Single node specification inside a canonical `MaterialDagRecipe`.
#[derive(Debug, Clone, PartialEq)]
pub struct DagNodeSpec {
    pub id: String,
    pub op: String,
    pub params: BTreeMap<String, JsonValue>,
    pub inputs: Vec<String>,
}

/// Canonical, resolution-independent Procedural Material DAG Master recipe.
/// Serialized deterministically to `materials/dag/<sha256>.json`.
#[derive(Debug, Clone, PartialEq)]
pub struct MaterialDagRecipe {
    pub schema: String,
    pub seed: u32,
    pub normal_convention: String,
    pub udim_cols: u32,
    pub udim_rows: u32,
    pub params: BTreeMap<String, JsonValue>,
    pub nodes: Vec<DagNodeSpec>,
    pub channel_bindings: BTreeMap<String, String>,
}

/// Convert a VibeScript `Value` into a deterministic canonical `serde_json::Value`.
pub fn vibe_value_to_json(v: &Value) -> Result<JsonValue, String> {
    match v {
        Value::Null => Ok(JsonValue::Null),
        Value::Bool(b) => Ok(JsonValue::Bool(*b)),
        Value::I64(i) => Ok(JsonValue::Number((*i).into())),
        Value::U64(u) => Ok(JsonValue::Number((*u).into())),
        Value::F64(f) => {
            if !f.is_finite() {
                return Err("Non-finite float is not allowed in canonical MaterialDagRecipe".into());
            }
            let num = serde_json::Number::from_f64(*f).ok_or("Failed to represent float in JSON")?;
            Ok(JsonValue::Number(num))
        }
        Value::String(s) | Value::Iri(s) | Value::Blank(s) | Value::Var(s) => {
            Ok(JsonValue::String(s.clone()))
        }
        Value::List(items) => {
            let mut out = Vec::with_capacity(items.len());
            for item in items {
                out.push(vibe_value_to_json(item)?);
            }
            Ok(JsonValue::Array(out))
        }
        Value::Record(map) => {
            let mut obj = Map::new();
            for (k, val) in map {
                obj.insert(k.clone(), vibe_value_to_json(val)?);
            }
            Ok(JsonValue::Object(obj))
        }
        other => Err(format!(
            "Unsupported VibeScript value in canonical MaterialDagRecipe: {other:?}"
        )),
    }
}

fn canonicalize_json(v: &JsonValue) -> JsonValue {
    match v {
        JsonValue::Object(map) => {
            let mut sorted: BTreeMap<String, JsonValue> = BTreeMap::new();
            for (k, val) in map {
                sorted.insert(k.clone(), canonicalize_json(val));
            }
            let mut out = Map::new();
            for (k, val) in sorted {
                out.insert(k, val);
            }
            JsonValue::Object(out)
        }
        JsonValue::Array(arr) => JsonValue::Array(arr.iter().map(canonicalize_json).collect()),
        other => other.clone(),
    }
}

fn parse_opt_u32_strict(obj: &Map<String, JsonValue>, key: &str, default: u32) -> Result<u32, String> {
    match obj.get(key) {
        None => Ok(default),
        Some(v) => v
            .as_u64()
            .and_then(|n| u32::try_from(n).ok())
            .ok_or_else(|| format!("MaterialDagRecipe field '{key}' must be a valid u32")),
    }
}

impl MaterialDagRecipe {
    /// Construct a canonical recipe from VibeScript `cook_material_graph` parameters.
    pub fn from_vibe_graph(
        seed: u32,
        normal_convention: &str,
        udim_cols: u32,
        udim_rows: u32,
        overrides: &BTreeMap<String, Value>,
        nodes: &BTreeMap<String, (String, BTreeMap<String, Value>, Vec<String>)>,
        explicit_outputs: &[(String, String)],
    ) -> Result<Self, String> {
        let mut json_params = BTreeMap::new();
        for (k, v) in overrides {
            json_params.insert(k.clone(), vibe_value_to_json(v)?);
        }
        let mut node_specs = Vec::with_capacity(nodes.len());
        for (id, (op, nparams, deps)) in nodes {
            let mut jp = BTreeMap::new();
            for (pk, pv) in nparams {
                jp.insert(pk.clone(), vibe_value_to_json(pv)?);
            }
            node_specs.push(DagNodeSpec {
                id: id.clone(),
                op: op.clone(),
                params: jp,
                inputs: deps.clone(),
            });
        }
        let mut channel_bindings = BTreeMap::new();
        for (usage, node_id) in explicit_outputs {
            channel_bindings.insert(usage.clone(), node_id.clone());
        }
        let recipe = Self {
            schema: MATERIAL_DAG_SCHEMA_V1.to_string(),
            seed,
            normal_convention: normal_convention.to_ascii_lowercase(),
            udim_cols: udim_cols.max(1),
            udim_rows: udim_rows.max(1),
            params: json_params,
            nodes: node_specs,
            channel_bindings,
        };
        recipe.validate()?;
        Ok(recipe)
    }

    /// Fail-closed validation: schema, graph bounds, unique node IDs, supported ops,
    /// non-dangling node inputs, valid channel bindings, and topological acyclicity.
    pub fn validate(&self) -> Result<Vec<String>, String> {
        if self.schema != MATERIAL_DAG_SCHEMA_V1 {
            return Err(format!(
                "Unsupported MaterialDagRecipe schema '{}' (expected '{MATERIAL_DAG_SCHEMA_V1}')",
                self.schema
            ));
        }
        if !matches!(self.normal_convention.as_str(), "opengl" | "directx") {
            return Err(format!(
                "Invalid normal_convention '{}' (expected 'opengl' or 'directx')",
                self.normal_convention
            ));
        }
        if self.udim_cols == 0 || self.udim_cols > 16 || self.udim_rows == 0 || self.udim_rows > 16 {
            return Err("MaterialDagRecipe UDIM grid must be within 1..=16".into());
        }
        if self.nodes.is_empty() || self.nodes.len() > MAX_DAG_NODES {
            return Err(format!(
                "MaterialDagRecipe node count {} out of bounds [1..={MAX_DAG_NODES}]",
                self.nodes.len()
            ));
        }

        let mut by_id: BTreeMap<&str, &DagNodeSpec> = BTreeMap::new();
        for node in &self.nodes {
            if node.id.trim().is_empty() {
                return Err("MaterialDagRecipe node id cannot be empty".into());
            }
            if node.inputs.len() > MAX_NODE_INPUTS {
                return Err(format!(
                    "MaterialDagRecipe node '{}' has {} inputs (max {MAX_NODE_INPUTS})",
                    node.id,
                    node.inputs.len()
                ));
            }
            if !SUPPORTED_DAG_OPS.contains(&node.op.as_str()) {
                return Err(format!(
                    "Unsupported MaterialDagRecipe op '{}' on node '{}'",
                    node.op, node.id
                ));
            }
            if by_id.insert(node.id.as_str(), node).is_some() {
                return Err(format!("Duplicate MaterialDagRecipe node id '{}'", node.id));
            }
        }
        for node in &self.nodes {
            for dep in &node.inputs {
                if !by_id.contains_key(dep.as_str()) {
                    return Err(format!(
                        "MaterialDagRecipe node '{}' references unknown input node '{dep}'",
                        node.id
                    ));
                }
            }
        }
        for (ch, target) in &self.channel_bindings {
            if !by_id.contains_key(target.as_str()) {
                return Err(format!(
                    "MaterialDagRecipe channel binding '{ch}' references unknown node '{target}'"
                ));
            }
        }

        let mut state: BTreeMap<&str, u8> = BTreeMap::new();
        let mut order = Vec::with_capacity(self.nodes.len());
        fn visit<'a>(
            id: &'a str,
            by_id: &BTreeMap<&'a str, &'a DagNodeSpec>,
            state: &mut BTreeMap<&'a str, u8>,
            order: &mut Vec<String>,
        ) -> Result<(), String> {
            match state.get(id).copied().unwrap_or(0) {
                2 => return Ok(()),
                1 => return Err(format!("Cycle detected in MaterialDagRecipe at node '{id}'")),
                _ => {}
            }
            state.insert(id, 1);
            if let Some(node) = by_id.get(id) {
                for dep in &node.inputs {
                    let (&k, _) = by_id
                        .get_key_value(dep.as_str())
                        .ok_or_else(|| format!("Unknown node dependency '{dep}'"))?;
                    visit(k, by_id, state, order)?;
                }
            }
            state.insert(id, 2);
            order.push(id.to_string());
            Ok(())
        }

        for &id in by_id.keys() {
            visit(id, &by_id, &mut state, &mut order)?;
        }
        Ok(order)
    }

    /// Deterministically serialize this recipe into canonical UTF-8 JSON bytes.
    pub fn to_canonical_json_bytes(&self) -> Result<Vec<u8>, String> {
        self.validate()?;
        let mut root = Map::new();
        let mut bindings = Map::new();
        for (k, v) in &self.channel_bindings {
            bindings.insert(k.clone(), JsonValue::String(v.clone()));
        }
        let mut sorted_nodes = self.nodes.clone();
        sorted_nodes.sort_by(|a, b| a.id.cmp(&b.id));
        let mut nodes_arr = Vec::with_capacity(sorted_nodes.len());
        for node in sorted_nodes {
            let mut nm = Map::new();
            nm.insert("id".into(), JsonValue::String(node.id));
            nm.insert(
                "inputs".into(),
                JsonValue::Array(node.inputs.into_iter().map(JsonValue::String).collect()),
            );
            nm.insert("op".into(), JsonValue::String(node.op));
            let mut pm = Map::new();
            for (pk, pv) in node.params {
                pm.insert(pk, canonicalize_json(&pv));
            }
            nm.insert("params".into(), JsonValue::Object(pm));
            nodes_arr.push(JsonValue::Object(nm));
        }
        let mut params_obj = Map::new();
        for (k, v) in &self.params {
            params_obj.insert(k.clone(), canonicalize_json(v));
        }

        root.insert("channel_bindings".into(), JsonValue::Object(bindings));
        root.insert("nodes".into(), JsonValue::Array(nodes_arr));
        root.insert(
            "normal_convention".into(),
            JsonValue::String(self.normal_convention.clone()),
        );
        root.insert("params".into(), JsonValue::Object(params_obj));
        root.insert("schema".into(), JsonValue::String(self.schema.clone()));
        root.insert("seed".into(), JsonValue::Number(self.seed.into()));
        root.insert("udim_cols".into(), JsonValue::Number(self.udim_cols.into()));
        root.insert("udim_rows".into(), JsonValue::Number(self.udim_rows.into()));

        serde_json::to_vec(&JsonValue::Object(root))
            .map_err(|e| format!("Failed to serialize MaterialDagRecipe: {e}"))
    }

    /// Compute the deterministic lowercase 64-hex SHA-256 content address of this Master recipe.
    pub fn sha256_hex(&self) -> Result<String, String> {
        let bytes = self.to_canonical_json_bytes()?;
        Ok(format!("{:x}", Sha256::digest(&bytes)))
    }

    /// Canonical `.hmc` bundle entry path: `materials/dag/<sha256>.json`.
    pub fn hmc_entry_key(&self) -> Result<String, String> {
        Ok(format!("materials/dag/{}.json", self.sha256_hex()?))
    }

    /// Fail-closed parser and validator for `materials/dag/<sha256>.json`.
    /// Rejects wrong JSON types on EVERY known field rather than silently defaulting.
    pub fn from_canonical_json_bytes(bytes: &[u8]) -> Result<Self, String> {
        let val: JsonValue = serde_json::from_slice(bytes)
            .map_err(|e| format!("Invalid MaterialDagRecipe JSON: {e}"))?;
        let obj = val
            .as_object()
            .ok_or("MaterialDagRecipe JSON root must be an object")?;
        let schema = obj
            .get("schema")
            .and_then(JsonValue::as_str)
            .ok_or("MaterialDagRecipe missing or invalid 'schema'")?
            .to_string();
        let seed = obj
            .get("seed")
            .and_then(JsonValue::as_u64)
            .and_then(|v| u32::try_from(v).ok())
            .ok_or("MaterialDagRecipe missing or invalid 'seed'")?;
        let normal_convention = match obj.get("normal_convention") {
            None => "opengl".to_string(),
            Some(v) => v
                .as_str()
                .ok_or("MaterialDagRecipe 'normal_convention' must be a string")?
                .to_ascii_lowercase(),
        };
        let udim_cols = parse_opt_u32_strict(obj, "udim_cols", 1)?;
        let udim_rows = parse_opt_u32_strict(obj, "udim_rows", 1)?;

        let mut params = BTreeMap::new();
        if let Some(pv) = obj.get("params") {
            let pobj = pv
                .as_object()
                .ok_or("MaterialDagRecipe 'params' must be a JSON object")?;
            for (k, v) in pobj {
                params.insert(k.clone(), v.clone());
            }
        }
        let mut channel_bindings = BTreeMap::new();
        if let Some(cv) = obj.get("channel_bindings") {
            let cobj = cv
                .as_object()
                .ok_or("MaterialDagRecipe 'channel_bindings' must be a JSON object")?;
            for (k, v) in cobj {
                let target = v
                    .as_str()
                    .ok_or_else(|| format!("MaterialDagRecipe channel_binding '{k}' must be a string"))?;
                channel_bindings.insert(k.clone(), target.to_string());
            }
        }
        let nodes_arr = obj
            .get("nodes")
            .and_then(JsonValue::as_array)
            .ok_or("MaterialDagRecipe missing or invalid 'nodes' array")?;
        if nodes_arr.len() > MAX_DAG_NODES {
            return Err(format!(
                "MaterialDagRecipe node count {} exceeds maximum ({MAX_DAG_NODES})",
                nodes_arr.len()
            ));
        }
        let mut nodes = Vec::with_capacity(nodes_arr.len());
        for item in nodes_arr {
            let nobj = item
                .as_object()
                .ok_or("MaterialDagRecipe node entry must be an object")?;
            let id = nobj
                .get("id")
                .and_then(JsonValue::as_str)
                .ok_or("MaterialDagRecipe node missing or invalid 'id'")?
                .to_string();
            let op = nobj
                .get("op")
                .and_then(JsonValue::as_str)
                .ok_or("MaterialDagRecipe node missing or invalid 'op'")?
                .to_string();
            let mut nparams = BTreeMap::new();
            if let Some(npv) = nobj.get("params") {
                let np = npv
                    .as_object()
                    .ok_or("MaterialDagRecipe node 'params' must be an object")?;
                for (pk, pv) in np {
                    nparams.insert(pk.clone(), pv.clone());
                }
            }
            let mut inputs = Vec::new();
            if let Some(inv) = nobj.get("inputs") {
                let inp = inv
                    .as_array()
                    .ok_or("MaterialDagRecipe node 'inputs' must be an array")?;
                if inp.len() > MAX_NODE_INPUTS {
                    return Err(format!(
                        "MaterialDagRecipe node '{id}' input count exceeds maximum ({MAX_NODE_INPUTS})"
                    ));
                }
                for iv in inp {
                    let s = iv
                        .as_str()
                        .ok_or("MaterialDagRecipe node input id must be a string")?;
                    inputs.push(s.to_string());
                }
            }
            nodes.push(DagNodeSpec {
                id,
                op,
                params: nparams,
                inputs,
            });
        }

        let recipe = Self {
            schema,
            seed,
            normal_convention,
            udim_cols,
            udim_rows,
            params,
            nodes,
            channel_bindings,
        };
        recipe.validate()?;
        Ok(recipe)
    }
}
