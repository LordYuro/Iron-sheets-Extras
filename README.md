# Iron Sheets — Larp Plugin & Rosé Theme

Standalone customization bundle, compiled WebAssembly plugin, visual design catalogue, and PR-ready upstream patches for [Yato238minus1/iron-sheets](https://github.com/Yato238minus1/iron-sheets).

## Repository Layout

- `themes/rose.toml` — Standalone **Rosé** ("Midnight Plum") theme with neon royal-purple glow (`glow = true`, `#7300ff`), soft lavender-ivory body text (`#ebe4f0`), burnished gold headings/links/accents (`#f5d061` / `#f2c14e`), WCAG AA focus ring (`#9d4edd`), and a matching WCAG AA lavender-ivory & antique-gold light variant.
- `plugins/larp/` — Standalone WebAssembly (`wasm32-unknown-unknown`) **Larp** v0.2.0 visual plugin (`larp.wasm`, zero external crate dependencies) built on the extensible Iron Sheets Plugin API (`api = 1`). Features GLSL optical bloom & glyph-masked phosphor trails, unified CRT post-processing & tab-switch glitch, Typewriter Focus Mode (with embedded Courier Prime font & ligature decorations), stylized Cyber Code Blocks & kinetic heading sweep, visible Circadian theme tinting & sky wash, ambient stars, static archival paper grain, reactive weather (including live Open-Meteo geocoding + weather), bitmap-atlas Idle Cipher screensaver, and an interactive 3D GPU **Larp: Galaxy View** pane.
- `LarpIdeas.md` & `larp-ideas-mockup.html` — Catalogue and self-contained interactive HTML mockup of 14 rich, atmospheric, busy-yet-performant Larp visual extension designs with host-rendering specs and performance budgets.
- `iron-sheets/` — Upstream `Yato238minus1/iron-sheets` clone on branch `api-for-plugins`.

---

## Quick Install

### 1. Rosé Theme (`themes/rose.toml`)

1. Open **iron sheets > Settings > Appearance > Theme > Open Themes Folder** (or command `view.themes_folder`).
2. Copy `themes/rose.toml` into `<config>/themes/rose.toml`.
3. Select **Rosé** in **Settings > Appearance > Theme**. Both Dark and Light variants pass all WCAG AA contrast checks (`min 3.41:1` focus ring, `>= 4.5:1` text pairs).

### 2. Larp WASM Plugin (`plugins/larp/`)

- **Drag & Drop**: Drag `plugins/larp/larp.wasm` directly onto the iron sheets window (its embedded `iron-sheets.manifest` custom section and embedded `CourierPrime-Regular.ttf` font install/register automatically).
- **Or Manual Folder**: Copy `plugins/larp/plugin.toml` and `plugins/larp/larp.wasm` into `<config>/plugins/larp/`, then click **Reload** in **Settings > Plugins**.
- Approve **Enable**, **Read**, **Visual**, **Theme**, **Input**, and **Network** (`geocoding-api.open-meteo.com`, `api.open-meteo.com` for live location weather) permissions in **Settings > Plugins**.
- Configure all effects directly under **Settings > Plugins > Larp**, launch **Larp: Typewriter Focus Mode** or **Larp: Galaxy View** from the command palette, or toggle any effect individually.

To rebuild `larp.wasm` from source:

```bash
cd plugins/larp
cargo test
cargo build --release --target wasm32-unknown-unknown
cp target/wasm32-unknown-unknown/release/larp.wasm larp.wasm
```

---

## Windows vs. Linux OpenGL Portability Fixes

Reproduced and resolved the root causes behind the black hole shader and galactic dust fog disappearing or degrading on Windows drivers while working on Linux:

1. **No Attributeless VAOs / `gl_VertexID` Bitmasks**: Replaced `gl_VertexID` vertex generation with explicit static triangle (`[-1,-1, 3,-1, -1,3]`) and unit-quad (`quad_vbo`) vertex buffers bound to `location = 0`.
2. **Undefined `smoothstep(hi, lo, x)` Edge Ordering**: Replaced all inverted `smoothstep(hi, lo, x)` calls with `1.0 - smoothstep(lo, hi, x)` in `galaxy_gl.rs` and `spotlight.rs`.
3. **Undefined `pow(0, y)` & Negative Bases**: Guarded `pow(max(..., 1e-5), ...)` across Fresnel, accretion disk, starflare, and spotlight attenuation expressions.
4. **High-Multiplier `sin(...) * 43758.5453` Precision Artifacts**: Replaced sine-based PRNG with deterministic polynomial `hash12` / `hash22`.
5. **sRGB Framebuffer Double-Gamma**: Explicitly disabled `GL_FRAMEBUFFER_SRGB` when not running embedded ES contexts and cleanly restored GL state, plus upgraded the CPU fallback with layered spiral galactic dust fog and Doppler-tinted accretion disk.

---

## Measured Performance (`--profile perf`, Linux)

| Benchmark | Baseline | Active | Delta |
|---|---:|---:|---:|
| `perf_theme_glow_100k_typing` (100 KB typing) | 0.61 ms med (p90 0.83, max 1.07) | 0.78 ms med (p90 1.42, max 1.72) | +0.17 ms |
| `perf_plugin_typewriter_100k_typing` (Courier Prime + scaled ligatures + spotlight) | 0.65 ms med (p90 1.16, max 2.98) | 0.86 ms med (p90 1.19, max 4.04) | +0.21 ms |
| `perf_plugin_crt_overlay_frame` (full-window CRT overlay) | 0.26 ms med (p90 0.32, max 0.47) | 0.33 ms med (p90 0.42, max 0.80) | +0.07 ms |
| `perf_plugin_color_glow_100k_typing` (100 KB typing, per-token glow) | 0.62 ms med (p90 0.85, max 2.52) | 0.80 ms med (p90 0.97, max 2.74) | +0.18 ms |
| `perf_plugin_codeblock_fx_scroll` (45 Holo blocks, hover + wheel scroll) | 0.28 ms med (p90 0.38, max 0.44) | 0.32 ms med (p90 0.42, max 0.48) | +0.04 ms |
| `perf_plugin_galaxy_2000_notes` (2,008 stars / 11,978 edge vertices) | build 2.99 ms, upload 1.73 ms | 4.39 ms galaxy / 8.33 ms solar | 120+ FPS |

---

## Upstream PR Summary (`iron-sheets/`)

See [iron-sheets/PR_SUMMARY.md](iron-sheets/PR_SUMMARY.md) and [iron-sheets/docs/adr/plugins-visual-effects.md](iron-sheets/docs/adr/plugins-visual-effects.md) for the complete architecture notes, documentation updates (`docs/themes.md`, `docs/plugins.md`, `docs/features.md`), and merged feature branches:

1. `feat/theme-neon-glow`
2. `feat/plugin-visual-api`
3. `feat/plugin-galaxy-crossplatform-gl`
4. `feat/plugin-typewriter-font-ligatures`
5. `feat/plugin-crt-effects`
6. `feat/plugin-codeblocks-and-color-glow`
7. `docs/pr-plugin-visual-api`
