# Tasks: LPD reticle and window geometry

**Input**: Design documents from `specs/053-lpd-window/`

**Tests**: test-first (constitution IV).

## Phase 1: Foundational

- [X] T001 Test then add `Camera` (data-model.md `Camera.forward`, `Camera.right`, `Camera.up`,
  `Camera.focal`) and `TerrainView::aim` in `crates/apollosim-tui/src/widgets/terrain_view.rs`;
  the APS-52 tests unchanged

## Phase 2: User Story 1 - Look through the commander's window (P1)

- [X] T002 [US1] Tests: cabin outside the outline, view inside, whole outline fits; in
  `crates/apollosim-tui/src/widgets/window.rs`
- [X] T003 [US1] Implement `CommanderWindow` with the outline (data-model.md `Window outline`) per
  `contracts/window-api.md` in `crates/apollosim-tui/src/widgets/window.rs`, exported from
  `widgets/mod.rs`

## Phase 3: User Story 2 - Read the LPD angle (P1)

- [X] T004 [US2] Tests: marker at the agc's `lpd_angle` within one pixel, no marker behind or
  outside; in `crates/apollosim-tui/src/widgets/window.rs`
- [X] T005 [US2] LPD scale, horizontal line, labels, site marker in
  `crates/apollosim-tui/src/widgets/window.rs`

## Phase 4: Polish

- [X] T006 Window benchmark in `crates/apollosim-tui/benches/half_blocks.rs`; snapshots
- [X] T007 SRC-29 in `docs/sources.md`, tui README, CHANGELOG, roadmap note; gates

## Dependencies

T001 → US1 → US2 → T006, T007.
