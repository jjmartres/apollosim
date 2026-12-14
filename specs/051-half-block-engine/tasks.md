# Tasks: Half-block rendering engine

**Input**: Design documents from `specs/051-half-block-engine/`

**Tests**: test-first (constitution IV).

## Phase 1: Setup

- [X] T001 Add `criterion` as a dev-dependency and a `[[bench]] half_blocks` (harness false) in
  `crates/apollosim-tui/Cargo.toml`; check `cargo deny check`

## Phase 2: User Story 1 - Draw an image into a pixel canvas (P1)

**Independent test**: fill known samples, draw, read back the cells.

- [X] T002 [US1] Tests: sizes (data-model.md `Pixels.samples`), rounded 2×2 average, two pixels
  per cell, clipping, overlay over a drawn canvas, empty area, no reallocation on a smaller or
  equal resize, in `crates/apollosim-tui/src/widgets/canvas.rs`
- [X] T003 [US1] Implement `Pixels` (data-model.md `Pixels.cols`, `Pixels.rows`,
  `Pixels.samples`) per `contracts/pixels-api.md` in `crates/apollosim-tui/src/widgets/canvas.rs`,
  re-exported from `crates/apollosim-tui/src/widgets/mod.rs`

## Phase 3: User Story 2 - Know the frame budget is met (P1)

- [X] T004 [US2] Benchmark the 100×36 window through `HalfBlocks` and `Pixels` in
  `crates/apollosim-tui/benches/half_blocks.rs`; run it in release and record the times

## Phase 4: Polish

- [X] T005 TUI README (canvas, benchmark and its results), CHANGELOG; gates (fmt, clippy, tests,
  CI=true, layering, deny, coverage, screenshots AE 0)

## Dependencies

T001 → T002 → T003 → T004 → T005.

## Implementation strategy

MVP: US1 (the canvas); US2 proves the budget.
