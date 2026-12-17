#![deny(unsafe_code)]

pub mod cipher;
pub mod circadian;
pub mod draw;
pub mod galaxy;
pub mod host;
pub mod json;
pub mod reply;
pub mod settings;
pub mod shaders;
pub mod state;
pub mod typewriter;
pub mod weather;

use reply::ReplyBuilder;
use state::{EditorSnap, LarpState};

#[cfg(target_arch = "wasm32")]
#[allow(unsafe_code)]
#[unsafe(link_section = "iron-sheets.manifest")]
#[used]
static MANIFEST: [u8; include_bytes!("../plugin.toml").len()] = *include_bytes!("../plugin.toml");

pub fn handle_event(state: &mut LarpState, ev: &str, startup: bool) -> (String, bool) {
    let ev_type = json::json_str(ev, "type").unwrap_or_default();
    let mut dirty = false;
    let mut out = ReplyBuilder::default();

    match ev_type.as_str() {
        "start" => {
            if let Some(thm) = host::get_theme() {
                state.theme.update_from_snapshot(&thm);
            }
            circadian::refresh_clock_if_due(state, true);
            if !state.shaders_registered {
                out.shaders.extend(shaders::register_core_shaders());
                galaxy::register_galaxy_shaders(&mut out.shaders);
                state.shaders_registered = true;
            }
            if !state.assets_registered {
                out.register_fonts.push(typewriter::font_registration_json());
                out.register_textures.extend(cipher::register_cipher_textures());
                state.assets_registered = true;
            }
            weather::refresh_weather(state, &mut out.http_requests);
            if startup && state.crt_auto_boot {
                state.crt_boot_pending = true;
            }
            out.settings = Some(settings::render_settings_json(state));
        }
        "command" => {
            if let Some(cmd) = json::json_str(ev, "cmd") {
                let arg = json::json_str(ev, "arg").unwrap_or_default();
                let (toast, changed) = state.apply_cmd(&cmd, &arg);
                out.toast = toast;
                dirty = changed;
                weather::refresh_weather(state, &mut out.http_requests);
                out.settings = Some(settings::render_settings_json(state));
                if state.invalidate_decorations_pending {
                    state.invalidate_decorations_pending = false;
                    out.invalidate_decorations = true;
                }
            }
        }
        "widget_action" => {
            let surface = json::json_str(ev, "surface").unwrap_or_default();
            let id = json::json_str(ev, "id").unwrap_or_default();
            if surface == "hud:typewriter-exit" && id == "exit" {
                let (toast, changed) = state.apply_cmd("toggle-typewriter", "false");
                out.toast = toast;
                dirty = changed;
                out.settings = Some(settings::render_settings_json(state));
                if state.invalidate_decorations_pending {
                    state.invalidate_decorations_pending = false;
                    out.invalidate_decorations = true;
                }
            } else if surface == "pane:galaxy" {
                match id.as_str() {
                    "solar" => {
                        state.galaxy_solar = json::json_bool(ev, "value").unwrap_or(!state.galaxy_solar);
                        state.galaxy_dirty = true;
                        dirty = true;
                    }
                    "labels" => {
                        state.galaxy_labels = json::json_bool(ev, "value").unwrap_or(!state.galaxy_labels);
                        dirty = true;
                    }
                    "pause" => {
                        state.galaxy_paused = json::json_bool(ev, "value").unwrap_or(!state.galaxy_paused);
                        dirty = true;
                    }
                    "filter" => {
                        state.galaxy_filter = json::json_str(ev, "value").unwrap_or_default();
                        state.galaxy_dirty = true;
                    }
                    "reset" => {
                        state.galaxy_yaw = 0.45;
                        state.galaxy_pitch = 0.38;
                        state.galaxy_zoom = 1.35;
                        state.galaxy_orbit_phase = 0.0;
                    }
                    _ => {}
                }
                if state.galaxy_dirty {
                    galaxy::refresh_galaxy_data(state, &mut out.shaders);
                }
                out.pane = Some(galaxy::build_galaxy_pane_json(state));
                out.settings = Some(settings::render_settings_json(state));
            }
        }
        "pane_open" => {
            if json::json_str(ev, "pane").as_deref() == Some("galaxy") {
                state.galaxy_open = true;
                galaxy::refresh_galaxy_data(state, &mut out.shaders);
                out.pane = Some(galaxy::build_galaxy_pane_json(state));
            }
        }
        "index_changed" => {
            if state.galaxy_open {
                galaxy::refresh_galaxy_data(state, &mut out.shaders);
                out.pane = Some(galaxy::build_galaxy_pane_json(state));
            }
        }
        "decorate" => {
            if state.typewriter && state.typewriter_ligatures {
                out.decorations = typewriter::build_ligature_decorations(ev);
            }
        }
        "theme_changed" => {
            state.theme.update_from_snapshot(ev);
        }
        "tick" => {
            if let Some(t) = json::json_f64(ev, "time_s") {
                state.time_s = t;
            }
            state.has_seen_tick = true;
            if state.crt_boot_pending {
                state.crt_boot_pending = false;
                state.crt_boot_start_s = state.time_s;
                state.crt_boot_end_s = state.time_s + 1.3;
            }
            let dt = json::json_f32(ev, "dt_s").unwrap_or(0.016).clamp(0.0, 0.1);
            if state.galaxy_open && !state.galaxy_paused {
                state.galaxy_orbit_phase += dt * 0.12;
            }
            circadian::refresh_clock_if_due(state, false);
            let prev_status = state.weather_status.clone();
            weather::refresh_weather(state, &mut out.http_requests);
            if state.weather_status != prev_status {
                out.settings = Some(settings::render_settings_json(state));
            }
        }
        "http_response" => {
            if weather::handle_http_response(state, ev, &mut out.http_requests) {
                out.settings = Some(settings::render_settings_json(state));
            }
        }
        "key" => {
            let pressed = json::json_bool(ev, "pressed").unwrap_or(false);
            if pressed {
                state.idle_veil_active = false;
                state.idle_veil_preview = false;
                let key_name = json::json_str(ev, "key").unwrap_or_default();
                let ctrl = json::json_bool(ev, "ctrl").unwrap_or(false);
                let alt = json::json_bool(ev, "alt").unwrap_or(false);
                let meta = json::json_bool(ev, "meta").unwrap_or(false);
                let is_typing_key = !ctrl
                    && !alt
                    && !meta
                    && !matches!(
                        key_name.as_str(),
                        "Escape" | "Tab" | "ArrowUp" | "ArrowDown" | "ArrowLeft" | "ArrowRight"
                            | "Home" | "End" | "PageUp" | "PageDown"
                    );
                if state.phosphor_trail && is_typing_key {
                    state.phosphor_ignite_until_s = state.time_s + 0.05;
                    state.phosphor_active_until_s = state.time_s + 1.1;
                }
            }
        }
        "pointer" => {
            let kind = json::json_str(ev, "kind").unwrap_or_default();
            if !state.idle_veil_preview || kind == "down" || kind == "click" {
                state.idle_veil_active = false;
                state.idle_veil_preview = false;
            }
            if json::json_str(ev, "pane").as_deref() == Some("galaxy") {
                match kind.as_str() {
                    "drag" => {
                        if let Some(d_arr) = json::json_arr(ev, "delta") {
                            let d = json::parse_f32_array(d_arr);
                            if d.len() == 2 {
                                state.galaxy_yaw += d[0] * 0.008;
                                state.galaxy_pitch =
                                    (state.galaxy_pitch + d[1] * 0.008).clamp(-1.35, 1.35);
                            }
                        }
                    }
                    "scroll" => {
                        if let Some(d_arr) = json::json_arr(ev, "delta") {
                            let d = json::parse_f32_array(d_arr);
                            if d.len() == 2 {
                                state.galaxy_zoom =
                                    (state.galaxy_zoom * (1.0 + d[1] * 0.0025)).clamp(0.4, 4.5);
                            }
                        }
                    }
                    "click" => {
                        if let Some(n_arr) = json::json_arr(ev, "norm") {
                            let n = json::parse_f32_array(n_arr);
                            if n.len() == 2
                                && let Some(star) = galaxy::pick_star_at(
                                    &state.galaxy_scene,
                                    [n[0], n[1]],
                                    state.galaxy_yaw,
                                    state.galaxy_pitch,
                                    state.galaxy_zoom,
                                    state.galaxy_orbit_phase,
                                    state.galaxy_aspect,
                                )
                            {
                                out.open = Some(format!(r#"{{"path":{},"line":null}}"#, json::quote(&star.path)));
                                out.toast = Some(format!("Opening {}", star.title));
                            }
                        }
                    }
                    _ => {}
                }
            }
        }
        "idle" => {
            let active = json::json_bool(ev, "active").unwrap_or(false);
            if state.idle_cipher {
                state.idle_veil_active = active;
                if !active {
                    state.idle_veil_preview = false;
                }
            }
        }
        "tab_switch" => {
            if state.tab_glitch {
                state.tab_glitch_start_s = state.time_s;
                state.tab_glitch_end_s = state.time_s + 0.16;
            }
        }
        "viewport_changed" => {
            state.last_editor = EditorSnap::from_json(ev);
            draw::update_heading_jump(state);
        }
        "shader_error" => {
            let shader = json::json_str(ev, "shader").unwrap_or_default();
            let err = json::json_str(ev, "error").unwrap_or_default();
            host::log(&format!("shader_error[{shader}]: {err}"));
        }
        _ => {}
    }

    if matches!(
        ev_type.as_str(),
        "viewport_changed" | "command" | "theme_changed" | "tick"
    ) {
        let hover_or_flicker = state.codeblocks
            && (state.codeblock_flicker
                || (state.codeblock_scan
                    && state
                        .last_editor
                        .visible_code_blocks
                        .iter()
                        .any(|b| b.hovered)));
        if ev_type != "tick" || hover_or_flicker {
            out.draw_layers.push(draw::build_codeblocks_layer(state));
        }
        let sweep_now_active = state.heading_sweep && state.heading_sweep_end_s > state.time_s;
        if ev_type != "tick" || sweep_now_active || state.sweep_layer_was_active {
            if let Some(layer) = draw::build_heading_sweep_layer(state) {
                out.draw_layers.push(layer);
            }
            state.sweep_layer_was_active = sweep_now_active;
        }
    }

    let phosphor_now_active = state.phosphor_trail && state.phosphor_active_until_s > state.time_s;
    if state.shaders_registered
        && (matches!(
            ev_type.as_str(),
            "start" | "command" | "theme_changed" | "key" | "widget_action"
        ) || (ev_type == "tick" && (phosphor_now_active || state.phosphor_pass_was_active)))
    {
        shaders::sync_glow_and_phosphor_passes(state, &mut out.shaders);
        state.phosphor_pass_was_active = phosphor_now_active;
    }
    let crt_now_active =
        state.crt_boot_end_s > state.time_s || (state.tab_glitch && state.tab_glitch_end_s > state.time_s);
    if state.shaders_registered
        && (matches!(
            ev_type.as_str(),
            "start" | "command" | "theme_changed" | "tab_switch" | "widget_action"
        ) || (ev_type == "tick" && (crt_now_active || state.crt_pass_was_active)))
    {
        shaders::sync_crt_and_glitch_pass(state, &mut out.shaders);
        state.crt_pass_was_active = crt_now_active;
    }
    if matches!(
        ev_type.as_str(),
        "start" | "command" | "widget_action"
    ) {
        let es = typewriter::editor_style_json(state);
        if es != state.last_editor_style {
            state.last_editor_style = es.clone();
            out.editor_style = Some(es);
        }
        let hud = typewriter::exit_hud_json(state);
        if hud != state.last_exit_hud {
            state.last_exit_hud = hud.clone();
            out.huds.push(hud);
        }
    }

    let mut synced_atmo = false;
    if matches!(
        ev_type.as_str(),
        "start" | "command" | "theme_changed" | "tick"
    ) {
        let ov = circadian::theme_override_json(state);
        if ov != state.last_circadian_override {
            state.last_circadian_override = ov.clone();
            out.theme_overrides = Some(ov);
            if state.shaders_registered {
                shaders::sync_atmosphere_and_paper_passes(state, &mut out.shaders);
                synced_atmo = true;
            }
        }
    }

    if state.shaders_registered
        && matches!(
            ev_type.as_str(),
            "start" | "command" | "theme_changed" | "widget_action"
        )
    {
        shaders::sync_typewriter_pass(state, &mut out.shaders);
        if !synced_atmo {
            shaders::sync_atmosphere_and_paper_passes(state, &mut out.shaders);
        }
    }
    if state.shaders_registered
        && matches!(
            ev_type.as_str(),
            "start" | "command" | "idle" | "key" | "pointer" | "http_response"
        )
    {
        shaders::sync_weather_and_cipher_passes(state, &mut out.shaders);
    }

    if state.galaxy_open && state.galaxy_dirty && ev_type == "command" {
        galaxy::refresh_galaxy_data(state, &mut out.shaders);
        out.pane = Some(galaxy::build_galaxy_pane_json(state));
    }
    if state.shaders_registered
        && (state.galaxy_open
            && matches!(
                ev_type.as_str(),
                "pane_open" | "index_changed" | "widget_action" | "pointer" | "command" | "tick"
            ))
    {
        galaxy::sync_galaxy_passes(state, &mut out.shaders);
        if ev_type != "tick" || !state.galaxy_paused {
            out.draw_layers.push(galaxy::build_galaxy_labels_layer(state));
        }
    }

    let desired_hz = state.desired_tick_hz();
    if ev_type == "start" || desired_hz != state.last_tick_hz {
        state.last_tick_hz = desired_hz;
        out.set_tick_hz = Some(desired_hz);
    }

    let desired_idle_ms = u64::from(state.idle_timeout_s) * 1000;
    if ev_type == "start" || desired_idle_ms != state.last_idle_threshold_ms {
        state.last_idle_threshold_ms = desired_idle_ms;
        out.idle_threshold_ms = Some(desired_idle_ms);
    }

    (out.build(), dirty)
}

#[cfg(target_arch = "wasm32")]
mod wasm_entry {
    use super::*;
    use std::sync::{Mutex, OnceLock};

    static STATE: OnceLock<Mutex<(LarpState, bool)>> = OnceLock::new();

    #[allow(unsafe_code)]
    #[unsafe(no_mangle)]
    pub extern "C" fn iron_call(len: usize) -> i32 {
        let ev_str = host::fetch(len);
        let cell = STATE.get_or_init(|| {
            let mut st = LarpState::default();
            if let Some(saved) = host::load_state() {
                st.decode_into(&saved);
            }
            Mutex::new((st, false))
        });

        let reply_json = {
            let mut guard = cell.lock().unwrap();
            let (ref mut st, ref mut started) = *guard;
            let startup = !*started;
            *started = true;
            let (reply_json, dirty) = handle_event(st, &ev_str, startup);
            if dirty {
                let encoded = st.encode();
                host::save_state(&encoded);
            }
            reply_json
        };

        host::write_reply(&reply_json);
        0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use state::{CodeStyle, Hemisphere, IdleCharset, IdleSpeed, PaperStrength, WeatherSetting};

    #[test]
    fn state_round_trips_through_json() {
        let mut st = LarpState::default();
        st.typewriter = true;
        st.typewriter_font = false;
        st.typewriter_ligatures = false;
        st.crt_screen = true;
        st.crt_flicker = true;
        st.codeblock_style = CodeStyle::Cyberpunk;
        st.galaxy_solar = true;
        st.ui_glow = true;
        st.glow_intensity = 1.25;
        st.ambient_stars = false;
        st.phosphor_trail = false;
        st.tab_glitch = false;
        st.weather_mode = WeatherSetting::Location;
        st.weather_hemisphere = Hemisphere::South;
        st.weather_location = "Berlin".into();
        st.idle_cipher = true;
        st.idle_timeout_s = 300;
        st.idle_speed = IdleSpeed::Calm;
        st.idle_charset = IdleCharset::Hex;
        st.circadian_tint = false;
        st.circadian_strength = 0.35;
        st.heading_sweep = false;
        st.paper_grain = true;
        st.paper_strength = PaperStrength::Archival;

        let encoded = st.encode();
        let mut decoded = LarpState::default();
        decoded.decode_into(&encoded);
        assert_eq!(decoded, st);
    }

    #[test]
    fn commands_handle_both_settings_args_and_palette_toggles() {
        let mut st = LarpState::default();
        let (reply, _) = handle_event(&mut st, r#"{"type":"start","roots":[],"api":1}"#, true);
        assert!(reply.contains("\"settings\":["));
        assert!(reply.contains("\"kind\":\"toggle\""));
        assert!(reply.contains("\"kind\":\"slider\""));
        assert!(reply.contains("\"kind\":\"select\""));
        assert!(reply.contains("\"set_tick_hz\":60")); // crt_auto_boot active at t=0..1.3

        // Toggle via Settings ("true"/"false")
        let (_, dirty) = handle_event(
            &mut st,
            r#"{"type":"command","cmd":"toggle-typewriter","arg":"true"}"#,
            false,
        );
        assert!(dirty && st.typewriter);

        // Toggle via Palette (empty arg)
        let (_, _) = handle_event(
            &mut st,
            r#"{"type":"command","cmd":"toggle-typewriter","arg":""}"#,
            false,
        );
        assert!(!st.typewriter);

        // Select via display name
        let (_, _) = handle_event(
            &mut st,
            r#"{"type":"command","cmd":"cycle-codeblock-style","arg":"Cyberpunk"}"#,
            false,
        );
        assert_eq!(st.codeblock_style, CodeStyle::Cyberpunk);

        // Slider via percentage arg (110 -> 1.10) and repeat arg is an idempotent no-op
        let (_, dirty_slider) = handle_event(
            &mut st,
            r#"{"type":"command","cmd":"set-glow-intensity","arg":"110"}"#,
            false,
        );
        assert!(dirty_slider);
        assert!((st.glow_intensity - 1.10).abs() < 1e-4);

        let (noop_rep, noop_dirty) = handle_event(
            &mut st,
            r#"{"type":"command","cmd":"set-glow-intensity","arg":"110"}"#,
            false,
        );
        assert!(!noop_dirty);
        assert!(!noop_rep.contains("\"toast\""));

        // Circadian preview hour -1 -> None, 18.0 -> Some(18)
        let (_, _) = handle_event(
            &mut st,
            r#"{"type":"command","cmd":"set-circadian-preview","arg":"18.0"}"#,
            false,
        );
        assert_eq!(st.circadian_preview_hour, Some(18));
        let (_, _) = handle_event(
            &mut st,
            r#"{"type":"command","cmd":"set-circadian-preview","arg":"-1.0"}"#,
            false,
        );
        assert_eq!(st.circadian_preview_hour, None);
    }

    #[test]
    fn json_parser_ignores_keys_inside_nested_objects_or_strings() {
        let ev = r##"{"type":"theme_changed","id":"rose","name":"Rosé","dark":true,"colors":{"heading":"#f5d061","link":"#f2c14e"},"extra":{"glow_color":"#7300ff","note":"dark:false","circadian":{"night":"#7300ff","day":"#f5d061"}}}"##;
        let mut st = LarpState::default();
        let _ = handle_event(&mut st, ev, false);
        assert!(st.theme.dark);
        assert_eq!(st.theme.glow_color.as_deref(), Some("#7300ff"));
        assert_eq!(st.theme.circadian_day.as_deref(), Some("#f5d061"));
    }

    #[test]
    fn glsl_shaders_follow_cross_platform_portability_rules() {
        for src in [
            shaders::BLOOM_H_FRAG,
            shaders::BLOOM_V_FRAG,
            shaders::PHOSPHOR_FRAG,
            shaders::CRT_POST_FRAG,
            shaders::TYPEWRITER_FRAG,
            shaders::STARS_FRAG,
            shaders::PAPER_FRAG,
            weather::WEATHER_FRAG,
            cipher::CIPHER_FRAG,
            galaxy::GAL_BG_FRAG,
            galaxy::GAL_EDGES_VERT,
            galaxy::GAL_EDGES_FRAG,
            galaxy::GAL_STARS_VERT,
            galaxy::GAL_STARS_FRAG,
        ] {
            assert!(!src.contains("#version"), "host prepends #version");
            assert!(!src.contains("precision "), "host prepends precision");
            assert!(!src.contains("43758.5453"), "avoid sin PRNG artifacts");
            assert!(!src.contains("gl_VertexID"), "avoid attributeless VAO");
        }
    }

    #[test]
    fn galaxy_builds_3d_buffers_projects_labels_and_picks_stars_on_click() {
        let graph = r##"{"nodes":[{"path":"/notes/alpha.md","title":"Alpha","tags":["shader"],"headings":["Intro","GLSL"]},{"path":"/notes/beta.md","title":"Beta","tags":["lore"],"headings":["World"]}],"edges":[[0,1]]}"##;
        let (scene, inst_bytes, edge_bytes) = galaxy::build_scene_from_graph(graph, "", true);
        assert_eq!(scene.stars.len(), 2);
        assert_eq!(scene.planet_count, 3);
        assert_eq!(scene.instance_count, 5);
        assert_eq!(inst_bytes.len(), 5 * 40);
        assert_eq!(scene.edge_vert_count, 2);
        assert_eq!(edge_bytes.len(), 2 * 28);

        // Filter isolates matching tag/title
        let (filtered, _, _) = galaxy::build_scene_from_graph(graph, "shader", true);
        assert!(filtered.stars[0].matches_filter);
        assert!(!filtered.stars[1].matches_filter);
        assert_eq!(filtered.planet_count, 2); // only Alpha's 2 headings

        // Click picking hits Alpha at its exact projected coordinate
        let mut st = LarpState::default();
        st.galaxy_open = true;
        st.galaxy_scene = scene;
        let (proj, _) = galaxy::project_point(
            st.galaxy_scene.stars[0].pos,
            st.galaxy_yaw,
            st.galaxy_pitch,
            st.galaxy_zoom,
            st.galaxy_orbit_phase,
            st.galaxy_aspect,
        )
        .unwrap();
        let click_ev = format!(
            r#"{{"type":"pointer","kind":"click","pos":[400.0,300.0],"delta":[0.0,0.0],"button":"primary","pane":"galaxy","norm":[{:.5},{:.5}]}}"#,
            proj[0], proj[1]
        );
        let (click_rep, _) = handle_event(&mut st, &click_ev, false);
        assert!(click_rep.contains("\"open\":{\"path\":\"/notes/alpha.md\",\"line\":null}"));
    }

    fn json_brackets_balanced(s: &str) -> bool {
        let mut stack = Vec::new();
        let mut in_str = false;
        let mut esc = false;
        for b in s.bytes() {
            if in_str {
                if esc {
                    esc = false;
                } else if b == b'\\' {
                    esc = true;
                } else if b == b'"' {
                    in_str = false;
                }
                continue;
            }
            match b {
                b'"' => in_str = true,
                b'{' | b'[' => stack.push(b),
                b'}' => {
                    if stack.pop() != Some(b'{') {
                        return false;
                    }
                }
                b']' => {
                    if stack.pop() != Some(b'[') {
                        return false;
                    }
                }
                _ => {}
            }
        }
        !in_str && stack.is_empty()
    }

    #[test]
    fn start_reply_size_and_all_event_replies_are_valid_and_deduplicated() {
        let mut st = LarpState::default();
        let (start_rep, _) = handle_event(&mut st, r#"{"type":"start","roots":[],"api":1}"#, true);
        assert!(start_rep.len() < 300_000, "start reply size {} too large", start_rep.len());
        assert!(json_brackets_balanced(&start_rep));
        assert_eq!(start_rep.matches("\"id\":\"larp_stars_pass\"").count(), 1);
        assert_eq!(start_rep.matches("\"id\":\"larp_paper_pass\"").count(), 1);

        // Unrelated command should NOT re-emit unchanged editor_style
        let (crt_rep, _) = handle_event(
            &mut st,
            r#"{"type":"command","cmd":"toggle-crt-screen","arg":"true"}"#,
            false,
        );
        assert!(!crt_rep.contains("\"editor_style\""));

        let events = [
            r#"{"type":"theme_changed","id":"rose","name":"Rosé","dark":true,"colors":{},"extra":{}}"#,
            r#"{"type":"viewport_changed","editor_rect":[0,0,800,600],"caret_rect":[10,10,2,16],"visible_headings":[],"visible_code_blocks":[]}"#,
            r#"{"type":"decorate","items":[{"key":1,"text":"hello -> world","skip":[]}]}"#,
            r#"{"type":"tick","time_s":10.0,"dt_s":0.016}"#,
            r#"{"type":"key","key":"A","pressed":true,"ctrl":false,"alt":false,"meta":false}"#,
            r#"{"type":"pointer","kind":"move","pos":[10,10],"delta":[1,1]}"#,
            r#"{"type":"idle","idle_ms":120000,"active":true}"#,
            r#"{"type":"tab_switch","from":null,"to":null,"tab_id":3}"#,
            r#"{"type":"pane_open","pane":"galaxy","active":null}"#,
            r#"{"type":"widget_action","surface":"pane:galaxy","id":"reset","value":true}"#,
            r#"{"type":"http_response","id":"larp-geo","ok":false,"status":null,"headers":{},"body":"","truncated":false,"error":"offline"}"#,
        ];
        for ev in events {
            let (rep, _) = handle_event(&mut st, ev, false);
            assert!(json_brackets_balanced(&rep), "unbalanced JSON for {ev}: {rep}");
        }
    }

    #[test]
    fn weather_live_open_meteo_and_idle_cipher_atlases_work() {
        // Atlas size and non-empty glyphs
        for cs in [
            IdleCharset::Katakana,
            IdleCharset::Cipher,
            IdleCharset::Hex,
            IdleCharset::Binary,
        ] {
            let rgba = cipher::build_atlas_rgba8(cs);
            assert_eq!(rgba.len(), 128 * 8 * 4);
            assert!(rgba.iter().any(|&b| b == 255));
        }

        // Civil date month calculation (2026-12-17 -> month 12)
        assert_eq!(weather::month_from_unix_ms(1_797_465_600_000), 12);
        assert_eq!(
            weather::seasonal_weather(12, Hemisphere::North),
            state::ResolvedWeather::Snow
        );
        assert_eq!(
            weather::seasonal_weather(12, Hemisphere::South),
            state::ResolvedWeather::Embers
        );

        let mut st = LarpState::default();
        let (start_rep, _) = handle_event(&mut st, r#"{"type":"start","roots":[],"api":1}"#, true);
        assert!(start_rep.contains("\"id\":\"cipher-katakana\""));
        assert!(start_rep.contains("\"id\":\"cipher-binary\""));

        // Enable Location (Live) weather -> queues Open-Meteo geocoding HTTP request
        let (loc_rep, _) = handle_event(
            &mut st,
            r#"{"type":"command","cmd":"set-weather-location","arg":"Tokyo Bay"}"#,
            false,
        );
        assert!(loc_rep.contains("https://geocoding-api.open-meteo.com/v1/search?name=Tokyo%20Bay"));

        // Simulate geocoding response -> queues forecast HTTP request
        let geo_ev = r#"{"type":"http_response","id":"larp-geo","ok":true,"status":200,"headers":{},"body":"{\"results\":[{\"name\":\"Tokyo\",\"latitude\":35.6895,\"longitude\":139.6917}]}","truncated":false,"error":null}"#;
        let (wx_req_rep, _) = handle_event(&mut st, geo_ev, false);
        assert!(wx_req_rep.contains("https://api.open-meteo.com/v1/forecast?latitude=35.6895&longitude=139.6917"));

        // Simulate forecast response with WMO snow code 73
        let wx_ev = r#"{"type":"http_response","id":"larp-wx","ok":true,"status":200,"headers":{},"body":"{\"current\":{\"temperature_2m\":-1.5,\"weather_code\":73}}","truncated":false,"error":null}"#;
        let (wx_done_rep, _) = handle_event(&mut st, wx_ev, false);
        assert_eq!(st.weather_resolved, Some(state::ResolvedWeather::Snow));
        assert!(wx_done_rep.contains("Tokyo: -1.5°C · Snow"));
        assert!(wx_done_rep.contains("\"u_mode\":{\"t\":\"float\",\"v\":3.0000}"));

        // Idle cipher activates on idle and clears immediately on key
        let _ = handle_event(
            &mut st,
            r#"{"type":"command","cmd":"toggle-idle-cipher","arg":"true"}"#,
            false,
        );
        let (idle_on, _) = handle_event(&mut st, r#"{"type":"idle","idle_ms":125000,"active":true}"#, false);
        assert!(idle_on.contains("\"id\":\"larp_cipher_pass\""));
        assert!(idle_on.contains("\"enabled\":true"));

        let (wake_rep, _) = handle_event(
            &mut st,
            r#"{"type":"key","key":"Space","pressed":true,"ctrl":false,"alt":false,"meta":false}"#,
            false,
        );
        assert!(wake_rep.contains("\"id\":\"larp_cipher_pass\""));
        assert!(wake_rep.contains("\"enabled\":false"));
    }

    #[test]
    fn circadian_produces_distinct_colors_across_day_and_respects_theme_extra() {
        let mut st = LarpState::default();
        let _ = handle_event(&mut st, r#"{"type":"start","roots":[],"api":1}"#, true);

        let (noon_rep, _) = handle_event(
            &mut st,
            r#"{"type":"command","cmd":"set-circadian-preview","arg":"12"}"#,
            false,
        );
        assert!(noon_rep.contains("\"theme_overrides\":{\"clear\":true,\"tint\":{\"color\":\"#38bdf8\""));

        let (dusk_rep, _) = handle_event(
            &mut st,
            r#"{"type":"command","cmd":"set-circadian-preview","arg":"19"}"#,
            false,
        );
        assert!(dusk_rep.contains("\"color\":\"#e68c40\"") || dusk_rep.contains("\"tint\":{\"color\":"));
        assert_ne!(
            circadian::circadian_hex_for(&LarpState { circadian_preview_hour: Some(12), ..LarpState::default() }),
            circadian::circadian_hex_for(&LarpState { circadian_preview_hour: Some(23), ..LarpState::default() })
        );

        // Theme extra overrides circadian palette
        let _ = handle_event(
            &mut st,
            r##"{"type":"theme_changed","id":"rose","name":"Rosé","dark":true,"colors":{},"extra":{"circadian":{"day":"#f5d061","night":"#7300ff"}}}"##,
            false,
        );
        assert_eq!(circadian::circadian_hex_for(&st), "#fd9044"); // at 19h blends day(#f5d061)->dusk(#ff7b3a)
        st.circadian_preview_hour = Some(12);
        assert_eq!(circadian::circadian_hex_for(&st), "#f5d061");

        // Turning circadian off clears theme_overrides
        let (off_rep, _) = handle_event(
            &mut st,
            r#"{"type":"command","cmd":"toggle-circadian","arg":"false"}"#,
            false,
        );
        assert!(off_rep.contains("\"theme_overrides\":{\"clear\":true}"));
    }

    #[test]
    fn typewriter_registers_font_applies_style_exits_via_hud_and_builds_disjoint_ligatures() {
        let mut st = LarpState::default();
        let (start_rep, _) = handle_event(&mut st, r#"{"type":"start","roots":[],"api":1}"#, true);
        assert!(start_rep.contains("\"register_fonts\":[{\"id\":\"typewriter\",\"bytes_b64\":"));
        assert!(start_rep.contains("\"id\":\"larp_typewriter_fx\""));

        let (tw_on, _) = handle_event(
            &mut st,
            r#"{"type":"command","cmd":"toggle-typewriter","arg":"true"}"#,
            false,
        );
        assert!(tw_on.contains("\"font_family\":\"plugin:larp/typewriter\""));
        assert!(tw_on.contains("\"hide_chrome\":true"));
        assert!(tw_on.contains("\"invalidate_decorations\":true"));
        assert!(tw_on.contains("\"id\":\"typewriter-exit\""));

        // Decorate with skip range over `->` inside inline code
        let deco_ev = r#"{"type":"decorate","items":[{"key":42,"text":"a -> `b -> c` != d --- e...","skip":[[5,13]]}]}"#;
        let (deco_rep, _) = handle_event(&mut st, deco_ev, false);
        assert!(deco_rep.contains("\"key\":42"));
        assert!(deco_rep.contains("\"range\":[2,4]"));
        assert!(!deco_rep.contains("\"range\":[8,10]")); // skipped!
        assert!(deco_rep.contains("\"glyph_replace\":\"→\""));
        assert!(deco_rep.contains("\"glyph_replace\":\"≠\""));
        assert!(deco_rep.contains("\"glyph_replace\":\"—\""));
        assert!(deco_rep.contains("\"glyph_replace\":\"…\""));

        // Exit via HUD button
        let (exit_rep, dirty) = handle_event(
            &mut st,
            r#"{"type":"widget_action","surface":"hud:typewriter-exit","id":"exit","value":true}"#,
            false,
        );
        assert!(dirty && !st.typewriter);
        assert!(exit_rep.contains("\"editor_style\":{\"clear\":true}"));
    }

    #[test]
    fn codeblocks_and_heading_sweep_translate_coords_and_settle() {
        let mut st = LarpState::default();
        let _ = handle_event(&mut st, r#"{"type":"start","roots":[],"api":1}"#, true);
        let _ = handle_event(&mut st, r#"{"type":"tick","time_s":0.05}"#, false);
        let _ = handle_event(&mut st, r#"{"type":"tick","time_s":2.0}"#, false);

        let vp = r#"{"type":"viewport_changed","editor_rect":[100.0,50.0,800.0,600.0],"caret_rect":[120.0,96.0,2.0,18.0],"visible_headings":[{"line":2,"level":1,"text":"Signal","rect":[110.0,90.0,400.0,24.0]}],"visible_code_blocks":[{"start_line":5,"end_line":10,"lang":"rust","rect":[110.0,150.0,500.0,120.0],"hovered":true}]}"#;
        let (rep, _) = handle_event(&mut st, vp, false);
        assert!(rep.contains("\"id\":\"larp_codeblocks\""));
        assert!(rep.contains("\"x\":10.0,\"y\":100.0")); // 110-100, 150-50
        assert!(rep.contains("\"text\":\"RUST\""));
        assert!(rep.contains("\"id\":\"larp_heading_sweep\""));
        assert!(rep.contains("\"set_tick_hz\":60")); // 450ms sweep active

        // After 500ms sweep completes and clears
        let (after, _) = handle_event(&mut st, r#"{"type":"tick","time_s":2.55}"#, false);
        assert!(after.contains("\"id\":\"larp_heading_sweep\""));
        assert!(after.contains("\"cmds\":[]"));

        // Toggling codeblocks off clears layer
        let (off_rep, _) = handle_event(
            &mut st,
            r#"{"type":"command","cmd":"toggle-codeblocks","arg":"false"}"#,
            false,
        );
        assert!(off_rep.contains("\"id\":\"larp_codeblocks\",\"target\":\"editor_overlay\",\"z\":3,\"space\":\"px\",\"clear\":true,\"cmds\":[]"));
    }

    #[test]
    fn crt_boot_and_tab_glitch_settle_to_idle() {
        let mut st = LarpState::default();
        let (start_rep, _) = handle_event(&mut st, r#"{"type":"start","roots":[],"api":1}"#, true);
        assert!(start_rep.contains("\"id\":\"larp_crt_post\""));
        assert!(start_rep.contains("\"id\":\"larp_crt_post_pass\""));
        assert!(start_rep.contains("\"u_boot_t\":{\"t\":\"float\",\"v\":-1.0000}"));
        assert!(start_rep.contains("\"set_tick_hz\":60"));
        assert!(st.crt_boot_pending);

        // First tick at 18.5s (e.g. after @reload / Replace) anchors boot cleanly at 18.5..19.8
        let (boot_start, _) = handle_event(&mut st, r#"{"type":"tick","time_s":18.5}"#, false);
        assert!(!st.crt_boot_pending);
        assert!(boot_start.contains("\"id\":\"larp_crt_post_pass\""));
        assert!(boot_start.contains("\"u_boot_t\":{\"t\":\"float\",\"v\":0.0000}"));
        assert!(boot_start.contains("\"enabled\":true"));

        // Mid-boot (~50%)
        let (boot_mid, _) = handle_event(&mut st, r#"{"type":"tick","time_s":19.15}"#, false);
        assert!(boot_mid.contains("\"u_boot_t\":{\"t\":\"float\",\"v\":0.5000}"));
        assert!(boot_mid.contains("\"enabled\":true"));

        // Even with a large time jump past 19.8s, latched transition emits settled/disabled pass and drops tick_hz
        let (settled, _) = handle_event(&mut st, r#"{"type":"tick","time_s":25.0}"#, false);
        assert!(settled.contains("\"u_boot_t\":{\"t\":\"float\",\"v\":-1.0000}"));
        assert!(settled.contains("\"enabled\":false"));
        assert!(settled.contains("\"set_tick_hz\":1"));

        // Subsequent idle tick at 26.0s doesn't re-emit CRT pass
        let (idle_rep, _) = handle_event(&mut st, r#"{"type":"tick","time_s":26.0}"#, false);
        assert!(!idle_rep.contains("\"id\":\"larp_crt_post_pass\""));

        // Tab switch triggers 160ms glitch
        let (glitch_rep, _) = handle_event(
            &mut st,
            r#"{"type":"tab_switch","from":null,"to":null,"tab_id":2}"#,
            false,
        );
        assert!(glitch_rep.contains("\"u_glitch_t\":{\"t\":\"float\",\"v\":1.0000}"));
        assert!(glitch_rep.contains("\"set_tick_hz\":60"));

        // After 200ms glitch settles
        let (after_glitch, _) = handle_event(&mut st, r#"{"type":"tick","time_s":26.25}"#, false);
        assert!(after_glitch.contains("\"u_glitch_t\":{\"t\":\"float\",\"v\":0.0000}"));
        assert!(after_glitch.contains("\"enabled\":false"));
    }

    #[test]
    fn glow_passes_are_static_and_phosphor_cools_to_zero_idle_cost() {
        let mut st = LarpState::default();
        assert!(!st.ui_glow, "ui_glow must default off to avoid double-blooming editor");
        let (start_rep, _) = handle_event(&mut st, r#"{"type":"start","roots":[],"api":1}"#, true);
        assert!(start_rep.contains("\"id\":\"larp_bloom_h\""));
        assert!(start_rep.contains("\"id\":\"larp_bloom_v\""));
        assert!(start_rep.contains("\"output_target\":\"bloom_h\""));
        assert!(start_rep.contains("\"tex\":\"rt:bloom_h\""));
        assert!(shaders::BLOOM_H_FRAG.contains("u_theme_text"));
        assert!(start_rep.contains("\"id\":\"larp_phosphor\""));
        assert!(start_rep.contains("\"id\":\"larp_glow_editor_h\""));
        assert!(start_rep.contains("\"id\":\"larp_glow_editor_v\""));
        assert!(start_rep.contains("\"id\":\"larp_glow_ui_h\""));
        assert!(start_rep.contains("\"id\":\"larp_glow_ui_v\""));

        // Advance past startup boot (first tick starts boot, second at 2.0s completes it)
        let _ = handle_event(&mut st, r#"{"type":"tick","time_s":0.05}"#, false);
        let _ = handle_event(&mut st, r#"{"type":"tick","time_s":2.0}"#, false);
        // Keystroke ignites phosphor
        let (key_rep, _) = handle_event(
            &mut st,
            r#"{"type":"key","key":"A","pressed":true,"ctrl":false,"alt":false,"meta":false}"#,
            false,
        );
        assert!(key_rep.contains("\"u_ignite\":{\"t\":\"float\",\"v\":1.0000}"));
        assert!(key_rep.contains("\"animated\":true"));
        assert!(key_rep.contains("\"set_tick_hz\":60"));

        // 100ms later: ignite turns off, cooling continues
        let (cool_rep, _) = handle_event(&mut st, r#"{"type":"tick","time_s":2.1}"#, false);
        assert!(cool_rep.contains("\"u_ignite\":{\"t\":\"float\",\"v\":0.0000}"));
        assert!(cool_rep.contains("\"animated\":true"));

        // After 1.2s: phosphor settles completely
        let (done_rep, _) = handle_event(&mut st, r#"{"type":"tick","time_s":3.2}"#, false);
        assert!(done_rep.contains("\"animated\":false"));
    }
}
