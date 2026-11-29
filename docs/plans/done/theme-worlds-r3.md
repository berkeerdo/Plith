# Theme Worlds Plan 3 (Settings r2, Firn, Kablo, Şerit)

> A ticked box means the step was taken, not that nothing deviated.
> Deviations, deliberate omissions and decisions are in STATUS / journal.

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** the Görünüm section becomes a visual theme picker with Vurgu, Zemin, Özel and Sıfırla, the settings window gets the r2 refresh, and Firn, Kablo and Şerit ship as material packs with their own motion.

**Architecture:** this plan covers spec section 10 items 3 and 4 in two parts that merge separately. **Part A** (`feature/settings-r2`) is the settings window: pure display lists in `plith-core::sheet`, drawn by the `plith-sheet` render thread. **Part B** (`feature/theme-worlds`) first turns Halka's hard-coded art and timeline into pack data (`MaterialArt` with floor, edge and overlays; a timeline per `Signature`). Then it adds the three packs on that path.

**Tech Stack:** Rust 2024, `windows` crate (Direct2D, WinRT `UISettings`), PowerShell + System.Drawing for art scripts, Higgsfield `gpt_image_2_6` for art.

**Spec:** `docs/specs/2026-11-26-theme-worlds-design.md` (binding; sections 4 to 8 and 11). Mock: artifact `UQpu8w5MWVvn9diUWpZUjs`. Comps r2: `docs/design/themes/r2/`. Done before this plan: `plans/done/theme-packs.md` and `plans/done/halka-island.md`.

## Master's calls in this plan (Berke may overrule; cost if wrong in brackets)
- **Cards show the open island in miniature (Berke picked option A, 2026-11-27).** Spec 6 says a card shows the pack's `pill` raster. Halka's pill raster was dropped on 2026-11-27 (`691c43e`), Halka's collapsed face is Gece black, and each material's character sits on its bottom edge. So a card is the pack's whole open floor scaled down (or its colour gradient), with no pill. Numbers: `docs/design/settings/r2/gorunum.md`. [The card art function, Task A6.]
- **Zemin and Vurgu rows stay, dimmed, where a pack fixes them (Berke, 2026-11-27).** This overrides spec 5.1's "only when". The row keeps its label in `Muted`, has no controls, and a sub line names the reason. [Task A7.]
- **No pill rasters for new packs.** Firn, Kablo and Şerit have a `color` collapsed face, with stops measured from the comps' `*-pill.jpg`. Spec 4.1's `pill-*` file is struck in Task B1. [One manifest block per pack.]
- **Placement becomes pack data.** The new keys are `floor.anchor=x,y` (the floor pixel at 1x placed on the island's source point (width / 2, 33)), `edge.height=<DIP>`, and `overlay.<name>=<top|bottom>,x,y`. In that last key, x is DIP from the island's centre, and y is DIP from the source point (`top`) or from the island's bottom edge (`bottom`). Halka's `place.rs` constants move into its `theme.ini`. [The parser keys.]
- **Punch is a renderer rule.** With `flow.style=punch`, every `Ink::Flow` fill, stroke, station, trace, meter and seek draws as a row of round holes in `ink.primary`. A hole is 3 DIP across (or the line thickness plus 1 when thinner), at a 5 DIP pitch along the long axis. A station becomes one 6 DIP hole. Core page builders do not change. [One render module.]
- **Signature constants** (Task B2; tuned only on the console with Berke):
  - `layers`: three bands drop 10 DIP into place, starting at progress 0.40, 0.55 and 0.70, each over 0.20 of progress.
  - `tension`: `wire-slack` fades out while `wire-taut` fades in, between progress 0.50 and 0.85.
  - `feed`: the floor slides in from the left between progress 0.10 and 0.80, ease out cubic.
  - Collapse runs the overlays in reverse, reusing Halka's `RISE_MS` and `RISE_STEP_MS`.
- **The Windows accent lives in `plith-system`** (`accent.rs`, which already allows `windows`). It adds features `UI_ViewManagement` and `Foundation`.
- **The card hover preview stays out** (spec 11 places it after the signatures exist). It is a follow-up in STATUS, not in this plan.

## Global Constraints
- Contrast bar per pixel inside `text_zone`: ink 7:1, muted 4.5:1, faint and flow 3:1 (flow skipped for `punch`). Failures are fixed in the art, never in the ink or the bar (spec 11).
- Raster budget per pack: 1 MB embedded, 9 MB decoded at 2x (ADR 0023; was 3 MB). Use 2x art from scale 1.5 up and 1x below (`TWO_X_FROM = 1.5`).
- The settings window keeps the Gece palette in every theme. Its station uses the active accent solved against Gece's floor, and Gece lime when the accent is near-neutral (`NEUTRAL_CHROMA = 0.03`).
- Settings keys `accent.<id>` (`#RRGGBB` or `windows`) and `floor.<id>` (adjustable packs only). Sıfırla removes the key. Changes apply live, with no save button.
- Window 760 x 560 DIP, rows 56, sidebar 176 with the 28 DIP icon and "Plith" in place of the title. Sections General, Görünüm, Idle, Osd, About.
- Labels: Turkish UI words upper-case with Turkish rules. Theme names are Plith words (`ŞERİT`, `FİRN`) in every language. Windows and Voicemeeter names use invariant rules.
- Bar: 240 fps at 240 Hz, 0 to 1 hitches per motion, measured in a console session only. Never move the mouse from a script. Builds and full suites run through `node ~/.claude/bin/heavy-run.mjs -- <cmd>`. Full suites run locally (the office VM cannot run D3D or WIC).
- Structure: 500 source, 800 test, 80 per function, `src/foo.rs` + `src/foo/bar.rs`, never `mod.rs`.
  - Do not grow `settings.rs` (494), `list.rs` (449), `paint.rs` (445), `render_pages.rs` (480), `tests/material.rs` (764) or `state/sheet.rs` (432). New code goes in new submodules.
- No em dash anywhere. Code, docs and commits in English. Conventional Commits, no AI attribution. Ask before every commit to `main` and every push.
- Every regenerated output (renders, art cuts) goes to a fresh, uniquely named folder. Never `rm` a variable or glob path.

## Review Focus
1. **Per-theme picks.** A user sets Vurgu on Kablo, switches to Firn, then back: Kablo's accent is still there, and Sıfırla on Firn does not touch `accent.kablo` (Task A7 `reset_touches_only_active_theme`).
2. **A migrated user** (`theme=york`) opens Görünüm. The GECE card is selected and Zemin shows `#1C2420` as the Özel pick. Sıfırla writes a file without `floor.gece`, and the island returns to Gece's own floor (Task A7 `york_user_resets_to_gece`).
3. **The Windows accent changes** while the island is open and Vurgu is on `windows`. The island and the station recolour on the next frame. A near-neutral Windows accent shows the pack default, and the row says why (Task A9 `windows_accent_change_reaches_island`, `neutral_windows_accent_falls_back`).
4. **A half-typed hex in Özel** (`#1C5`, `zz`) changes nothing. Esc restores the colour before the field opened, and Enter on a valid hex applies it (Task A8 `partial_hex_changes_nothing`, `esc_restores_previous`).
5. **A theme switch mid-motion between new signatures** (Firn expanding, switch to Şerit). There is no stale edge strip or floor offset, and the new signature starts from its open rest, not mid-timeline (Task B3 `switch_mid_layers_to_feed_is_clean`).

---

## Part A: Settings r2 (branch `feature/settings-r2` from `main`)

### Task A1: Mock Görünüm and get Berke's pick
**Files:** Create: a review page (artifact) and `docs/design/settings/r2/gorunum.md` (the picked layout in numbers).

- [x] **Step 1:** Extend the settings r2 mock with the Görünüm section at true size (760 x 560, Gece). It needs five cards in one row (the card rule above) with name and blurb, plus the Vurgu row (pack default, swatches, WINDOWS, ÖZEL, SIFIRLA, and the muted shift line "Okunsun diye biraz açıldı"). Draw it twice: Zemin row on Gece, and Halka selected (no Zemin row). The Özel field opens under Vurgu, with a hue strip, an S/L square with the unreachable part greyed, and a hex box. Use the comp rasters for the card floors.
- [x] **Step 2:** Publish it on Berke's private page. **Stop until Berke picks.** Record every DIP number of the picked layout in `gorunum.md` (card size and gap, swatch size, field rects). Later tasks read their numbers from there.

### Task A2: 760 x 560 window, rows 56, brand sidebar
**Files:**
- Modify: `crates/plith-core/src/sheet.rs:34-36`, `sheet/layout.rs`, `crates/plith-shell/src/sheet_window.rs:44`.
- Update: the 840/640 test and example sites listed in the code map: `plith-render/src/sheet/tests.rs`, `plith-render/tests/sheet.rs`, `plith-shell/src/sheet_window/tests.rs`, `examples/render_sheet.rs`, `render_pages/halka_states.rs` and `sheet/tests.rs`.

**Interfaces:**
- Produces: `SHEET_W = 760.0`, `SHEET_H = 560.0`, and in `layout.rs`: `SIDE_W = 176.0`, `X = 204.0`, `R = 732.0`, `ROW = 56.0` (every row, with or without a sub line), `FIRST_ROW = 92.0`.
- Sidebar: icon 28 DIP at (20, 20), "Plith" beside it, section entries 34 high. The selected entry gets a `FloorHigh` fill and a 6 DIP `Flow` square.

- [x] **Step 1: failing tests** in `sheet/tests.rs`:
  - `fits_760_by_560`: every target and node of every section lies inside the window in every language.
  - `rows_are_56`
  - `sidebar_has_brand_not_title`: no `SheetText::Title` node; an `Image` node of 28 DIP.
- [x] **Step 2:** `cargo test -p plith-core sheet`. Expected: FAIL. Implement, then PASS. Then `node ~/.claude/bin/heavy-run.mjs -- cargo test --workspace`.
- [x] **Step 3:** Commit `feat(sheet): 760 by 560 window and brand sidebar`.

### Task A3: Boxed segments, real switches, boxed buttons, fixed colours
**Files:** Modify: `crates/plith-core/src/sheet/controls.rs`, `crates/plith-core/src/draw.rs` (`Ink`), `crates/plith-render/src/palette` resolve site, and their tests.

**Interfaces:**
- Produces `Ink::Fixed([u8; 3])`, drawn as that colour in any palette, for swatches and cards.
- `Page::choice` draws a segment box: 1 DIP `Track` border, radius 6, padding 2. Each cell is mono label with 9 DIP side padding. The selected cell is an `Ink` fill (radius 4) with `Floor` text.
- `Page::toggle` draws a 36 x 20 switch: on is an `Ink` fill with a `Floor` knob on the right; off is a `Track` border with a `Muted` knob on the left. The `ON`/`OFF` words go away.
- `Page::button` is a `Track`-bordered box, radius 6, padding 7 x 12.
- Choice wrapping keeps `CHOICE_W` but wraps whole boxes.

- [x] **Step 1: failing tests:**
  - `choice_selected_cell_is_filled` (a `Fill` with `Ink::Ink` behind the picked word, `Floor` text on it)
  - `toggle_is_a_switch` (no ON/OFF text; knob x differs by 16 DIP between on and off)
  - `button_is_boxed`
  - render test `fixed_ink_draws_its_colour` (offscreen pixel equals the RGB within 2 levels)
- [x] **Step 2:** FAIL, then implement, then PASS. Update the fit budgets in `lang/sheet/fit.rs` for the box padding (labels may wrap, never shorten). Commit `feat(sheet): boxed segments and switches`.

### Task A4: Language list in the window
**Files:**
- Create: `crates/plith-core/src/sheet/list.rs` and `sheet/list/tests.rs`.
- Modify: `sheet/general.rs`, `sheet.rs` (`SheetView` gains `open_list: Option<u8>`), `sheet/keys.rs`, and `plith/src/app/sheet_side.rs`.

**Interfaces:**
- Produces `SheetAction::OpenList(u8)`, `SheetAction::CloseList` and `pub(super) fn dropdown(p: &mut Page, row: u8, t: f64, shown: &str, sub: &str, open: bool, items: Vec<Word>)`.
- Closed, the row is a 168 x 32 box showing "Otomatik" with the resolved language muted beside it.
- Open, the list is 200 wide, drawn over the rows below, with each language in its own name.
- Keys: up and down move, Enter picks, Esc closes. A click outside closes without a change.

- [x] **Step 1: failing tests:**
  - `language_row_is_one_box`
  - `open_list_shows_nine_items`
  - `arrow_enter_picks` (emits `SettingChange::Lang`)
  - `esc_closes_without_change`
  - `click_outside_closes`
- [x] **Step 2:** FAIL, then implement, then PASS. Commit `feat(sheet): language list in the window`.

### Task A5: Idle and About refresh
**Files:** Modify: `sheet/idle.rs`, `sheet/preview.rs`, `sheet/about.rs` (`ICON_DIP`), `sheet.rs:39-41`, and their tests.

**Interfaces:**
- `PREVIEW_SCALE = 0.84`. Cells form 3 columns x 2 rows, each `(R - X - 20) / 3` wide. The selected cell has a solid `Ink` border and a `FloorHigh` fill, with no inner square.
- Location and unit rows exist only while `settings.weather` is on.
- `ICON_DIP = 56.0`. The update state and its one button share one row (state left, button right).

- [x] **Step 1: failing tests:**
  - `previews_in_two_rows_of_three`
  - `weather_off_hides_location_and_unit` (rows 5 and 6 absent; focus walk skips them)
  - `weather_on_shows_them`
  - `about_icon_is_56`
  - `update_is_one_row`
- [x] **Step 2:** FAIL, then implement, then PASS. Commit `feat(sheet): idle previews and about refresh`.

### Task A6: Görünüm cards
**Files:**
- Modify: `sheet/look.rs`, `sheet.rs` (`ThemeCard`), and `plith/src/app/state/sheet.rs:353` (`theme_cards`; move it into a new `state/sheet/cards.rs`).
- Create: `crates/plith/src/app/card_art.rs` and `card_art/tests.rs`.

**Interfaces:**
- `ThemeCard { id: ThemeId, name: String, blurb: String, art: ArtId }`.
- `pub fn card_art(pack: &BuiltinPack, parsed: &Pack, scale: f64) -> Arc<ArtPixels>` scales the whole open floor to the thumbnail width in `gorunum.md` (87.2 DIP at aspect 1240 : 694, cropped from the top) with the island's bottom corners (radius 9) cut transparent. For a `color` floor it fills the two stops top to bottom.
- A card is the `Image`, then the name (upper-cased) and the blurb in the UI language (fallback `en`) below.
- Selected: a solid `Ink` border and a `FloorHigh` fill. A click emits `SettingChange::Theme(id)`. Each card is a focus target `Row(0, k)`.

- [x] **Step 1: failing tests:**
  - `five_slots_for_registry_cards` (cards come from `facts.themes` in registry order; two today)
  - `selected_card_has_ink_border`
  - `card_click_switches_theme`
  - `card_art_is_whole_floor` (Halka card centre pixel within 12 levels of `floor.mean`; the bottom corner pixel is transparent)
  - `gece_card_is_gradient`
  - fit test: every pack name and blurb fits the card width in every language (wrap to two lines allowed)
- [x] **Step 2:** FAIL, then implement, then PASS. Commit `feat(sheet): theme cards`.

### Task A7: Vurgu and Zemin rows with Sıfırla
**Files:**
- Create: `crates/plith-core/src/sheet/colour_row.rs` and `colour_row/tests.rs`.
- Modify: `sheet/look.rs`, and `SheetFacts` (gains `resolved: ResolvedTheme`, `picks: (Option<AccentPick>, Option<Rgb>)` and `pack: PackFacts { flow_default, swatches, flow_adjustable, floor_adjustable, floor_default }`).

**Interfaces:**
- `pub(super) fn colour_row(p: &mut Page, row: u8, t: f64, kind: ColourKind, facts: &SheetFacts)` with `enum ColourKind { Accent, Floor }`.
- Items:
  - the pack default (`Fixed` square)
  - up to 6 swatches
  - WINDOWS (accent only)
  - ÖZEL (opens the field, Task A8)
  - SIFIRLA, shown only while a pick is set; it emits `SettingChange::Accent(id, None)` or `Floor(id, None)`
- The square of the current pick has an `Ink` ring.
- Sub line: from `resolved.accent_shift`, `Lighter` gives "Okunsun diye biraz açıldı", `Darker` gives "Okunsun diye biraz koyulaştı", `Fallback` gives "Bu renk okunmuyor, tema rengi kullanılıyor". New `SheetText` entries in 8 languages.
- `floor_refused` shows "Bu zeminde yazı okunmuyor" on Zemin.
- Where the pack fixes a colour, the row stays dimmed: label `Muted`, no controls, sub line "Bu temanın zemini malzemenin kendisi, değişmez" (Zemin) or "Bu temada işaretin rengi malzemenin kendisi" (Vurgu). Berke's pick over spec 5.1.

- [x] **Step 1: failing tests:**
  - `halka_zemin_is_dimmed` (Zemin row has its reason line and no targets)
  - `gece_has_both`
  - `serit_has_both_dimmed` (a test pack with `flow.adjustable=false`)
  - `swatch_click_sets_accent`
  - `reset_only_when_pick_set`
  - `reset_touches_only_active_theme` (Review Focus 1)
  - `york_user_resets_to_gece` (Review Focus 2: parse `theme=york`, build Görünüm, assert the Zemin Özel ring is on `#1C2420`, apply SIFIRLA, `serialize` has no `floor.gece`)
  - `shift_line_follows_solve`
- [x] **Step 2:** FAIL, then implement, then PASS (`cargo test -p plith-core`; then the full suite through heavy-run). Commit `feat(sheet): accent and floor rows with reset`.

### Task A8: The Özel colour field
**Files:**
- Create: `crates/plith-core/src/theme/field.rs` and `field/tests.rs` (pure pixels), `crates/plith-core/src/sheet/colour_field.rs` and `colour_field/tests.rs` (layout, keys).
- Modify: `sheet/field.rs` (the hex box reuses the text field).

**Interfaces:**
- `pub fn hue_strip(w: u32, h: u32) -> ArtPixels`
- `pub fn sl_square(hue: f64, w: u32, h: u32, backdrop: &Backdrop) -> ArtPixels`: HSL. A pixel whose colour fails 3:1 against `backdrop` (`worst_contrast`) is blended 70% toward `#2B2824`, the spec 11 greying.
- `pub fn pick_at(hue: f64, s: f64, l: f64) -> Rgb`
- `SheetView` gains `field: Option<FieldState { kind: ColourKind, hue: f64, s: f64, l: f64, hex: String, before: Option<Rgb> }>`.
- Drag on the square or strip applies live (`SettingChange::Accent`/`Floor` with `AccentPick::Colour`).
- The hex box applies only on a full `#RRGGBB` (or `RRGGBB`) with Enter. Esc closes and re-applies `before` (or `None`).
- Regenerate the field art only when the hue or the backdrop changes.

- [x] **Step 1: failing tests:**
  - `hue_strip_ends_red`
  - `sl_square_greys_unreachable` (Halka backdrop: the white corner is greyed, the black corner is not)
  - `pick_at_round_trips_hex`
  - `drag_applies_live`
  - `partial_hex_changes_nothing` (Review Focus 4)
  - `esc_restores_previous`
  - `enter_applies_valid_hex`
  - `sl_square_120_px_under_2_ms` (release, `#[ignore]` locally; it times one 2x regeneration)
- [x] **Step 2:** FAIL, then implement, then PASS. Commit `feat(sheet): custom colour field`.

### Task A9: Windows accent, live
**Files:**
- Create: `crates/plith-system/src/accent.rs` and `accent/tests.rs`.
- Modify: `crates/plith-system/Cargo.toml` (features `UI_ViewManagement`, `Foundation`), `crates/plith/src/app/state.rs:171` (feed `windows_accent`), and the app's WM_APP dispatch.

**Interfaces:**
- `pub struct AccentWatch`
- `AccentWatch::start(waker: impl Fn() + Send + 'static) -> windows::core::Result<Self>`: `UISettings::GetColorValue(UIColorType::Accent)` plus `ColorValuesChanged`, calling `waker` from the event.
- `AccentWatch::current(&self) -> Option<Rgb>`
- The app stores the value, and on a wake re-runs the theme path (`resolve`, `theme_paint`, `set_theme`, `refresh_sheet`) only when the value changed.
- A near-neutral Windows accent resolves to the pack default through the existing solve (spec 11).

- [x] **Step 1: failing tests:**
  - `windows_accent_change_reaches_island` (Review Focus 3: app test with a fake source; `Relayouter` records a new `ThemePaint` with the solved colour)
  - `neutral_windows_accent_falls_back` (`#808080` gives the pack default, `accent_shift == Fallback`)
  - `same_value_no_resend`
  - a live `#[ignore]` test that reads the real value once
- [x] **Step 2:** FAIL, then implement, then PASS. `node scripts/check-deps.mjs` passes. Commit `feat(system): follow the windows accent`.

### Task A10: Render set, Berke's look, merge
- [x] **Step 1:** Run `render_sheet` into a fresh folder: every section in tr and de, the language list open, Görünüm for Gece (both rows, field open), Halka (Vurgu, a shifted pick), and a york-migrated user. Inspect every PNG yourself first.
- [x] **Step 2:** Publish on Berke's private page. **Stop until Berke has looked.** Apply what he asks, then rerun Step 1.
- [x] **Step 3:** Run the checks: `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, the full suite through heavy-run, `node scripts/structure-check.mjs`, `node scripts/check-deps.mjs`, and a release build.
- [ ] **Step 4:** Do a console session with Berke: open settings, click each card with the island open, a swatch, WINDOWS (change the Windows accent in Windows Settings), Özel drag, SIFIRLA, and the language list with keys. (2026-11-28, partly: console motion with this build measured at 240 fps, 0 hitches; the Idle page reworked on Berke's word, `a771989`; the click list has no log evidence, see `journal/2026-11.md`.)
- [x] **Step 5:** Update STATUS and ROADMAP. **Ask before merging** to `main` and pushing.

---

## Part B: Firn, Kablo, Şerit (branch `feature/theme-worlds` from `main` after Part A merges)

### Task B1: Material as pack data (no visible change)
**Files:**
- Modify: `crates/plith-core/src/theme/pack.rs`, `pack/parse.rs` (keys), `crates/plith-core/src/material/art.rs`, `material/place.rs`, `crates/plith/src/app/material_art.rs:38-46`, `crates/plith-render/src/paint/material.rs`, `crates/plith-render/tests/pack_contrast.rs`, `themes/halka/theme.ini`, and spec 4.1/4.2 (new keys; `pill-*` struck).
- Create: `pack/placement.rs` (keeps `pack.rs` under 500).

**Interfaces:**
- `Pack` gains `placement: Placement { anchor: (f64, f64), edge_height: Option<f64>, overlays: Vec<OverlayAt { name: String, from: Edge, x: f64, y: f64 }> }` with `enum Edge { Top, Bottom }`.
  - Every name in `motion.overlays` must have an `overlay.<name>` line, or the pack is refused.
  - `edge.height` must be present when the pack ships `edge-*` files, and absent otherwise.
- `MaterialArt { floor: Arc<ArtPixels>, edge: Option<Arc<ArtPixels>>, overlays: Vec<Arc<ArtPixels>> }`, in `motion.overlays` order.
- `material_art::load` reads file names from the parsed pack: `floor-1x`, `edge-1x`, `<overlay>-1x` and their 2x forms.
- `ThemePaint` gains `placement: Arc<Placement>`, `signature: Signature` and `flow_style: FlowStyle`.
- Halka's `theme.ini` gains `floor.anchor=320,33.23`, `overlay.ring-1=top,-109,-8.23`, `overlay.ring-2=top,-149,21.77`, `overlay.ring-3=top,-177,61.77` and `overlay.disc=top,-69,-33.23`. `place.rs` keeps only `source_point` and `reveal_radius`.
- `pack_contrast` reads floor sizes from the decoded files and excludes the bottom `edge.height` from the zone.

- [x] **Step 1: failing tests:**
  - `placement_parses` and `overlay_without_place_refused`
  - `edge_files_need_height`
  - `halka_places_match_old_constants` (equal to the removed constants)
- [x] **Step 2:** FAIL, then implement, then run every existing Halka test unchanged (`plith-render` `tests/material.rs`, `thread/tests/material*`, `pack_contrast`). Expected: PASS with no expected value edited. Commit `refactor(core): material placement as pack data`.

### Task B2: A timeline per signature
**Files:**
- Modify: `crates/plith-core/src/material.rs` (dispatch).
- Create: `material/rings.rs` (move the current timeline), `material/layers.rs`, `material/tension.rs`, `material/feed.rs`, each with tests under `material/tests/`.

**Interfaces:**
- `MaterialLayers { reveal: Reveal, overlays: [Overlay; MAX_OVERLAYS], floor_dx: f64, pill: f32 }`, with `MAX_OVERLAYS = 4`, `Overlay { alpha: f32, dy: f64 }` and `enum Reveal { Circle(f64), Full }`.
- `MaterialMotion::new(signature: Signature)` and `set_signature(&mut self, Signature)`, which resets to the open or collapsed rest without a timeline.
- `MaterialLayers::open(sig)` and `collapsed(sig)`. `layers` and `tension` rest open with their overlays at alpha 1 (the edge is the world). `rings` rests at 0.
- `content_gate` keeps Halka's rule (no overlay mid-motion). `idle_look_alpha` and `morph_progress` stay.
- Constants as in the master's calls above.

- [x] **Step 1: failing tests:**
  - for each of `layers`, `tension` and `feed`: `at_rest_open_and_collapsed`, `in_order_at_listed_progress`, `collapse_mid_expand_starts_from_current`, `reopen_replays_only_below_ten_percent`, `page_switch_does_not_replay`
  - plus `feed_floor_dx_eases_in` (dx = -width at progress 0.10, 0 at 0.80)
  - and `set_signature_resets_to_rest`
  - All existing `rings` tests pass unchanged after the move.
- [x] **Step 2:** FAIL, then implement, then PASS. Commit `feat(core): layers, tension and feed timelines`.

### Task B3: Paint edge, overlays at their places, floor offset
**Files:**
- Modify: `crates/plith-render/src/paint/material.rs` (split: new `paint/material/edge.rs`), `crates/plith-render/src/thread/run/material.rs` (`note_theme` passes the signature).
- Create: `crates/plith-render/tests/material_worlds.rs` (not in `tests/material.rs`, which is at 764).

**Interfaces:**
- Draw order inside the clip:
  1. the floor at `floor_dx`;
  2. the edge, at y = island bottom minus `edge.height`, stretched to the island width by mirror extend;
  3. the overlays at `Placement` plus `dy`, with alpha;
  4. pages, as today.
- `Reveal::Full` skips the circle clip. Bitmaps are built once per `ThemePaint`, with no allocation per frame.

- [x] **Step 1: failing tests** with 1 x 1 fake packs for each signature:
  - `edge_follows_bottom_while_growing`
  - `overlay_bottom_anchor`
  - `feed_floor_offset_left`
  - `switch_mid_layers_to_feed_is_clean` (Review Focus 5)
  - `halka_frames_unchanged` (the pixels of the existing Halka render fixture)
- [x] **Step 2:** FAIL, then implement, then PASS through `node ~/.claude/bin/heavy-run.mjs -- cargo test -p plith-render`. Commit `feat(render): edge, placed overlays and feed`.

- [x] **Step 3 (A10 look, 2026-11-27):** `card_art` composes the open rest: the floor, then the edge and the overlays at `Placement` with `MaterialLayers::open(sig)` alpha and `dy`, scaled to the thumbnail. Halka rests with its rings faded out, so its card stays the plain fabric; the edge packs (Firn, Kablo, Şerit) show their edge. Tests `edge_pack_card_shows_edge` (a 1 x 1 fake pack: a bottom pixel is the edge colour) and `halka_card_unchanged`. Commit `feat(app): cards show the open rest`.
### Task B4: Punch flow style
**Files:**
- Create: `crates/plith-render/src/punch.rs` and its test file.
- Modify: `crates/plith-render/src/list.rs` (one call at the `Ink::Flow` sites; no growth past 460), `crates/plith-render/src/live.rs` (trace, meter, seek), and `Painter::set_theme` (keep `flow_style`).

**Interfaces:**
- `pub(crate) fn holes_along(rect: Rect, pitch: f64) -> impl Iterator<Item = (f64, f64, f64)>` (centre x, centre y, radius) per the punch rule above.
- Holes fill with `ink.primary`.

- [x] **Step 1: failing tests:**
  - `holes_along_horizontal_and_vertical` (count, pitch 5, diameter rule)
  - offscreen: `punch_ruler_is_holes` (pixels between holes are floor, not flow)
  - `punch_station_is_one_hole`
  - `fill_style_unchanged` (Gece fixture pixels)
- [x] **Step 2:** FAIL, then implement, then PASS. Commit `feat(render): punched levels`.

### Task B5: Firn, Kablo and Şerit art
**Files:**
- Create: `docs/design/themes/<id>/make-<id>.ps1` and `README.md` for `firn`, `kablo` and `serit`. Script output goes into `crates/plith-core/themes/<id>/`.

- [x] **Step 1: Ask Berke** for the credit budget, then generate with Higgsfield `gpt_image_2_6`.
  - Quality high, 1920 x 1264 (3 px per DIP, as Halka), no text in the prompt, the comp `*-floor.jpg` as reference.
  - Firn: snow face plus 3 layer bands.
  - Kablo: gutta-percha face, plus a taut and a slack wire-and-copper strip.
  - Şerit: cream tape, wide enough to feed (the floor art at 2 x the island width).
  - Show Berke the raw picks. **Stop until he picks.**
- [x] **Step 2:** Each script is run as `pwsh -File make-<id>.ps1 -In <picks> -Out <new folder>`. It writes:
  - the floor, the edge and the overlays at 1x and 2x (256-colour PNG where noise allows);
  - the `floor.mean`, `lum_min` and `lum_max` of the text zone, and the collapsed stops from the comp pill;
  - the sizes against 1 MB embedded and 3 MB decoded.
  - If the text zone fails the bar per pixel, the script tones the art inside the zone and records how (spec 11).
- [x] **Step 3:** Copy into the pack folders. Commit `feat(design): cut the firn, kablo and serit art`. (Done as `93c4574` with 14 DIP strips; Berke on 2026-11-29 asked for the comps' strip height with text kept clear, so Task B5b and Step 4 follow. Decoded budget amended to 9 MB per pack at 2x, Ruling B14 in the SDD ledger.)
- [x] **Step 4 (after B5b):** Re-cut the Firn bands and Kablo wires at the comps' height (about 36 to 40 DIP, inside `floor.reserve_bottom`), mirror-padded to at least 664 DIP wide so a 1.05 overshoot island never shows their ends. Re-measure contrast, sizes and the composites. Commit `feat(design): firn and kablo strips at comp height`. (Done `3950397`: bands 38 DIP, cable 30 DIP.)

### Task B5b: Keep text above the bottom strip (Berke, 2026-11-29)
**Files:**
- Modify: `crates/plith-core/src/theme/pack.rs` / `pack/parse.rs` or `pack/placement.rs` (key), the page layout code that places the footer and the lowest rows (audio `layout.rs`, `tabbar.rs` footer, any page whose content reaches the bottom), and the code that passes the pack to page builders.
- Create: tests next to the layout code.

**Interfaces:**
- New manifest key `floor.reserve_bottom=<DIP>` (default 0, must be 0 or above and below 120). It is pack data like `edge.height`.
- Page builders receive the reserve and keep every text, mark and control at or above `island height - reserve`. The audio footer moves up by the reserve; the content cap shrinks by the same amount (rows past it behave as today when they exceed the cap).
- With reserve 0 every page is pixel-identical to today.

- [x] **Step 1: failing tests:**
  - `reserve_parses` (absent = 0, a value, a negative value refused)
  - `audio_footer_clears_reserve` (footer label bottom at or above height - reserve - 2, for the shortest and tallest audio page)
  - `every_page_clears_reserve` (no text node of any open page below height - reserve, reserve 40)
  - `zero_reserve_unchanged` (existing layout tests and the Gece and Halka render fixtures pass with no expected value edited)
- [x] **Step 2:** FAIL, then implement, then PASS. Commit `feat(core): pack reserve below the content`. (Done `0668aa9`.)

### Task B6: The three packs
**Files:**
- Create: `crates/plith-core/themes/{firn,kablo,serit}/theme.ini`.
- Modify: `theme/builtin.rs` (`BUILTIN: [BuiltinPack; 5]`) and `builtin/tests.rs`.

**Interfaces:**
- Values:
  - Ink from `contrast.mjs`: Firn ink `#0E1A2B`, muted `#34465E`, faint `#52647C`, flow `#1C5D99`; Kablo `#F3E6DA`, `#C4AE9E`, `#9C8574`, flow `#E0874A`; Şerit `#1E1610`, `#574634`, `#7A6650`, flow `#1E1610`.
  - Firn and Kablo: `flow.adjustable=true`, swatches checked at load. Şerit: `flow.style=punch`, `flow.adjustable=false`. All three: `floor.adjustable=false`.
  - Motion: `layers`, `tension`, `feed`.
  - Blurbs in 8 languages, written with the art (tr first, Berke reads them in Task B7).
  - Order in `BUILTIN`: gece, halka, firn, kablo, serit.

- [x] **Step 1: failing tests:**
  - `five_builtins_parse`
  - `builtin_ids_match_folders`
  - `each_pack_files_present`
  - `pack_contrast` (per pixel, 1x and 2x, all four material packs)
  - `lum_bounds_are_honest`
  - every swatch passes unchanged
  - the fit test for five names and blurbs
- [x] **Step 2:** FAIL, then implement, then PASS (full suite through heavy-run). Commit `feat(core): firn, kablo and serit packs`.

### Task B7: Render set, Berke's look, merge
- [x] **Step 1:** Generalize `render_pages --halka` into `--world <id> <new folder>` (in `render_pages/world_states.rs`; `render_pages.rs` must not grow). For each world, at 1x and 2x:
  - collapsed with Karot, Clock and Playing;
  - Hidden;
  - audio, media and welcome open;
  - the expand strip at progress 0 / 0.25 / 0.40 / 0.55 / 0.70 / 1.0;
  - the settings cards.
  Inspect every PNG yourself first.
- [x] **Step 2:** Publish. **Stop until Berke has looked**, then apply his changes and rerun. (2026-11-29: Berke looked, "önerilerinle devam edelim güzel gözüküyorlar": no changes, the eight look points stand as published.)
- [x] **Step 3:** Run the five checks of Task A10 Step 3. Ask before merging and pushing. (2026-11-29 at f744697: all five pass, 1905 tests, release build in a separate target dir because the running plith.exe locks target/release.)

### Task B8: Console measurement with Berke
**Files:** Create: `docs/quality/2026-11-XX-theme-worlds-motion.md`. Modify: STATUS, ROADMAP, this plan (banner, move to `plans/done/`).

- [x] **Step 1:** Berke is at the PC; `query session` shows console and the log has `remote false`. (2026-11-29: tscon from RDP, `>console`, `remote false`, 240 Hz.)
- [x] **Step 2:** Release build with the demo driver. Expand and collapse audio, media and welcome ten times each, for `--theme firn`, `kablo`, `serit` and `gece` (control). Do a live switch between two worlds while open. (Nine passes, ten for Gece, under the 75 s watchdog; the live switch has no log evidence, Berke moved on.)
- [x] **Step 3:** Record every `motion` line (fps, hitches, worst gap, draw and present ms) per theme, plus render wakes at rest for 60 s (allowed 2). (`quality/2026-11-29-theme-worlds-motion.md`; idle 1 wake per world.)
- [x] **Step 4:** If a world misses the bar, cut one step at a time and remeasure each: shorter overlay span, then no overlays, then a plain fade. Tune the constants only from what Berke saw, then rerun Step 2 once. (Not needed: the one 2-hitch Şerit collapse was a present stall and did not return in a rerun; Berke gave no look notes, so nothing was tuned.)
- [x] **Step 5:** Rewrite STATUS. Next is the R7 parity close, then 0.4.0, and the card hover preview as a follow-up. Commit `docs: theme worlds measured`.
