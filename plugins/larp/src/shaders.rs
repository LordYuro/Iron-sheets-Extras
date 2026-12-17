use crate::cipher;
use crate::circadian;
use crate::json;
use crate::state::LarpState;
use crate::weather;

pub const BLOOM_H_FRAG: &str = r#"
in vec2 v_uv;
uniform sampler2D u_screen;
uniform vec2 u_resolution;
uniform float u_dpi;
uniform float u_dark;
uniform vec4 u_theme_bg;
uniform vec4 u_theme_panel;
uniform vec4 u_theme_text;
uniform vec4 u_glow_tint;
uniform float u_is_ui;
out vec4 fragColor;

vec3 extract_accent(vec2 uv, vec3 bg_ref, vec3 panel_ref) {
    vec3 c = texture(u_screen, clamp(uv, vec2(0.001), vec2(0.999))).rgb;
    float d_bg = length(c - bg_ref);
    float d_panel = length(c - panel_ref);
    float bg_dist = (u_is_ui > 0.5) ? min(d_bg, d_panel) : d_bg;

    // Reject normal body text (including anti-aliased edges) along the bg -> text RGB line
    vec3 text_dir = u_theme_text.rgb - bg_ref;
    float len2 = max(dot(text_dir, text_dir), 1e-4);
    float t = clamp(dot(c - bg_ref, text_dir) / len2, 0.0, 1.0);
    float off_text = length(c - (bg_ref + text_dir * t));

    float max_c = max(c.r, max(c.g, c.b));
    float min_c = min(c.r, min(c.g, c.b));
    float chroma = max_c - min_c;

    float mask = smoothstep(0.09, 0.24, bg_dist)
               * smoothstep(0.09, 0.26, off_text)
               * smoothstep(0.08, 0.25, chroma);

    vec3 glow_col = (u_dark > 0.5)
        ? mix(c, u_glow_tint.rgb, 0.12)
        : mix(u_glow_tint.rgb, c, 0.65);
    return glow_col * clamp(mask * 1.35, 0.0, 1.35);
}

void main() {
    float step_x = (1.15 * max(u_dpi, 1.0)) / max(u_resolution.x, 1.0);
    vec3 bg_ref = (u_is_ui > 0.5) ? u_theme_panel.rgb : u_theme_bg.rgb;
    vec3 panel_ref = u_theme_panel.rgb;

    vec3 accum = vec3(0.0);
    float w_sum = 0.0;
    for (int i = -6; i <= 6; i++) {
        float fi = float(i);
        float w = exp(-0.5 * (fi * fi) / 6.76);
        accum += extract_accent(v_uv + vec2(fi * step_x, 0.0), bg_ref, panel_ref) * w;
        w_sum += w;
    }
    fragColor = vec4(accum / max(w_sum, 1e-4), 1.0);
}
"#;

pub const BLOOM_V_FRAG: &str = r#"
in vec2 v_uv;
uniform sampler2D u_tex0;
uniform vec2 u_resolution;
uniform float u_dpi;
uniform float u_dark;
uniform float u_intensity;
out vec4 fragColor;

float hash12(vec2 p) {
    vec3 p3 = fract(vec3(p.xyx) * 0.1031);
    p3 += dot(p3, p3.yzx + 33.33);
    return fract((p3.x + p3.y) * p3.z);
}

void main() {
    float step_y = (1.15 * max(u_dpi, 1.0)) / max(u_resolution.y, 1.0);
    vec3 accum = vec3(0.0);
    float w_sum = 0.0;
    for (int i = -6; i <= 6; i++) {
        float fi = float(i);
        float w = exp(-0.5 * (fi * fi) / 6.76);
        vec2 uv = clamp(v_uv + vec2(0.0, fi * step_y), vec2(0.001), vec2(0.999));
        accum += texture(u_tex0, uv).rgb * w;
        w_sum += w;
    }

    vec3 bloom = (accum / max(w_sum, 1e-4)) * u_intensity;
    float dither = (hash12(gl_FragCoord.xy) - 0.5) / 255.0;
    vec3 out_rgb = max(vec3(0.0), bloom * ((u_dark > 0.5) ? 0.92 : 0.72) + dither);
    float alpha = clamp(length(bloom) * 0.65, 0.0, 0.85);
    fragColor = vec4(out_rgb, alpha);
}
"#;

pub const PHOSPHOR_FRAG: &str = r#"
in vec2 v_uv;
uniform sampler2D u_screen;
uniform sampler2D u_prev_frame;
uniform vec2 u_resolution;
uniform vec2 u_logical_size;
uniform float u_dpi;
uniform float u_dt;
uniform vec4 u_caret;
uniform vec4 u_theme_bg;
uniform vec4 u_glow_tint;
uniform float u_ignite;
uniform float u_intensity;
out vec4 fragColor;

float glyph_signal(vec2 uv, vec3 bg) {
    vec3 c = texture(u_screen, clamp(uv, vec2(0.001), vec2(0.999))).rgb;
    float diff = length(c - bg);
    return smoothstep(0.07, 0.28, diff);
}

void main() {
    float decay = exp(-clamp(u_dt, 0.0, 0.1) * 3.6);
    vec3 prev = texture(u_prev_frame, v_uv).rgb * decay;
    // Cool phosphor softly from hot gold toward theme violet as it fades
    prev = mix(prev, prev * vec3(0.78, 0.56, 1.14), clamp(u_dt * 2.4, 0.0, 0.28));

    vec3 spark = vec3(0.0);
    if (u_ignite > 0.01 && u_caret.w > 0.0001) {
        vec2 uv_top = vec2(v_uv.x, 1.0 - v_uv.y);
        float aspect = u_logical_size.y / max(u_logical_size.x, 1.0);
        float char_h = u_caret.w;
        float char_w = char_h * aspect * 0.62;
        vec2 glyph_center = vec2(u_caret.x - char_w * 0.58, u_caret.y + char_h * 0.50);
        vec2 delta = (uv_top - glyph_center) / max(vec2(char_w * 1.15, char_h * 0.72), vec2(1e-4));
        float r2 = dot(delta, delta);
        float win = 1.0 - smoothstep(0.35, 1.55, r2);

        if (win > 0.001) {
            vec2 px_pt = vec2(max(u_dpi, 1.0)) / max(u_resolution, vec2(1.0));
            vec3 bg = u_theme_bg.rgb;
            float core = glyph_signal(v_uv, bg);
            float halo = (
                glyph_signal(v_uv + vec2(px_pt.x * 1.8, 0.0), bg) +
                glyph_signal(v_uv - vec2(px_pt.x * 1.8, 0.0), bg) +
                glyph_signal(v_uv + vec2(0.0, px_pt.y * 1.8), bg) +
                glyph_signal(v_uv - vec2(0.0, px_pt.y * 1.8), bg)
            ) * 0.25;

            vec3 gold_hot = vec3(1.0, 0.84, 0.38);
            vec3 violet_aura = mix(vec3(0.62, 0.30, 1.0), u_glow_tint.rgb, 0.55);
            spark = (gold_hot * core * 0.92 + violet_aura * halo * 0.42) * win * u_ignite * u_intensity;
        }
    }

    vec3 next_rgb = min(vec3(0.96), prev + spark * (1.0 - prev));
    if (dot(next_rgb, vec3(1.0)) < 0.004) {
        next_rgb = vec3(0.0);
    }
    // Output alpha 1.0 so feedback ping-pong + additive composite preserves exact linear decay
    fragColor = vec4(next_rgb, 1.0);
}
"#;

pub const CRT_POST_FRAG: &str = r#"
in vec2 v_uv;
uniform sampler2D u_screen;
uniform vec2 u_resolution;
uniform float u_time;
uniform vec4 u_glow_tint;
uniform float u_crt;
uniform float u_flicker;
uniform float u_boot_t;
uniform float u_glitch_t;
out vec4 fragColor;

float hash12(vec2 p) {
    vec3 p3 = fract(vec3(p.xyx) * 0.1031);
    p3 += dot(p3, p3.yzx + 33.33);
    return fract((p3.x + p3.y) * p3.z);
}

void main() {
    vec2 uv = v_uv;

    // 1. Optional CRT barrel curvature
    float vig = 1.0;
    if (u_crt > 0.5) {
        vec2 cc = uv - 0.5;
        float r2 = dot(cc, cc);
        uv = uv + cc * r2 * 0.045;
        if (uv.x < 0.0 || uv.x > 1.0 || uv.y < 0.0 || uv.y > 1.0) {
            fragColor = vec4(0.015, 0.01, 0.025, 1.0);
            return;
        }
        vig = 1.0 - r2 * 0.42;
    }

    // 2. Tab switch horizontal sync slice + chromatic snap
    float slice_shift = 0.0;
    if (u_glitch_t > 0.001) {
        float band = floor(uv.y * 26.0);
        float rnd = hash12(vec2(band, floor(u_time * 48.0)));
        if (rnd > 0.62) {
            slice_shift = (rnd - 0.80) * 0.09 * u_glitch_t;
        }
    }

    vec2 sample_uv = clamp(vec2(uv.x + slice_shift, uv.y), vec2(0.001), vec2(0.999));

    // 3. CRT power-on aperture squeeze
    if (u_boot_t >= 0.0 && u_boot_t < 1.0) {
        float horiz_open = smoothstep(0.02, 0.28, u_boot_t);
        float vert_open = smoothstep(0.18, 0.68, u_boot_t);
        float sx = max(horiz_open, 0.02);
        float sy = max(vert_open, 0.006);
        vec2 b_uv = vec2((sample_uv.x - 0.5) / sx + 0.5, (sample_uv.y - 0.5) / sy + 0.5);
        if (b_uv.x < 0.0 || b_uv.x > 1.0 || b_uv.y < 0.0 || b_uv.y > 1.0) {
            float line_glow = (1.0 - smoothstep(0.0, 0.018, abs(sample_uv.y - 0.5)))
                            * (1.0 - smoothstep(0.0, 0.48 * sx, abs(sample_uv.x - 0.5)))
                            * (1.0 - smoothstep(0.25, 0.72, u_boot_t));
            vec3 beam_col = mix(u_glow_tint.rgb, vec3(1.0, 0.90, 0.65), 0.70);
            fragColor = vec4(beam_col * line_glow * 1.4, 1.0);
            return;
        }
        sample_uv = b_uv;
    }

    // 4. Chromatic aberration (CRT sub-pixel + tab glitch burst)
    float chroma_px = ((u_crt > 0.5) ? 1.15 : 0.0) + u_glitch_t * 6.5;
    vec2 texel = vec2(chroma_px / max(u_resolution.x, 1.0), 0.0);
    float r = texture(u_screen, clamp(sample_uv + texel, vec2(0.001), vec2(0.999))).r;
    float g = texture(u_screen, sample_uv).g;
    float b = texture(u_screen, clamp(sample_uv - texel, vec2(0.001), vec2(0.999))).b;
    vec3 col = vec3(r, g, b);

    // 5. CRT scanlines & flicker
    if (u_crt > 0.5) {
        float scan = 0.93 + 0.07 * sin(gl_FragCoord.y * 1.570796);
        float flick = 1.0 - 0.032 * u_flicker * (0.5 + 0.5 * sin(u_time * 47.0));
        col *= scan * vig * flick;
    }

    // 6. Boot flash settle
    if (u_boot_t >= 0.0 && u_boot_t < 1.0) {
        float flash = (1.0 - smoothstep(0.15, 0.85, u_boot_t)) * 0.45;
        col = mix(col, vec3(1.0, 0.94, 0.78), flash);
    }

    fragColor = vec4(col, 1.0);
}
"#;

pub const TYPEWRITER_FRAG: &str = r#"
in vec2 v_uv;
uniform vec2 u_resolution;
uniform float u_time;
uniform float u_dark;
uniform vec4 u_caret;
uniform vec4 u_theme_bg;
uniform vec4 u_glow_tint;
uniform float u_sparkles;
out vec4 fragColor;

float hash12(vec2 p) {
    vec3 p3 = fract(vec3(p.xyx) * 0.1031);
    p3 += dot(p3, p3.yzx + 33.33);
    return fract((p3.x + p3.y) * p3.z);
}

void main() {
    vec2 uv_top = vec2(v_uv.x, 1.0 - v_uv.y);
    float focus_y = (u_caret.w > 0.0001) ? (u_caret.y + 0.5 * u_caret.w) : 0.5;
    float dist_y = abs(uv_top.y - focus_y);

    // Keep active writing band crystal clear; gently dim outer paragraphs
    float dim_band = smoothstep(0.06, 0.34, dist_y);
    float dim_alpha = dim_band * ((u_dark > 0.5) ? 0.56 : 0.30);
    vec3 veil_col = (u_dark > 0.5) ? mix(u_theme_bg.rgb, vec3(0.01, 0.005, 0.02), 0.55) : u_theme_bg.rgb;

    // Subtle warm beam glow across the active line
    float beam = 1.0 - smoothstep(0.0, 0.10, dist_y);
    vec3 beam_col = mix(vec3(0.96, 0.82, 0.38), u_glow_tint.rgb, 0.30);
    float beam_alpha = beam * ((u_dark > 0.5) ? 0.055 : 0.035);

    vec3 out_col = veil_col;
    float out_alpha = dim_alpha;

    if (beam_alpha > 0.001) {
        float total_a = out_alpha + beam_alpha;
        out_col = (out_col * out_alpha + beam_col * beam_alpha) / max(total_a, 1e-4);
        out_alpha = max(out_alpha, beam_alpha);
    }

    // Subtle drifting dust motes inside the illuminated spotlight band
    if (u_sparkles > 0.5 && beam > 0.05) {
        float aspect = u_resolution.x / max(u_resolution.y, 1.0);
        for (int i = 0; i < 14; i++) {
            float fi = float(i);
            float h1 = hash12(vec2(fi * 7.13, 1.7));
            float h2 = hash12(vec2(fi * 13.37, 5.9));
            vec2 pos = vec2(
                fract(h1 + u_time * (0.012 + 0.015 * h2) + 0.02 * sin(u_time * 0.6 + fi)),
                fract(focus_y + (h2 - 0.5) * 0.22 + 0.018 * cos(u_time * 0.45 + fi * 1.3))
            );
            float d = length((uv_top - pos) * vec2(aspect, 1.0));
            float twinkle = 0.5 + 0.5 * sin(u_time * (1.8 + h1 * 2.2) + fi * 2.1);
            float mote = (1.0 - smoothstep(0.0015, 0.0075, d)) * beam * twinkle;
            vec3 mote_col = mix(vec3(0.98, 0.85, 0.45), u_glow_tint.rgb, h1 * 0.45);
            out_col = mix(out_col, mote_col, clamp(mote * 0.75, 0.0, 1.0));
            out_alpha = max(out_alpha, mote * 0.55);
        }
    }

    fragColor = vec4(out_col, clamp(out_alpha, 0.0, 0.78));
}
"#;

pub const STARS_FRAG: &str = r#"
in vec2 v_uv;
uniform vec2 u_resolution;
uniform float u_time;
uniform float u_dark;
uniform vec4 u_theme_accent;
uniform vec4 u_star_tint;
uniform vec4 u_sky_tint;
uniform float u_stars;
uniform float u_sky_strength;
out vec4 fragColor;

vec2 hash22(vec2 p) {
    vec3 p3 = fract(vec3(p.xyx) * vec3(0.1031, 0.1030, 0.0973));
    p3 += dot(p3, p3.yzx + 33.33);
    return fract((p3.xx + p3.yz) * p3.zy);
}

void main() {
    vec3 col = vec3(0.0);
    float alpha = 0.0;

    // Subtle circadian horizon gradient wash on editor underlay
    if (u_sky_strength > 0.001) {
        float horizon = pow(max(1.0 - v_uv.y, 1e-5), 1.45);
        float wash_a = horizon * u_sky_strength * ((u_dark > 0.5) ? 0.24 : 0.14);
        col += u_sky_tint.rgb * wash_a;
        alpha += wash_a;
    }

    // Multi-depth twinkling starfield
    if (u_stars > 0.5) {
        float aspect = u_resolution.x / max(u_resolution.y, 1.0);
        vec2 uv_a = vec2(v_uv.x * aspect, v_uv.y);
        float vis_scale = (u_dark > 0.5) ? 1.0 : 0.45;

        for (int layer = 0; layer < 2; layer++) {
            float fl = float(layer);
            float density = (layer == 0) ? 18.0 : 30.0;
            vec2 gv = fract(uv_a * density) - 0.5;
            vec2 id = floor(uv_a * density) + fl * 47.0;
            vec2 rnd = hash22(id);

            if (rnd.x > 0.72) {
                vec2 star_pos = (rnd - 0.5) * 0.65;
                float d = length(gv - star_pos);
                float size = (layer == 0) ? 0.075 : 0.045;
                float core = 1.0 - smoothstep(0.0, size, d);
                float twinkle = 0.55 + 0.45 * sin(u_time * (1.2 + rnd.y * 2.4) + rnd.x * 19.0);
                float bright = core * core * twinkle * ((layer == 0) ? 0.75 : 0.48) * vis_scale;
                vec3 s_col = mix(u_star_tint.rgb, u_theme_accent.rgb, rnd.y * 0.35);
                col += s_col * bright;
                alpha += bright * 0.85;
            }
        }
    }

    fragColor = vec4(col, clamp(alpha, 0.0, 0.65));
}
"#;

pub const PAPER_FRAG: &str = r#"
in vec2 v_uv;
uniform float u_dark;
uniform float u_intensity;
uniform float u_vignette;
out vec4 fragColor;

float hash12(vec2 p) {
    vec3 p3 = fract(vec3(p.xyx) * 0.1031);
    p3 += dot(p3, p3.yzx + 33.33);
    return fract((p3.x + p3.y) * p3.z);
}

void main() {
    float n1 = hash12(floor(gl_FragCoord.xy));
    float n2 = hash12(floor(gl_FragCoord.xy * 0.5) + 19.3);
    float grain = ((n1 * 0.65 + n2 * 0.35) - 0.5) * 0.065 * u_intensity;

    vec2 cc = v_uv - 0.5;
    float vig = smoothstep(0.18, 0.74, dot(cc, cc)) * 0.22 * u_vignette;

    vec3 paper_col = (u_dark > 0.5)
        ? vec3(0.08, 0.06, 0.12) + grain
        : vec3(0.92, 0.86, 0.74) + grain;
    float a = abs(grain) * ((u_dark > 0.5) ? 0.55 : 0.75) + vig * ((u_dark > 0.5) ? 0.45 : 0.30);
    fragColor = vec4(paper_col, clamp(a, 0.0, 0.28));
}
"#;

pub fn op_register_shader(id: &str, vert: Option<&str>, frag: &str) -> String {
    let v_field = match vert {
        Some(v) => json::quote(v),
        None => "null".to_string(),
    };
    format!(
        r#"{{"op":"register_shader","id":{},"vert":{v_field},"frag":{}}}"#,
        json::quote(id),
        json::quote(frag),
    )
}

pub fn op_remove_pass(id: &str) -> String {
    format!(r#"{{"op":"remove_pass","id":{}}}"#, json::quote(id))
}

#[allow(clippy::too_many_arguments)]
pub fn op_set_pass_rt(
    id: &str,
    target: &str,
    z: i32,
    shader: &str,
    blend: &str,
    uniforms_json: &str,
    textures_json: &str,
    capture_screen: bool,
    feedback: bool,
    output_target: Option<&str>,
    resolution_scale: f32,
    animated: bool,
    fps: u32,
    enabled: bool,
) -> String {
    let out_field = match output_target {
        Some(rt) => json::quote(rt),
        None => "null".to_string(),
    };
    format!(
        concat!(
            "{{\"op\":\"set_pass\",\"id\":{},\"target\":{},\"z\":{},\"shader\":{},",
            "\"blend\":{},\"depth_test\":false,\"uniforms\":{},\"textures\":{},",
            "\"draw\":{{\"kind\":\"fullscreen\"}},\"capture_screen\":{},\"feedback\":{},",
            "\"output_target\":{},\"resolution_scale\":{:.3},",
            "\"animated\":{},\"fps\":{},\"enabled\":{}}}"
        ),
        json::quote(id),
        json::quote(target),
        z,
        json::quote(shader),
        json::quote(blend),
        uniforms_json,
        textures_json,
        capture_screen,
        feedback,
        out_field,
        resolution_scale,
        animated,
        fps,
        enabled,
    )
}

#[allow(clippy::too_many_arguments)]
pub fn op_set_pass(
    id: &str,
    target: &str,
    z: i32,
    shader: &str,
    blend: &str,
    uniforms_json: &str,
    textures_json: &str,
    capture_screen: bool,
    feedback: bool,
    animated: bool,
    fps: u32,
    enabled: bool,
) -> String {
    op_set_pass_rt(
        id,
        target,
        z,
        shader,
        blend,
        uniforms_json,
        textures_json,
        capture_screen,
        feedback,
        None,
        1.0,
        animated,
        fps,
        enabled,
    )
}

pub fn uniform_float(name: &str, val: f32) -> String {
    format!("{}:{{\"t\":\"float\",\"v\":{val:.4}}}", json::quote(name))
}

pub fn uniform_color(name: &str, hex: &str) -> String {
    format!(
        "{}:{{\"t\":\"color\",\"v\":{}}}",
        json::quote(name),
        json::quote(hex)
    )
}

pub fn register_core_shaders() -> Vec<String> {
    vec![
        op_register_shader("larp_bloom_h", None, BLOOM_H_FRAG),
        op_register_shader("larp_bloom_v", None, BLOOM_V_FRAG),
        op_register_shader("larp_phosphor", None, PHOSPHOR_FRAG),
        op_register_shader("larp_crt_post", None, CRT_POST_FRAG),
        op_register_shader("larp_typewriter_fx", None, TYPEWRITER_FRAG),
        op_register_shader("larp_stars", None, STARS_FRAG),
        op_register_shader("larp_paper", None, PAPER_FRAG),
        op_register_shader("larp_weather", None, weather::WEATHER_FRAG),
        op_register_shader("larp_cipher", None, cipher::CIPHER_FRAG),
    ]
}

pub fn glow_tint_hex(st: &LarpState) -> &str {
    st.theme
        .glow_color
        .as_deref()
        .unwrap_or(st.theme.focus.as_str())
}

pub fn sync_glow_and_phosphor_passes(st: &LarpState, ops: &mut Vec<String>) {
    let tint = glow_tint_hex(st);
    let blend = if st.theme.dark { "screen" } else { "alpha" };

    // 2-pass separable Gaussian accent bloom on editor_overlay (static, zero idle wakeups)
    let ed_h_u = format!(
        "{{{},{}}}",
        uniform_color("u_glow_tint", tint),
        uniform_float("u_is_ui", 0.0),
    );
    ops.push(op_set_pass_rt(
        "larp_glow_editor_h",
        "editor_overlay",
        5,
        "larp_bloom_h",
        "replace",
        &ed_h_u,
        "[]",
        true,
        false,
        Some("bloom_h"),
        1.0,
        false,
        60,
        st.color_glow,
    ));
    let ed_v_u = format!("{{{}}}", uniform_float("u_intensity", st.glow_intensity));
    ops.push(op_set_pass_rt(
        "larp_glow_editor_v",
        "editor_overlay",
        6,
        "larp_bloom_v",
        blend,
        &ed_v_u,
        r#"[{"unit":0,"tex":"rt:bloom_h"}]"#,
        false,
        false,
        None,
        1.0,
        false,
        60,
        st.color_glow,
    ));

    // Optional UI control bloom on window_overlay (off by default to prevent double-bloom)
    let ui_h_u = format!(
        "{{{},{}}}",
        uniform_color("u_glow_tint", tint),
        uniform_float("u_is_ui", 1.0),
    );
    ops.push(op_set_pass_rt(
        "larp_glow_ui_h",
        "window_overlay",
        3,
        "larp_bloom_h",
        "replace",
        &ui_h_u,
        "[]",
        true,
        false,
        Some("ui_bloom_h"),
        0.5,
        false,
        60,
        st.ui_glow,
    ));
    let ui_v_u = format!(
        "{{{}}}",
        uniform_float("u_intensity", st.glow_intensity * 0.65)
    );
    ops.push(op_set_pass_rt(
        "larp_glow_ui_v",
        "window_overlay",
        4,
        "larp_bloom_v",
        blend,
        &ui_v_u,
        r#"[{"unit":0,"tex":"rt:ui_bloom_h"}]"#,
        false,
        false,
        None,
        1.0,
        false,
        60,
        st.ui_glow,
    ));

    // Glyph-masked phosphor trail (animated ONLY during the 1.1s cooling window after a keystroke)
    let phosphor_cooling = st.phosphor_trail && st.phosphor_active_until_s > st.time_s;
    let ignite = if st.phosphor_trail && st.phosphor_ignite_until_s > st.time_s {
        1.0
    } else {
        0.0
    };
    let phos_u = format!(
        "{{{},{},{}}}",
        uniform_color("u_glow_tint", tint),
        uniform_float("u_ignite", ignite),
        uniform_float("u_intensity", st.glow_intensity.clamp(0.4, 1.4)),
    );
    ops.push(op_set_pass(
        "larp_phosphor_pass",
        "editor_overlay",
        8,
        "larp_phosphor",
        "additive",
        &phos_u,
        "[]",
        true,
        true,
        phosphor_cooling,
        60,
        st.phosphor_trail,
    ));
}

pub fn sync_crt_and_glitch_pass(st: &LarpState, ops: &mut Vec<String>) {
    let boot_active = st.crt_boot_end_s > st.time_s && st.crt_boot_end_s > st.crt_boot_start_s;
    let boot_t = if boot_active {
        let dur = (st.crt_boot_end_s - st.crt_boot_start_s).max(0.01);
        ((st.time_s - st.crt_boot_start_s) / dur).clamp(0.0, 0.999) as f32
    } else {
        -1.0
    };

    let glitch_active =
        st.tab_glitch && st.tab_glitch_end_s > st.time_s && st.tab_glitch_end_s > st.tab_glitch_start_s;
    let glitch_t = if glitch_active {
        let dur = (st.tab_glitch_end_s - st.tab_glitch_start_s).max(0.01);
        ((st.tab_glitch_end_s - st.time_s) / dur).clamp(0.0, 1.0) as f32
    } else {
        0.0
    };

    let enabled = st.crt_screen || boot_active || glitch_active;
    let animated = (st.crt_screen && st.crt_flicker) || boot_active || glitch_active;
    let tint = glow_tint_hex(st);

    let crt_u = format!(
        "{{{},{},{},{},{}}}",
        uniform_color("u_glow_tint", tint),
        uniform_float("u_crt", if st.crt_screen { 1.0 } else { 0.0 }),
        uniform_float("u_flicker", if st.crt_flicker { 0.7 } else { 0.0 }),
        uniform_float("u_boot_t", boot_t),
        uniform_float("u_glitch_t", glitch_t),
    );
    ops.push(op_set_pass(
        "larp_crt_post_pass",
        "window_overlay",
        50,
        "larp_crt_post",
        "replace",
        &crt_u,
        "[]",
        true,
        false,
        animated,
        60,
        enabled,
    ));
}

pub fn sync_typewriter_pass(st: &LarpState, ops: &mut Vec<String>) {
    let tint = glow_tint_hex(st);
    let tw_u = format!(
        "{{{},{}}}",
        uniform_color("u_glow_tint", tint),
        uniform_float("u_sparkles", if st.typewriter_sparkles { 1.0 } else { 0.0 }),
    );
    ops.push(op_set_pass(
        "larp_typewriter_pass",
        "editor_overlay",
        2,
        "larp_typewriter_fx",
        "alpha",
        &tw_u,
        "[]",
        false,
        false,
        st.typewriter && st.typewriter_sparkles,
        30,
        st.typewriter,
    ));
}

pub fn sync_atmosphere_and_paper_passes(st: &LarpState, ops: &mut Vec<String>) {
    let star_tint = st
        .theme
        .star_color
        .as_deref()
        .unwrap_or(st.theme.heading.as_str());
    let sky_hex = circadian::circadian_hex_for(st);
    let sky_strength = if st.circadian_tint {
        st.circadian_strength.clamp(0.05, 0.45)
    } else {
        0.0
    };
    let stars_u = format!(
        "{{{},{},{},{}}}",
        uniform_color("u_star_tint", star_tint),
        uniform_color("u_sky_tint", &sky_hex),
        uniform_float("u_stars", if st.ambient_stars { 1.0 } else { 0.0 }),
        uniform_float("u_sky_strength", sky_strength),
    );
    ops.push(op_set_pass(
        "larp_stars_pass",
        "editor_underlay",
        1,
        "larp_stars",
        "alpha",
        &stars_u,
        "[]",
        false,
        false,
        st.ambient_stars,
        24,
        st.ambient_stars || st.circadian_tint,
    ));

    let (paper_int, paper_vig) = st.paper_strength.metrics();
    let paper_u = format!(
        "{{{},{}}}",
        uniform_float("u_intensity", paper_int),
        uniform_float("u_vignette", paper_vig),
    );
    ops.push(op_set_pass(
        "larp_paper_pass",
        "window_overlay",
        10,
        "larp_paper",
        "alpha",
        &paper_u,
        "[]",
        false,
        false,
        false,
        60,
        st.paper_grain,
    ));
}

pub fn sync_weather_and_cipher_passes(st: &LarpState, ops: &mut Vec<String>) {
    let resolved = weather::effective_weather(st);
    let wx_enabled = resolved.is_some();
    let mode_f = resolved.map_or(1.0, |w| w.shader_mode_int() as f32);
    let wx_u = format!("{{{}}}", uniform_float("u_mode", mode_f));
    ops.push(op_set_pass(
        "larp_weather_pass",
        "editor_overlay",
        6,
        "larp_weather",
        "alpha",
        &wx_u,
        "[]",
        false,
        false,
        wx_enabled,
        45,
        wx_enabled,
    ));

    let cipher_enabled = st.idle_cipher && st.idle_veil_active;
    let cipher_u = format!(
        "{{{},{}}}",
        uniform_float("u_speed", st.idle_speed.speed_f32()),
        uniform_float("u_opacity", 0.86),
    );
    let tex_bind = format!(
        r#"[{{"unit":0,"tex":{}}}]"#,
        json::quote(st.idle_charset.tex_id())
    );
    ops.push(op_set_pass(
        "larp_cipher_pass",
        "window_overlay",
        40,
        "larp_cipher",
        "alpha",
        &cipher_u,
        &tex_bind,
        false,
        false,
        cipher_enabled,
        30,
        cipher_enabled,
    ));
}
