use crate::json;
use crate::state::{CodeStyle, LarpState};

struct CodePalette {
    rim: String,
    bracket: String,
    badge_bg: String,
    badge_fg: String,
    scan: String,
}

fn with_alpha(hex: &str, alpha: u8) -> String {
    let stripped = hex.trim().strip_prefix('#').unwrap_or("9d4edd");
    let rgb = if stripped.len() >= 6 {
        &stripped[..6]
    } else {
        "9d4edd"
    };
    format!("#{rgb}{alpha:02x}")
}

fn palette_for(st: &LarpState, hovered: bool, flicker_mul: f32) -> CodePalette {
    let a = |base: u8| -> u8 {
        let boosted = if hovered {
            f32::from(base) * 1.25
        } else {
            f32::from(base)
        };
        (boosted * flicker_mul).clamp(16.0, 255.0) as u8
    };
    match st.codeblock_style {
        CodeStyle::Theme => CodePalette {
            rim: with_alpha(&st.theme.focus, a(115)),
            bracket: with_alpha(&st.theme.heading, a(215)),
            badge_bg: with_alpha(&st.theme.code_bg, 225),
            badge_fg: with_alpha(&st.theme.heading, 240),
            scan: with_alpha(&st.theme.link, a(95)),
        },
        CodeStyle::Holo => CodePalette {
            rim: with_alpha("#4df0ff", a(120)),
            bracket: with_alpha("#9d4edd", a(225)),
            badge_bg: with_alpha("#121a2d", 230),
            badge_fg: with_alpha("#4df0ff", 245),
            scan: with_alpha("#4df0ff", a(105)),
        },
        CodeStyle::Ember => CodePalette {
            rim: with_alpha("#ff5e7e", a(120)),
            bracket: with_alpha("#ffb84d", a(225)),
            badge_bg: with_alpha("#241219", 230),
            badge_fg: with_alpha("#ffb84d", 245),
            scan: with_alpha("#ffb84d", a(105)),
        },
        CodeStyle::Cyberpunk => CodePalette {
            rim: with_alpha("#ff2a85", a(130)),
            bracket: with_alpha("#00f5d4", a(230)),
            badge_bg: with_alpha("#180c24", 235),
            badge_fg: with_alpha("#00f5d4", 245),
            scan: with_alpha("#ff2a85", a(115)),
        },
    }
}

pub fn build_codeblocks_layer(st: &LarpState) -> String {
    let Some(ed) = st.last_editor.editor_rect else {
        return r#"{"id":"larp_codeblocks","target":"editor_overlay","z":3,"space":"px","clear":true,"cmds":[]}"#.to_string();
    };
    if !st.codeblocks || st.last_editor.visible_code_blocks.is_empty() {
        return r#"{"id":"larp_codeblocks","target":"editor_overlay","z":3,"space":"px","clear":true,"cmds":[]}"#.to_string();
    }

    let flicker_mul = if st.codeblock_flicker {
        0.82 + 0.18 * (st.time_s * 19.0).sin().abs() as f32
    } else {
        1.0
    };

    let mut cmds: Vec<String> = Vec::new();
    for block in &st.last_editor.visible_code_blocks {
        let x = block.rect[0] - ed[0];
        let y = block.rect[1] - ed[1];
        let w = block.rect[2].max(16.0);
        let h = block.rect[3].max(16.0);
        let pal = palette_for(st, block.hovered, flicker_mul);

        // Outer neon rim
        cmds.push(format!(
            r#"{{"op":"rect","x":{x:.1},"y":{y:.1},"w":{w:.1},"h":{h:.1},"stroke":{},"stroke_w":{:.1},"rounding":5.0}}"#,
            json::quote(&pal.rim),
            if block.hovered { 1.5 } else { 1.0 }
        ));

        // 4 corner targeting brackets
        let arm = (w.min(h) * 0.22).clamp(7.0, 14.0);
        let corners = [
            [[x, y + arm], [x, y], [x + arm, y]],
            [[x + w - arm, y], [x + w, y], [x + w, y + arm]],
            [[x, y + h - arm], [x, y + h], [x + arm, y + h]],
            [[x + w - arm, y + h], [x + w, y + h], [x + w, y + h - arm]],
        ];
        for pts in corners {
            cmds.push(format!(
                r#"{{"op":"polyline","pts":[[{:.1},{:.1}],[{:.1},{:.1}],[{:.1},{:.1}]],"color":{},"width":1.8,"closed":false}}"#,
                pts[0][0], pts[0][1], pts[1][0], pts[1][1], pts[2][0], pts[2][1],
                json::quote(&pal.bracket)
            ));
        }

        // Language pill badge in top-right
        if !block.lang.is_empty() {
            let label = block.lang.to_ascii_uppercase();
            let bw = (label.chars().count() as f32 * 6.8 + 12.0).min(w * 0.5);
            let bx = x + w - bw - 8.0;
            let by = y + 4.0;
            cmds.push(format!(
                r#"{{"op":"rect","x":{bx:.1},"y":{by:.1},"w":{bw:.1},"h":16.0,"fill":{},"stroke":{},"stroke_w":1.0,"rounding":4.0}}"#,
                json::quote(&pal.badge_bg),
                json::quote(&pal.bracket)
            ));
            cmds.push(format!(
                r#"{{"op":"text","x":{:.1},"y":{:.1},"text":{},"size":10.5,"color":{},"font":"monospace","align":"center"}}"#,
                bx + bw * 0.5,
                by + 8.0,
                json::quote(&label),
                json::quote(&pal.badge_fg)
            ));
        }

        // Animated hover scan sweep
        if block.hovered && st.codeblock_scan {
            let phase = (st.time_s * 0.85).fract() as f32;
            let sy = y + 2.0 + phase * (h - 6.0).max(1.0);
            cmds.push(format!(
                r#"{{"op":"rect","x":{:.1},"y":{sy:.1},"w":{:.1},"h":3.0,"fill":{},"rounding":1.5}}"#,
                x + 2.0,
                (w - 4.0).max(4.0),
                json::quote(&pal.scan)
            ));
        }
    }

    format!(
        r#"{{"id":"larp_codeblocks","target":"editor_overlay","z":3,"space":"px","clear":true,"cmds":[{}]}}"#,
        cmds.join(",")
    )
}

pub fn update_heading_jump(st: &mut LarpState) {
    if !st.heading_sweep {
        st.last_heading_line = None;
        st.heading_sweep_rect = None;
        return;
    }
    let Some(caret) = st.last_editor.caret_rect else {
        return;
    };
    let cy = caret[1] + caret[3] * 0.5;
    let current = st
        .last_editor
        .visible_headings
        .iter()
        .find(|h| cy >= h.rect[1] - 2.0 && cy <= h.rect[1] + h.rect[3] + 2.0);

    match current {
        Some(h) if st.last_heading_line != Some(h.line) => {
            st.last_heading_line = Some(h.line);
            st.heading_sweep_rect = Some(h.rect);
            st.heading_sweep_start_s = st.time_s;
            st.heading_sweep_end_s = st.time_s + 0.45;
        }
        None => {
            st.last_heading_line = None;
        }
        _ => {}
    }
}

pub fn build_heading_sweep_layer(st: &LarpState) -> Option<String> {
    let ed = st.last_editor.editor_rect?;
    if !st.heading_sweep || st.heading_sweep_end_s <= st.time_s {
        return Some(
            r#"{"id":"larp_heading_sweep","target":"editor_overlay","z":7,"space":"px","clear":true,"cmds":[]}"#.to_string(),
        );
    }
    let rect = st.heading_sweep_rect?;
    let dur = (st.heading_sweep_end_s - st.heading_sweep_start_s).max(0.01);
    let t = ((st.time_s - st.heading_sweep_start_s) / dur).clamp(0.0, 1.0) as f32;
    let ease = 1.0 - (1.0 - t) * (1.0 - t);
    let fade = if t > 0.70 {
        (1.0 - (t - 0.70) / 0.30).clamp(0.0, 1.0)
    } else {
        1.0
    };

    let x0 = rect[0] - ed[0];
    let y_line = rect[1] - ed[1] + rect[3] - 2.0;
    let span_w = (rect[2] * 0.85).max(32.0);
    let x1 = x0 + span_w * ease;

    let gold = with_alpha(&st.theme.heading, (220.0 * fade) as u8);
    let glow = with_alpha(
        st.theme.glow_color.as_deref().unwrap_or(&st.theme.focus),
        (140.0 * fade) as u8,
    );

    let cmds = format!(
        concat!(
            "{{\"op\":\"line\",\"x1\":{x0:.1},\"y1\":{y_line:.1},\"x2\":{x1:.1},\"y2\":{y_line:.1},\"color\":{glow},\"width\":4.5}},",
            "{{\"op\":\"line\",\"x1\":{x0:.1},\"y1\":{y_line:.1},\"x2\":{x1:.1},\"y2\":{y_line:.1},\"color\":{gold},\"width\":1.8}},",
            "{{\"op\":\"circle\",\"cx\":{x1:.1},\"cy\":{y_line:.1},\"r\":3.2,\"fill\":{gold}}}"
        ),
        x0 = x0,
        y_line = y_line,
        x1 = x1,
        glow = json::quote(&glow),
        gold = json::quote(&gold),
    );

    Some(format!(
        r#"{{"id":"larp_heading_sweep","target":"editor_overlay","z":7,"space":"px","clear":true,"cmds":[{cmds}]}}"#
    ))
}
