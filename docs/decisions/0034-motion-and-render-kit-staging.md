# 0034 The motion and render code becomes a shared kit, in three stages

Date: 2026-12-11. Status: accepted; not built. Asked for by desktop-shell (its ADR 0003), which
builds a menu bar on Plith's springs and render thread and depends on Plith by a pinned git rev.

**Context:** `plith-core` holds the springs, tuning, timeline, geometry, draw lists, scene and
theme packs, next to island features (brief, gate, shelf, pages, settings, setup). `plith-render`
holds the device, the composition target, the frame clock and text, but its loop is the island:
`thread/run/engine.rs` drives `IslandMotion`, pages, material, ambient and prewarm in one
`Engine`. Three shipped executables use `plith-render`: `plith`, `plith-osd` and `plith-setup`.
A split there touches the motion every user sees, and green tests cannot see a stutter.

**Decision:**
- **Stage 1, in Plith, ships alone:** the render thread splits into a generic frame loop (clock
  choice, vblank wait, present, GPU health and device recovery, frame times, motion reports)
  and a driver trait the loop calls per frame. The island engine becomes the first driver, in
  the same crate. No behaviour change. Before merge: every existing render test passes
  unchanged; a console motion run at the bar (240 fps at 240 Hz, 0 to 1 hitches) of the demo,
  the gate demo and an OSD show; the setup window started on this PC. It ships in a patch
  release after Berke ran it. This stage is desktop-shell's critical path.
- **Stage 2, in Plith's workspace:** two crates, `plith-kit-motion` (spring, tuning, timeline,
  motion stats, the generic parts of geometry, layout, draw and scene, theme palette and pack
  loader) and `plith-kit-render` (device, target, frame clock, text, `Paint`, the loop from
  stage 1). `plith-core` and `plith-render` depend on them and keep everything that names the
  island. Modules move one at a time, mechanically; a module that names the island stays,
  which the plan decides per module. desktop-shell pins a rev on the kit crates.
- **Stage 3, its own repository, by tag:** only when the kit has stood still, meaning
  desktop-shell moved its pin twice without needing a kit change, or Berke says so. Until then
  a separate repository makes every kit change two PRs and a pin bump inside Plith.
- The kit keeps Plith's MIT license and notice, the `windows` crate pin, toolchain, lints and
  `clippy.toml`. A kit API change that desktop-shell needs is a Plith PR, as desktop-shell 0003
  says.
- Each stage gets its own spec and plan; this ADR fixes only the order and the gates.

**Rejected:**
- Splitting `plith-render` and moving to a new repository in one step: a motion regression
  would arrive together with a crate move and a dependency change, and could not be bisected.
- A kit repository from day one (desktop-shell 0003's target, kept, only later): it doubles
  the review and release work while the API still moves.
- Copying the engine into desktop-shell: two engines drift, and the 240 fps bar is held in one
  place only.

**Consequences:**
- Plith carries a trait seam in its hottest loop. A dynamic call per frame is acceptable; if a
  motion run shows a cost, the driver becomes a generic parameter instead.
- Stage 1 competes with island-in-context work (film mode, quiet dot) for the console; its
  order against them is Berke's call.
- Crate names `plith-core` and `plith-render` stay, so no import churn in Plith's other crates
  until stage 2.
