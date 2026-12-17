use crate::json;

#[derive(Default)]
pub struct ReplyBuilder {
    pub toast: Option<String>,
    pub settings: Option<String>,
    pub shaders: Vec<String>,
    pub draw_layers: Vec<String>,
    pub theme_overrides: Option<String>,
    pub editor_style: Option<String>,
    pub register_fonts: Vec<String>,
    pub register_textures: Vec<String>,
    pub decorations: Vec<String>,
    pub invalidate_decorations: bool,
    pub huds: Vec<String>,
    pub pane: Option<String>,
    pub open: Option<String>,
    pub http_requests: Vec<String>,
    pub set_tick_hz: Option<u32>,
    pub idle_threshold_ms: Option<u64>,
}

impl ReplyBuilder {
    pub fn build(self) -> String {
        let mut fields: Vec<String> = Vec::new();
        if let Some(t) = self.toast {
            fields.push(format!("\"toast\":{}", json::quote(&t)));
        }
        if let Some(s) = self.settings {
            fields.push(format!("\"settings\":{s}"));
        }
        if !self.shaders.is_empty() {
            fields.push(format!("\"shaders\":[{}]", self.shaders.join(",")));
        }
        if !self.draw_layers.is_empty() {
            fields.push(format!("\"draw_layers\":[{}]", self.draw_layers.join(",")));
        }
        if let Some(to) = self.theme_overrides {
            fields.push(format!("\"theme_overrides\":{to}"));
        }
        if let Some(es) = self.editor_style {
            fields.push(format!("\"editor_style\":{es}"));
        }
        if !self.register_fonts.is_empty() {
            fields.push(format!("\"register_fonts\":[{}]", self.register_fonts.join(",")));
        }
        if !self.register_textures.is_empty() {
            fields.push(format!(
                "\"register_textures\":[{}]",
                self.register_textures.join(",")
            ));
        }
        if !self.decorations.is_empty() {
            fields.push(format!("\"decorations\":[{}]", self.decorations.join(",")));
        }
        if self.invalidate_decorations {
            fields.push("\"invalidate_decorations\":true".to_string());
        }
        if !self.huds.is_empty() {
            fields.push(format!("\"huds\":[{}]", self.huds.join(",")));
        }
        if let Some(p) = self.pane {
            fields.push(format!("\"pane\":{p}"));
        }
        if let Some(o) = self.open {
            fields.push(format!("\"open\":{o}"));
        }
        if !self.http_requests.is_empty() {
            fields.push(format!(
                "\"http_requests\":[{}]",
                self.http_requests.join(",")
            ));
        }
        if let Some(hz) = self.set_tick_hz {
            fields.push(format!("\"set_tick_hz\":{hz}"));
        }
        if let Some(ms) = self.idle_threshold_ms {
            fields.push(format!("\"idle_threshold_ms\":{ms}"));
        }
        format!("{{{}}}", fields.join(","))
    }
}
