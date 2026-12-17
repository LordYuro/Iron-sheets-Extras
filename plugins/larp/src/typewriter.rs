use crate::json;
use crate::state::LarpState;

static COURIER_PRIME_BYTES: &[u8] = include_bytes!("../assets/CourierPrime-Regular.ttf");

pub fn font_registration_json() -> String {
    let b64 = json::b64_encode(COURIER_PRIME_BYTES);
    format!(r#"{{"id":"typewriter","bytes_b64":"{b64}"}}"#)
}

pub fn editor_style_json(st: &LarpState) -> String {
    if !st.typewriter {
        return r#"{"clear":true}"#.to_string();
    }
    let font_field = if st.typewriter_font {
        r#","font_family":"plugin:larp/typewriter""#
    } else {
        ""
    };
    format!(
        r#"{{"clear":true,"column_max_width":680.0,"center_caret_y":0.5,"hide_chrome":true,"line_height_scale":1.25{font_field}}}"#
    )
}

pub fn exit_hud_json(st: &LarpState) -> String {
    if st.typewriter {
        r#"{"id":"typewriter-exit","anchor":"top_right","offset":[-12.0,12.0],"interactive":true,"clear":true,"widgets":[{"kind":"button","id":"exit","label":"Exit Typewriter"}]}"#.to_string()
    } else {
        r#"{"id":"typewriter-exit","anchor":"top_right","offset":[0.0,0.0],"interactive":false,"clear":true,"widgets":[]}"#.to_string()
    }
}

const LIGATURES: &[(&str, &str)] = &[
    ("---", "—"),
    ("...", "…"),
    ("->", "→"),
    ("<-", "←"),
    ("=>", "⇒"),
    ("!=", "≠"),
    ("<=", "≤"),
    (">=", "≥"),
];

pub fn build_ligature_decorations(ev: &str) -> Vec<String> {
    let Some(items_arr) = json::json_arr(ev, "items") else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for item in json::array_items(items_arr) {
        let Some(key) = json::json_u64(item, "key") else {
            continue;
        };
        let Some(text) = json::json_str(item, "text") else {
            continue;
        };
        let skips: Vec<[usize; 2]> = json::json_arr(item, "skip")
            .map(|arr| {
                json::array_items(arr)
                    .into_iter()
                    .filter_map(|pair| {
                        let v = json::parse_usize_array(pair);
                        (v.len() == 2 && v[0] < v[1]).then_some([v[0], v[1]])
                    })
                    .collect()
            })
            .unwrap_or_default();

        let spans = find_ligature_spans(&text, &skips);
        if spans.is_empty() {
            continue;
        }
        let mut decos = Vec::with_capacity(spans.len());
        for (a, b, repl) in spans {
            decos.push(format!(
                r#"{{"range":[{a},{b}],"style":"custom","glyph_replace":{}}}"#,
                json::quote(repl)
            ));
        }
        out.push(format!(r#"{{"key":{key},"decos":[{}]}}"#, decos.join(",")));
    }
    out
}

pub fn find_ligature_spans(text: &str, skips: &[[usize; 2]]) -> Vec<(usize, usize, &'static str)> {
    let mut out = Vec::new();
    let mut i = 0usize;
    let mut skip_idx = 0usize;
    let len = text.len();

    while i < len {
        while skip_idx < skips.len() && skips[skip_idx][1] <= i {
            skip_idx += 1;
        }
        if skip_idx < skips.len() && i >= skips[skip_idx][0] && i < skips[skip_idx][1] {
            i = skips[skip_idx][1].min(len);
            while i < len && !text.is_char_boundary(i) {
                i += 1;
            }
            continue;
        }
        if !text.is_char_boundary(i) {
            i += 1;
            continue;
        }
        let rest = &text[i..];
        let mut matched: Option<(usize, &'static str)> = None;
        for &(pat, repl) in LIGATURES {
            if rest.starts_with(pat) {
                let end = i + pat.len();
                let overlaps_skip = skips
                    .iter()
                    .any(|&[sa, sb]| i < sb && end > sa);
                if !overlaps_skip {
                    matched = Some((end, repl));
                }
                break;
            }
        }
        if let Some((end, repl)) = matched {
            out.push((i, end, repl));
            i = end;
        } else if let Some(ch) = rest.chars().next() {
            i += ch.len_utf8();
        } else {
            break;
        }
    }
    out
}
