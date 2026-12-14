# 0036 The island state carries the theme world and the accent

Date: 2026-12-11. Status: accepted; built 2026-12-14; details pinned by 0037; amends 0033 (its struct). Asked for by
desktop-shell: Berke picked the bar's look on 2026-12-11, the bar wears the active Plith world
on a plain surface, so it must know the world, the accent and when either changes.

**Context:** ADR 0033's struct tells a bar where the island is, not how it looks. A theme id is
`[a-z0-9-]{1,32}` (`ThemeId`). The accent a user picks (`accent.<id>`: a colour, the Windows
accent, or the pack's own flow) is solved per face against that face's backdrop
(`theme::registry::solve`), so "the resolved accent" differs between the open face, the
collapsed face and any other surface. A punch pack does not solve at all.

**Decision:**
- Three fields join the struct, and `layout` goes up by one:
  - `theme_id`: 32 bytes UTF-8, zero padded (the theme.ini `id`; 16 would cut a valid id).
  - `accent_wanted`: RGB, the accent **before** the solve: the pick, or the pack's flow when
    the pack is not adjustable, no pick is set, or a near-neutral Windows accent was swapped
    (`wanted_accent`).
  - `flow_collapsed`: RGB, the flow the collapsed pill draws, solved against the collapsed face.
- A world or accent switch is a field change: written on the UI thread and signalled like the
  others. A Windows accent change while `accent` follows Windows is one too.
- The bar solves `accent_wanted` against its own backdrop with the same `solve_accent` (shared
  through the kit, stage 2). Until then it may draw `flow_collapsed` as is.

**Rejected:**
- One "resolved accent": there is no single one, it depends on the backdrop it is solved for.
- A settings file the bar reads: it holds the pick, not the Windows accent at this moment nor
  the solve, and the bar would need a watcher of its own.

**Consequences:**
- Plith not running: the bar falls back to Gece (its own choice, desktop-shell).
- A new face or a new accent rule in Plith changes what `flow_collapsed` holds without a layout
  change; the field names stay the contract.
