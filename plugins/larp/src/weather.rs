use crate::host;
use crate::json;
use crate::state::{Hemisphere, LarpState, ResolvedWeather, WeatherSetting};

pub const WEATHER_FRAG: &str = r#"
in vec2 v_uv;
uniform vec2 u_resolution;
uniform float u_time;
uniform vec2 u_scroll;
uniform float u_dark;
uniform vec4 u_theme_accent;
uniform float u_mode;
out vec4 fragColor;

float hash12(vec2 p) {
    vec3 p3 = fract(vec3(p.xyx) * 0.1031);
    p3 += dot(p3, p3.yzx + 33.33);
    return fract((p3.x + p3.y) * p3.z);
}

vec2 hash22(vec2 p) {
    vec3 p3 = fract(vec3(p.xyx) * vec3(0.1031, 0.1030, 0.0973));
    p3 += dot(p3, p3.yzx + 33.33);
    return fract((p3.xx + p3.yz) * p3.zy);
}

void main() {
    float aspect = u_resolution.x / max(u_resolution.y, 1.0);
    vec2 uv_top = vec2(v_uv.x * aspect, 1.0 - v_uv.y);
    float boost = 1.0 + clamp(abs(u_scroll.y) * 0.035, 0.0, 2.2);
    vec3 col = vec3(0.0);
    float alpha = 0.0;

    if (u_mode < 1.5) {
        // Mode 1: Cyber Rain streaks
        vec2 r_uv = vec2(uv_top.x + uv_top.y * 0.18, uv_top.y);
        for (int i = 0; i < 2; i++) {
            float fi = float(i);
            float cols = (i == 0) ? 28.0 : 44.0;
            float speed = ((i == 0) ? 1.55 : 1.05) * boost;
            vec2 grid = vec2(r_uv.x * cols, r_uv.y * (cols * 0.22) - u_time * speed);
            vec2 id = floor(grid);
            vec2 f = fract(grid);
            vec2 rnd = hash22(id + fi * 31.0);
            if (rnd.x > 0.78) {
                float dx = abs(f.x - (0.2 + 0.6 * rnd.y));
                float streak = (1.0 - smoothstep(0.015, 0.055, dx)) * smoothstep(0.15, 0.95, f.y) * (1.0 - smoothstep(0.88, 1.0, f.y));
                float vis = streak * ((i == 0) ? 0.34 : 0.20) * ((u_dark > 0.5) ? 1.0 : 0.65);
                vec3 rcol = mix(vec3(0.45, 0.82, 1.0), u_theme_accent.rgb, 0.40);
                col += rcol * vis;
                alpha += vis;
            }
        }
    } else if (u_mode < 2.5) {
        // Mode 2: Rising Furnace Embers
        for (int i = 0; i < 2; i++) {
            float fi = float(i);
            float scale = (i == 0) ? 14.0 : 22.0;
            float speed = ((i == 0) ? 0.32 : 0.22) * boost;
            vec2 grid = vec2(uv_top.x * scale + sin(u_time * 0.8 + uv_top.y * 4.0 + fi) * 0.25, uv_top.y * scale + u_time * speed);
            vec2 id = floor(grid);
            vec2 f = fract(grid) - 0.5;
            vec2 rnd = hash22(id + fi * 53.0);
            if (rnd.x > 0.80) {
                vec2 center = (rnd - 0.5) * 0.55;
                float d = length(f - center);
                float ember = 1.0 - smoothstep(0.02, 0.14, d);
                float pulse = 0.55 + 0.45 * sin(u_time * (2.5 + rnd.y * 3.0) + rnd.x * 12.0);
                float vis = ember * pulse * ((i == 0) ? 0.55 : 0.32);
                vec3 ecol = mix(vec3(1.0, 0.42, 0.12), vec3(1.0, 0.85, 0.38), rnd.y);
                col += ecol * vis;
                alpha += vis * 0.85;
            }
        }
    } else {
        // Mode 3: Quiet Snowfall
        for (int i = 0; i < 2; i++) {
            float fi = float(i);
            float scale = (i == 0) ? 16.0 : 26.0;
            float speed = ((i == 0) ? 0.26 : 0.16) * boost;
            vec2 grid = vec2(uv_top.x * scale + sin(u_time * 0.55 + uv_top.y * 3.0 + fi) * 0.3, uv_top.y * scale - u_time * speed);
            vec2 id = floor(grid);
            vec2 f = fract(grid) - 0.5;
            vec2 rnd = hash22(id + fi * 71.0);
            if (rnd.x > 0.78) {
                vec2 center = (rnd - 0.5) * 0.55;
                float d = length(f - center);
                float flake = 1.0 - smoothstep(0.04, 0.16, d);
                float vis = flake * ((i == 0) ? 0.42 : 0.24) * ((u_dark > 0.5) ? 1.0 : 0.55);
                vec3 scol = (u_dark > 0.5) ? vec3(0.88, 0.93, 1.0) : vec3(0.45, 0.56, 0.75);
                col += scol * vis;
                alpha += vis;
            }
        }
    }

    // Focus margins gently so center reading stays crystal clear
    float edge = 0.55 + 0.45 * smoothstep(0.05, 0.48, abs(v_uv.x - 0.5));
    fragColor = vec4(col * edge, clamp(alpha * edge, 0.0, 0.55));
}
"#;

pub fn month_from_unix_ms(unix_ms: i64) -> u32 {
    let days = unix_ms.div_euclid(86_400_000);
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    m as u32
}

pub fn seasonal_weather(month: u32, hemi: Hemisphere) -> ResolvedWeather {
    let winter = match hemi {
        Hemisphere::North => matches!(month, 12 | 1 | 2),
        Hemisphere::South => matches!(month, 6 | 7 | 8),
    };
    let summer = match hemi {
        Hemisphere::North => matches!(month, 6 | 7 | 8),
        Hemisphere::South => matches!(month, 12 | 1 | 2),
    };
    if winter {
        ResolvedWeather::Snow
    } else if summer {
        ResolvedWeather::Embers
    } else {
        ResolvedWeather::Rain
    }
}

pub fn map_wmo_code(code: u32) -> (ResolvedWeather, &'static str) {
    match code {
        0 | 1 => (ResolvedWeather::Embers, "Clear"),
        2 | 3 => (ResolvedWeather::Embers, "Cloudy"),
        45 | 48 => (ResolvedWeather::Snow, "Fog"),
        51..=67 | 80..=82 => (ResolvedWeather::Rain, "Rain"),
        71..=77 | 85..=86 => (ResolvedWeather::Snow, "Snow"),
        95..=99 => (ResolvedWeather::Rain, "Thunderstorm"),
        _ => (ResolvedWeather::Rain, "Mixed"),
    }
}

pub fn url_encode(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char);
            }
            b' ' => out.push_str("%20"),
            other => {
                use std::fmt::Write;
                let _ = write!(out, "%{other:02X}");
            }
        }
    }
    out
}

pub fn effective_weather(st: &LarpState) -> Option<ResolvedWeather> {
    match st.weather_mode {
        WeatherSetting::Off => None,
        WeatherSetting::Rain => Some(ResolvedWeather::Rain),
        WeatherSetting::Embers => Some(ResolvedWeather::Embers),
        WeatherSetting::Snow => Some(ResolvedWeather::Snow),
        WeatherSetting::Seasonal => st.weather_resolved.or(Some(ResolvedWeather::Rain)),
        WeatherSetting::Location => st.weather_resolved.or(Some(ResolvedWeather::Rain)),
    }
}

pub fn refresh_weather(st: &mut LarpState, http_out: &mut Vec<String>) {
    match st.weather_mode {
        WeatherSetting::Off => {
            st.weather_status = "Off".to_string();
        }
        WeatherSetting::Rain => st.weather_status = "Manual: Rain".to_string(),
        WeatherSetting::Embers => st.weather_status = "Manual: Embers".to_string(),
        WeatherSetting::Snow => st.weather_status = "Manual: Snow".to_string(),
        WeatherSetting::Seasonal => {
            if (st.time_s - st.weather_last_fetch_s) >= 300.0 {
                st.weather_last_fetch_s = st.time_s;
                let month = host::clock()
                    .and_then(|c| json::json_i64(&c, "unix_ms"))
                    .map_or(10, month_from_unix_ms);
                let res = seasonal_weather(month, st.weather_hemisphere);
                st.weather_resolved = Some(res);
                st.weather_status = format!("Seasonal (m{month}): {res:?}");
            }
        }
        WeatherSetting::Location => {
            let due = (st.time_s - st.weather_last_fetch_s) >= 900.0;
            if due && !st.weather_geo_pending {
                let city = if st.weather_location.trim().is_empty() {
                    "Berlin"
                } else {
                    st.weather_location.trim()
                };
                st.weather_last_fetch_s = st.time_s;
                st.weather_geo_pending = true;
                st.weather_status = format!("Looking up {city}...");
                let url = format!(
                    "https://geocoding-api.open-meteo.com/v1/search?name={}&count=1&language=en&format=json",
                    url_encode(city)
                );
                http_out.push(format!(
                    r#"{{"id":"larp-geo","method":"GET","url":{},"timeout_ms":5000}}"#,
                    json::quote(&url)
                ));
            }
        }
    }
}

pub fn handle_http_response(st: &mut LarpState, ev: &str, http_out: &mut Vec<String>) -> bool {
    let id = json::json_str(ev, "id").unwrap_or_default();
    let ok = json::json_bool(ev, "ok").unwrap_or(false);
    let body = json::json_str(ev, "body").unwrap_or_default();

    match id.as_str() {
        "larp-geo" => {
            st.weather_geo_pending = false;
            if !ok {
                st.weather_status = "Geocoding request failed".to_string();
                return true;
            }
            let Some(results) = json::json_arr(&body, "results") else {
                st.weather_status = "City not found".to_string();
                return true;
            };
            let items = json::array_items(results);
            let Some(first) = items.first() else {
                st.weather_status = "City not found".to_string();
                return true;
            };
            let (Some(lat), Some(lon)) = (json::json_f64(first, "latitude"), json::json_f64(first, "longitude")) else {
                st.weather_status = "Invalid geocoding response".to_string();
                return true;
            };
            let name = json::json_str(first, "name").unwrap_or_else(|| "Location".to_string());
            st.weather_pending_lat_lon = Some((lat, lon, name));
            let url = format!(
                "https://api.open-meteo.com/v1/forecast?latitude={lat:.4}&longitude={lon:.4}&current=weather_code,temperature_2m"
            );
            http_out.push(format!(
                r#"{{"id":"larp-wx","method":"GET","url":{},"timeout_ms":5000}}"#,
                json::quote(&url)
            ));
            true
        }
        "larp-wx" => {
            if !ok {
                st.weather_status = "Weather fetch failed".to_string();
                return true;
            }
            let Some(current) = json::json_obj(&body, "current") else {
                st.weather_status = "Invalid weather response".to_string();
                return true;
            };
            let code = json::json_u32(current, "weather_code").unwrap_or(0);
            let temp = json::json_f32(current, "temperature_2m").unwrap_or(0.0);
            let (resolved, label) = map_wmo_code(code);
            st.weather_resolved = Some(resolved);
            let city_name = st
                .weather_pending_lat_lon
                .as_ref()
                .map_or("Live", |x| x.2.as_str());
            st.weather_status = format!("{city_name}: {temp:.1}°C · {label}");
            true
        }
        _ => false,
    }
}
