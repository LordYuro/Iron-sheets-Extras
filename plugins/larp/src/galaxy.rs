use crate::host;
use crate::json;
use crate::shaders;
use crate::state::LarpState;

pub const GAL_BG_FRAG: &str = r#"
in vec2 v_uv;
uniform vec2 u_resolution;
uniform float u_time;
uniform float u_dark;
uniform vec4 u_theme_accent;
uniform vec4 u_theme_heading;
uniform float u_yaw;
uniform float u_pitch;
uniform float u_zoom;
out vec4 fragColor;

float hash12(vec2 p) {
    vec3 p3 = fract(vec3(p.xyx) * 0.1031);
    p3 += dot(p3, p3.yzx + 33.33);
    return fract((p3.x + p3.y) * p3.z);
}

float noise2(vec2 p) {
    vec2 i = floor(p);
    vec2 f = fract(p);
    vec2 u = f * f * (3.0 - 2.0 * f);
    float a = hash12(i);
    float b = hash12(i + vec2(1.0, 0.0));
    float c = hash12(i + vec2(0.0, 1.0));
    float d = hash12(i + vec2(1.0, 1.0));
    return mix(mix(a, b, u.x), mix(c, d, u.x), u.y);
}

float fbm(vec2 p) {
    float v = 0.0;
    float a = 0.5;
    for (int i = 0; i < 4; i++) {
        v += a * noise2(p);
        p *= 2.05;
        a *= 0.5;
    }
    return v;
}

void main() {
    float aspect = u_resolution.x / max(u_resolution.y, 1.0);
    vec2 p = (v_uv - 0.5) * vec2(aspect, 1.0);
    float r = length(p);
    float ang = atan(p.y, p.x);

    // Deep cosmos backdrop
    vec3 bg = (u_dark > 0.5) ? vec3(0.022, 0.014, 0.042) : vec3(0.055, 0.038, 0.095);

    // Spiral galactic dust nebula
    float spiral = ang + r * 4.2 - u_yaw * 0.35 - u_time * 0.04;
    float dust = fbm(vec2(cos(spiral), sin(spiral)) * 1.8 + p * 2.6 * clamp(u_zoom * 0.6, 0.5, 1.8));
    float disk_falloff = 1.0 - smoothstep(0.08, 0.85, r);
    vec3 nebula_col = mix(u_theme_accent.rgb * 0.55, u_theme_heading.rgb * 0.45, dust);
    bg += nebula_col * dust * disk_falloff * 0.42;

    // Central relativistic black hole & accretion halo
    float bh_r = 0.048 * clamp(u_zoom * 0.75, 0.5, 1.6);
    float tilt = 0.35 + 0.45 * abs(sin(u_pitch));
    vec2 dp = vec2(p.x, p.y / max(tilt, 0.25));
    float dr = length(dp);
    float ring = (1.0 - smoothstep(0.0, bh_r * 0.9, abs(dr - bh_r * 1.65)));
    float doppler = 0.72 + 0.28 * cos(ang + 0.6);
    vec3 acc_col = mix(u_theme_accent.rgb, vec3(1.0, 0.84, 0.42), doppler);
    bg += acc_col * ring * 0.85;

    float fresnel = (1.0 - smoothstep(bh_r * 0.85, bh_r * 1.35, r)) * smoothstep(bh_r * 0.55, bh_r * 0.95, r);
    bg += mix(u_theme_heading.rgb, vec3(1.0), 0.35) * fresnel * 0.65;

    // Event horizon void
    float horizon = smoothstep(bh_r * 0.82, bh_r * 1.02, r);
    bg *= horizon;

    // Fine background stars
    vec2 sg = floor(v_uv * vec2(180.0 * aspect, 180.0));
    float sr = hash12(sg);
    if (sr > 0.994) {
        float tw = 0.55 + 0.45 * sin(u_time * 2.1 + sr * 90.0);
        bg += vec3(0.95, 0.92, 1.0) * tw * 0.55 * horizon;
    }

    fragColor = vec4(bg, 1.0);
}
"#;

pub const GAL_EDGES_VERT: &str = r#"
layout(location = 0) in vec3 a_pos;
layout(location = 1) in vec4 a_col;
uniform vec2 u_resolution;
uniform float u_yaw;
uniform float u_pitch;
uniform float u_zoom;
uniform float u_orbit_t;
out vec4 v_col;

void main() {
    float yaw = u_yaw + u_orbit_t;
    float cy = cos(yaw), sy = sin(yaw);
    vec3 p1 = vec3(cy * a_pos.x - sy * a_pos.z, a_pos.y, sy * a_pos.x + cy * a_pos.z);

    float cp = cos(u_pitch), sp = sin(u_pitch);
    vec3 p2 = vec3(p1.x, cp * p1.y - sp * p1.z, sp * p1.y + cp * p1.z);

    float cam_z = max(p2.z + 3.2 / max(u_zoom, 0.25), 0.25);
    float aspect = u_resolution.x / max(u_resolution.y, 1.0);
    vec2 ndc = vec2((p2.x / cam_z) / aspect * 1.45, (p2.y / cam_z) * 1.45);
    gl_Position = vec4(ndc, 0.0, 1.0);
    v_col = a_col;
}
"#;

pub const GAL_EDGES_FRAG: &str = r#"
in vec4 v_col;
out vec4 fragColor;
void main() {
    fragColor = v_col;
}
"#;

pub const GAL_STARS_VERT: &str = r#"
layout(location = 0) in vec2 a_quad;
layout(location = 1) in vec4 a_star;
layout(location = 2) in vec4 a_col;
layout(location = 3) in vec2 a_meta;
uniform vec2 u_resolution;
uniform float u_yaw;
uniform float u_pitch;
uniform float u_zoom;
uniform float u_orbit_t;
out vec2 v_q;
out vec4 v_col;

void main() {
    vec3 pos = a_star.xyz;
    float orbit_r = a_meta.y;
    if (orbit_r > 0.0001) {
        float ang = a_meta.x + u_orbit_t * 2.4;
        pos += vec3(cos(ang) * orbit_r, sin(ang * 0.7) * orbit_r * 0.22, sin(ang) * orbit_r);
    }

    float yaw = u_yaw + u_orbit_t;
    float cy = cos(yaw), sy = sin(yaw);
    vec3 p1 = vec3(cy * pos.x - sy * pos.z, pos.y, sy * pos.x + cy * pos.z);

    float cp = cos(u_pitch), sp = sin(u_pitch);
    vec3 p2 = vec3(p1.x, cp * p1.y - sp * p1.z, sp * p1.y + cp * p1.z);

    float cam_z = max(p2.z + 3.2 / max(u_zoom, 0.25), 0.25);
    float aspect = u_resolution.x / max(u_resolution.y, 1.0);
    vec2 center = vec2((p2.x / cam_z) / aspect * 1.45, (p2.y / cam_z) * 1.45);
    float sz = (a_star.w / cam_z) * 1.6;
    gl_Position = vec4(center + a_quad * vec2(sz / aspect, sz), 0.0, 1.0);
    v_q = a_quad;
    v_col = a_col;
}
"#;

pub const GAL_STARS_FRAG: &str = r#"
in vec2 v_q;
in vec4 v_col;
out vec4 fragColor;

void main() {
    float d = length(v_q);
    float core = 1.0 - smoothstep(0.0, 0.34, d);
    float halo = pow(max(1.0 - clamp(d, 0.0, 1.0), 1e-5), 2.2);
    float flare = max(core, halo * 0.65);
    vec3 rgb = mix(v_col.rgb, vec3(1.0, 0.98, 0.92), core * 0.65);
    fragColor = vec4(rgb, flare * v_col.a);
}
"#;

#[derive(Debug, Clone, PartialEq)]
pub struct StarNode {
    pub path: String,
    pub title: String,
    pub tags: Vec<String>,
    pub headings: Vec<String>,
    pub pos: [f32; 3],
    pub size: f32,
    pub color: [f32; 4],
    pub matches_filter: bool,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct GalaxyScene {
    pub stars: Vec<StarNode>,
    pub edges: Vec<[usize; 2]>,
    pub planet_count: usize,
    pub edge_vert_count: u32,
    pub instance_count: u32,
}

fn fnv1a_hash(s: &str) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in s.bytes() {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0100_0000_01b3);
    }
    h
}

fn hash_f32(seed: u64) -> f32 {
    let x = (seed ^ (seed >> 33)).wrapping_mul(0xff51_afd7_ed55_8ccd);
    let x = (x ^ (x >> 33)).wrapping_mul(0xc4ce_b9fe_1a85_ec53);
    ((x >> 40) as f32) / 16_777_216.0
}

fn tag_color(tags: &[String], matched: bool) -> [f32; 4] {
    let alpha = if matched { 0.96 } else { 0.22 };
    if let Some(first) = tags.first() {
        let h = fnv1a_hash(first);
        let palette: [[f32; 3]; 6] = [
            [0.96, 0.82, 0.38], // gold
            [0.65, 0.42, 1.00], // royal violet
            [0.32, 0.86, 1.00], // cyber cyan
            [1.00, 0.42, 0.62], // rose pink
            [0.52, 0.94, 0.66], // mint
            [1.00, 0.66, 0.32], // amber
        ];
        let c = palette[(h as usize) % palette.len()];
        [c[0], c[1], c[2], alpha]
    } else {
        [0.92, 0.86, 0.98, alpha]
    }
}

pub fn build_scene_from_graph(
    graph_json: &str,
    filter: &str,
    solar_systems: bool,
) -> (GalaxyScene, Vec<u8>, Vec<u8>) {
    let mut stars = Vec::new();
    let mut edges = Vec::new();
    let filter_l = filter.trim().to_ascii_lowercase();

    if let Some(nodes_arr) = json::json_arr(graph_json, "nodes") {
        let node_items = json::array_items(nodes_arr);
        let mut raw_nodes = Vec::with_capacity(node_items.len());
        for item in node_items {
            let path = json::json_str(item, "path").unwrap_or_default();
            let title = json::json_str(item, "title").unwrap_or_else(|| path.clone());
            let tags = json::json_arr(item, "tags")
                .map(json::parse_string_array)
                .unwrap_or_default();
            let headings = json::json_arr(item, "headings")
                .map(json::parse_string_array)
                .unwrap_or_default();
            raw_nodes.push((path, title, tags, headings));
        }

        let mut degrees = vec![0usize; raw_nodes.len()];
        if let Some(edges_arr) = json::json_arr(graph_json, "edges") {
            for e in json::array_items(edges_arr) {
                let pair = json::parse_usize_array(e);
                if pair.len() == 2 && pair[0] < raw_nodes.len() && pair[1] < raw_nodes.len() {
                    degrees[pair[0]] += 1;
                    degrees[pair[1]] += 1;
                    edges.push([pair[0], pair[1]]);
                }
            }
        }

        let n_total = raw_nodes.len().max(1) as f32;
        for (idx, (path, title, tags, headings)) in raw_nodes.into_iter().enumerate() {
            let h = fnv1a_hash(&path);
            let r_jit = hash_f32(h);
            let a_jit = hash_f32(h.wrapping_add(17));
            let y_jit = hash_f32(h.wrapping_add(53));

            let deg = degrees[idx] as f32;
            let base_r = 0.28 + 1.15 * ((idx as f32 + 0.5) / n_total).sqrt() / (1.0 + deg * 0.14);
            let arm = (idx % 3) as f32 * (core::f32::consts::TAU / 3.0);
            let theta = arm + base_r * 3.1 + (a_jit - 0.5) * 0.9;
            let x = base_r * theta.cos() + (r_jit - 0.5) * 0.12;
            let z = base_r * theta.sin() + (a_jit - 0.5) * 0.12;
            let y = (y_jit - 0.5) * (0.28 / (0.6 + base_r));

            let matches_filter = filter_l.is_empty()
                || title.to_ascii_lowercase().contains(&filter_l)
                || path.to_ascii_lowercase().contains(&filter_l)
                || tags.iter().any(|t| t.to_ascii_lowercase().contains(&filter_l));

            let size = (0.040 + (deg * 0.008).min(0.045)) * if matches_filter { 1.0 } else { 0.65 };
            let color = tag_color(&tags, matches_filter);
            stars.push(StarNode {
                path,
                title,
                tags,
                headings,
                pos: [x, y, z],
                size,
                color,
                matches_filter,
            });
        }
    }

    // Build instance buffer: stride 40 bytes = [x,y,z,size, r,g,b,a, phase, orbit_r]
    let mut inst_bytes = Vec::with_capacity(stars.len() * 40);
    let mut push_inst = |pos: [f32; 3], size: f32, col: [f32; 4], phase: f32, orbit_r: f32| {
        for f in [pos[0], pos[1], pos[2], size, col[0], col[1], col[2], col[3], phase, orbit_r] {
            inst_bytes.extend_from_slice(&f.to_le_bytes());
        }
    };

    for s in &stars {
        push_inst(s.pos, s.size, s.color, 0.0, 0.0);
    }

    let mut planet_count = 0usize;
    if solar_systems {
        for s in &stars {
            if !s.matches_filter {
                continue;
            }
            for (hi, _heading) in s.headings.iter().take(5).enumerate() {
                let orbit_r = 0.055 + (hi as f32) * 0.022;
                let phase = (hi as f32) * 1.45;
                let pcol = [s.color[0] * 0.85, s.color[1] * 0.90, 1.0, s.color[3] * 0.85];
                push_inst(s.pos, 0.018, pcol, phase, orbit_r);
                planet_count += 1;
            }
        }
    }

    // Build edges buffer: stride 28 bytes = [x, y, z, r, g, b, a]
    let max_edges = edges.len().min(4000);
    let mut edge_bytes = Vec::with_capacity(max_edges * 2 * 28);
    let mut push_vert = |pos: [f32; 3], col: [f32; 4]| {
        for f in [pos[0], pos[1], pos[2], col[0], col[1], col[2], col[3]] {
            edge_bytes.extend_from_slice(&f.to_le_bytes());
        }
    };

    let mut edge_verts = 0u32;
    for &[a, b] in edges.iter().take(max_edges) {
        let sa = &stars[a];
        let sb = &stars[b];
        let alpha = if sa.matches_filter && sb.matches_filter {
            0.32
        } else {
            0.06
        };
        let ca = [sa.color[0], sa.color[1], sa.color[2], alpha];
        let cb = [sb.color[0], sb.color[1], sb.color[2], alpha];
        push_vert(sa.pos, ca);
        push_vert(sb.pos, cb);
        edge_verts += 2;
    }

    let instance_count = (stars.len() + planet_count) as u32;
    let scene = GalaxyScene {
        stars,
        edges,
        planet_count,
        edge_vert_count: edge_verts,
        instance_count,
    };
    (scene, inst_bytes, edge_bytes)
}

pub fn project_point(
    pos: [f32; 3],
    yaw: f32,
    pitch: f32,
    zoom: f32,
    orbit_t: f32,
    aspect: f32,
) -> Option<([f32; 2], f32)> {
    let total_yaw = yaw + orbit_t;
    let (cy, sy) = (total_yaw.cos(), total_yaw.sin());
    let p1 = [cy * pos[0] - sy * pos[2], pos[1], sy * pos[0] + cy * pos[2]];

    let (cp, sp) = (pitch.cos(), pitch.sin());
    let p2 = [p1[0], cp * p1[1] - sp * p1[2], sp * p1[1] + cp * p1[2]];

    let cam_z = p2[2] + 3.2 / zoom.max(0.25);
    if cam_z <= 0.25 {
        return None;
    }
    let ndc_x = (p2[0] / cam_z) / aspect.max(0.1) * 1.45;
    let ndc_y = (p2[1] / cam_z) * 1.45;
    let norm = [ndc_x * 0.5 + 0.5, 0.5 - ndc_y * 0.5];
    Some((norm, cam_z))
}

pub fn pick_star_at<'a>(
    scene: &'a GalaxyScene,
    norm_xy: [f32; 2],
    yaw: f32,
    pitch: f32,
    zoom: f32,
    orbit_t: f32,
    aspect: f32,
) -> Option<&'a StarNode> {
    let mut best: Option<(&StarNode, f32)> = None;
    for s in &scene.stars {
        if !s.matches_filter {
            continue;
        }
        let Some((p, _z)) = project_point(s.pos, yaw, pitch, zoom, orbit_t, aspect) else {
            continue;
        };
        let dx = p[0] - norm_xy[0];
        let dy = p[1] - norm_xy[1];
        let d2 = dx * dx + dy * dy;
        if d2 < 0.0018 && best.is_none_or(|(_, bd)| d2 < bd) {
            best = Some((s, d2));
        }
    }
    best.map(|(s, _)| s)
}

pub fn register_galaxy_shaders(ops: &mut Vec<String>) {
    ops.push(shaders::op_register_shader("larp_gal_bg", None, GAL_BG_FRAG));
    ops.push(shaders::op_register_shader(
        "larp_gal_edges",
        Some(GAL_EDGES_VERT),
        GAL_EDGES_FRAG,
    ));
    ops.push(shaders::op_register_shader(
        "larp_gal_stars",
        Some(GAL_STARS_VERT),
        GAL_STARS_FRAG,
    ));

    let quad: [f32; 12] = [
        -1.0, -1.0, 1.0, -1.0, 1.0, 1.0, -1.0, -1.0, 1.0, 1.0, -1.0, 1.0,
    ];
    let mut q_bytes = Vec::with_capacity(48);
    for f in quad {
        q_bytes.extend_from_slice(&f.to_le_bytes());
    }
    let q_b64 = json::b64_encode(&q_bytes);
    ops.push(format!(
        r#"{{"op":"upload_buffer","id":"gal_quad","kind":"vertex","data_b64":"{q_b64}","layout":{{"stride":8,"instanced":false,"attrs":[{{"location":0,"kind":"vec2","offset":0}}]}}}}"#
    ));
}

pub fn refresh_galaxy_data(st: &mut LarpState, ops: &mut Vec<String>) {
    let graph_json = host::workspace_graph().unwrap_or_else(|| r#"{"nodes":[],"edges":[]}"#.to_string());
    let (scene, inst_bytes, edge_bytes) =
        build_scene_from_graph(&graph_json, &st.galaxy_filter, st.galaxy_solar);

    if !inst_bytes.is_empty() {
        let b64 = json::b64_encode(&inst_bytes);
        ops.push(format!(
            r#"{{"op":"upload_buffer","id":"gal_stars","kind":"instance","data_b64":"{b64}","layout":{{"stride":40,"instanced":true,"attrs":[{{"location":1,"kind":"vec4","offset":0}},{{"location":2,"kind":"vec4","offset":16}},{{"location":3,"kind":"vec2","offset":32}}]}}}}"#
        ));
    }
    if !edge_bytes.is_empty() {
        let b64 = json::b64_encode(&edge_bytes);
        ops.push(format!(
            r#"{{"op":"upload_buffer","id":"gal_edges","kind":"vertex","data_b64":"{b64}","layout":{{"stride":28,"instanced":false,"attrs":[{{"location":0,"kind":"vec3","offset":0}},{{"location":1,"kind":"vec4","offset":12}}]}}}}"#
        ));
    }
    st.galaxy_scene = scene;
    st.galaxy_dirty = false;
}

pub fn sync_galaxy_passes(st: &LarpState, ops: &mut Vec<String>) {
    let u_common = format!(
        "{{{},{},{},{}}}",
        shaders::uniform_float("u_yaw", st.galaxy_yaw),
        shaders::uniform_float("u_pitch", st.galaxy_pitch),
        shaders::uniform_float("u_zoom", st.galaxy_zoom),
        shaders::uniform_float("u_orbit_t", st.galaxy_orbit_phase),
    );
    let animated = st.galaxy_open && !st.galaxy_paused;

    ops.push(shaders::op_set_pass(
        "larp_gal_bg_pass",
        "pane:galaxy",
        0,
        "larp_gal_bg",
        "replace",
        &u_common,
        "[]",
        false,
        false,
        animated,
        60,
        st.galaxy_open,
    ));

    let edges_enabled = st.galaxy_open && st.galaxy_scene.edge_vert_count > 0;
    ops.push(format!(
        concat!(
            "{{\"op\":\"set_pass\",\"id\":\"larp_gal_edges_pass\",\"target\":\"pane:galaxy\",\"z\":1,",
            "\"shader\":\"larp_gal_edges\",\"blend\":\"additive\",\"depth_test\":false,\"uniforms\":{},\"textures\":[],",
            "\"draw\":{{\"kind\":\"arrays\",\"vertex_buf\":\"gal_edges\",\"mode\":\"lines\",\"first\":0,\"count\":{},\"instances\":1}},",
            "\"capture_screen\":false,\"feedback\":false,\"animated\":{},\"fps\":60,\"enabled\":{}}}"
        ),
        u_common,
        st.galaxy_scene.edge_vert_count,
        animated && edges_enabled,
        edges_enabled,
    ));

    let stars_enabled = st.galaxy_open && st.galaxy_scene.instance_count > 0;
    ops.push(format!(
        concat!(
            "{{\"op\":\"set_pass\",\"id\":\"larp_gal_stars_pass\",\"target\":\"pane:galaxy\",\"z\":2,",
            "\"shader\":\"larp_gal_stars\",\"blend\":\"additive\",\"depth_test\":false,\"uniforms\":{},\"textures\":[],",
            "\"draw\":{{\"kind\":\"arrays\",\"vertex_buf\":\"gal_quad\",\"instance_buf\":\"gal_stars\",\"mode\":\"triangles\",\"first\":0,\"count\":6,\"instances\":{}}},",
            "\"capture_screen\":false,\"feedback\":false,\"animated\":{},\"fps\":60,\"enabled\":{}}}"
        ),
        u_common,
        st.galaxy_scene.instance_count,
        animated && stars_enabled,
        stars_enabled,
    ));
}

pub fn build_galaxy_pane_json(st: &LarpState) -> String {
    let count = st.galaxy_scene.stars.len();
    format!(
        concat!(
            "{{\"id\":\"galaxy\",\"title\":\"Larp: Galaxy View ({} stars)\",\"canvas\":\"galaxy\",",
            "\"widgets\":[{{\"kind\":\"row\",\"children\":[",
            "{{\"kind\":\"toggle\",\"id\":\"solar\",\"label\":\"Solar\",\"value\":{}}},",
            "{{\"kind\":\"toggle\",\"id\":\"labels\",\"label\":\"Labels\",\"value\":{}}},",
            "{{\"kind\":\"toggle\",\"id\":\"pause\",\"label\":\"Pause\",\"value\":{}}},",
            "{{\"kind\":\"text_input\",\"id\":\"filter\",\"label\":\"Filter\",\"value\":{},\"hint\":\"#tag or title\"}},",
            "{{\"kind\":\"button\",\"id\":\"reset\",\"label\":\"Reset View\",\"enabled\":true}}",
            "]}}]}}"
        ),
        count,
        st.galaxy_solar,
        st.galaxy_labels,
        st.galaxy_paused,
        json::quote(&st.galaxy_filter),
    )
}

pub fn build_galaxy_labels_layer(st: &LarpState) -> String {
    if !st.galaxy_open || !st.galaxy_labels || st.galaxy_scene.stars.is_empty() {
        return r#"{"id":"larp_galaxy_labels","target":"pane:galaxy","z":10,"space":"norm","clear":true,"cmds":[]}"#.to_string();
    }
    let mut projected: Vec<(&StarNode, [f32; 2], f32)> = Vec::new();
    for s in &st.galaxy_scene.stars {
        if !s.matches_filter {
            continue;
        }
        if let Some((p, z)) = project_point(
            s.pos,
            st.galaxy_yaw,
            st.galaxy_pitch,
            st.galaxy_zoom,
            st.galaxy_orbit_phase,
            st.galaxy_aspect,
        ) && (0.04..=0.96).contains(&p[0])
            && (0.05..=0.95).contains(&p[1])
        {
            projected.push((s, p, z));
        }
    }
    projected.sort_by(|a, b| a.2.total_cmp(&b.2));

    let mut cmds = Vec::new();
    for (s, p, _) in projected.into_iter().take(48) {
        let title: String = s.title.chars().take(24).collect();
        let x = p[0];
        let y = (p[1] - 0.022).max(0.02);
        cmds.push(format!(
            r##"{{"op":"text","x":{x:.4},"y":{y:.4},"text":{},"size":11.0,"color":"#ebe4f0d8","font":"proportional","align":"center_bottom"}}"##,
            json::quote(&title)
        ));
    }

    format!(
        r#"{{"id":"larp_galaxy_labels","target":"pane:galaxy","z":10,"space":"norm","clear":true,"cmds":[{}]}}"#,
        cmds.join(",")
    )
}
