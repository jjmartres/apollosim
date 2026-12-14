# Tasks: Low-altitude effects

**Input**: Design documents from `specs/055-low-altitude/`

**Tests**: test-first (constitution IV).

## Phase 1: Foundational

- [X] T001 Tests then the LM shape and `occludes` (data-model.md `Shape`) in
  `crates/apollosim-sim/src/shape.rs`

## Phase 2: User Story 2 - The LM's shadow (P1)

- [X] T002 [US2] Tests then `TerrainView::shadow` in `crates/apollosim-tui/src/widgets/terrain_view.rs`

## Phase 3: User Story 1 - Blowing dust (P1)

- [X] T003 [US1] Tests then `TerrainView::dust` (data-model.md `Dust.thrust`, `Dust.time`) in
  `crates/apollosim-tui/src/widgets/terrain_view.rs`
- [X] T004 [US1] [US2] Tests then pass-through in `crates/apollosim-tui/src/widgets/window.rs`

## Phase 4: Polish

- [X] T005 Benchmark in `crates/apollosim-tui/benches/half_blocks.rs`; READMEs, `docs/sources.md`,
  CHANGELOG, roadmap note; gates

## Dependencies

T001 → T002 → T003 → T004 → T005.
