# Tasks: Display fixes — round art, wrapped mission log, engine names

**Input**: Design documents from `specs/116-display-fixes/`

**Prerequisites**: plan.md, spec.md, research.md, data-model.md, quickstart.md

**Tests**: test-first (constitution IV): each story's tests are written and seen failing before
its code.

## Phase 1: Setup

- [X] T001 Add APS-116 [Bug] to epic APS-10 in docs/roadmap.md (story, acceptance, points) and
  an Unreleased "Fixed" section in CHANGELOG.md

## Phase 2: Foundational

- [X] T002 Add `cell_ratio` (default 2.0), `with_cell_ratio()` and `pixel_aspect()` to `Theme`
  per data-model.md `Cell ratio` in crates/apollosim-tui/src/theme.rs, with a unit test that the
  default aspect is exactly 1.0

## Phase 3: User Story 1 — the mission log shows whole messages (P1) 🎯 MVP

**Goal**: long entries wrap under the text column; the newest entries that fit are shown.

**Independent test**: render a `Timeline` with a long entry in a narrow area.

- [X] T003 [US1] Tests in crates/apollosim-tui/src/widgets/timeline.rs: a long entry wraps on
  continuation rows starting at column 13 with no word lost; more entries than fit keep the newest
  whole at the bottom; a too-small area shows the newest entry's first lines; a word longer than
  the column is split; the existing snapshots stay unchanged
- [X] T004 [US1] Implement wrapping and newest-that-fit selection in `Timeline::render` per
  data-model.md `Log entry` in crates/apollosim-tui/src/widgets/timeline.rs
- [X] T005 [US1] Pass every log line (not a `height / 2` tail) to `Timeline` in the three log
  panels of crates/apollosim/src/app.rs and the mock-up in crates/apollosim-tui/examples/mockup.rs;
  add an app test that a long CAPCOM call-out of the translunar phase is fully on screen

## Phase 4: User Story 2 — round things look round (P2)

**Goal**: half-block art follows the terminal's cell ratio.

**Independent test**: draw the art at a ratio of 2.57 and measure the discs.

- [X] T006 [P] [US2] Tests in crates/apollosim/src/caps.rs for `cell_ratio(columns, rows,
  pixel_width, pixel_height)`: 2.57 from the reported terminal, 2.0 for zero pixels, zero cells,
  and ratios outside [1, 4] (data-model.md `Cell ratio`)
- [X] T007 [US2] Implement `cell_ratio` and `probe()` (crossterm `terminal::window_size`, any error
  → 2.0) in crates/apollosim/src/caps.rs
- [X] T008 [US2] `App.cell_ratio` and `App.probe` in crates/apollosim/src/app.rs: probe at start and
  on `Event::Resize` when enabled (set by crates/apollosim/src/main.rs only), copy the ratio into
  the theme in `draw`; test that a disabled probe keeps 2.0
- [X] T009 [P] [US2] Test then scale the Earthrise art by the pixel aspect, the cache keyed on the
  ratio, in crates/apollosim-tui/src/widgets/mission_select.rs (the Moon's drawn rows × aspect
  match its columns at 2.57; snapshots unchanged at 2.0)
- [X] T010 [P] [US2] Test then scale the translunar map's vertical axis and discs in
  crates/apollosim-tui/src/widgets/cruise.rs
- [X] T011 [P] [US2] Test then scale the sextant view's vertical axis and discs in
  crates/apollosim-tui/src/widgets/optics_view.rs
- [X] T012 [P] [US2] Test then give the terrain `Camera` a vertical pixel scale (ray and
  projection) used by `TerrainView` in crates/apollosim-tui/src/widgets/terrain_view.rs

## Phase 5: User Story 3 — the log names the engine that fires (P3)

**Goal**: "S-IVB" for TLI, "SPS" for later CM burns.

**Independent test**: log lines of TLI and SPS engine events.

- [X] T013 [US3] Tests then `cruise_log_lines` (S-IVB up to `TLI_CUTOFF` + 60 s, SPS after) in
  crates/apollosim-tui/src/widgets/propulsion.rs, used by the translunar and entry log panels in
  crates/apollosim/src/app.rs

## Phase 6: Polish

- [X] T014 Document the cell ratio and the wrapped log in crates/apollosim-tui/README.md; mark
  APS-116 Delivered in docs/roadmap.md
- [X] T015 Run the gates: `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D
  warnings`, `cargo test --workspace`, `scripts/check-layering.sh`, `cargo deny check`; manual
  check per quickstart.md in tmux

## Dependencies

- T002 before T009–T012. US1 (T003–T005) and US3 (T013) are independent of T002.
- Within each story, tests before code.

## Parallel examples

- US2: T009, T010, T011, T012 touch different files once T002 is done; T006 alongside them.

## Implementation strategy

MVP is US1 (the cut CAPCOM call-outs); then US2 and US3; one pull request for the story.
