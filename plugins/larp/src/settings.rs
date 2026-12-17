use crate::json;
use crate::state::LarpState;

enum ControlKind<'a> {
    Toggle(bool),
    Slider {
        value: f32,
        min: f32,
        max: f32,
        step: f32,
        suffix: &'a str,
    },
    Select {
        value: &'a str,
        options: &'a [&'a str],
    },
    Text {
        value: &'a str,
        placeholder: &'a str,
    },
    Button(&'a str),
    Label(&'a str),
}

pub fn render_settings_json(st: &LarpState) -> String {
    let timeout_str = format!("{}s", st.idle_timeout_s);
    let circ_preview = st
        .circadian_preview_hour
        .map_or(-1.0, f32::from);

    let controls: Vec<(&str, &str, &str, ControlKind<'_>)> = vec![
        ("Typewriter", "Typewriter Focus Mode", "toggle-typewriter", ControlKind::Toggle(st.typewriter)),
        ("Typewriter", "Courier Prime Font", "toggle-typewriter-font", ControlKind::Toggle(st.typewriter_font)),
        ("Typewriter", "Typewriter Ligatures", "toggle-typewriter-ligatures", ControlKind::Toggle(st.typewriter_ligatures)),
        ("Typewriter", "Dust Sparkles", "toggle-typewriter-sparkles", ControlKind::Toggle(st.typewriter_sparkles)),

        ("Glow", "Syntax Color Glow", "toggle-color-glow", ControlKind::Toggle(st.color_glow)),
        ("Glow", "Focused UI Glow", "toggle-ui-glow", ControlKind::Toggle(st.ui_glow)),
        ("Glow", "Glow Intensity", "set-glow-intensity", ControlKind::Slider {
            value: (st.glow_intensity * 100.0).round().clamp(10.0, 150.0),
            min: 10.0,
            max: 150.0,
            step: 5.0,
            suffix: "%",
        }),

        ("Kinetic", "Typing Phosphor Trail", "toggle-phosphor-trail", ControlKind::Toggle(st.phosphor_trail)),
        ("Kinetic", "Tab Switch Glitch", "toggle-tab-glitch", ControlKind::Toggle(st.tab_glitch)),
        ("Kinetic", "Replay Tab Glitch", "trigger-tab-glitch", ControlKind::Button("Replay")),
        ("Kinetic", "Heading Jump Sweep", "toggle-heading-sweep", ControlKind::Toggle(st.heading_sweep)),

        ("Atmosphere", "Ambient Stars", "toggle-ambient-stars", ControlKind::Toggle(st.ambient_stars)),
        ("Atmosphere", "Circadian Theme Tint", "toggle-circadian", ControlKind::Toggle(st.circadian_tint)),
        ("Atmosphere", "Circadian Tint Strength", "set-circadian-strength", ControlKind::Slider {
            value: (st.circadian_strength * 100.0).round().clamp(5.0, 45.0),
            min: 5.0,
            max: 45.0,
            step: 5.0,
            suffix: "%",
        }),
        ("Atmosphere", "Circadian Preview Hour (-1 = Live)", "set-circadian-preview", ControlKind::Slider {
            value: circ_preview,
            min: -1.0,
            max: 23.0,
            step: 1.0,
            suffix: "h",
        }),
        ("Atmosphere", "Analog Paper Grain", "toggle-paper-grain", ControlKind::Toggle(st.paper_grain)),
        ("Atmosphere", "Paper Grain Strength", "cycle-paper-strength", ControlKind::Select {
            value: st.paper_strength.display_name(),
            options: &["Subtle", "Medium", "Archival"],
        }),

        ("Weather", "Mode", "cycle-weather-mode", ControlKind::Select {
            value: st.weather_mode.display_name(),
            options: &["Off", "Seasonal", "Location (Live)", "Rain", "Embers", "Snow"],
        }),
        ("Weather", "Season Hemisphere", "cycle-weather-hemisphere", ControlKind::Select {
            value: st.weather_hemisphere.display_name(),
            options: &["Northern", "Southern"],
        }),
        ("Weather", "Location City", "set-weather-location", ControlKind::Text {
            value: &st.weather_location,
            placeholder: "e.g. Berlin, Tokyo, Reykjavik",
        }),
        ("Weather", "Refresh Live Weather", "refresh-weather", ControlKind::Button("Refresh")),
        ("Weather", "Live Status", "refresh-weather", ControlKind::Label(&st.weather_status)),

        ("Screensaver", "Idle Cipher Veil", "toggle-idle-cipher", ControlKind::Toggle(st.idle_cipher)),
        ("Screensaver", "Glyph Style", "cycle-idle-charset", ControlKind::Select {
            value: st.idle_charset.display_name(),
            options: &["Japanese (Katakana)", "Runes", "Hex", "Binary"],
        }),
        ("Screensaver", "Idle Timeout", "cycle-idle-timeout", ControlKind::Select {
            value: &timeout_str,
            options: &["30s", "60s", "120s", "300s", "600s"],
        }),
        ("Screensaver", "Glyph Speed", "cycle-idle-speed", ControlKind::Select {
            value: st.idle_speed.display_name(),
            options: &["Gentle", "Calm", "Brisk"],
        }),
        ("Screensaver", "Preview Veil", "trigger-idle-cipher", ControlKind::Button("Preview")),

        ("Code Blocks", "Stylized Code Blocks", "toggle-codeblocks", ControlKind::Toggle(st.codeblocks)),
        ("Code Blocks", "Style", "cycle-codeblock-style", ControlKind::Select {
            value: st.codeblock_style.display_name(),
            options: &["Theme", "Holo", "Ember", "Cyberpunk"],
        }),
        ("Code Blocks", "Hover Scan", "toggle-codeblock-scan", ControlKind::Toggle(st.codeblock_scan)),
        ("Code Blocks", "Flicker", "toggle-codeblock-flicker", ControlKind::Toggle(st.codeblock_flicker)),

        ("CRT", "CRT Screen Overlay", "toggle-crt-screen", ControlKind::Toggle(st.crt_screen)),
        ("CRT", "CRT Flicker", "toggle-crt-flicker", ControlKind::Toggle(st.crt_flicker)),
        ("CRT", "CRT Boot on Startup", "toggle-crt-auto-boot", ControlKind::Toggle(st.crt_auto_boot)),
        ("CRT", "Power-On Boot", "trigger-crt-boot", ControlKind::Button("Replay")),

        ("Galaxy", "Solar Systems", "toggle-galaxy-solar", ControlKind::Toggle(st.galaxy_solar)),
        ("Galaxy", "Star Labels", "toggle-galaxy-labels", ControlKind::Toggle(st.galaxy_labels)),
        ("Galaxy", "Pause Orbit", "toggle-galaxy-pause", ControlKind::Toggle(st.galaxy_paused)),

        ("Reset", "Defaults", "reset-defaults", ControlKind::Button("Reset")),
    ];

    let mut out = String::from("[");
    for (i, (group, label, cmd, kind)) in controls.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        let kind_fields = match kind {
            ControlKind::Toggle(checked) => format!("\"kind\":\"toggle\",\"checked\":{checked}"),
            ControlKind::Slider { value, min, max, step, suffix } => {
                if suffix.is_empty() {
                    format!(
                        "\"kind\":\"slider\",\"value\":{value:.2},\"min\":{min:.2},\"max\":{max:.2},\"step\":{step:.2}"
                    )
                } else {
                    format!(
                        "\"kind\":\"slider\",\"value\":{value:.2},\"min\":{min:.2},\"max\":{max:.2},\"step\":{step:.2},\"suffix\":{}",
                        json::quote(suffix)
                    )
                }
            }
            ControlKind::Select { value, options } => {
                let mut opts = String::from("[");
                for (oi, opt) in options.iter().enumerate() {
                    if oi > 0 {
                        opts.push(',');
                    }
                    opts.push_str(&json::quote(opt));
                }
                opts.push(']');
                format!(
                    "\"kind\":\"select\",\"value\":{},\"options\":{opts}",
                    json::quote(value)
                )
            }
            ControlKind::Text { value, placeholder } => format!(
                "\"kind\":\"text\",\"value\":{},\"placeholder\":{}",
                json::quote(value),
                json::quote(placeholder)
            ),
            ControlKind::Button(text) => {
                format!("\"kind\":\"button\",\"text\":{}", json::quote(text))
            }
            ControlKind::Label(text) => {
                format!("\"kind\":\"label\",\"text\":{}", json::quote(text))
            }
        };
        out.push_str(&format!(
            "{{\"group\":{},\"label\":{},\"cmd\":{},{} }}",
            json::quote(group),
            json::quote(label),
            json::quote(cmd),
            kind_fields
        ));
    }
    out.push(']');
    out
}
