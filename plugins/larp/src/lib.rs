#[cfg(target_arch = "wasm32")]
#[unsafe(link_section = "iron-sheets.manifest")]
#[used]
static MANIFEST: [u8; include_bytes!("../plugin.toml").len()] = *include_bytes!("../plugin.toml");

#[cfg(target_arch = "wasm32")]
#[link(wasm_import_module = "iron")]
unsafe extern "C" {
    fn args(ptr: *mut u8);
    fn reply(ptr: *const u8, len: usize);
    fn host(ptr: *const u8, len: usize) -> i32;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CodeStyle {
    Holo,
    Ember,
    Cyberpunk,
    Theme,
}

impl CodeStyle {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Theme => "theme",
            Self::Holo => "holo",
            Self::Ember => "ember",
            Self::Cyberpunk => "cyberpunk",
        }
    }

    pub fn display_name(self) -> &'static str {
        match self {
            Self::Theme => "Theme",
            Self::Holo => "Holo",
            Self::Ember => "Ember",
            Self::Cyberpunk => "Cyberpunk",
        }
    }

    pub fn from_str(s: &str) -> Self {
        match s {
            "holo" => Self::Holo,
            "ember" => Self::Ember,
            "cyberpunk" => Self::Cyberpunk,
            _ => Self::Theme,
        }
    }

    pub fn next(self) -> Self {
        match self {
            Self::Theme => Self::Holo,
            Self::Holo => Self::Ember,
            Self::Ember => Self::Cyberpunk,
            Self::Cyberpunk => Self::Theme,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LarpState {
    pub galaxy_solar: bool,
    pub galaxy_labels: bool,
    pub galaxy_paused: bool,
    pub typewriter: bool,
    pub typewriter_font: bool,
    pub typewriter_ligatures: bool,
    pub typewriter_sparkles: bool,
    pub crt_auto_boot: bool,
    pub crt_boot_seq: u64,
    pub crt_screen: bool,
    pub crt_flicker: bool,
    pub codeblocks: bool,
    pub codeblock_style: CodeStyle,
    pub codeblock_flicker: bool,
    pub codeblock_scan: bool,
    pub color_glow: bool,
    pub ui_glow: bool,
    pub ambient_stars: bool,
}

impl Default for LarpState {
    fn default() -> Self {
        Self {
            galaxy_solar: false,
            galaxy_labels: true,
            galaxy_paused: false,
            typewriter: false,
            typewriter_font: true,
            typewriter_ligatures: true,
            typewriter_sparkles: true,
            crt_auto_boot: true,
            crt_boot_seq: 0,
            crt_screen: false,
            crt_flicker: false,
            codeblocks: true,
            codeblock_style: CodeStyle::Theme,
            codeblock_flicker: false,
            codeblock_scan: true,
            color_glow: true,
            ui_glow: true,
            ambient_stars: true,
        }
    }
}

impl LarpState {
    pub fn encode(&self) -> String {
        format!(
            concat!(
                "{{\"galaxy_solar\":{},\"galaxy_labels\":{},\"galaxy_paused\":{},",
                "\"typewriter\":{},\"typewriter_font\":{},\"typewriter_ligatures\":{},\"typewriter_sparkles\":{},",
                "\"crt_auto_boot\":{},\"crt_screen\":{},\"crt_flicker\":{},",
                "\"codeblocks\":{},\"codeblock_style\":\"{}\",\"codeblock_flicker\":{},\"codeblock_scan\":{},",
                "\"color_glow\":{},\"ui_glow\":{},\"ambient_stars\":{}}}"
            ),
            self.galaxy_solar,
            self.galaxy_labels,
            self.galaxy_paused,
            self.typewriter,
            self.typewriter_font,
            self.typewriter_ligatures,
            self.typewriter_sparkles,
            self.crt_auto_boot,
            self.crt_screen,
            self.crt_flicker,
            self.codeblocks,
            self.codeblock_style.as_str(),
            self.codeblock_flicker,
            self.codeblock_scan,
            self.color_glow,
            self.ui_glow,
            self.ambient_stars,
        )
    }

    pub fn decode_into(&mut self, raw: &str) {
        if raw.trim().is_empty() {
            return;
        }
        if let Some(v) = json_bool(raw, "galaxy_solar") {
            self.galaxy_solar = v;
        }
        if let Some(v) = json_bool(raw, "galaxy_labels") {
            self.galaxy_labels = v;
        }
        if let Some(v) = json_bool(raw, "galaxy_paused") {
            self.galaxy_paused = v;
        }
        if let Some(v) = json_bool(raw, "typewriter") {
            self.typewriter = v;
        }
        if let Some(v) = json_bool(raw, "typewriter_font") {
            self.typewriter_font = v;
        }
        if let Some(v) = json_bool(raw, "typewriter_ligatures") {
            self.typewriter_ligatures = v;
        }
        if let Some(v) = json_bool(raw, "typewriter_sparkles") {
            self.typewriter_sparkles = v;
        }
        if let Some(v) = json_bool(raw, "crt_auto_boot") {
            self.crt_auto_boot = v;
        }
        if let Some(v) = json_bool(raw, "crt_screen") {
            self.crt_screen = v;
        }
        if let Some(v) = json_bool(raw, "crt_flicker") {
            self.crt_flicker = v;
        }
        if let Some(v) = json_bool(raw, "codeblocks") {
            self.codeblocks = v;
        }
        if let Some(s) = json_str(raw, "codeblock_style") {
            self.codeblock_style = CodeStyle::from_str(&s);
        }
        if let Some(v) = json_bool(raw, "codeblock_flicker") {
            self.codeblock_flicker = v;
        }
        if let Some(v) = json_bool(raw, "codeblock_scan") {
            self.codeblock_scan = v;
        }
        if let Some(v) = json_bool(raw, "color_glow") {
            self.color_glow = v;
        }
        if let Some(v) = json_bool(raw, "ui_glow") {
            self.ui_glow = v;
        }
        if let Some(v) = json_bool(raw, "ambient_stars") {
            self.ambient_stars = v;
        }
    }

    pub fn apply_cmd(&mut self, cmd: &str) -> Option<&'static str> {
        match cmd {
            "toggle-galaxy-solar" => {
                self.galaxy_solar = !self.galaxy_solar;
                Some(if self.galaxy_solar {
                    "Galaxy: Solar Systems ON"
                } else {
                    "Galaxy: Solar Systems OFF"
                })
            }
            "toggle-galaxy-labels" => {
                self.galaxy_labels = !self.galaxy_labels;
                Some(if self.galaxy_labels {
                    "Galaxy: Labels ON"
                } else {
                    "Galaxy: Labels OFF"
                })
            }
            "toggle-galaxy-pause" => {
                self.galaxy_paused = !self.galaxy_paused;
                Some(if self.galaxy_paused {
                    "Galaxy: Orbit Paused"
                } else {
                    "Galaxy: Orbit Resumed"
                })
            }
            "toggle-typewriter" => {
                self.typewriter = !self.typewriter;
                Some(if self.typewriter {
                    "Typewriter Focus Mode ON"
                } else {
                    "Typewriter Focus Mode OFF"
                })
            }
            "toggle-typewriter-font" => {
                self.typewriter_font = !self.typewriter_font;
                Some(if self.typewriter_font {
                    "Typewriter Courier Prime Font ON"
                } else {
                    "Typewriter Courier Prime Font OFF"
                })
            }
            "toggle-typewriter-ligatures" => {
                self.typewriter_ligatures = !self.typewriter_ligatures;
                Some(if self.typewriter_ligatures {
                    "Typewriter Ligatures ON"
                } else {
                    "Typewriter Ligatures OFF"
                })
            }
            "toggle-typewriter-sparkles" => {
                self.typewriter_sparkles = !self.typewriter_sparkles;
                Some(if self.typewriter_sparkles {
                    "Typewriter Sparkles ON"
                } else {
                    "Typewriter Sparkles OFF"
                })
            }
            "trigger-crt-boot" => {
                self.crt_boot_seq += 1;
                Some("CRT Boot Animation Triggered")
            }
            "toggle-crt-auto-boot" => {
                self.crt_auto_boot = !self.crt_auto_boot;
                Some(if self.crt_auto_boot {
                    "CRT Startup Boot ON"
                } else {
                    "CRT Startup Boot OFF"
                })
            }
            "toggle-crt-screen" => {
                self.crt_screen = !self.crt_screen;
                Some(if self.crt_screen {
                    "CRT Screen Overlay ON"
                } else {
                    "CRT Screen Overlay OFF"
                })
            }
            "toggle-crt-flicker" => {
                self.crt_flicker = !self.crt_flicker;
                if self.crt_flicker {
                    self.crt_screen = true;
                }
                Some(if self.crt_flicker {
                    "CRT Flicker ON"
                } else {
                    "CRT Flicker OFF"
                })
            }
            "toggle-codeblocks" => {
                self.codeblocks = !self.codeblocks;
                Some(if self.codeblocks {
                    "Cyber Code Blocks ON"
                } else {
                    "Cyber Code Blocks OFF"
                })
            }
            "cycle-codeblock-style" => {
                self.codeblock_style = self.codeblock_style.next();
                match self.codeblock_style {
                    CodeStyle::Holo => Some("Code Block Style: Holo"),
                    CodeStyle::Ember => Some("Code Block Style: Ember"),
                    CodeStyle::Cyberpunk => Some("Code Block Style: Cyberpunk"),
                    CodeStyle::Theme => Some("Code Block Style: Theme"),
                }
            }
            "toggle-codeblock-flicker" => {
                self.codeblock_flicker = !self.codeblock_flicker;
                Some(if self.codeblock_flicker {
                    "Code Block Flicker ON"
                } else {
                    "Code Block Flicker OFF"
                })
            }
            "toggle-codeblock-scan" => {
                self.codeblock_scan = !self.codeblock_scan;
                Some(if self.codeblock_scan {
                    "Code Block Hover Scan ON"
                } else {
                    "Code Block Hover Scan OFF"
                })
            }
            "toggle-color-glow" => {
                self.color_glow = !self.color_glow;
                Some(if self.color_glow {
                    "Syntax Color Glow ON"
                } else {
                    "Syntax Color Glow OFF"
                })
            }
            "toggle-ui-glow" => {
                self.ui_glow = !self.ui_glow;
                Some(if self.ui_glow {
                    "Focused UI Glow ON"
                } else {
                    "Focused UI Glow OFF"
                })
            }
            "toggle-ambient-stars" => {
                self.ambient_stars = !self.ambient_stars;
                Some(if self.ambient_stars {
                    "Background Stars ON"
                } else {
                    "Background Stars OFF"
                })
            }
            "reset-defaults" => {
                let seq = self.crt_boot_seq;
                *self = Self::default();
                self.crt_boot_seq = seq;
                Some("Larp visual settings reset")
            }
            _ => None,
        }
    }

    pub fn effects_json(&self) -> String {
        let tw_font = if self.typewriter_font {
            "\"typewriter\""
        } else {
            "null"
        };
        let crt_flick = if self.crt_flicker { 0.70 } else { 0.0 };
        format!(
            concat!(
                "\"effects\":{{",
                "\"focus_spotlight\":{{\"enabled\":{},\"column_width\":680.0,\"hide_chrome\":true,\"center_height\":0.5,\"font\":{},\"ligatures\":{},\"sparkles\":{},\"exit_cmd\":\"toggle-typewriter\"}},",
                "\"crt_boot\":{{\"trigger_seq\":{},\"duration_ms\":1300,\"tint\":\"#7300ff\"}},",
                "\"crt_screen\":{{\"enabled\":{},\"scanlines\":0.34,\"vignette\":0.30,\"curvature\":0.22,\"flicker\":{},\"chromatic\":0.22,\"tint\":\"#7300ff\"}},",
                "\"code_blocks\":{{\"enabled\":{},\"style\":\"{}\",\"flicker\":{},\"hover_scan\":{},\"border_glow\":true,\"lang_badge\":true,\"copy_button\":true}},",
                "\"color_glow\":{{\"enabled\":{},\"intensity\":0.85,\"include_ui\":{}}},",
                "\"ambient_stars\":{{\"enabled\":{},\"density\":1.0,\"intensity\":1.0}}",
                "}}"
            ),
            self.typewriter,
            tw_font,
            self.typewriter_ligatures,
            self.typewriter_sparkles,
            self.crt_boot_seq,
            self.crt_screen,
            crt_flick,
            self.codeblocks,
            self.codeblock_style.as_str(),
            self.codeblock_flicker,
            self.codeblock_scan,
            self.color_glow,
            self.ui_glow,
            self.ambient_stars,
        )
    }

    pub fn settings_json(&self) -> String {
        enum Kind<'a> {
            Check(bool),
            Value(&'a str),
            Button(&'a str),
        }
        let entries: [(&str, &str, &str, Kind<'_>); 19] = [
            ("Typewriter", "Typewriter Focus Mode", "toggle-typewriter", Kind::Check(self.typewriter)),
            ("Typewriter", "Courier Prime Font", "toggle-typewriter-font", Kind::Check(self.typewriter_font)),
            ("Typewriter", "Typewriter Ligatures", "toggle-typewriter-ligatures", Kind::Check(self.typewriter_ligatures)),
            ("Typewriter", "Dust Sparkles", "toggle-typewriter-sparkles", Kind::Check(self.typewriter_sparkles)),
            ("Background", "Ambient Stars", "toggle-ambient-stars", Kind::Check(self.ambient_stars)),
            ("Code Blocks", "Stylized Code Blocks", "toggle-codeblocks", Kind::Check(self.codeblocks)),
            ("Code Blocks", "Style", "cycle-codeblock-style", Kind::Value(self.codeblock_style.display_name())),
            ("Code Blocks", "Hover Scan", "toggle-codeblock-scan", Kind::Check(self.codeblock_scan)),
            ("Code Blocks", "Flicker", "toggle-codeblock-flicker", Kind::Check(self.codeblock_flicker)),
            ("Glow", "Syntax Color Glow", "toggle-color-glow", Kind::Check(self.color_glow)),
            ("Glow", "Focused UI Glow", "toggle-ui-glow", Kind::Check(self.ui_glow)),
            ("CRT", "CRT Screen Overlay", "toggle-crt-screen", Kind::Check(self.crt_screen)),
            ("CRT", "CRT Flicker", "toggle-crt-flicker", Kind::Check(self.crt_flicker)),
            ("CRT", "CRT Boot on Startup", "toggle-crt-auto-boot", Kind::Check(self.crt_auto_boot)),
            ("CRT", "Power-On Boot", "trigger-crt-boot", Kind::Button("Replay")),
            ("Galaxy", "Solar Systems", "toggle-galaxy-solar", Kind::Check(self.galaxy_solar)),
            ("Galaxy", "Star Labels", "toggle-galaxy-labels", Kind::Check(self.galaxy_labels)),
            ("Galaxy", "Pause Orbit", "toggle-galaxy-pause", Kind::Check(self.galaxy_paused)),
            ("Reset", "Defaults", "reset-defaults", Kind::Button("Reset")),
        ];
        let mut out = String::from("[");
        for (i, (group, label, cmd, kind)) in entries.iter().enumerate() {
            if i > 0 {
                out.push(',');
            }
            let extra = match kind {
                Kind::Check(b) => format!("\"checked\":{b}"),
                Kind::Value(v) => format!("\"value\":\"{}\"", json_escape(v)),
                Kind::Button(b) => format!("\"button\":\"{}\"", json_escape(b)),
            };
            out.push_str(&format!(
                "{{\"group\":\"{}\",\"label\":\"{}\",\"cmd\":\"{}\",{}}}",
                json_escape(group),
                json_escape(label),
                cmd,
                extra,
            ));
        }
        out.push(']');
        out
    }

    pub fn galaxy_pane_json(&self) -> String {
        format!(
            "{{\"id\":\"galaxy\",\"title\":\"Larp: Galaxy View\",\"galaxy\":{{\"solar_systems\":{},\"glow\":1.05,\"show_labels\":{},\"paused\":{},\"filter\":\"\",\"solar_toggle_cmd\":\"toggle-galaxy-solar\"}}}}",
            self.galaxy_solar, self.galaxy_labels, self.galaxy_paused
        )
    }
}

pub fn handle_event(state: &mut LarpState, ev: &str, startup: bool) -> (String, bool) {
    let ev_type = json_str(ev, "type").unwrap_or_default();
    let mut dirty = false;
    let mut toast: Option<&'static str> = None;
    let mut pane_kind: Option<String> = None;

    match ev_type.as_str() {
        "start" => {
            if startup && state.crt_auto_boot {
                state.crt_boot_seq = state.crt_boot_seq.max(1);
            }
        }
        "command" => {
            if let Some(cmd) = json_str(ev, "cmd") {
                toast = state.apply_cmd(&cmd);
                dirty = toast.is_some();
            }
        }
        "pane_open" => {
            pane_kind = json_str(ev, "pane");
        }
        _ => {}
    }

    let mut fields = Vec::new();
    if let Some(t) = toast {
        fields.push(format!("\"toast\":\"{}\"", json_escape(t)));
    }
    fields.push(state.effects_json());
    fields.push(format!("\"settings\":{}", state.settings_json()));
    if pane_kind.as_deref() == Some("galaxy") {
        fields.push(format!("\"pane\":{}", state.galaxy_pane_json()));
    }
    let reply = format!("{{{}}}", fields.join(","));
    (reply, dirty)
}

fn json_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c => out.push(c),
        }
    }
    out
}

fn json_unescape_str(bytes: &[u8], start: usize) -> Option<(String, usize)> {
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

fn find_key_value<'a>(json: &'a str, key: &str) -> Option<&'a str> {
    let needle = format!("\"{key}\"");
    let mut at = 0usize;
    while let Some(pos) = json[at..].find(&needle) {
        let after_key = at + pos + needle.len();
        let rest = json[after_key..].trim_start();
        if let Some(after_colon) = rest.strip_prefix(':') {
            return Some(after_colon.trim_start());
        }
        at = after_key;
    }
    None
}

pub fn json_str(json: &str, key: &str) -> Option<String> {
    let val = find_key_value(json, key)?;
    let bytes = val.as_bytes();
    if bytes.first() != Some(&b'"') {
        return None;
    }
    json_unescape_str(bytes, 1).map(|(s, _)| s)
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

pub fn unquote_json_string(raw: &str) -> String {
    let trimmed = raw.trim();
    if let Some(bytes) = trimmed.as_bytes().strip_prefix(b"\"")
        && let Some((s, _)) = json_unescape_str(bytes, 0)
    {
        return s;
    }
    String::new()
}

#[cfg(target_arch = "wasm32")]
mod wasm_entry {
    use super::*;
    use std::sync::{Mutex, OnceLock};

    static STATE: OnceLock<Mutex<(LarpState, bool)>> = OnceLock::new();

    fn host_call(req: &[u8]) -> Option<Vec<u8>> {
        let len = unsafe { host(req.as_ptr(), req.len()) };
        if len < 0 {
            return None;
        }
        let mut buf = vec![0u8; len as usize];
        unsafe { args(buf.as_mut_ptr()) };
        Some(buf)
    }

    fn load_persisted(st: &mut LarpState) {
        if let Some(raw_bytes) = host_call(br#"{"type":"load_state"}"#)
            && let Ok(raw) = String::from_utf8(raw_bytes)
        {
            let inner = unquote_json_string(&raw);
            st.decode_into(&inner);
        }
    }

    fn save_persisted(st: &LarpState) {
        let encoded = st.encode();
        let req = format!("{{\"type\":\"save_state\",\"data\":\"{}\"}}", json_escape(&encoded));
        let _ = host_call(req.as_bytes());
    }

    #[unsafe(no_mangle)]
    pub extern "C" fn iron_call(len: usize) -> i32 {
        let mut ev = vec![0u8; len];
        unsafe { args(ev.as_mut_ptr()) };
        let ev_str = String::from_utf8_lossy(&ev);

        let cell = STATE.get_or_init(|| {
            let mut st = LarpState::default();
            load_persisted(&mut st);
            Mutex::new((st, false))
        });

        let (reply_json, should_save) = {
            let mut guard = cell.lock().unwrap();
            let (ref mut st, ref mut started) = *guard;
            let startup = !*started;
            *started = true;
            let (reply_json, dirty) = handle_event(st, &ev_str, startup);
            if dirty {
                save_persisted(st);
            }
            (reply_json, dirty)
        };
        let _ = should_save;

        unsafe { reply(reply_json.as_ptr(), reply_json.len()) };
        0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn state_round_trips_all_toggles_through_json() {
        let mut st = LarpState::default();
        st.typewriter = true;
        st.typewriter_font = false;
        st.typewriter_ligatures = false;
        st.crt_screen = true;
        st.crt_flicker = true;
        st.codeblock_style = CodeStyle::Cyberpunk;
        st.galaxy_solar = true;
        st.ui_glow = false;
        st.ambient_stars = false;

        let encoded = st.encode();
        let mut decoded = LarpState::default();
        decoded.decode_into(&encoded);
        assert_eq!(decoded, st);
    }

    #[test]
    fn individual_commands_toggle_state_and_emit_effects_and_panes() {
        let mut st = LarpState::default();
        let (start_reply, _) = handle_event(&mut st, r#"{"type":"start","roots":[],"api":1}"#, true);
        assert!(start_reply.contains("\"trigger_seq\":1"));
        assert!(start_reply.contains("\"style\":\"theme\""));
        assert!(start_reply.contains("\"ambient_stars\":{\"enabled\":true"));
        assert!(start_reply.contains("\"settings\":["));
        assert!(!start_reply.contains("\"panel\":"));

        let (stars_reply, stars_dirty) = handle_event(
            &mut st,
            r#"{"type":"command","cmd":"toggle-ambient-stars","arg":""}"#,
            false,
        );
        assert!(stars_dirty);
        assert!(stars_reply.contains("\"ambient_stars\":{\"enabled\":false"));

        let (tw_reply, dirty) = handle_event(
            &mut st,
            r#"{"type":"command","cmd":"toggle-typewriter","arg":""}"#,
            false,
        );
        assert!(dirty);
        assert!(tw_reply.contains("\"focus_spotlight\":{\"enabled\":true"));
        assert!(tw_reply.contains("\"hide_chrome\":true"));
        assert!(tw_reply.contains("\"font\":\"typewriter\""));

        let (style_reply, _) = handle_event(
            &mut st,
            r#"{"type":"command","cmd":"cycle-codeblock-style","arg":""}"#,
            false,
        );
        assert!(style_reply.contains("\"style\":\"holo\""));

        let (flick_reply, _) = handle_event(
            &mut st,
            r#"{"type":"command","cmd":"toggle-crt-flicker","arg":""}"#,
            false,
        );
        assert!(st.crt_screen);
        assert!(flick_reply.contains("\"crt_screen\":{\"enabled\":true"));

        let (gal_reply, _) = handle_event(
            &mut st,
            r#"{"type":"pane_open","pane":"galaxy","active":null}"#,
            false,
        );
        assert!(gal_reply.contains("\"pane\":{\"id\":\"galaxy\""));
        assert!(gal_reply.contains("\"solar_toggle_cmd\":\"toggle-galaxy-solar\""));
    }

    #[test]
    fn unquote_load_state_answer_unescapes_inner_json() {
        let answer = br#""{\"typewriter\":true,\"codeblock_style\":\"ember\"}""#;
        let inner = unquote_json_string(&String::from_utf8_lossy(answer));
        let mut st = LarpState::default();
        st.decode_into(&inner);
        assert!(st.typewriter);
        assert_eq!(st.codeblock_style, CodeStyle::Ember);
    }
}
