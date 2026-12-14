# Tasks: Procedural lunar terrain in perspective

**Input**: Design documents from `specs/052-terrain-view/`

**Tests**: test-first (constitution IV).

## Phase 1: Foundational

- [X] T001 Test then add `Terrain::surface` (data-model.md `Surface.height`, `Surface.slope`),
  prefiltered by footprint, analytic slope, in `crates/apollosim-sim/src/terrain.rs`
- [X] T002 [P] Test then add the Sun (`SUN_ELEVATION`, `sun()`) in `crates/apollosim-sim/src/moon.rs`
- [X] T003 [P] Test then add `Pixels::set_pixel` in `crates/apollosim-tui/src/widgets/canvas.rs`

## Phase 2: User Story 1 - See the surface from the LM (P1)

- [X] T004 [US1] Tests: horizon row at 100 m, 2 km, 15 km; sky only when looking up; blended
  horizon pixels; in `crates/apollosim-tui/src/widgets/terrain_view.rs`
- [X] T005 [US1] Implement `TerrainView` (data-model.md `Camera.position`, `Camera.attitude`,
  `Camera.fov`) per `contracts/terrain-view-api.md` in
  `crates/apollosim-tui/src/widgets/terrain_view.rs`, exported from `widgets/mod.rs`

## Phase 3: User Story 2 - Read the relief from the sunlight (P1)

- [X] T006 [US2] Tests then shading: sunward crater wall brighter, flat ground mid-grey, in
  `crates/apollosim-tui/src/widgets/terrain_view.rs`

## Phase 4: User Story 3 - West crater (P2)

- [X] T007 [US3] Tests then West crater and its boulder field in
  `crates/apollosim-sim/src/terrain.rs`; re-pin the runs whose radar sees it in
  `crates/apollosim-sim/src/simulation.rs`

## Phase 5: Polish

- [X] T008 Benchmarks of the view (approach, 150 m) in `crates/apollosim-tui/benches/half_blocks.rs`
- [X] T009 READMEs, sources, CHANGELOG; gates (fmt, clippy, tests, CI=true, layering, deny,
  coverage, screenshots AE 0)

## Dependencies

T001–T003 → US1 → US2; US3 after T001; T008, T009 last.
