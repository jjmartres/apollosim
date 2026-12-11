# Tasks: Widget library from the mock-ups

**Input**: Design documents from `specs/012-widget-library/`
**Prerequisites**: plan.md, spec.md, research.md, data-model.md, contracts/, quickstart.md

**Tests**: included (test-first, constitution IV). For each widget, the snapshot and edge tests
are written first and fail (no snapshot, no type) before the widget exists. The mock-up
regression is a byte comparison with the baseline exported from `main` (research.md R4).

## Format: `[ID] [P?] [Story] Description`

## Phase 1: Setup

- [X] T001 Export the mock-up baseline from the unchanged code: 12 HTML files in the session scratchpad (research.md R4)
- [X] T002 Add `insta = "1.49.0"` to `[dev-dependencies]` in crates/apollosim-tui/Cargo.toml and run `cargo deny check licenses` if available

## Phase 2: Foundational

- [X] T003 Create crates/apollosim-tui/src/widgets/mod.rs with module docs and a test helper shared by the snapshot tests:
  - it renders a widget into a fixed-size `Buffer` for each `Flavor` and asserts `insta::assert_snapshot!("<name>@<flavor slug>")`;
  - an edge helper renders into every area from 0×0 to 20×6 inside a 30×10 buffer pre-filled with a marker, and asserts that no cell outside the area changed (research.md R5).
  
  Declare `pub mod tone; pub mod widgets;` in crates/apollosim-tui/src/lib.rs.
- [X] T004 Implement `canvas::{bitmap, under, overlay}` in crates/apollosim-tui/src/widgets/canvas.rs, moved from the example, with unit tests: under a half-block cell, odd pixel height, clipping

## Phase 3: User Story 1 - Build a screen from ready-made widgets (Priority: P1) 🎯 MVP

**Goal**: eight themed widgets with four-flavor snapshots.

**Independent Test**: `cargo test -p apollosim-tui` (quickstart §1–§2).

- [X] T005 [US1] Tests first, then `Tone` in crates/apollosim-tui/src/tone.rs (data-model.md Tone)
- [X] T006 [US1] Tests first (snapshots ×4, edges), then `Pill` in crates/apollosim-tui/src/widgets/pill.rs (data-model.md Pill.text, Pill.outside; research.md R2)
- [X] T007 [US1] Tests first, then `Panel` in crates/apollosim-tui/src/widgets/panel.rs (data-model.md Panel.accent, Panel.focused)
- [X] T008 [US1] Tests first, then `StatusLight` in crates/apollosim-tui/src/widgets/light.rs (data-model.md StatusLight.lit, StatusLight.warning, StatusLight.width)
- [X] T009 [US1] Tests first, then `Register` in crates/apollosim-tui/src/widgets/register.rs; the unknown-character test is included (data-model.md Register.text, Register.background)
- [X] T010 [US1] Tests first, then `HalfBlocks` in crates/apollosim-tui/src/widgets/canvas.rs (data-model.md HalfBlocks.pixel)
- [X] T011 [US1] Tests first, then `Gauge` in crates/apollosim-tui/src/widgets/gauge.rs; ratios -0.5, 0, 0.5, 1 and 1.5, and NaN (data-model.md Gauge.ratio)
- [X] T012 [US1] Tests first, then `Tape` in crates/apollosim-tui/src/widgets/tape.rs (data-model.md Tape.value, Tape.step)
- [X] T013 [US1] Tests first, then `Timeline` and `Entry` in crates/apollosim-tui/src/widgets/timeline.rs; the empty-list test is included (data-model.md Timeline.entries)
- [X] T014 [US1] Add the usage example to the docs of crates/apollosim-tui/src/widgets/mod.rs (panel + two gauges + timeline, under 30 lines, compiled as a doc test, SC-005); re-export the widgets; review and accept every snapshot (`cargo insta review` or the `.snap.new` files)

## Phase 4: User Story 2 - The mock-ups are built from the library (Priority: P2)

**Goal**: the example uses the library and its output is unchanged.

**Independent Test**: quickstart §3–§4.

- [X] T015 [US2] Rebuild crates/apollosim-tui/examples/mockup.rs on `apollosim_tui::widgets` and `apollosim_tui::tone`. Delete its private copies, pass the same explicit colours (`Pill::outside`) and keep only scene drawing and the HTML export
- [X] T016 [US2] Export the 12 scenes again and compare them byte for byte with the T001 baseline. Any difference is a bug in the widget, not in the baseline. Record the result and the line count (SC-002, SC-003) in research.md (SC-003 revised after measurement)

## Phase 5: User Story 3 - Shared vocabulary for meaning (Priority: P3)

**Goal**: tones are documented and used everywhere.

**Independent Test**: `tone::tests` in the four flavors.

- [X] T017 [US3] Use `Tone` in `Timeline` entries and in the example's log; document the mapping in crates/apollosim-tui/src/tone.rs (FR-005)

## Phase 6: Polish

- [X] T018 [P] Update crates/apollosim-tui/README.md (widget list), CONTRIBUTING.md (snapshot review: `cargo insta review`, CI rejects unreviewed snapshots) and CHANGELOG.md `[Unreleased]`
- [X] T019 Run the gates (quickstart §5): fmt, clippy, tests, layering, coverage > 90%, deny
- [ ] T020 Commit (`Refs: APS-12`, no attribution), push, open the PR, wait for the 11 checks

## Dependencies

- T002 → T003 → T004 → T005…T013. T006 (`Pill`) comes before T008 (`StatusLight` uses `Pill`)
  and T012 (`Tape` uses `Pill`). T004 (`bitmap`) comes before T009 (`Register`).
- US1 → US2 (the example needs every widget) → US3 → Polish.

## Parallel Opportunities

- T007, T010, T011 and T013 touch different files once T006 is done.
- T018 can run alongside T019.

## Implementation Strategy

US1 alone gives future screens their building blocks. US2 is the proof that the widgets are
complete, and US3 closes the vocabulary. One PR.
