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

    pub fn from_str(s: &str) -> Self {
        match s {
            "seasonal" => Self::Seasonal,
            "location" => Self::Location,
            "rain" => Self::Rain,
            "embers" => Self::Embers,
            "snow" => Self::Snow,
            _ => Self::Off,
        }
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

    pub fn from_str(s: &str) -> Self {
        match s {
            "south" => Self::South,
            _ => Self::North,
        }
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

    pub fn from_str(s: &str) -> Self {
        match s {
            "calm" => Self::Calm,
            "brisk" => Self::Brisk,
            _ => Self::Gentle,
        }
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

    pub fn from_str(s: &str) -> Self {
        match s {
            "cipher" => Self::Cipher,
            "hex" => Self::Hex,
            "binary" => Self::Binary,
            _ => Self::Katakana,
        }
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

    pub fn from_str(s: &str) -> Self {
        match s {
            "medium" => Self::Medium,
            "archival" => Self::Archival,
            _ => Self::Subtle,
        }
    }

    pub fn next(self) -> Self {
        match self {
            Self::Subtle => Self::Medium,
            Self::Medium => Self::Archival,
            Self::Archival => Self::Subtle,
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
    pub phosphor_trail: bool,
    pub tab_glitch: bool,
    pub tab_glitch_seq: u64,
    pub weather_mode: WeatherSetting,
    pub weather_hemisphere: Hemisphere,
    pub weather_location: String,
    pub idle_cipher: bool,
    pub idle_timeout_s: u32,
    pub idle_speed: IdleSpeed,
    pub idle_charset: IdleCharset,
    pub idle_cipher_seq: u64,
    pub circadian_tint: bool,
    pub circadian_preview_hour: Option<u8>,
    pub heading_sweep: bool,
    pub paper_grain: bool,
    pub paper_strength: PaperStrength,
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
            phosphor_trail: true,
            tab_glitch: true,
            tab_glitch_seq: 0,
            weather_mode: WeatherSetting::Off,
            weather_hemisphere: Hemisphere::North,
            weather_location: String::new(),
            idle_cipher: false,
            idle_timeout_s: 120,
            idle_speed: IdleSpeed::Gentle,
            idle_charset: IdleCharset::Katakana,
            idle_cipher_seq: 0,
            circadian_tint: true,
            circadian_preview_hour: None,
            heading_sweep: true,
            paper_grain: false,
            paper_strength: PaperStrength::Subtle,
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
                "\"color_glow\":{},\"ui_glow\":{},\"ambient_stars\":{},",
                "\"phosphor_trail\":{},\"tab_glitch\":{},",
                "\"weather_mode\":\"{}\",\"weather_hemisphere\":\"{}\",\"weather_location\":\"{}\",",
                "\"idle_cipher\":{},\"idle_timeout_s\":{},\"idle_speed\":\"{}\",\"idle_charset\":\"{}\",",
                "\"circadian_tint\":{},\"heading_sweep\":{},",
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
            self.ambient_stars,
            self.phosphor_trail,
            self.tab_glitch,
            self.weather_mode.as_str(),
            self.weather_hemisphere.as_str(),
            json_escape(&self.weather_location),
            self.idle_cipher,
            self.idle_timeout_s,
            self.idle_speed.as_str(),
            self.idle_charset.as_str(),
            self.circadian_tint,
            self.heading_sweep,
            self.paper_grain,
            self.paper_strength.as_str(),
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
        if let Some(v) = json_bool(raw, "phosphor_trail") {
            self.phosphor_trail = v;
        }
        if let Some(v) = json_bool(raw, "tab_glitch") {
            self.tab_glitch = v;
        }
        if let Some(s) = json_str(raw, "weather_mode") {
            self.weather_mode = WeatherSetting::from_str(&s);
        }
        if let Some(s) = json_str(raw, "weather_hemisphere") {
            self.weather_hemisphere = Hemisphere::from_str(&s);
        }
        if let Some(s) = json_str(raw, "weather_location") {
            self.weather_location = s.trim().chars().take(80).collect();
        }
        if let Some(v) = json_bool(raw, "idle_cipher") {
            self.idle_cipher = v;
        }
        if let Some(n) = json_u32(raw, "idle_timeout_s") {
            self.idle_timeout_s = n.clamp(5, 3600);
        }
        if let Some(s) = json_str(raw, "idle_speed") {
            self.idle_speed = IdleSpeed::from_str(&s);
        }
        if let Some(s) = json_str(raw, "idle_charset") {
            self.idle_charset = IdleCharset::from_str(&s);
        }
        if let Some(v) = json_bool(raw, "circadian_tint") {
            self.circadian_tint = v;
        }
        if let Some(v) = json_bool(raw, "heading_sweep") {
            self.heading_sweep = v;
        }
        if let Some(v) = json_bool(raw, "paper_grain") {
            self.paper_grain = v;
        }
        if let Some(s) = json_str(raw, "paper_strength") {
            self.paper_strength = PaperStrength::from_str(&s);
        }
    }

    pub fn apply_cmd(&mut self, cmd: &str, arg: &str) -> Option<String> {
        let s = |m: &str| Some(m.to_string());
        match cmd {
            "toggle-galaxy-solar" => {
                self.galaxy_solar = !self.galaxy_solar;
                s(if self.galaxy_solar {
                    "Galaxy: Solar Systems ON"
                } else {
                    "Galaxy: Solar Systems OFF"
                })
            }
            "toggle-galaxy-labels" => {
                self.galaxy_labels = !self.galaxy_labels;
                s(if self.galaxy_labels {
                    "Galaxy: Labels ON"
                } else {
                    "Galaxy: Labels OFF"
                })
            }
            "toggle-galaxy-pause" => {
                self.galaxy_paused = !self.galaxy_paused;
                s(if self.galaxy_paused {
                    "Galaxy: Orbit Paused"
                } else {
                    "Galaxy: Orbit Resumed"
                })
            }
            "toggle-typewriter" => {
                self.typewriter = !self.typewriter;
                s(if self.typewriter {
                    "Typewriter Focus Mode ON"
                } else {
                    "Typewriter Focus Mode OFF"
                })
            }
            "toggle-typewriter-font" => {
                self.typewriter_font = !self.typewriter_font;
                s(if self.typewriter_font {
                    "Typewriter Courier Prime Font ON"
                } else {
                    "Typewriter Courier Prime Font OFF"
                })
            }
            "toggle-typewriter-ligatures" => {
                self.typewriter_ligatures = !self.typewriter_ligatures;
                s(if self.typewriter_ligatures {
                    "Typewriter Ligatures ON"
                } else {
                    "Typewriter Ligatures OFF"
                })
            }
            "toggle-typewriter-sparkles" => {
                self.typewriter_sparkles = !self.typewriter_sparkles;
                s(if self.typewriter_sparkles {
                    "Typewriter Sparkles ON"
                } else {
                    "Typewriter Sparkles OFF"
                })
            }
            "trigger-crt-boot" => {
                self.crt_boot_seq += 1;
                s("CRT Boot Animation Triggered")
            }
            "toggle-crt-auto-boot" => {
                self.crt_auto_boot = !self.crt_auto_boot;
                s(if self.crt_auto_boot {
                    "CRT Startup Boot ON"
                } else {
                    "CRT Startup Boot OFF"
                })
            }
            "toggle-crt-screen" => {
                self.crt_screen = !self.crt_screen;
                s(if self.crt_screen {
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
                s(if self.crt_flicker {
                    "CRT Flicker ON"
                } else {
                    "CRT Flicker OFF"
                })
            }
            "toggle-codeblocks" => {
                self.codeblocks = !self.codeblocks;
                s(if self.codeblocks {
                    "Cyber Code Blocks ON"
                } else {
                    "Cyber Code Blocks OFF"
                })
            }
            "cycle-codeblock-style" => {
                self.codeblock_style = self.codeblock_style.next();
                match self.codeblock_style {
                    CodeStyle::Holo => s("Code Block Style: Holo"),
                    CodeStyle::Ember => s("Code Block Style: Ember"),
                    CodeStyle::Cyberpunk => s("Code Block Style: Cyberpunk"),
                    CodeStyle::Theme => s("Code Block Style: Theme"),
                }
            }
            "toggle-codeblock-flicker" => {
                self.codeblock_flicker = !self.codeblock_flicker;
                s(if self.codeblock_flicker {
                    "Code Block Flicker ON"
                } else {
                    "Code Block Flicker OFF"
                })
            }
            "toggle-codeblock-scan" => {
                self.codeblock_scan = !self.codeblock_scan;
                s(if self.codeblock_scan {
                    "Code Block Hover Scan ON"
                } else {
                    "Code Block Hover Scan OFF"
                })
            }
            "toggle-color-glow" => {
                self.color_glow = !self.color_glow;
                s(if self.color_glow {
                    "Syntax Color Glow ON"
                } else {
                    "Syntax Color Glow OFF"
                })
            }
            "toggle-ui-glow" => {
                self.ui_glow = !self.ui_glow;
                s(if self.ui_glow {
                    "Focused UI Glow ON"
                } else {
                    "Focused UI Glow OFF"
                })
            }
            "toggle-ambient-stars" => {
                self.ambient_stars = !self.ambient_stars;
                s(if self.ambient_stars {
                    "Background Stars ON"
                } else {
                    "Background Stars OFF"
                })
            }
            "toggle-phosphor-trail" => {
                self.phosphor_trail = !self.phosphor_trail;
                s(if self.phosphor_trail {
                    "Typing Phosphor Trail ON"
                } else {
                    "Typing Phosphor Trail OFF"
                })
            }
            "toggle-tab-glitch" => {
                self.tab_glitch = !self.tab_glitch;
                s(if self.tab_glitch {
                    "Tab Switch Glitch ON"
                } else {
                    "Tab Switch Glitch OFF"
                })
            }
            "trigger-tab-glitch" => {
                self.tab_glitch = true;
                self.tab_glitch_seq += 1;
                s("Tab Glitch Triggered")
            }
            "cycle-weather-mode" => {
                self.weather_mode = self.weather_mode.next();
                Some(format!("Weather: {}", self.weather_mode.display_name()))
            }
            "cycle-weather-hemisphere" => {
                self.weather_hemisphere = self.weather_hemisphere.next();
                Some(format!(
                    "Weather Hemisphere: {}",
                    self.weather_hemisphere.display_name()
                ))
            }
            "set-weather-location" => {
                let loc: String = arg.trim().chars().take(80).collect();
                self.weather_location = loc;
                if !self.weather_location.is_empty() && self.weather_mode == WeatherSetting::Off {
                    self.weather_mode = WeatherSetting::Location;
                }
                if self.weather_location.is_empty() {
                    s("Weather Location: Auto")
                } else {
                    Some(format!("Weather Location: {}", self.weather_location))
                }
            }
            "toggle-idle-cipher" => {
                self.idle_cipher = !self.idle_cipher;
                s(if self.idle_cipher {
                    "Idle Cipher Screensaver ON"
                } else {
                    "Idle Cipher Screensaver OFF"
                })
            }
            "cycle-idle-timeout" => {
                self.idle_timeout_s = match self.idle_timeout_s {
                    30 => 60,
                    60 => 120,
                    120 => 300,
                    300 => 600,
                    _ => 30,
                };
                Some(format!("Idle Cipher Timeout: {}s", self.idle_timeout_s))
            }
            "cycle-idle-speed" => {
                self.idle_speed = self.idle_speed.next();
                Some(format!(
                    "Idle Cipher Speed: {}",
                    self.idle_speed.display_name()
                ))
            }
            "cycle-idle-charset" => {
                self.idle_charset = self.idle_charset.next();
                Some(format!(
                    "Idle Cipher Glyphs: {}",
                    self.idle_charset.display_name()
                ))
            }
            "trigger-idle-cipher" => {
                self.idle_cipher = true;
                self.idle_cipher_seq += 1;
                s("Idle Cipher Veil Preview")
            }
            "toggle-circadian" => {
                self.circadian_tint = !self.circadian_tint;
                s(if self.circadian_tint {
                    "Circadian Theme Tint ON"
                } else {
                    "Circadian Theme Tint OFF"
                })
            }
            "set-circadian-preview" => {
                let t = arg.trim();
                if t.is_empty() || t.eq_ignore_ascii_case("live") {
                    self.circadian_preview_hour = None;
                    None
                } else if let Ok(h) = t.parse::<u8>()
                    && h < 24
                {
                    let was_off = !self.circadian_tint;
                    self.circadian_tint = true;
                    self.circadian_preview_hour = Some(h);
                    was_off.then(|| "Circadian Theme Tint ON".to_string())
                } else {
                    None
                }
            }
            "toggle-heading-sweep" => {
                self.heading_sweep = !self.heading_sweep;
                s(if self.heading_sweep {
                    "Kinetic Heading Sweep ON"
                } else {
                    "Kinetic Heading Sweep OFF"
                })
            }
            "toggle-paper-grain" => {
                self.paper_grain = !self.paper_grain;
                s(if self.paper_grain {
                    "Analog Paper Grain ON"
                } else {
                    "Analog Paper Grain OFF"
                })
            }
            "cycle-paper-strength" => {
                self.paper_strength = self.paper_strength.next();
                Some(format!(
                    "Paper Grain Strength: {}",
                    self.paper_strength.display_name()
                ))
            }
            "reset-defaults" => {
                let boot_seq = self.crt_boot_seq;
                let glitch_seq = self.tab_glitch_seq;
                let cipher_seq = self.idle_cipher_seq;
                *self = Self::default();
                self.crt_boot_seq = boot_seq;
                self.tab_glitch_seq = glitch_seq;
                self.idle_cipher_seq = cipher_seq;
                s("Larp visual settings reset")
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
        let weather_on = self.weather_mode != WeatherSetting::Off;
        let (paper_int, paper_vig) = self.paper_strength.metrics();
        let override_hr = self
            .circadian_preview_hour
            .map_or_else(|| "null".to_string(), |h| format!("{h}.0"));
        format!(
            concat!(
                "\"effects\":{{",
                "\"focus_spotlight\":{{\"enabled\":{},\"column_width\":680.0,\"hide_chrome\":true,\"center_height\":0.5,\"font\":{},\"ligatures\":{},\"sparkles\":{},\"exit_cmd\":\"toggle-typewriter\"}},",
                "\"crt_boot\":{{\"trigger_seq\":{},\"duration_ms\":1300,\"tint\":null}},",
                "\"crt_screen\":{{\"enabled\":{},\"scanlines\":0.34,\"vignette\":0.30,\"curvature\":0.22,\"flicker\":{},\"chromatic\":0.22,\"tint\":null}},",
                "\"code_blocks\":{{\"enabled\":{},\"style\":\"{}\",\"flicker\":{},\"hover_scan\":{},\"border_glow\":true,\"lang_badge\":true,\"copy_button\":true}},",
                "\"color_glow\":{{\"enabled\":{},\"intensity\":0.85,\"include_ui\":{}}},",
                "\"ambient_stars\":{{\"enabled\":{},\"density\":1.0,\"intensity\":1.0}},",
                "\"phosphor_trail\":{{\"enabled\":{},\"duration_ms\":800,\"intensity\":0.85,\"tint\":null}},",
                "\"tab_glitch\":{{\"enabled\":{},\"duration_ms\":160,\"intensity\":0.85,\"trigger_seq\":{},\"tint\":null}},",
                "\"weather\":{{\"enabled\":{},\"mode\":\"{}\",\"intensity\":0.85,\"scroll_boost\":1.0,\"hemisphere\":\"{}\",\"location\":\"{}\"}},",
                "\"idle_cipher\":{{\"enabled\":{},\"idle_timeout_s\":{},\"speed\":{:.2},\"opacity\":0.82,\"trigger_seq\":{},\"tint\":null,\"charset\":\"{}\"}},",
                "\"circadian_tint\":{{\"enabled\":{},\"intensity\":0.75,\"override_hour\":{}}},",
                "\"heading_sweep\":{{\"enabled\":{},\"duration_ms\":450,\"intensity\":0.90,\"tint\":null}},",
                "\"paper_grain\":{{\"enabled\":{},\"intensity\":{:.2},\"vignette\":{:.2}}}",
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
            self.phosphor_trail,
            self.tab_glitch,
            self.tab_glitch_seq,
            weather_on,
            self.weather_mode.as_str(),
            self.weather_hemisphere.as_str(),
            json_escape(&self.weather_location),
            self.idle_cipher,
            self.idle_timeout_s,
            self.idle_speed.speed_f32(),
            self.idle_cipher_seq,
            self.idle_charset.as_str(),
            self.circadian_tint,
            override_hr,
            self.heading_sweep,
            self.paper_grain,
            paper_int,
            paper_vig,
        )
    }

    pub fn settings_json(&self) -> String {
        enum Kind<'a> {
            Check(bool),
            Value(String),
            Button(&'a str),
            CityPicker(&'a str),
            CircadianPreview(String),
        }
        let timeout_label = format!("{}s", self.idle_timeout_s);
        let circ_val = self
            .circadian_preview_hour
            .map_or_else(|| "live".to_string(), |h| h.to_string());
        let entries: Vec<(&str, &str, &str, Kind<'_>)> = vec![
            ("Typewriter", "Typewriter Focus Mode", "toggle-typewriter", Kind::Check(self.typewriter)),
            ("Typewriter", "Courier Prime Font", "toggle-typewriter-font", Kind::Check(self.typewriter_font)),
            ("Typewriter", "Typewriter Ligatures", "toggle-typewriter-ligatures", Kind::Check(self.typewriter_ligatures)),
            ("Typewriter", "Dust Sparkles", "toggle-typewriter-sparkles", Kind::Check(self.typewriter_sparkles)),
            ("Kinetic", "Typing Phosphor Trail", "toggle-phosphor-trail", Kind::Check(self.phosphor_trail)),
            ("Kinetic", "Tab Switch Glitch", "toggle-tab-glitch", Kind::Check(self.tab_glitch)),
            ("Kinetic", "Replay Tab Glitch", "trigger-tab-glitch", Kind::Button("Replay")),
            ("Kinetic", "Heading Jump Sweep", "toggle-heading-sweep", Kind::Check(self.heading_sweep)),
            ("Atmosphere", "Ambient Stars", "toggle-ambient-stars", Kind::Check(self.ambient_stars)),
            ("Atmosphere", "Circadian Theme Tint", "toggle-circadian", Kind::Check(self.circadian_tint)),
            ("Atmosphere", "Circadian Preview", "set-circadian-preview", Kind::CircadianPreview(circ_val)),
            ("Atmosphere", "Analog Paper Grain", "toggle-paper-grain", Kind::Check(self.paper_grain)),
            ("Atmosphere", "Paper Grain Strength", "cycle-paper-strength", Kind::Value(self.paper_strength.display_name().to_string())),
            ("Weather", "Mode", "cycle-weather-mode", Kind::Value(self.weather_mode.display_name().to_string())),
            ("Weather", "Season Hemisphere", "cycle-weather-hemisphere", Kind::Value(self.weather_hemisphere.display_name().to_string())),
            ("Weather", "Location", "set-weather-location", Kind::CityPicker(&self.weather_location)),
            ("Screensaver", "Idle Cipher Veil", "toggle-idle-cipher", Kind::Check(self.idle_cipher)),
            ("Screensaver", "Glyph Style", "cycle-idle-charset", Kind::Value(self.idle_charset.display_name().to_string())),
            ("Screensaver", "Idle Timeout", "cycle-idle-timeout", Kind::Value(timeout_label)),
            ("Screensaver", "Glyph Speed", "cycle-idle-speed", Kind::Value(self.idle_speed.display_name().to_string())),
            ("Screensaver", "Preview Veil", "trigger-idle-cipher", Kind::Button("Preview")),
            ("Code Blocks", "Stylized Code Blocks", "toggle-codeblocks", Kind::Check(self.codeblocks)),
            ("Code Blocks", "Style", "cycle-codeblock-style", Kind::Value(self.codeblock_style.display_name().to_string())),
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
                Kind::CityPicker(t) => {
                    format!("\"widget\":\"city_picker\",\"text\":\"{}\"", json_escape(t))
                }
                Kind::CircadianPreview(v) => {
                    format!("\"widget\":\"circadian_preview\",\"value\":\"{}\"", json_escape(v))
                }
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
    let mut toast: Option<String> = None;
    let mut pane_kind: Option<String> = None;

    match ev_type.as_str() {
        "start" => {
            if startup && state.crt_auto_boot {
                state.crt_boot_seq = state.crt_boot_seq.max(1);
            }
        }
        "command" => {
            if let Some(cmd) = json_str(ev, "cmd") {
                let arg = json_str(ev, "arg").unwrap_or_default();
                toast = state.apply_cmd(&cmd, &arg);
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
        fields.push(format!("\"toast\":\"{}\"", json_escape(&t)));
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

pub fn json_u32(json: &str, key: &str) -> Option<u32> {
    let val = find_key_value(json, key)?;
    let end = val
        .bytes()
        .take_while(|b| b.is_ascii_digit())
        .count();
    if end == 0 {
        return None;
    }
    val[..end].parse().ok()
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
        st.heading_sweep = false;
        st.paper_grain = true;
        st.paper_strength = PaperStrength::Archival;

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
        assert!(start_reply.contains("\"phosphor_trail\":{\"enabled\":true"));
        assert!(start_reply.contains("\"tab_glitch\":{\"enabled\":true"));
        assert!(start_reply.contains("\"circadian_tint\":{\"enabled\":true"));
        assert!(start_reply.contains("\"heading_sweep\":{\"enabled\":true"));
        assert!(start_reply.contains("\"weather\":{\"enabled\":false"));
        assert!(start_reply.contains("\"idle_cipher\":{\"enabled\":false"));
        assert!(start_reply.contains("\"paper_grain\":{\"enabled\":false"));
        assert!(start_reply.contains("\"settings\":["));
        assert!(!start_reply.contains("\"panel\":"));

        let (stars_reply, stars_dirty) = handle_event(
            &mut st,
            r#"{"type":"command","cmd":"toggle-ambient-stars","arg":""}"#,
            false,
        );
        assert!(stars_dirty);
        assert!(stars_reply.contains("\"ambient_stars\":{\"enabled\":false"));

        let (loc_reply, loc_dirty) = handle_event(
            &mut st,
            r#"{"type":"command","cmd":"set-weather-location","arg":"Tokyo"}"#,
            false,
        );
        assert!(loc_dirty);
        assert_eq!(st.weather_mode, WeatherSetting::Location);
        assert_eq!(st.weather_location, "Tokyo");
        assert!(loc_reply.contains("\"weather\":{\"enabled\":true,\"mode\":\"location\""));
        assert!(loc_reply.contains("\"location\":\"Tokyo\""));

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

        let (circ_reply, _) = handle_event(
            &mut st,
            r#"{"type":"command","cmd":"set-circadian-preview","arg":"18"}"#,
            false,
        );
        assert!(circ_reply.contains("\"override_hour\":18.0"));
        let (char_reply, char_dirty) = handle_event(
            &mut st,
            r#"{"type":"command","cmd":"cycle-idle-charset","arg":""}"#,
            false,
        );
        assert!(char_dirty);
        assert!(char_reply.contains("\"charset\":\"cipher\""));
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
