//! Shared argument validation, texture/dependency propagation, and record helpers.
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

use crate::*;

pub(crate) fn extract_textures(source: &Value) -> Option<&Value> {
    let Value::Record(rec) = source else {
        return None;
    };
    if let Some(textures) = rec.get("textures") {
        return Some(textures);
    }
    for nested_key in ["container_10d", "asset", "assembly"] {
        if let Some(nested) = rec.get(nested_key) {
            if let Some(textures) = extract_textures(nested) {
                return Some(textures);
            }
        }
    }
    None
}

pub(crate) fn extract_dependencies(source: &Value) -> Option<&Value> {
    let Value::Record(rec) = source else {
        return None;
    };
    if let Some(deps) = rec.get("dependencies") {
        return Some(deps);
    }
    for nested_key in ["container_10d", "asset", "assembly"] {
        if let Some(nested) = rec.get(nested_key) {
            if let Some(deps) = extract_dependencies(nested) {
                return Some(deps);
            }
        }
    }
    None
}

pub(crate) fn propagate_textures(source: &Value, target: &mut Value) {
    let Value::Record(ref mut dest) = target else {
        return;
    };
    if let Some(textures) = extract_textures(source).cloned() {
        match (dest.get_mut("textures"), textures) {
            (Some(Value::List(existing)), Value::List(incoming)) => {
                for item in incoming {
                    if !existing.contains(&item) {
                        existing.push(item);
                    }
                }
            }
            (None, incoming) => {
                dest.insert("textures".into(), incoming);
            }
            _ => {}
        }
    }
    if let Some(deps) = extract_dependencies(source).cloned() {
        match (dest.get_mut("dependencies"), deps) {
            (Some(Value::List(existing)), Value::List(incoming)) => {
                for item in incoming {
                    if !existing.contains(&item) {
                        existing.push(item);
                    }
                }
            }
            (None, incoming) => {
                dest.insert("dependencies".into(), incoming);
            }
            _ => {}
        }
    }
}
pub(crate) type Args = BTreeMap<String, Value>;
pub(crate) fn record(v: &Value) -> Result<&Args, String> {
    if let Value::Record(r) = v {
        Ok(r)
    } else {
        Err("Expected a record".into())
    }
}
pub(crate) fn required<'a>(a: &'a Args, k: &str) -> Result<&'a Value, String> {
    a.get(k).ok_or_else(|| format!("Missing {k}"))
}
pub(crate) fn text(v: &Value) -> Result<&str, String> {
    if let Value::String(v) = v {
        Ok(v)
    } else {
        Err("Expected string".into())
    }
}
pub(crate) fn num(v: &Value) -> Result<f64, String> {
    let n = match v {
        Value::F64(n) => *n,
        Value::I64(n) => *n as f64,
        Value::U64(n) => *n as f64,
        _ => return Err("Expected number".into()),
    };
    if !n.is_finite() {
        Err("Expected finite number".into())
    } else {
        Ok(n)
    }
}
pub(crate) fn integer(v: &Value, name: &str) -> Result<usize, String> {
    match v {
        Value::I64(n) => usize::try_from(*n).map_err(|_| format!("Invalid {name}")),
        Value::U64(n) => usize::try_from(*n).map_err(|_| format!("Invalid {name}")),
        _ => Err(format!("{name} requires an integer")),
    }
}
pub(crate) fn number(a: &Args, k: &str, default: f64) -> Result<f64, String> {
    a.get(k).map(num).unwrap_or(Ok(default))
}
pub(crate) fn count(a: &Args, k: &str, default: usize, max: usize) -> Result<usize, String> {
    let n = a.get(k).map(|v| integer(v, k)).unwrap_or(Ok(default))?;
    if n == 0 || n > max {
        Err(format!("{k} outside 1..{max}"))
    } else {
        Ok(n)
    }
}
pub(crate) fn list(v: &Value) -> Result<&[Value], String> {
    if let Value::List(v) = v {
        Ok(v)
    } else {
        Err("Expected list".into())
    }
}
pub(crate) fn boolean(a: &Args, k: &str, default: bool) -> Result<bool, String> {
    match a.get(k) {
        None => Ok(default),
        Some(Value::Bool(v)) => Ok(*v),
        _ => Err(format!("{k} requires boolean")),
    }
}
pub(crate) fn fields(a: &Args, allowed: &[&str]) -> Result<(), String> {
    if let Some(k) = a.keys().find(|k| !allowed.contains(&k.as_str())) {
        Err(format!("Unknown argument: {k}"))
    } else {
        Ok(())
    }
}
pub(crate) fn vector<const N: usize>(v: &Value) -> Result<[f64; N], String> {
    let values = list(v)?;
    if values.len() != N {
        return Err(format!("Expected {N} components"));
    }
    let mut out = [0.; N];
    for (i, v) in values.iter().enumerate() {
        out[i] = num(v)?;
    }
    Ok(out)
}
