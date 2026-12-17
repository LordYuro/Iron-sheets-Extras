pub fn escape_inner(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                use std::fmt::Write;
                let _ = write!(out, "\\u{:04x}", c as u32);
            }
            c => out.push(c),
        }
    }
    out
}

pub fn quote(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    out.push_str(&escape_inner(s));
    out.push('"');
    out
}

pub fn b64_encode(bytes: &[u8]) -> String {
    const TBL: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let b0 = chunk[0];
        let b1 = *chunk.get(1).unwrap_or(&0);
        let b2 = *chunk.get(2).unwrap_or(&0);
        let n = (u32::from(b0) << 16) | (u32::from(b1) << 8) | u32::from(b2);
        out.push(TBL[((n >> 18) & 0x3f) as usize] as char);
        out.push(TBL[((n >> 12) & 0x3f) as usize] as char);
        out.push(if chunk.len() > 1 {
            TBL[((n >> 6) & 0x3f) as usize] as char
        } else {
            '='
        });
        out.push(if chunk.len() > 2 {
            TBL[(n & 0x3f) as usize] as char
        } else {
            '='
        });
    }
    out
}

fn unescape_str(bytes: &[u8], start: usize) -> Option<(String, usize)> {
    let mut out = String::new();
    let mut i = start;
    while i < bytes.len() {
        match bytes[i] {
            b'"' => return Some((out, i + 1)),
            b'\\' => {
                i += 1;
                if i >= bytes.len() {
                    return None;
                }
                match bytes[i] {
                    b'"' => out.push('"'),
                    b'\\' => out.push('\\'),
                    b'/' => out.push('/'),
                    b'n' => out.push('\n'),
                    b'r' => out.push('\r'),
                    b't' => out.push('\t'),
                    b'b' => out.push('\x08'),
                    b'f' => out.push('\x0c'),
                    b'u' if i + 4 < bytes.len() => {
                        if let Ok(hex) = core::str::from_utf8(&bytes[i + 1..i + 5])
                            && let Ok(code) = u32::from_str_radix(hex, 16)
                            && let Some(ch) = char::from_u32(code)
                        {
                            out.push(ch);
                            i += 4;
                        }
                    }
                    c => out.push(c as char),
                }
                i += 1;
            }
            _ => {
                let s = core::str::from_utf8(&bytes[i..]).ok()?;
                let ch = s.chars().next()?;
                out.push(ch);
                i += ch.len_utf8();
            }
        }
    }
    None
}

fn skip_ws(b: &[u8], mut i: usize) -> usize {
    while i < b.len() && b[i].is_ascii_whitespace() {
        i += 1;
    }
    i
}

fn skip_value(b: &[u8], mut i: usize) -> Option<usize> {
    i = skip_ws(b, i);
    if i >= b.len() {
        return None;
    }
    match b[i] {
        b'"' => {
            i += 1;
            while i < b.len() {
                match b[i] {
                    b'"' => return Some(i + 1),
                    b'\\' => i += 2,
                    _ => i += 1,
                }
            }
            None
        }
        b'{' | b'[' => {
            let mut depth = 0usize;
            while i < b.len() {
                match b[i] {
                    b'"' => {
                        i = skip_value(b, i)?;
                        continue;
                    }
                    b'{' | b'[' => depth += 1,
                    b'}' | b']' => {
                        depth -= 1;
                        if depth == 0 {
                            return Some(i + 1);
                        }
                    }
                    _ => {}
                }
                i += 1;
            }
            None
        }
        _ => {
            while i < b.len()
                && !b[i].is_ascii_whitespace()
                && !matches!(b[i], b',' | b'}' | b']')
            {
                i += 1;
            }
            Some(i)
        }
    }
}

/// Finds a key at the top level of the given JSON object slice.
pub fn find_key_value<'a>(json: &'a str, key: &str) -> Option<&'a str> {
    let b = json.as_bytes();
    let mut i = skip_ws(b, 0);
    if b.get(i) != Some(&b'{') {
        return None;
    }
    i += 1;
    while i < b.len() {
        i = skip_ws(b, i);
        if i >= b.len() || b[i] == b'}' {
            return None;
        }
        if b[i] == b',' {
            i += 1;
            continue;
        }
        if b[i] != b'"' {
            return None;
        }
        let (k, after_k) = unescape_str(b, i + 1)?;
        i = skip_ws(b, after_k);
        if b.get(i) != Some(&b':') {
            return None;
        }
        i = skip_ws(b, i + 1);
        if k == key {
            return Some(&json[i..]);
        }
        i = skip_value(b, i)?;
    }
    None
}

pub fn json_str(json: &str, key: &str) -> Option<String> {
    let val = find_key_value(json, key)?;
    let bytes = val.as_bytes();
    if bytes.first() != Some(&b'"') {
        return None;
    }
    unescape_str(bytes, 1).map(|(s, _)| s)
}

pub fn json_bool(json: &str, key: &str) -> Option<bool> {
    let val = find_key_value(json, key)?;
    if val.starts_with("true") {
        Some(true)
    } else if val.starts_with("false") {
        Some(false)
    } else {
        None
    }
}

fn num_slice(val: &str) -> Option<&str> {
    let end = val
        .bytes()
        .take_while(|b| {
            b.is_ascii_digit() || matches!(b, b'-' | b'+' | b'.' | b'e' | b'E')
        })
        .count();
    (end > 0).then(|| &val[..end])
}

pub fn json_u32(json: &str, key: &str) -> Option<u32> {
    num_slice(find_key_value(json, key)?)?.parse().ok()
}

pub fn json_u64(json: &str, key: &str) -> Option<u64> {
    num_slice(find_key_value(json, key)?)?.parse().ok()
}

pub fn json_i64(json: &str, key: &str) -> Option<i64> {
    num_slice(find_key_value(json, key)?)?.parse().ok()
}

pub fn json_f32(json: &str, key: &str) -> Option<f32> {
    num_slice(find_key_value(json, key)?)?.parse().ok()
}

pub fn json_f64(json: &str, key: &str) -> Option<f64> {
    num_slice(find_key_value(json, key)?)?.parse().ok()
}

pub fn json_obj<'a>(json: &'a str, key: &str) -> Option<&'a str> {
    let val = find_key_value(json, key)?;
    let b = val.as_bytes();
    if b.first() != Some(&b'{') {
        return None;
    }
    let end = skip_value(b, 0)?;
    Some(&val[..end])
}

pub fn json_arr<'a>(json: &'a str, key: &str) -> Option<&'a str> {
    let val = find_key_value(json, key)?;
    let b = val.as_bytes();
    if b.first() != Some(&b'[') {
        return None;
    }
    let end = skip_value(b, 0)?;
    Some(&val[..end])
}

pub fn array_items(arr: &str) -> Vec<&str> {
    let b = arr.as_bytes();
    let mut i = skip_ws(b, 0);
    if b.get(i) != Some(&b'[') {
        return Vec::new();
    }
    i += 1;
    let mut out = Vec::new();
    while i < b.len() {
        i = skip_ws(b, i);
        if i >= b.len() || b[i] == b']' {
            break;
        }
        if b[i] == b',' {
            i += 1;
            continue;
        }
        let Some(end) = skip_value(b, i) else {
            break;
        };
        out.push(&arr[i..end]);
        i = end;
    }
    out
}

pub fn parse_f32_array(arr: &str) -> Vec<f32> {
    array_items(arr)
        .into_iter()
        .filter_map(|item| item.trim().parse::<f32>().ok())
        .collect()
}

pub fn parse_usize_array(arr: &str) -> Vec<usize> {
    array_items(arr)
        .into_iter()
        .filter_map(|item| item.trim().parse::<usize>().ok())
        .collect()
}

pub fn parse_string_array(arr: &str) -> Vec<String> {
    array_items(arr)
        .into_iter()
        .filter_map(|item| {
            let bytes = item.trim().as_bytes();
            bytes
                .strip_prefix(b"\"")
                .and_then(|rest| unescape_str(rest, 0).map(|(s, _)| s))
        })
        .collect()
}

pub fn unquote_json_string(raw: &str) -> String {
    let trimmed = raw.trim();
    if let Some(bytes) = trimmed.as_bytes().strip_prefix(b"\"")
        && let Some((s, _)) = unescape_str(bytes, 0)
    {
        return s;
    }
    String::new()
}
