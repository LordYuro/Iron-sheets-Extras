# Larp Ideas: Busy, Atmospheric & High-Performance Visual Extensions

A curated catalogue of 14 expressive, cyber-retro, and tactile **Larp** visual features designed to make **iron sheets** feel alive and kinetic while respecting strict **< 1 ms typing latency** and **0% idle CPU/GPU wakeups** when animations settle.

---

## 1. Acoustic Mechanical Switch & Typewriter Carriage Synth
- **Visual & Sensory Concept**: Subtle visual shockwave ring at the caret plus crisp low-latency mechanical keyswitch clicks (Topre / IBM Model M / manual Olympia carriage return bell on `Enter`).
- **Interaction Hook**: Fires on `editor` keystroke events (`insert` vs `Enter` vs `Backspace`); exposes sound-profile & mute toggle in Larp Controls.
- **Declarative / Host Architecture**: Host holds a tiny pre-decoded PCM ring buffer (~60 KB) mixed on a dedicated audio callback; plugin configures `sound_profile` and volume via `effects.audio_fx`.
- **Performance Budget**: 0.00 ms on the UI thread (non-blocking lock-free atomic counter increments), zero allocations per keystroke.

## 2. Typing Heat-Flux Phosphor Trail
- **Visual Concept**: Recently edited characters/lines glow briefly in warm amber/violet phosphor and cool over `800 ms` back to their syntax color — creating the feel of an oscilloscope burning words onto glass.
- **Interaction Hook**: Driven by cursor edits in the active editor buffer; intensity scales with live typing WPM.
- **Declarative / Host Architecture**: `Cached` stores a small fixed ring of the last 32 edited byte ranges with timestamps; `paint_galley_glow` blends decay alpha during its single existing pass over visible lines.
- **Performance Budget**: Capped at 32 entries (`O(1)` lookup per visible line); requests repaints only until `last_edit + 800 ms` expires, then 0 idle repaints.

## 3. Terminal Glitch & Chromatic Snap on Tab Switch
- **Visual Concept**: Switching tabs triggers a `160 ms` CRT horizontal sync slice and micro chromatic aberration snap across the newly focused viewport.
- **Interaction Hook**: Edge-triggered via an incrementing `tab_switch_seq` (same edge-trigger pattern as `crt_boot`).
- **Declarative / Host Architecture**: Reuses the existing `CrtGl` fullscreen triangle VAO with a lightweight slice-offset shader uniform (`u_glitch_t`).
- **Performance Budget**: Bounded `160 ms` animation window; zero overhead between tab switches.

## 4. Callout Hologram & Keepout Frames
- **Visual Concept**: Obsidian-style `> [!warning]`, `> [!danger]`, and `> [!tip]` callouts receive angled hazard stripes, corner targeting brackets, and pulsing neon borders in both preview and live mode.
- **Interaction Hook**: Enabled alongside `code_blocks` via `effects.callout_fx`; hover intensifies the corner reticles.
- **Declarative / Host Architecture**: Single batched `egui::Mesh` per visible callout rect reusing `codeblock::CodeBlockPalette`; hover scan gated strictly on `ui.rect_contains_pointer(rect)`.
- **Performance Budget**: < 0.05 ms per visible callout; zero idle repaints when not hovered.

## 5. Constellation Tag Nebulae in Galaxy View
- **Visual Concept**: Notes sharing `#tags` nucleate soft volumetric purple/gold nebula clouds and gravitational filaments inside the 3D Galaxy renderer instead of sharp edges alone.
- **Interaction Hook**: Filtering by `#tag` in Galaxy View brightens the matching cluster nebula and dims unrelated star systems.
- **Declarative / Host Architecture**: Computed alongside `GalaxyGraph` on the background worker thread and uploaded as additional instanced dust billboards into the existing `dust_vbo`.
- **Performance Budget**: 0 ms UI-thread cost (worker-computed once on index generation change); < 0.2 ms GPU overdraw using additive point/quad instancing.

## 6. Reactive Weather Vignette (Rain / Ash / Embers)
- **Visual Concept**: Subtle drifting cyber-rain streaks, rising furnace embers, or quiet snow drifting behind dark-mode sidebars and outer margins, accelerating slightly while scrolling quickly.
- **Interaction Hook**: Driven by continuous `smooth_scroll_delta`; toggles cleanly between `rain`, `embers`, and `off`.
- **Declarative / Host Architecture**:Procedural grid-hashed particle shader on the existing fullscreen triangle VAO (like `spotlight.rs` twinkles — zero CPU particle array needed!).
- **Performance Budget**: 1 fragment pass (~0.08 ms GPU) or skipped cleanly when `animations = false` or Reduced Motion is active.

## 7. Nixie-Tube Pomodoro & Word-Sprint HUD Pill
- **Visual Concept**: Floating, non-intrusive translucent glass pill in the bottom-right corner displaying warm orange Nixie-tube countdown digits, live session word-count delta, and WPM sparks.
- **Interaction Hook**: Start/pause/reset commands exposed in Palette and Larp Controls pane; auto-triggers a mini CRT bloom flash on session completion.
- **Declarative / Host Architecture**: Hosted in a tiny declarative `effects.hud_pill` overlay widget driven by plugin timers / command state (no full-window redraws while paused).
- **Performance Budget**: Repaints at 1 Hz only while a sprint timer is actively ticking (`request_repaint_after(1s)`).

## 8. Holographic Minimap & Radar Backlink Sweep
- **Visual Concept**: Compact radar/minimap strip down the right scrollbar gutter plotting heading density, linked note citations, and active cursor sonar rings.
- **Interaction Hook**: Hovering a radar blip previews the heading title in a tooltip; clicking jumps smoothly to that byte offset.
- **Declarative / Host Architecture**: Samples `LineCache` heading units (capped at 120 buckets across document height) cached per document version.
- **Performance Budget**: O(120) cached rects rebuilt only when `doc.version` changes; ~0.04 ms paint time.

## 9. Matrix / Cipher Idle Screensaver
- **Visual Concept**: After `N` minutes of complete keyboard/mouse inactivity, cascading phosphor glyphs softly veil the workspace until the next keystroke or mouse move clears them in a `200 ms` dissolve.
- **Interaction Hook**: Configurable idle threshold (`idle_timeout_s`); any input event immediately cancels and restores zero-overhead editing.
- **Declarative / Host Architecture**: Procedural atlas-lookup fragment shader on a single fullscreen triangle VAO; completely skipped while typing.
- **Performance Budget**: 0.00 ms during active editing; 30 FPS capped while screensaver is active.

## 10. Dynamic Circadian Sky & Ambient Tint
- **Visual Concept**: Subtly shifts beam/phosphor/accent glow temperatures over the local day cycle (cool crisp cyan at morning, amber parchment at sunset, midnight violet `#7300ff` late at night).
- **Interaction Hook**: Evaluated periodically (every 60s or on focus gain) without touching base WCAG-verified theme tokens.
- **Declarative / Host Architecture**: Plugin reads wall-clock hour/sun curve or system preference and emits updated `tint` colors inside `EffectsPatch`.
- **Performance Budget**: Zero per-frame cost (updates once per minute via single JSON `EffectsPatch`).

## 11. Kinetic Heading Underline Sweep & Anchor Ping
- **Visual Concept**: Jumping to a heading via Quick Open, Outline, or `[[Note#Heading]]` triggers a fast horizontal laser underline sweep across that heading and ripples outward for `450 ms`.
- **Interaction Hook**: Fires whenever `pending_cursor` lands on a heading line in Editor or Preview.
- **Declarative / Host Architecture**: Single animated stroke rect timed against `ctx.input(|i| i.time)` in `editor/view.rs` and `preview/markdown.rs`, releasing repaints at `t >= 1.0`.
- **Performance Budget**: 1 rect + 1 feathered pill during the 450 ms transition; 0 idle cost.

## 12. Analog Paper Grain & Ink Bleed Texture
- **Visual Concept**: Tactile fine paper noise + subtle warm edge vignette tuned especially for Light themes (`Rosé Light` / `Sepia`) so long-form typewriter drafts feel like archival cotton stock.
- **Interaction Hook**: Independent toggle (`paper_grain`) with intensity slider; pairs naturally with Courier Prime Typewriter mode.
- **Declarative / Host Architecture**: Static tiled texture or procedural polynomial `hash12` overlay pass blended at ~3% opacity, requiring **zero** repaint timer once drawn.
- **Performance Budget**: Static overlay (0 idle repaints, < 0.03 ms composite).

## 13. Live Diagnostic Oscilloscope Waveform Strip
- **Visual Concept**: A razor-thin `18 px` phosphor oscilloscope line embedded cleanly in the status bar showing typing cadence spikes, plugin call latency pulses, and frame times in real time.
- **Interaction Hook**: Clicking the waveform opens the Performance / Plugin Diagnostics readout.
- **Declarative / Host Architecture**: 64-sample circular ring buffer rendered as a single `Shape::line` polyline only when the user types or a plugin answers.
- **Performance Budget**: < 0.02 ms draw cost; decays flat after 1.5s of idle and stops requesting repaints.

## 14. Semantic Graph Proximity Halo
- **Visual Concept**: In Split View, hovering over `[[WikiLink]]` briefly projects a translucent miniature radial star constellation around the cursor showing the target note's title, tag color, and direct outgoing hops from `Index`.
- **Interaction Hook**: Triggered after `250 ms` hover dwell on a valid `[[WikiLink]]` while Galaxy/Visual FX are enabled.
- **Declarative / Host Architecture**: Queries the already-indexed `Index` link graph (up to 8 nearest neighbors) and renders a cached 12-edge miniature constellation inside a non-blocking tooltip popup.
- **Performance Budget**: Read-only O(deg) lookup on hover dwell; zero cost while editing or scrolling.
