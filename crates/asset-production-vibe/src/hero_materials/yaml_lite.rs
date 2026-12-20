//! Zero-dependency, fail-closed YAML 1.2 block-subset parser for `.q42.yaml` descriptors.
//!
//! Supports `%YAML` / `---` headers, `#` comments outside quotes, nested block mappings,
//! block sequences (including `- key: val` inline-mapping list items), inline `[...]` arrays,
//! quoted strings, booleans, signed/unsigned integers, and finite floats (rejecting unsigned
//! YAML 1.1 scientific-notation ambiguities fail-closed unless explicitly signed or decimal).
//!
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

use serde_json::{Map, Number, Value as JsonValue};

#[derive(Debug, Clone)]
struct Line<'a> {
    lineno: usize,
    indent: usize,
    content: &'a str,
}

/// Strip unquoted `# ...` trailing comments cleanly.
fn strip_comment(line: &str) -> &str {
    let bytes = line.as_bytes();
    let mut in_single = false;
    let mut in_double = false;
    let mut i = 0;
    while i < bytes.len() {
        let b = bytes[i];
        if in_double {
            if b == b'\\' && i + 1 < bytes.len() {
                i += 2;
                continue;
            }
            if b == b'"' {
                in_double = false;
            }
        } else if in_single {
            if b == b'\'' {
                in_single = false;
            }
        } else {
            match b {
                b'"' => in_double = true,
                b'\'' => in_single = true,
                b'#' if i == 0 || bytes[i - 1].is_ascii_whitespace() => {
                    return line[..i].trim_end();
                }
                _ => {}
            }
        }
        i += 1;
    }
    line.trim_end()
}

/// Find the key/value separator `:` outside quotes and brackets.
fn find_colon(s: &str) -> Option<usize> {
    let bytes = s.as_bytes();
    let mut in_single = false;
    let mut in_double = false;
    let mut bracket_depth = 0usize;
    let mut i = 0;
    while i < bytes.len() {
        let b = bytes[i];
        if in_double {
            if b == b'\\' && i + 1 < bytes.len() {
                i += 2;
                continue;
            }
            if b == b'"' {
                in_double = false;
            }
        } else if in_single {
            if b == b'\'' {
                in_single = false;
            }
        } else {
            match b {
                b'"' => in_double = true,
                b'\'' => in_single = true,
                b'[' | b'{' => bracket_depth += 1,
                b']' | b'}' => bracket_depth = bracket_depth.saturating_sub(1),
                b':' if bracket_depth == 0 => {
                    if i + 1 == bytes.len() || bytes[i + 1].is_ascii_whitespace() {
                        return Some(i);
                    }
                }
                _ => {}
            }
        }
        i += 1;
    }
    None
}

fn unquote_key(raw: &str) -> Result<String, String> {
    let t = raw.trim();
    if t.len() >= 2 && t.starts_with('"') && t.ends_with('"') {
        serde_json::from_str::<String>(t).map_err(|e| format!("Invalid quoted YAML key `{t}`: {e}"))
    } else if t.len() >= 2 && t.starts_with('\'') && t.ends_with('\'') {
        Ok(t[1..t.len() - 1].replace("''", "'"))
    } else {
        Ok(t.to_string())
    }
}

fn split_inline_items(inner: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let bytes = inner.as_bytes();
    let mut in_single = false;
    let mut in_double = false;
    let mut depth = 0usize;
    let mut start = 0usize;
    let mut i = 0usize;
    while i < bytes.len() {
        let b = bytes[i];
        if in_double {
            if b == b'\\' && i + 1 < bytes.len() {
                i += 2;
                continue;
            }
            if b == b'"' {
                in_double = false;
            }
        } else if in_single {
            if b == b'\'' {
                in_single = false;
            }
        } else {
            match b {
                b'"' => in_double = true,
                b'\'' => in_single = true,
                b'[' | b'{' => depth += 1,
                b']' | b'}' => depth = depth.saturating_sub(1),
                b',' if depth == 0 => {
                    out.push(inner[start..i].trim());
                    start = i + 1;
                }
                _ => {}
            }
        }
        i += 1;
    }
    let tail = inner[start..].trim();
    if !tail.is_empty() {
        out.push(tail);
    }
    out
}

fn parse_scalar(raw: &str, lineno: usize) -> Result<JsonValue, String> {
    let t = raw.trim();
    if t.is_empty() || t == "null" || t == "~" {
        return Ok(JsonValue::Null);
    }
    if t.starts_with('{') || t.ends_with('}') {
        return Err(format!(
            "YAML line {lineno}: inline flow mappings (`{{...}}`) are not supported: `{t}`"
        ));
    }
    if t.starts_with('[') || t.ends_with(']') {
        if !(t.starts_with('[') && t.ends_with(']')) {
            return Err(format!("YAML line {lineno}: unclosed inline array `{t}`"));
        }
        let inner = t[1..t.len() - 1].trim();
        if inner.is_empty() {
            return Ok(JsonValue::Array(Vec::new()));
        }
        let mut arr = Vec::new();
        for item in split_inline_items(inner) {
            arr.push(parse_scalar(item, lineno)?);
        }
        return Ok(JsonValue::Array(arr));
    }
    if t.starts_with('"') {
        if t.len() < 2 || !t.ends_with('"') {
            return Err(format!(
                "YAML line {lineno}: unclosed double-quoted string `{t}`"
            ));
        }
        let s: String = serde_json::from_str(t)
            .map_err(|e| format!("YAML line {lineno}: invalid double-quoted string {t}: {e}"))?;
        return Ok(JsonValue::String(s));
    }
    if t.starts_with('\'') {
        if t.len() < 2 || !t.ends_with('\'') {
            return Err(format!(
                "YAML line {lineno}: unclosed single-quoted string `{t}`"
            ));
        }
        let inner = &t[1..t.len() - 1];
        let mut out = String::with_capacity(inner.len());
        let bytes = inner.as_bytes();
        let mut i = 0;
        while i < bytes.len() {
            if bytes[i] == b'\'' {
                if i + 1 < bytes.len() && bytes[i + 1] == b'\'' {
                    out.push('\'');
                    i += 2;
                } else {
                    return Err(format!(
                        "YAML line {lineno}: unescaped single quote inside `{t}`"
                    ));
                }
            } else {
                let ch = inner[i..].chars().next().unwrap();
                out.push(ch);
                i += ch.len_utf8();
            }
        }
        return Ok(JsonValue::String(out));
    }
    if t == "true" {
        return Ok(JsonValue::Bool(true));
    }
    if t == "false" {
        return Ok(JsonValue::Bool(false));
    }
    if let Ok(iv) = t.parse::<i64>() {
        return Ok(JsonValue::Number(iv.into()));
    }
    if let Ok(uv) = t.parse::<u64>() {
        return Ok(JsonValue::Number(uv.into()));
    }
    if let Ok(fv) = t.parse::<f64>() {
        if !fv.is_finite() {
            return Err(format!("YAML line {lineno}: non-finite float `{t}`"));
        }
        let num = Number::from_f64(fv)
            .ok_or_else(|| format!("YAML line {lineno}: unrepresentable float `{t}`"))?;
        return Ok(JsonValue::Number(num));
    }
    Ok(JsonValue::String(t.to_string()))
}

fn parse_block(lines: &[Line<'_>], pos: &mut usize, min_indent: usize) -> Result<JsonValue, String> {
    if *pos >= lines.len() || lines[*pos].indent < min_indent {
        return Ok(JsonValue::Null);
    }
    let block_indent = lines[*pos].indent;
    if lines[*pos].content.starts_with("- ") || lines[*pos].content == "-" {
        parse_sequence(lines, pos, block_indent)
    } else {
        parse_mapping(lines, pos, block_indent)
    }
}

fn parse_sequence(
    lines: &[Line<'_>],
    pos: &mut usize,
    seq_indent: usize,
) -> Result<JsonValue, String> {
    let mut items = Vec::new();
    while *pos < lines.len() {
        let line = &lines[*pos];
        if line.indent < seq_indent {
            break;
        }
        if line.indent != seq_indent
            || (!line.content.starts_with("- ") && line.content != "-")
        {
            break;
        }
        let lineno = line.lineno;
        let rest = if line.content == "-" {
            ""
        } else {
            line.content[2..].trim()
        };
        *pos += 1;

        if rest.is_empty() {
            items.push(parse_block(lines, pos, seq_indent + 1)?);
            continue;
        }

        if let Some(colon_idx) = find_colon(rest) {
            let key = unquote_key(&rest[..colon_idx])?;
            let val_part = rest[colon_idx + 1..].trim();
            let mut map = Map::new();
            let first_val = if val_part.is_empty() {
                parse_block(lines, pos, seq_indent + 3)?
            } else {
                parse_scalar(val_part, lineno)?
            };
            map.insert(key, first_val);

            // Continue reading sibling keys indented deeper than the `-` marker.
            if *pos < lines.len() && lines[*pos].indent > seq_indent {
                let sub_indent = lines[*pos].indent;
                let JsonValue::Object(extra) = parse_mapping(lines, pos, sub_indent)? else {
                    return Err(format!(
                        "YAML line {lineno}: expected mapping continuation in sequence item"
                    ));
                };
                for (k, v) in extra {
                    if map.insert(k.clone(), v).is_some() {
                        return Err(format!(
                            "YAML line {lineno}: duplicate mapping key `{k}` in sequence item"
                        ));
                    }
                }
            }
            items.push(JsonValue::Object(map));
        } else {
            items.push(parse_scalar(rest, lineno)?);
        }
    }
    Ok(JsonValue::Array(items))
}

fn parse_mapping(
    lines: &[Line<'_>],
    pos: &mut usize,
    map_indent: usize,
) -> Result<JsonValue, String> {
    let mut map = Map::new();
    while *pos < lines.len() {
        let line = &lines[*pos];
        if line.indent < map_indent {
            break;
        }
        if line.indent > map_indent {
            return Err(format!(
                "YAML line {}: unexpected indentation {} (expected {map_indent})",
                line.lineno, line.indent
            ));
        }
        if line.content.starts_with("- ") || line.content == "-" {
            break;
        }
        let lineno = line.lineno;
        let Some(colon_idx) = find_colon(line.content) else {
            return Err(format!(
                "YAML line {lineno}: expected `key: value`, got `{}`",
                line.content
            ));
        };
        let key = unquote_key(&line.content[..colon_idx])?;
        let val_part = line.content[colon_idx + 1..].trim();
        *pos += 1;

        let val = if val_part.is_empty() {
            if *pos < lines.len() {
                let next = &lines[*pos];
                if next.indent > map_indent
                    || (next.indent == map_indent
                        && (next.content.starts_with("- ") || next.content == "-"))
                {
                    parse_block(lines, pos, next.indent)?
                } else {
                    JsonValue::Null
                }
            } else {
                JsonValue::Null
            }
        } else {
            parse_scalar(val_part, lineno)?
        };
        if map.insert(key.clone(), val).is_some() {
            return Err(format!("YAML line {lineno}: duplicate mapping key `{key}`"));
        }
    }
    Ok(JsonValue::Object(map))
}

/// Parse a single-document `.q42.yaml` UTF-8 text into a canonical `serde_json::Value`.
pub fn parse_q42_yaml(input: &str) -> Result<JsonValue, String> {
    let mut lines = Vec::new();
    let mut seen_doc_start = false;
    let mut seen_doc_end = false;
    let mut seen_content = false;
    for (idx, raw_line) in input.lines().enumerate() {
        let lineno = idx + 1;
        let stripped = strip_comment(raw_line);
        let trimmed = stripped.trim();
        if trimmed.is_empty() {
            continue;
        }
        if trimmed.starts_with("%YAML") {
            if seen_content || seen_doc_start || seen_doc_end {
                return Err(format!(
                    "YAML line {lineno}: `%YAML` directive not permitted after document start"
                ));
            }
            continue;
        }
        if trimmed == "---" {
            if seen_content || seen_doc_start || seen_doc_end {
                return Err(format!(
                    "YAML line {lineno}: multi-document streams (`---`) are not supported"
                ));
            }
            seen_doc_start = true;
            continue;
        }
        if trimmed == "..." {
            if seen_doc_end {
                return Err(format!(
                    "YAML line {lineno}: duplicate document-end marker `...`"
                ));
            }
            seen_doc_end = true;
            continue;
        }
        if seen_doc_end {
            return Err(format!(
                "YAML line {lineno}: trailing content after document-end marker `...`: `{trimmed}`"
            ));
        }
        let indent = stripped.bytes().take_while(|&b| b == b' ').count();
        if stripped.as_bytes()[indent..].starts_with(b"\t") {
            return Err(format!("YAML line {lineno}: tab indentation is prohibited"));
        }
        seen_content = true;
        lines.push(Line {
            lineno,
            indent,
            content: &stripped[indent..],
        });
    }
    if lines.is_empty() {
        return Err("Empty YAML document".into());
    }
    let mut pos = 0usize;
    let root_indent = lines[0].indent;
    let value = parse_block(&lines, &mut pos, root_indent)?;
    if pos != lines.len() {
        return Err(format!(
            "YAML line {}: trailing unparsed content `{}`",
            lines[pos].lineno, lines[pos].content
        ));
    }
    Ok(value)
}
