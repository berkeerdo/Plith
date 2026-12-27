# One Volume Look Implementation Plan

> A ticked box means the step was taken, not that nothing deviated.
> Deviations, deliberate omissions and decisions are in STATUS / journal. Merged as PR #15 on
> 2026-12-27. Tasks 1 to 7 are one commit; Task 1 red runs were skipped. Deferred minors: theme
> paint rebuilt per OSD prefs change, seal to island overlap in the shrink, `look_of` untested
> on a material paint and a punch pack.

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development
> (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use
> checkbox (`- [ ]`) syntax for tracking.

**Goal:** A volume, mute or brightness change looks and moves the same over the desktop, a film
and a game: the island's brief, grown from a line at the top and shrunk back.

**Architecture:** The UIAccess helper keeps its window, pipe, timing and exit rules and drops its
own seal painter. It builds the island's list with `brief_pill`, moves the shape with
`IslandMotion` from `SEAL_REST` (200 x 0) to `BRIEF` and back, and paints with
`plith_render::Painter`. Protocol v5 drops `slim` from `Level` and adds the pill look to `Prefs`.

**Tech Stack:** Rust 2024, `windows` crate; plith-core, plith-render, plith-ipc, plith-osd, plith.
No new dependency.

**Spec:** `docs/specs/2026-12-26-one-volume-look-design.md`; ADR 0041 (Task 7).

## Today in code (read 2026-12-26)
- Helper: `paint.rs` (331) and `paint/form.rs` (84) draw the R6 seal (`FULL` 300 x 40, `SLIM`
  200 x 22) in Gece constants; `model.rs` (295) runs an opacity and a level spring; `render.rs`
  (417) logs opacity fades only.
- Island level brief (`idle_pill/brief.rs`, 247): glyph, device label, 4 DIP bar, value; no `Lang`.
- `Painter`, `PaintFrame`, `PageContent`, `PageLayers::empty`, `MaterialLayers::OPEN`,
  `SurfaceLayout::island_origin` are public. `Painter` changes palette only through
  `set_theme(ThemePaint)`; punch comes only from a `ThemePaint`.
- A plain world's island floor and border come from the open palette, the pill's inks from the
  collapsed one (`plith-render/src/paint.rs` lines 216 and 271).
- `band::top_centre` does not round the width to even; `SurfaceLayout::new` does.
- `feature/film-mode` holds the v4 `slim` flag; this work builds on it.

## Global Constraints
- `BriefRouter::route` and ADR 0029 to 0031 untouched; pause, track and output briefs untouched.
- The helper loads no theme pack and reads no island state mapping.
- Limits: 500 source, 800 test, 80 per function, 150 `main.rs` (non-blank lines); `src/foo.rs` +
  `src/foo/bar.rs`, never `mod.rs`; pure logic in plith-core, or in the helper's pure `model.rs`
  and `render/frame.rs` with tests beside them.
- No em dash; no dash as a sentence separator. English everywhere.
- Builds and tests only through `node ~/.claude/bin/heavy-run.mjs -- cargo ...`, never while
  Berke games. The plith crate is bin only: `cargo test -p plith --bin plith <filter>`.
- Conventional Commits, subject at most 50 chars, bullet body, no AI attribution.
- Installing the helper is an ask step for Berke (sudo), never automatic.
- Motion bar: 240 fps at 240 Hz, 0 to 1 hitches, console only; never move the mouse from a script.

## Review Focus
1. A key held through the shrink: the brief grows again from the shape on screen, never from
   zero, and the list updates without a second grow (Task 4).
2. `Prefs` after the first `Level` (helper restarted mid gesture): the first brief draws in the
   default pill palette, the next in the user's world, with no stack rebuild (Task 5).
3. Device loss during a grow: the rebuilt stack keeps the look and the shape carries on (Task 5).
4. Odd monitor widths at 125 % and 175 %: the helper's centre pixel equals the island's (Task 5).
5. A punch world and a material world: the helper pill equals the collapsed island, the bar as
   holes in punch (Tasks 2, 6).

---

### Task 1: Pill palette bytes and the rest line in core

**Files:**
- Modify: `crates/plith-core/src/theme.rs` (114), `crates/plith-core/src/theme/tests.rs` (47)
- Modify: `crates/plith-core/src/shapes.rs` (110), `crates/plith-core/src/shapes/tests.rs` (28)

**Interfaces:**
- `pub const PILL_ROLES: usize = 9;` (order: the `Palette` fields, floor to flow)
- `impl Palette { pub fn to_rgba8(&self) -> [[u8; 4]; PILL_ROLES]; pub fn from_rgba8(roles: [[u8; 4]; PILL_ROLES]) -> Self; pub fn pill_default() -> Self }`
- `pub fn pill_palette(open: &Palette, collapsed: &Palette, material: bool) -> Palette`
- `pub const SEAL_REST: IslandShape` = 200 x 0, radius 0.

- [x] **Step 1: Failing tests** in `theme/tests.rs`: `rgba8_round_trips_an_8_bit_palette`
  (`from_rgba8(Palette::setup().to_rgba8()) == Palette::setup()`); `rgba8_order_is_floor_to_flow`
  (`[0]` is floor, `[8]` is flow); `rgba8_rounds_and_clamps` (0.5 to 128, 1.2 to 255, -0.1 to 0);
  `pill_palette_of_a_plain_world_takes_floor_and_border_from_open` (inks equal collapsed);
  `pill_palette_of_a_material_world_is_the_collapsed_face`;
  `pill_default_is_gece_plain_pill_palette`. In `shapes/tests.rs`:
  `seal_rest_is_the_hidden_sliver_without_height` (width equals `REST_HIDDEN.width`, height 0,
  radius 0).
- [x] **Step 2: Run, watch fail:** `node ~/.claude/bin/heavy-run.mjs -- cargo test -p plith-core theme:: shapes::`
- [x] **Step 3: Implement**, then run again: pass.
- [x] **Step 4: Commit:** `feat(core): pill palette bytes and seal rest`

### Task 2: A plain palette setter on the render painter

**Files:**
- Modify: `crates/plith-render/src/paint.rs` (416), `crates/plith-render/src/offscreen.rs` (162)
- Create: `crates/plith-render/tests/seal.rs`

**Interfaces:**
- `Painter::set_plain(&mut self, palette: Palette, punch: bool)`: open and collapsed become
  `palette`, `kit.punch = punch`, the material stays unset. `Offscreen::set_plain` forwards.

- [x] **Step 1: Failing tests** in `tests/seal.rs`: `set_plain_repaints_the_pill_in_the_new_palette`
  (floor pixel at the shape centre near the new floor; `page_rebuilds` up by 1);
  `zero_height_island_draws_nothing` (`SEAL_REST` shape, brief list: every pixel alpha 0, no
  error); `a_growing_shape_clips_the_brief` (shape 300 x 10: a pixel at y 20 inside the list is
  alpha 0); `set_plain_with_punch_draws_the_bar_as_holes` (same probe as `tests/punch.rs`).
- [x] **Step 2: Run, watch fail:** `node ~/.claude/bin/heavy-run.mjs -- cargo test -p plith-render --test seal`
- [x] **Step 3: Implement** (about 10 lines in `paint.rs`, still under 430); run: pass.
- [x] **Step 4: Commit:** `feat(render): plain palette setter on the painter`

### Task 3: Protocol v5 and the end of the slim seal

**Files:**
- Modify: `crates/plith-ipc/src/message.rs` (293), `message/tests.rs` (292), `client.rs` (469),
  `lib.rs` (37), `tests/pipe.rs` (630), `tests/prefs.rs` (149), `examples/send_osd.rs` (72)
- Modify: `crates/plith-core/src/osd.rs` (111), `osd/tests.rs` (140), `brief/tests.rs` (208),
  `pages/idle_pill/brief/tests.rs` (246)
- Modify: `crates/plith/src/osd.rs` (150), `osd/tests.rs` (91), `app/osd_slot.rs` (250),
  `app/feed/osd.rs` (76), `app/feed/film.rs` (29), `app/film.rs` (212), `app/film/tests.rs` (426)
- Modify: `crates/plith-osd/src/app.rs` (348), `app/tests.rs` (211), `model.rs` (295)

**Interfaces:**
- `PROTOCOL_VERSION = 5`; `MAX_MESSAGE = 312` (longest `Prefs` is 299: 4 + 1 + 255 + 2 + 36 + 1).
- `pub const LOOK_ROLES: usize = 9;`
  `#[derive(Clone, Copy, Debug, PartialEq, Eq)] pub struct Look { pub roles: [[u8; 4]; LOOK_ROLES], pub punch: bool }`
- `Message::Level { meter, percent, muted, label, muted_word }` (no `slim`).
- `Message::Prefs { display: String, hold_ms: u16, look: Look }`; wire: path, hold, 36 role
  bytes, punch flag byte.
- `OsdLink::set_prefs(&self, display: String, hold_ms: u16, look: Look) -> Result<(), EncodeError>`
- `OsdLevel` loses `slim`; `Feed::set_film_seal` and `FilmFeed::slim` go; `tell_feed_film` goes.
- plith: `pub fn look_of_palette(palette: &Palette, punch: bool) -> Look`;
  `OsdPrefs { display, hold_ms, look }`, `look` starts at
  `look_of_palette(&Palette::pill_default(), false)`.

- [x] **Step 1: Failing tests** in `message/tests.rs`: `prefs_with_a_look_round_trips`;
  `longest_prefs_is_299_bytes_and_fits_max_message`; `a_punch_byte_of_2_is_a_flag_error`
  (`DecodeError::Flag(2)`); `a_prefs_cut_inside_the_look_is_short`;
  `an_empty_level_is_9_bytes` (v4 was 10); `a_v4_frame_is_a_fatal_version_error`
  (`Version(4)`, `is_fatal()`). In `plith/src/osd/tests.rs`: `level_message_carries_no_slim`.
  In `app/film/tests.rs` the three `slim` tests become `a_level_over_a_film_reaches_the_sink`
  (non-empty `seal_levels("film", DIA, true)`).
- [x] **Step 2: Run, watch fail:** `node ~/.claude/bin/heavy-run.mjs -- cargo test -p plith-ipc`
- [x] **Step 3: Implement** across the files; every `OsdLevel` and `Prefs` literal updated.
  `describe` logs `prefs ... floor=#RRGGBB punch=<bool>`.
- [x] **Step 4: Verify:** `node ~/.claude/bin/heavy-run.mjs -- cargo test -p plith-ipc -p plith-core -p plith-osd`
  and `node ~/.claude/bin/heavy-run.mjs -- cargo test -p plith --bin plith osd film`
- [x] **Step 5: Commit:** `feat(ipc): protocol v5 carries the pill look`

### Task 4: The helper model on the island springs

**Files:**
- Modify: `crates/plith-osd/src/model.rs` (295, stays under 320), `model/tests.rs` (354,
  rewritten, under 450)

**Interfaces:**
- `pub struct SealFrame { pub shape: IslandShape, pub list: Arc<DisplayList> }`
- `pub fn level_of(meter: Meter, percent: u8, muted: bool, label: &str, muted_word: &str) -> OsdLevel`
- `pub fn warm_frames(label: &str, muted_word: &str) -> [SealFrame; 2]` (shape `REST_HIDDEN`;
  plain and muted lists)
- `pub const BYE_SHRINK_S: f64 = 0.5;` (was `BYE_FADE_S`); `LEVEL` tuning and the opacity spring go.
- `OsdModel`: `apply`, `step`, `frame() -> SealFrame`, `is_moving()` (was `is_fading`),
  `is_showing()` (target is `BRIEF`), `is_hidden()` (at `SEAL_REST` and settled); `should_exit`,
  `deadline`, `hold_ms`, `set_hold`, `client_gone`, `disconnected`, `wants_prewarm` unchanged.

- [x] **Step 1: Failing tests:** `a_level_from_hidden_starts_at_the_rest_line` (shape
  `SEAL_REST` before the first step); `a_level_grows_to_the_brief_and_settles_exactly` (2 s of
  1/240 steps: shape `== BRIEF`); `the_list_is_the_island_brief`
  (`*frame().list == brief_pill(&Brief::Level(l), Lang::En)`);
  `the_level_list_is_the_same_in_every_language` (over `Lang::ALL`);
  `mute_and_brightness_lists_are_the_island_briefs`; `the_hold_shrinks_it_back_to_nothing`
  (after hold plus 2 s: `is_hidden()`, height 0);
  `a_level_while_shrinking_grows_from_the_shape_on_screen` (height never drops after the second
  `Level`); `a_held_key_swaps_the_list_without_a_new_grow` (shape stays `BRIEF`, list not
  `Arc::ptr_eq`, `step` true once); `the_same_level_keeps_the_list_arc`; `hide_shrinks_at_once`;
  `bye_shrinks_and_exits_within_bye_shrink_s`; `the_shape_never_leaves_the_320_by_40_surface`;
  the exit and grace tests of today, kept.
- [x] **Step 2: Run, watch fail:** `node ~/.claude/bin/heavy-run.mjs -- cargo test -p plith-osd model::`
- [x] **Step 3: Implement**; run: pass. (`render.rs` is adjusted in Task 5; keep the crate
  compiling with a temporary `is_fading` alias only if needed, removed in Task 5.)
- [x] **Step 4: Commit:** `feat(osd): brief model on the island springs`

### Task 5: The helper paints the island brief

**Files:**
- Delete: `crates/plith-osd/src/paint.rs` (331), `paint/form.rs` (84), `paint/tests.rs` (180)
- Modify: `crates/plith-osd/src/main.rs` (70), `render.rs` (417, stays under 450),
  `render/stack.rs` (104), `render/stack/tests.rs` (19), `render/motion.rs` (56),
  `render/motion/tests.rs` (47), `app.rs` (348), `app/tests.rs` (211), `band.rs` (322),
  `band/tests.rs` (26)
- Create: `crates/plith-osd/src/render/frame.rs`, `render/frame/tests.rs`

**Interfaces:**
- `render/frame.rs`: `pub struct Pill { pub palette: Palette, pub punch: bool }`;
  `pub fn pill_of(look: &Look) -> Pill`; `#[derive(Default)] pub struct Content`;
  `Content::for_list(&mut self, list: &Arc<DisplayList>) -> (Arc<PageContent>, u64)`;
  `pub fn paint_frame(frame: &SealFrame, layout: &SurfaceLayout, content: (Arc<PageContent>, u64)) -> PaintFrame`
  (origin `layout.island_origin(shape)`, `PageLayers::empty()`, `content_opacity 0.0`,
  `LiveValues::default()`, `MaterialLayers::OPEN`).
- `Stack::build(hwnd: HWND, layout: &SurfaceLayout, warp: bool, pill: Pill) -> Result<Self, String>`;
  `Stack::set_pill(&mut self, pill: Pill)`;
  `Stack::paint(&mut self, frame: &SealFrame) -> Result<(f64, f64), Error>`;
  `Stack::prewarm(&mut self, frames: &[SealFrame]) -> Result<f64, Error>`; `family()` captured
  at build.
- `app.rs`: `pub const SURFACE_DIP: (f64, f64) = (320.0, 40.0);` `band::top_centre` rounds the
  width up to even.
- `Engine` keeps the last `Pill`; `Prefs` calls `stack.set_pill`; rebuilds use it.
  `MotionTrack::frame(kind, moving)`; kind `OsdShow` while showing, `OsdHide` otherwise.

- [x] **Step 1: Failing tests:** `frame/tests.rs`: `origin_centres_the_shape_in_the_surface`
  (640 px at scale 2, `BRIEF`: origin `(10.0, 0.0)`); `the_pill_list_is_the_frame_list`
  (`Arc::ptr_eq`); `same_list_keeps_content_and_generation`;
  `new_list_bumps_the_generation`; `pages_are_empty_and_content_opacity_is_zero`;
  `pill_of_maps_roles_and_punch`. `band/tests.rs`: `top_centre_width_is_even` (321 DIP at 1.0
  gives 322); `helper_centre_is_the_island_centre` (monitor 2561 wide at 1.25 and 1.75: helper
  `x + width / 2` equals `SurfaceLayout::new` `x + width / 2`). `app/tests.rs`:
  `surface_holds_the_brief_with_overshoot` (`SURFACE_DIP >= BRIEF * OVERSHOOT` on both axes);
  `placement_follows_the_monitor_size_and_scale` updated to 320 x 40. `motion/tests.rs`:
  parameter renamed `moving`, assertions kept.
- [x] **Step 2: Run, watch fail:** `node ~/.claude/bin/heavy-run.mjs -- cargo test -p plith-osd`
- [x] **Step 3: Implement**; delete the R6 painter; run: pass. Then
  `node ~/.claude/bin/heavy-run.mjs -- cargo clippy -p plith-osd -- -D warnings`
- [x] **Step 4: Commit:** `feat(osd): paint the island brief in the helper`

### Task 6: The app sends the pill look

**Files:**
- Modify: `crates/plith/src/osd.rs` (150), `osd/tests.rs` (91), `app/osd_slot.rs` (250),
  `app/osd_slot/tests.rs` (245), `app/state/theme.rs` (71), `app/state/live.rs` (224),
  `app/state/accent.rs` (47), `app/state.rs` (396, a field only if the look must outlive `osd`)

**Interfaces:**
- `pub fn look_of(paint: &ThemePaint) -> Look` (pure: `pill_palette(&paint.open(),
  &paint.collapsed(), paint.art().is_some())`, punch from `paint.flow_style() == FlowStyle::Punch`).
- `OsdSlot::set_look(&mut self, look: Look)`: kept for every side, sent when it changed.
- `State::send_osd_look(&mut self, paint: &ThemePaint)`, called after each `theme_paint`
  (live.rs, accent.rs, theme.rs); the look is kept so a side started later gets it.

- [x] **Step 1: Failing tests:** `look_of_a_plain_world_takes_floor_from_open`;
  `look_of_the_builtin_punch_world_sets_punch`; `look_of_gece_is_the_default_look`;
  `a_new_look_reaches_the_running_side_once`; `the_same_look_is_not_sent_again`;
  `a_side_started_later_gets_the_last_look`.
- [x] **Step 2: Run, watch fail:** `node ~/.claude/bin/heavy-run.mjs -- cargo test -p plith --bin plith osd`
- [x] **Step 3: Implement**; run: pass.
- [x] **Step 4: Commit:** `feat(app): send the pill look to the helper`

### Task 7: ADR, status, checks

**Files:**
- Create: `docs/decisions/0041-one-volume-look.md` (Context, Decision, Rejected, Consequences)
- Modify: `docs/decisions/0039-film-mode.md` (status: slim seal superseded by 0041),
  `docs/decisions/0029-one-indicator-per-change.md` (status: the seal draws the island brief
  since 0041), `docs/plans/active/osd-r6.md` (one line: seal form superseded by 0041),
  `docs/STATUS.md` (one bullet: one volume look, protocol v5, helper reinstall owed, console owed)

- [x] **Step 1:** Write the ADR and notes; no em dash.
- [x] **Step 2: Checks:** `node scripts/structure-check.mjs`;
  `node ~/.claude/bin/heavy-run.mjs -- cargo clippy --workspace --all-targets -- -D warnings`;
  `node ~/.claude/bin/heavy-run.mjs -- cargo test --workspace`
- [x] **Step 3: Commit:** `docs: one volume look decision`

### Task 8: Ask, install, console (Berke)

- [x] **Step 1: Ask Berke** whether to build and install the v5 helper now. Only on his yes:
  `scripts\build-osd.ps1`, then under sudo `scripts\install-osd.ps1 -Yes -Sha256 <hash>`.
  Without it the dev `plith.exe` cannot reach the installed v4 helper.
- [x] **Step 2: Console check by Berke** (never RDP, never a scripted mouse; minimize Warp):
  volume up, down and mute, plus one brightness step if a monitor allows it, in each scene:
  desktop in Hidden; desktop in another look; fullscreen film in Dia (YouTube), playing and
  paused; a game. Compare side by side: same place, shape, contents, colours and motion.
  Read the `motion` lines (`plith.log` for the island, `plith-osd.log` for `osd-show` and
  `osd-hide`): 240 fps, 0 to 1 hitches each.
- [x] **Step 3:** Record in `docs/quality/<date>-one-volume-look-console.md`; update STATUS.
- [x] **Step 4: Commit:** `docs: one volume look console record`
