use crate::galaxy::GalaxyScene;
use crate::json;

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

    pub fn from_any(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "theme" => Some(Self::Theme),
            "holo" => Some(Self::Holo),
            "ember" => Some(Self::Ember),
            "cyberpunk" => Some(Self::Cyberpunk),
            _ => None,
        }
    }

    pub fn from_str(s: &str) -> Self {
        Self::from_any(s).unwrap_or(Self::Theme)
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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WeatherSetting {
    Off,
    Seasonal,
    Location,
    Rain,
    Embers,
    Snow,
}

impl WeatherSetting {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Off => "off",
            Self::Seasonal => "seasonal",
            Self::Location => "location",
            Self::Rain => "rain",
            Self::Embers => "embers",
            Self::Snow => "snow",
        }
    }

    pub fn display_name(self) -> &'static str {
        match self {
            Self::Off => "Off",
            Self::Seasonal => "Seasonal",
            Self::Location => "Location (Live)",
            Self::Rain => "Rain",
            Self::Embers => "Embers",
            Self::Snow => "Snow",
        }
    }

    pub fn from_any(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "off" => Some(Self::Off),
            "seasonal" => Some(Self::Seasonal),
            "location" | "location (live)" => Some(Self::Location),
            "rain" => Some(Self::Rain),
            "embers" => Some(Self::Embers),
            "snow" => Some(Self::Snow),
            _ => None,
        }
    }

    pub fn from_str(s: &str) -> Self {
        Self::from_any(s).unwrap_or(Self::Off)
    }

    pub fn next(self) -> Self {
        match self {
            Self::Off => Self::Seasonal,
            Self::Seasonal => Self::Location,
            Self::Location => Self::Rain,
            Self::Rain => Self::Embers,
            Self::Embers => Self::Snow,
            Self::Snow => Self::Off,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResolvedWeather {
    Rain,
    Embers,
    Snow,
}

impl ResolvedWeather {
    pub fn shader_mode_int(self) -> i32 {
        match self {
            Self::Rain => 1,
            Self::Embers => 2,
            Self::Snow => 3,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Hemisphere {
    North,
    South,
}

impl Hemisphere {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::North => "north",
            Self::South => "south",
        }
    }

    pub fn display_name(self) -> &'static str {
        match self {
            Self::North => "Northern",
            Self::South => "Southern",
        }
    }

    pub fn from_any(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "north" | "northern" => Some(Self::North),
            "south" | "southern" => Some(Self::South),
            _ => None,
        }
    }

    pub fn from_str(s: &str) -> Self {
        Self::from_any(s).unwrap_or(Self::North)
    }

    pub fn next(self) -> Self {
        match self {
            Self::North => Self::South,
            Self::South => Self::North,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IdleSpeed {
    Gentle,
    Calm,
    Brisk,
}

impl IdleSpeed {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Gentle => "gentle",
            Self::Calm => "calm",
            Self::Brisk => "brisk",
        }
    }

    pub fn display_name(self) -> &'static str {
        match self {
            Self::Gentle => "Gentle",
            Self::Calm => "Calm",
            Self::Brisk => "Brisk",
        }
    }

    pub fn speed_f32(self) -> f32 {
        match self {
            Self::Gentle => 0.35,
            Self::Calm => 0.55,
            Self::Brisk => 0.85,
        }
    }

    pub fn from_any(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "gentle" => Some(Self::Gentle),
            "calm" => Some(Self::Calm),
            "brisk" => Some(Self::Brisk),
            _ => None,
        }
    }

    pub fn from_str(s: &str) -> Self {
        Self::from_any(s).unwrap_or(Self::Gentle)
    }

    pub fn next(self) -> Self {
        match self {
            Self::Gentle => Self::Calm,
            Self::Calm => Self::Brisk,
            Self::Brisk => Self::Gentle,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IdleCharset {
    Katakana,
    Cipher,
    Hex,
    Binary,
}

impl IdleCharset {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Katakana => "katakana",
            Self::Cipher => "cipher",
            Self::Hex => "hex",
            Self::Binary => "binary",
        }
    }

    pub fn display_name(self) -> &'static str {
        match self {
            Self::Katakana => "Japanese (Katakana)",
            Self::Cipher => "Runes",
            Self::Hex => "Hex",
            Self::Binary => "Binary",
        }
    }

    pub fn tex_id(self) -> &'static str {
        match self {
            Self::Katakana => "cipher-katakana",
            Self::Cipher => "cipher-runes",
            Self::Hex => "cipher-hex",
            Self::Binary => "cipher-binary",
        }
    }

    pub fn from_any(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "katakana" | "japanese (katakana)" => Some(Self::Katakana),
            "cipher" | "runes" => Some(Self::Cipher),
            "hex" => Some(Self::Hex),
            "binary" => Some(Self::Binary),
            _ => None,
        }
    }

    pub fn from_str(s: &str) -> Self {
        Self::from_any(s).unwrap_or(Self::Katakana)
    }

    pub fn next(self) -> Self {
        match self {
            Self::Katakana => Self::Cipher,
            Self::Cipher => Self::Hex,
            Self::Hex => Self::Binary,
            Self::Binary => Self::Katakana,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PaperStrength {
    Subtle,
    Medium,
    Archival,
}

impl PaperStrength {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Subtle => "subtle",
            Self::Medium => "medium",
            Self::Archival => "archival",
        }
    }

    pub fn display_name(self) -> &'static str {
        match self {
            Self::Subtle => "Subtle",
            Self::Medium => "Medium",
            Self::Archival => "Archival",
        }
    }

    pub fn metrics(self) -> (f32, f32) {
        match self {
            Self::Subtle => (0.45, 0.35),
            Self::Medium => (0.72, 0.48),
            Self::Archival => (1.05, 0.65),
        }
    }

    pub fn from_any(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "subtle" => Some(Self::Subtle),
            "medium" => Some(Self::Medium),
            "archival" => Some(Self::Archival),
            _ => None,
        }
    }

    pub fn from_str(s: &str) -> Self {
        Self::from_any(s).unwrap_or(Self::Subtle)
    }

    pub fn next(self) -> Self {
        match self {
            Self::Subtle => Self::Medium,
            Self::Medium => Self::Archival,
            Self::Archival => Self::Subtle,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct ThemeInfo {
    pub dark: bool,
    pub glow_color: Option<String>,
    pub star_color: Option<String>,
    pub heading: String,
    pub link: String,
    pub focus: String,
    pub code_bg: String,
    pub circadian_dawn: Option<String>,
    pub circadian_day: Option<String>,
    pub circadian_dusk: Option<String>,
    pub circadian_night: Option<String>,
}

impl Default for ThemeInfo {
    fn default() -> Self {
        Self {
            dark: true,
            glow_color: None,
            star_color: None,
            heading: "#f5d061".to_string(),
            link: "#f2c14e".to_string(),
            focus: "#9d4edd".to_string(),
            code_bg: "#1a1328".to_string(),
            circadian_dawn: None,
            circadian_day: None,
            circadian_dusk: None,
            circadian_night: None,
        }
    }
}

impl ThemeInfo {
    pub fn update_from_snapshot(&mut self, json: &str) {
        if let Some(d) = json::json_bool(json, "dark") {
            self.dark = d;
        }
        if let Some(colors) = json::json_obj(json, "colors") {
            if let Some(c) = json::json_str(colors, "heading") {
                self.heading = c;
            }
            if let Some(c) = json::json_str(colors, "link") {
                self.link = c;
            }
            if let Some(c) = json::json_str(colors, "ui_focus_ring") {
                self.focus = c;
            }
            if let Some(c) = json::json_str(colors, "editor_code_bg") {
                self.code_bg = c;
            }
        }
        if let Some(extra) = json::json_obj(json, "extra") {
            self.glow_color = json::json_str(extra, "glow_color");
            self.star_color = json::json_str(extra, "star_color");
            if let Some(circ) = json::json_obj(extra, "circadian") {
                self.circadian_dawn = json::json_str(circ, "dawn");
                self.circadian_day = json::json_str(circ, "day");
                self.circadian_dusk = json::json_str(circ, "dusk");
                self.circadian_night = json::json_str(circ, "night");
            } else {
                self.circadian_dawn = None;
                self.circadian_day = None;
                self.circadian_dusk = None;
                self.circadian_night = None;
            }
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct VisibleCodeBlock {
    pub start_line: usize,
    pub end_line: usize,
    pub lang: String,
    pub rect: [f32; 4],
    pub hovered: bool,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct VisibleHeading {
    pub line: usize,
    pub level: u8,
    pub text: String,
    pub rect: [f32; 4],
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct EditorSnap {
    pub editor_rect: Option<[f32; 4]>,
    pub caret_rect: Option<[f32; 4]>,
    pub visible_code_blocks: Vec<VisibleCodeBlock>,
    pub visible_headings: Vec<VisibleHeading>,
}

impl EditorSnap {
    pub fn from_json(json: &str) -> Self {
        let mut out = Self::default();
        if let Some(arr) = json::json_arr(json, "editor_rect") {
            let v = json::parse_f32_array(arr);
            if v.len() == 4 {
                out.editor_rect = Some([v[0], v[1], v[2], v[3]]);
            }
        }
        if let Some(arr) = json::json_arr(json, "caret_rect") {
            let v = json::parse_f32_array(arr);
            if v.len() == 4 {
                out.caret_rect = Some([v[0], v[1], v[2], v[3]]);
            }
        }
        if let Some(arr) = json::json_arr(json, "visible_code_blocks") {
            for item in json::array_items(arr) {
                let Some(rect_arr) = json::json_arr(item, "rect") else {
                    continue;
                };
                let rv = json::parse_f32_array(rect_arr);
                if rv.len() != 4 {
                    continue;
                }
                out.visible_code_blocks.push(VisibleCodeBlock {
                    start_line: json::json_u32(item, "start_line").unwrap_or(0) as usize,
                    end_line: json::json_u32(item, "end_line").unwrap_or(0) as usize,
                    lang: json::json_str(item, "lang").unwrap_or_default(),
                    rect: [rv[0], rv[1], rv[2], rv[3]],
                    hovered: json::json_bool(item, "hovered").unwrap_or(false),
                });
            }
        }
        if let Some(arr) = json::json_arr(json, "visible_headings") {
            for item in json::array_items(arr) {
                let Some(rect_arr) = json::json_arr(item, "rect") else {
                    continue;
                };
                let rv = json::parse_f32_array(rect_arr);
                if rv.len() != 4 {
                    continue;
                }
                out.visible_headings.push(VisibleHeading {
                    line: json::json_u32(item, "line").unwrap_or(0) as usize,
                    level: json::json_u32(item, "level").unwrap_or(1) as u8,
                    text: json::json_str(item, "text").unwrap_or_default(),
                    rect: [rv[0], rv[1], rv[2], rv[3]],
                });
            }
        }
        out
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct LarpState {
    // Persisted settings
    pub galaxy_solar: bool,
    pub galaxy_labels: bool,
    pub galaxy_paused: bool,
    pub typewriter: bool,
    pub typewriter_font: bool,
    pub typewriter_ligatures: bool,
    pub typewriter_sparkles: bool,
    pub crt_auto_boot: bool,
    pub crt_screen: bool,
    pub crt_flicker: bool,
    pub codeblocks: bool,
    pub codeblock_style: CodeStyle,
    pub codeblock_flicker: bool,
    pub codeblock_scan: bool,
    pub color_glow: bool,
    pub ui_glow: bool,
    pub glow_intensity: f32,
    pub ambient_stars: bool,
    pub phosphor_trail: bool,
    pub tab_glitch: bool,
    pub weather_mode: WeatherSetting,
    pub weather_hemisphere: Hemisphere,
    pub weather_location: String,
    pub idle_cipher: bool,
    pub idle_timeout_s: u32,
    pub idle_speed: IdleSpeed,
    pub idle_charset: IdleCharset,
    pub circadian_tint: bool,
    pub circadian_strength: f32,
    pub heading_sweep: bool,
    pub paper_grain: bool,
    pub paper_strength: PaperStrength,

    // Transient runtime state
    pub time_s: f64,
    pub shaders_registered: bool,
    pub assets_registered: bool,
    pub theme: ThemeInfo,
    pub crt_boot_start_s: f64,
    pub crt_boot_end_s: f64,
    pub tab_glitch_start_s: f64,
    pub tab_glitch_end_s: f64,
    pub phosphor_ignite_until_s: f64,
    pub phosphor_active_until_s: f64,
    pub idle_veil_active: bool,
    pub idle_veil_preview: bool,
    pub heading_sweep_start_s: f64,
    pub heading_sweep_end_s: f64,
    pub heading_sweep_rect: Option<[f32; 4]>,
    pub last_heading_line: Option<usize>,
    pub last_editor: EditorSnap,
    pub circadian_preview_hour: Option<u8>,
    pub circadian_hour_f: f32,
    pub circadian_last_check_s: f64,
    pub last_circadian_override: String,
    pub weather_resolved: Option<ResolvedWeather>,
    pub weather_status: String,
    pub weather_last_fetch_s: f64,
    pub weather_geo_pending: bool,
    pub weather_pending_lat_lon: Option<(f64, f64, String)>,
    pub galaxy_open: bool,
    pub galaxy_yaw: f32,
    pub galaxy_pitch: f32,
    pub galaxy_zoom: f32,
    pub galaxy_filter: String,
    pub galaxy_dirty: bool,
    pub galaxy_orbit_phase: f32,
    pub galaxy_aspect: f32,
    pub galaxy_scene: GalaxyScene,
    pub last_tick_hz: u32,
    pub last_idle_threshold_ms: u64,
    pub last_editor_style: String,
    pub last_exit_hud: String,
    pub invalidate_decorations_pending: bool,
    pub has_seen_tick: bool,
    pub crt_boot_pending: bool,
    pub crt_pass_was_active: bool,
    pub phosphor_pass_was_active: bool,
    pub sweep_layer_was_active: bool,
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
            crt_screen: false,
            crt_flicker: false,
            codeblocks: true,
            codeblock_style: CodeStyle::Theme,
            codeblock_flicker: false,
            codeblock_scan: true,
            color_glow: true,
            ui_glow: false,
            glow_intensity: 0.75,
            ambient_stars: true,
            phosphor_trail: true,
            tab_glitch: true,
            weather_mode: WeatherSetting::Off,
            weather_hemisphere: Hemisphere::North,
            weather_location: String::new(),
            idle_cipher: false,
            idle_timeout_s: 120,
            idle_speed: IdleSpeed::Gentle,
            idle_charset: IdleCharset::Katakana,
            circadian_tint: true,
            circadian_strength: 0.20,
            heading_sweep: true,
            paper_grain: false,
            paper_strength: PaperStrength::Subtle,

            time_s: 0.0,
            shaders_registered: false,
            assets_registered: false,
            theme: ThemeInfo::default(),
            crt_boot_start_s: -1.0,
            crt_boot_end_s: -1.0,
            tab_glitch_start_s: -1.0,
            tab_glitch_end_s: -1.0,
            phosphor_ignite_until_s: -1.0,
            phosphor_active_until_s: -1.0,
            idle_veil_active: false,
            idle_veil_preview: false,
            heading_sweep_start_s: -1.0,
            heading_sweep_end_s: -1.0,
            heading_sweep_rect: None,
            last_heading_line: None,
            last_editor: EditorSnap::default(),
            circadian_preview_hour: None,
            circadian_hour_f: 22.0,
            circadian_last_check_s: -1000.0,
            last_circadian_override: String::new(),
            weather_resolved: None,
            weather_status: "Idle".to_string(),
            weather_last_fetch_s: -1000.0,
            weather_geo_pending: false,
            weather_pending_lat_lon: None,
            galaxy_open: false,
            galaxy_yaw: 0.45,
            galaxy_pitch: 0.38,
            galaxy_zoom: 1.35,
            galaxy_filter: String::new(),
            galaxy_dirty: false,
            galaxy_orbit_phase: 0.0,
            galaxy_aspect: 1.45,
            galaxy_scene: GalaxyScene::default(),
            last_tick_hz: 0,
            last_idle_threshold_ms: 0,
            last_editor_style: String::new(),
            last_exit_hud: String::new(),
            invalidate_decorations_pending: false,
            has_seen_tick: false,
            crt_boot_pending: false,
            crt_pass_was_active: false,
            phosphor_pass_was_active: false,
            sweep_layer_was_active: false,
        }
    }
}

fn apply_bool(slot: &mut bool, arg: &str) {
    match arg.trim().to_ascii_lowercase().as_str() {
        "true" | "1" | "on" => *slot = true,
        "false" | "0" | "off" => *slot = false,
        _ => *slot = !*slot,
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
                "\"color_glow\":{},\"ui_glow\":{},\"glow_intensity\":{:.2},\"ambient_stars\":{},",
                "\"phosphor_trail\":{},\"tab_glitch\":{},",
                "\"weather_mode\":\"{}\",\"weather_hemisphere\":\"{}\",\"weather_location\":{},",
                "\"idle_cipher\":{},\"idle_timeout_s\":{},\"idle_speed\":\"{}\",\"idle_charset\":\"{}\",",
                "\"circadian_tint\":{},\"circadian_strength\":{:.2},\"heading_sweep\":{},",
                "\"paper_grain\":{},\"paper_strength\":\"{}\"}}"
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
            self.glow_intensity,
            self.ambient_stars,
            self.phosphor_trail,
            self.tab_glitch,
            self.weather_mode.as_str(),
            self.weather_hemisphere.as_str(),
            json::quote(&self.weather_location),
            self.idle_cipher,
            self.idle_timeout_s,
            self.idle_speed.as_str(),
            self.idle_charset.as_str(),
            self.circadian_tint,
            self.circadian_strength,
            self.heading_sweep,
            self.paper_grain,
            self.paper_strength.as_str(),
        )
    }

    pub fn decode_into(&mut self, raw: &str) {
        if raw.trim().is_empty() {
            return;
        }
        if let Some(v) = json::json_bool(raw, "galaxy_solar") {
            self.galaxy_solar = v;
        }
        if let Some(v) = json::json_bool(raw, "galaxy_labels") {
            self.galaxy_labels = v;
        }
        if let Some(v) = json::json_bool(raw, "galaxy_paused") {
            self.galaxy_paused = v;
        }
        if let Some(v) = json::json_bool(raw, "typewriter") {
            self.typewriter = v;
        }
        if let Some(v) = json::json_bool(raw, "typewriter_font") {
            self.typewriter_font = v;
        }
        if let Some(v) = json::json_bool(raw, "typewriter_ligatures") {
            self.typewriter_ligatures = v;
        }
        if let Some(v) = json::json_bool(raw, "typewriter_sparkles") {
            self.typewriter_sparkles = v;
        }
        if let Some(v) = json::json_bool(raw, "crt_auto_boot") {
            self.crt_auto_boot = v;
        }
        if let Some(v) = json::json_bool(raw, "crt_screen") {
            self.crt_screen = v;
        }
        if let Some(v) = json::json_bool(raw, "crt_flicker") {
            self.crt_flicker = v;
        }
        if let Some(v) = json::json_bool(raw, "codeblocks") {
            self.codeblocks = v;
        }
        if let Some(s) = json::json_str(raw, "codeblock_style") {
            self.codeblock_style = CodeStyle::from_str(&s);
        }
        if let Some(v) = json::json_bool(raw, "codeblock_flicker") {
            self.codeblock_flicker = v;
        }
        if let Some(v) = json::json_bool(raw, "codeblock_scan") {
            self.codeblock_scan = v;
        }
        if let Some(v) = json::json_bool(raw, "color_glow") {
            self.color_glow = v;
        }
        if let Some(v) = json::json_bool(raw, "ui_glow") {
            self.ui_glow = v;
        }
        if let Some(v) = json::json_f32(raw, "glow_intensity") {
            let pct = ((v * 100.0 / 5.0).round() * 5.0).clamp(10.0, 150.0);
            self.glow_intensity = pct / 100.0;
        }
        if let Some(v) = json::json_bool(raw, "ambient_stars") {
            self.ambient_stars = v;
        }
        if let Some(v) = json::json_bool(raw, "phosphor_trail") {
            self.phosphor_trail = v;
        }
        if let Some(v) = json::json_bool(raw, "tab_glitch") {
            self.tab_glitch = v;
        }
        if let Some(s) = json::json_str(raw, "weather_mode") {
            self.weather_mode = WeatherSetting::from_str(&s);
        }
        if let Some(s) = json::json_str(raw, "weather_hemisphere") {
            self.weather_hemisphere = Hemisphere::from_str(&s);
        }
        if let Some(s) = json::json_str(raw, "weather_location") {
            self.weather_location = s.trim().chars().take(80).collect();
        }
        if let Some(v) = json::json_bool(raw, "idle_cipher") {
            self.idle_cipher = v;
        }
        if let Some(n) = json::json_u32(raw, "idle_timeout_s") {
            self.idle_timeout_s = n.clamp(5, 3600);
        }
        if let Some(s) = json::json_str(raw, "idle_speed") {
            self.idle_speed = IdleSpeed::from_str(&s);
        }
        if let Some(s) = json::json_str(raw, "idle_charset") {
            self.idle_charset = IdleCharset::from_str(&s);
        }
        if let Some(v) = json::json_bool(raw, "circadian_tint") {
            self.circadian_tint = v;
        }
        if let Some(v) = json::json_f32(raw, "circadian_strength") {
            let pct = ((v * 100.0 / 5.0).round() * 5.0).clamp(5.0, 45.0);
            self.circadian_strength = pct / 100.0;
        }
        if let Some(v) = json::json_bool(raw, "heading_sweep") {
            self.heading_sweep = v;
        }
        if let Some(v) = json::json_bool(raw, "paper_grain") {
            self.paper_grain = v;
        }
        if let Some(s) = json::json_str(raw, "paper_strength") {
            self.paper_strength = PaperStrength::from_str(&s);
        }
    }

    pub fn desired_tick_hz(&self) -> u32 {
        let anim_60 = self.crt_boot_pending
            || self.crt_pass_was_active
            || self.phosphor_pass_was_active
            || self.sweep_layer_was_active
            || self.crt_boot_end_s > self.time_s
            || (self.tab_glitch && self.tab_glitch_end_s > self.time_s)
            || (self.phosphor_trail && self.phosphor_active_until_s > self.time_s)
            || (self.heading_sweep && self.heading_sweep_end_s > self.time_s);
        if anim_60 {
            return 60;
        }
        let hover_scan = self.codeblocks
            && self.codeblock_scan
            && self.last_editor.visible_code_blocks.iter().any(|b| b.hovered);
        if hover_scan || (self.codeblocks && self.codeblock_flicker && !self.last_editor.visible_code_blocks.is_empty()) {
            return 30;
        }
        if self.galaxy_open && !self.galaxy_paused {
            return 30;
        }
        if self.circadian_tint && self.circadian_preview_hour.is_none() {
            return 1;
        }
        if self.weather_mode == WeatherSetting::Location {
            return 1;
        }
        0
    }

    pub fn apply_cmd(&mut self, cmd: &str, arg: &str) -> (Option<String>, bool) {
        let s = |m: &str| (Some(m.to_string()), true);
        match cmd {
            "toggle-galaxy-solar" => {
                apply_bool(&mut self.galaxy_solar, arg);
                self.galaxy_dirty = true;
                s(if self.galaxy_solar {
                    "Galaxy: Solar Systems ON"
                } else {
                    "Galaxy: Solar Systems OFF"
                })
            }
            "toggle-galaxy-labels" => {
                apply_bool(&mut self.galaxy_labels, arg);
                s(if self.galaxy_labels {
                    "Galaxy: Labels ON"
                } else {
                    "Galaxy: Labels OFF"
                })
            }
            "toggle-galaxy-pause" => {
                apply_bool(&mut self.galaxy_paused, arg);
                s(if self.galaxy_paused {
                    "Galaxy: Orbit Paused"
                } else {
                    "Galaxy: Orbit Resumed"
                })
            }
            "toggle-typewriter" => {
                apply_bool(&mut self.typewriter, arg);
                self.invalidate_decorations_pending = true;
                s(if self.typewriter {
                    "Typewriter Focus Mode ON"
                } else {
                    "Typewriter Focus Mode OFF"
                })
            }
            "toggle-typewriter-font" => {
                apply_bool(&mut self.typewriter_font, arg);
                s(if self.typewriter_font {
                    "Typewriter Courier Prime Font ON"
                } else {
                    "Typewriter Courier Prime Font OFF"
                })
            }
            "toggle-typewriter-ligatures" => {
                apply_bool(&mut self.typewriter_ligatures, arg);
                self.invalidate_decorations_pending = true;
                s(if self.typewriter_ligatures {
                    "Typewriter Ligatures ON"
                } else {
                    "Typewriter Ligatures OFF"
                })
            }
            "toggle-typewriter-sparkles" => {
                apply_bool(&mut self.typewriter_sparkles, arg);
                s(if self.typewriter_sparkles {
                    "Typewriter Sparkles ON"
                } else {
                    "Typewriter Sparkles OFF"
                })
            }
            "trigger-crt-boot" => {
                if self.has_seen_tick {
                    self.crt_boot_start_s = self.time_s;
                    self.crt_boot_end_s = self.time_s + 1.3;
                    self.crt_boot_pending = false;
                } else {
                    self.crt_boot_pending = true;
                }
                (Some("CRT Boot Animation Triggered".to_string()), false)
            }
            "toggle-crt-auto-boot" => {
                apply_bool(&mut self.crt_auto_boot, arg);
                s(if self.crt_auto_boot {
                    "CRT Startup Boot ON"
                } else {
                    "CRT Startup Boot OFF"
                })
            }
            "toggle-crt-screen" => {
                apply_bool(&mut self.crt_screen, arg);
                s(if self.crt_screen {
                    "CRT Screen Overlay ON"
                } else {
                    "CRT Screen Overlay OFF"
                })
            }
            "toggle-crt-flicker" => {
                apply_bool(&mut self.crt_flicker, arg);
                if self.crt_flicker {
                    self.crt_screen = true;
                }
                s(if self.crt_flicker {
                    "CRT Flicker ON"
                } else {
                    "CRT Flicker OFF"
                })
            }
            "toggle-codeblocks" => {
                apply_bool(&mut self.codeblocks, arg);
                s(if self.codeblocks {
                    "Cyber Code Blocks ON"
                } else {
                    "Cyber Code Blocks OFF"
                })
            }
            "cycle-codeblock-style" => {
                self.codeblock_style = CodeStyle::from_any(arg).unwrap_or_else(|| self.codeblock_style.next());
                (
                    Some(format!("Code Block Style: {}", self.codeblock_style.display_name())),
                    true,
                )
            }
            "toggle-codeblock-flicker" => {
                apply_bool(&mut self.codeblock_flicker, arg);
                s(if self.codeblock_flicker {
                    "Code Block Flicker ON"
                } else {
                    "Code Block Flicker OFF"
                })
            }
            "toggle-codeblock-scan" => {
                apply_bool(&mut self.codeblock_scan, arg);
                s(if self.codeblock_scan {
                    "Code Block Hover Scan ON"
                } else {
                    "Code Block Hover Scan OFF"
                })
            }
            "toggle-color-glow" => {
                apply_bool(&mut self.color_glow, arg);
                s(if self.color_glow {
                    "Syntax Color Glow ON"
                } else {
                    "Syntax Color Glow OFF"
                })
            }
            "toggle-ui-glow" => {
                apply_bool(&mut self.ui_glow, arg);
                s(if self.ui_glow {
                    "Focused UI Glow ON"
                } else {
                    "Focused UI Glow OFF"
                })
            }
            "set-glow-intensity" => {
                let next = if let Ok(v) = arg.trim().parse::<f32>() {
                    let raw_pct = if v > 2.0 { v } else { v * 100.0 };
                    let pct = ((raw_pct / 5.0).round() * 5.0).clamp(10.0, 150.0);
                    pct / 100.0
                } else if self.glow_intensity < 0.6 {
                    0.75
                } else if self.glow_intensity < 1.0 {
                    1.15
                } else {
                    0.45
                };
                if (next - self.glow_intensity).abs() < 1e-4 {
                    (None, false)
                } else {
                    self.glow_intensity = next;
                    (
                        Some(format!("Glow Intensity: {:.0}%", self.glow_intensity * 100.0)),
                        true,
                    )
                }
            }
            "toggle-ambient-stars" => {
                apply_bool(&mut self.ambient_stars, arg);
                s(if self.ambient_stars {
                    "Background Stars ON"
                } else {
                    "Background Stars OFF"
                })
            }
            "toggle-phosphor-trail" => {
                apply_bool(&mut self.phosphor_trail, arg);
                s(if self.phosphor_trail {
                    "Typing Phosphor Trail ON"
                } else {
                    "Typing Phosphor Trail OFF"
                })
            }
            "toggle-tab-glitch" => {
                apply_bool(&mut self.tab_glitch, arg);
                s(if self.tab_glitch {
                    "Tab Switch Glitch ON"
                } else {
                    "Tab Switch Glitch OFF"
                })
            }
            "trigger-tab-glitch" => {
                self.tab_glitch = true;
                self.tab_glitch_start_s = self.time_s;
                self.tab_glitch_end_s = self.time_s + 0.16;
                (Some("Tab Glitch Triggered".to_string()), true)
            }
            "cycle-weather-mode" => {
                self.weather_mode =
                    WeatherSetting::from_any(arg).unwrap_or_else(|| self.weather_mode.next());
                self.weather_last_fetch_s = -1000.0;
                (
                    Some(format!("Weather: {}", self.weather_mode.display_name())),
                    true,
                )
            }
            "cycle-weather-hemisphere" => {
                self.weather_hemisphere =
                    Hemisphere::from_any(arg).unwrap_or_else(|| self.weather_hemisphere.next());
                (
                    Some(format!(
                        "Weather Hemisphere: {}",
                        self.weather_hemisphere.display_name()
                    )),
                    true,
                )
            }
            "set-weather-location" => {
                let loc: String = arg.trim().chars().take(80).collect();
                self.weather_location = loc;
                self.weather_last_fetch_s = -1000.0;
                self.weather_geo_pending = false;
                if !self.weather_location.is_empty() && self.weather_mode == WeatherSetting::Off {
                    self.weather_mode = WeatherSetting::Location;
                }
                if self.weather_location.is_empty() {
                    s("Weather Location: Auto")
                } else {
                    (
                        Some(format!("Weather Location: {}", self.weather_location)),
                        true,
                    )
                }
            }
            "refresh-weather" => {
                self.weather_last_fetch_s = -1000.0;
                self.weather_geo_pending = false;
                if self.weather_mode != WeatherSetting::Location {
                    self.weather_mode = WeatherSetting::Location;
                }
                (Some("Refreshing Live Weather...".to_string()), true)
            }
            "toggle-idle-cipher" => {
                apply_bool(&mut self.idle_cipher, arg);
                if !self.idle_cipher {
                    self.idle_veil_active = false;
                    self.idle_veil_preview = false;
                }
                s(if self.idle_cipher {
                    "Idle Cipher Screensaver ON"
                } else {
                    "Idle Cipher Screensaver OFF"
                })
            }
            "cycle-idle-timeout" => {
                let cleaned = arg.trim().trim_end_matches('s');
                if let Ok(secs) = cleaned.parse::<u32>() {
                    self.idle_timeout_s = secs.clamp(5, 3600);
                } else {
                    self.idle_timeout_s = match self.idle_timeout_s {
                        30 => 60,
                        60 => 120,
                        120 => 300,
                        300 => 600,
                        _ => 30,
                    };
                }
                (
                    Some(format!("Idle Cipher Timeout: {}s", self.idle_timeout_s)),
                    true,
                )
            }
            "cycle-idle-speed" => {
                self.idle_speed =
                    IdleSpeed::from_any(arg).unwrap_or_else(|| self.idle_speed.next());
                (
                    Some(format!("Idle Cipher Speed: {}", self.idle_speed.display_name())),
                    true,
                )
            }
            "cycle-idle-charset" => {
                self.idle_charset =
                    IdleCharset::from_any(arg).unwrap_or_else(|| self.idle_charset.next());
                (
                    Some(format!(
                        "Idle Cipher Glyphs: {}",
                        self.idle_charset.display_name()
                    )),
                    true,
                )
            }
            "trigger-idle-cipher" => {
                self.idle_cipher = true;
                self.idle_veil_active = true;
                self.idle_veil_preview = true;
                (Some("Idle Cipher Veil Preview".to_string()), true)
            }
            "toggle-circadian" => {
                apply_bool(&mut self.circadian_tint, arg);
                s(if self.circadian_tint {
                    "Circadian Theme Tint ON"
                } else {
                    "Circadian Theme Tint OFF"
                })
            }
            "set-circadian-strength" => {
                let next = if let Ok(v) = arg.trim().parse::<f32>() {
                    let raw_pct = if v > 1.0 { v } else { v * 100.0 };
                    let pct = ((raw_pct / 5.0).round() * 5.0).clamp(5.0, 45.0);
                    pct / 100.0
                } else if self.circadian_strength < 0.16 {
                    0.25
                } else if self.circadian_strength < 0.30 {
                    0.35
                } else {
                    0.15
                };
                if (next - self.circadian_strength).abs() < 1e-4 {
                    (None, false)
                } else {
                    self.circadian_strength = next;
                    (
                        Some(format!(
                            "Circadian Strength: {:.0}%",
                            self.circadian_strength * 100.0
                        )),
                        true,
                    )
                }
            }
            "set-circadian-preview" => {
                let t = arg.trim();
                if t.is_empty() || t.eq_ignore_ascii_case("live") {
                    self.circadian_preview_hour = None;
                    (None, false)
                } else if let Ok(f) = t.parse::<f32>() {
                    let h = f.round() as i32;
                    if h < 0 {
                        self.circadian_preview_hour = None;
                        (None, false)
                    } else {
                        let clamped = (h.min(23)) as u8;
                        let was_off = !self.circadian_tint;
                        self.circadian_tint = true;
                        self.circadian_preview_hour = Some(clamped);
                        (
                            was_off.then(|| "Circadian Theme Tint ON".to_string()),
                            was_off,
                        )
                    }
                } else {
                    (None, false)
                }
            }
            "toggle-heading-sweep" => {
                apply_bool(&mut self.heading_sweep, arg);
                s(if self.heading_sweep {
                    "Kinetic Heading Sweep ON"
                } else {
                    "Kinetic Heading Sweep OFF"
                })
            }
            "toggle-paper-grain" => {
                apply_bool(&mut self.paper_grain, arg);
                s(if self.paper_grain {
                    "Analog Paper Grain ON"
                } else {
                    "Analog Paper Grain OFF"
                })
            }
            "cycle-paper-strength" => {
                self.paper_strength =
                    PaperStrength::from_any(arg).unwrap_or_else(|| self.paper_strength.next());
                (
                    Some(format!(
                        "Paper Grain Strength: {}",
                        self.paper_strength.display_name()
                    )),
                    true,
                )
            }
            "reset-defaults" => {
                let time_s = self.time_s;
                let shaders_registered = self.shaders_registered;
                let assets_registered = self.assets_registered;
                let theme = self.theme.clone();
                let last_editor = self.last_editor.clone();
                let galaxy_open = self.galaxy_open;
                *self = Self::default();
                self.time_s = time_s;
                self.shaders_registered = shaders_registered;
                self.assets_registered = assets_registered;
                self.theme = theme;
                self.last_editor = last_editor;
                self.galaxy_open = galaxy_open;
                self.invalidate_decorations_pending = true;
                self.galaxy_dirty = true;
                s("Larp visual settings reset")
            }
            _ => (None, false),
        }
    }
}
