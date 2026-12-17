use crate::host;
use crate::json;
use crate::state::LarpState;

fn parse_rgb(hex: &str) -> Option<[u8; 3]> {
    let h = hex.trim().strip_prefix('#')?;
    if h.len() < 6 {
        return None;
    }
    let r = u8::from_str_radix(&h[0..2], 16).ok()?;
    let g = u8::from_str_radix(&h[2..4], 16).ok()?;
    let b = u8::from_str_radix(&h[4..6], 16).ok()?;
    Some([r, g, b])
}

fn lerp_rgb(a: [u8; 3], b: [u8; 3], t: f32) -> [u8; 3] {
    let t = t.clamp(0.0, 1.0);
    let mix = |x: u8, y: u8| -> u8 { (f32::from(x) + (f32::from(y) - f32::from(x)) * t).round() as u8 };
    [mix(a[0], b[0]), mix(a[1], b[1]), mix(a[2], b[2])]
}

pub fn refresh_clock_if_due(st: &mut LarpState, force: bool) {
    if st.circadian_preview_hour.is_some() {
        return;
    }
    if !force && (st.time_s - st.circadian_last_check_s) < 60.0 {
        return;
    }
    st.circadian_last_check_s = st.time_s;
    if let Some(clk) = host::clock() {
        let h = json::json_u32(&clk, "local_hour").unwrap_or(22).min(23);
        let m = json::json_u32(&clk, "local_minute").unwrap_or(0).min(59);
        st.circadian_hour_f = h as f32 + (m as f32 / 60.0);
    }
}

pub fn active_hour_f(st: &LarpState) -> f32 {
    st.circadian_preview_hour
        .map_or(st.circadian_hour_f, f32::from)
        .rem_euclid(24.0)
}

pub fn circadian_hex_for(st: &LarpState) -> String {
    let night = st
        .theme
        .circadian_night
        .as_deref()
        .and_then(parse_rgb)
        .unwrap_or([0x6b, 0x21, 0xff]);
    let dawn = st
        .theme
        .circadian_dawn
        .as_deref()
        .and_then(parse_rgb)
        .unwrap_or([0xe8, 0x79, 0xa8]);
    let noon = st
        .theme
        .circadian_day
        .as_deref()
        .and_then(parse_rgb)
        .unwrap_or([0x38, 0xbd, 0xf8]);
    let afternoon = st
        .theme
        .circadian_day
        .as_deref()
        .and_then(parse_rgb)
        .unwrap_or([0xf5, 0xc4, 0x51]);
    let dusk = st
        .theme
        .circadian_dusk
        .as_deref()
        .and_then(parse_rgb)
        .unwrap_or([0xff, 0x7b, 0x3a]);

    let h = active_hour_f(st);
    let rgb = if h < 5.0 {
        night
    } else if h < 8.0 {
        lerp_rgb(night, dawn, (h - 5.0) / 3.0)
    } else if h < 12.0 {
        lerp_rgb(dawn, noon, (h - 8.0) / 4.0)
    } else if h < 16.0 {
        lerp_rgb(noon, afternoon, (h - 12.0) / 4.0)
    } else if h < 20.0 {
        lerp_rgb(afternoon, dusk, (h - 16.0) / 4.0)
    } else if h < 22.5 {
        lerp_rgb(dusk, night, (h - 20.0) / 2.5)
    } else {
        night
    };
    format!("#{:02x}{:02x}{:02x}", rgb[0], rgb[1], rgb[2])
}

pub fn theme_override_json(st: &LarpState) -> String {
    if !st.circadian_tint {
        return r#"{"clear":true}"#.to_string();
    }
    let hex = circadian_hex_for(st);
    let strength = st.circadian_strength.clamp(0.05, 0.45);
    format!(
        r#"{{"clear":true,"tint":{{"color":"{hex}","strength":{strength:.3},"scope":"all"}}}}"#
    )
}
