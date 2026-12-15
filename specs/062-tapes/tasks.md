# Tasks: Altitude and altitude-rate tapes

**Input**: Design documents from `specs/062-tapes/`

**Tests**: test-first (requested): each story's tests are written before its code and must fail first.

## Phase 1: Setup

- [X] T001 Add `AltitudeMeter` (data-model.md `AltitudeMeter.altitude`, `AltitudeMeter.rate`), `ALTITUDE_COUNT`, `RATE_COUNT`, `Crew::mode_select_pgncs` and `Commands::altitude_meter` in crates/apollosim-agc/src/io.rs; fill the new fields where structs are built (mock, lib tests, simplified)

## Phase 2: Foundational

None.

## Phase 3: User Story 2 - The computer's meter output (Priority: P1)

**Goal**: R10's altitude meter drive from the simplified LGC.

**Independent Test**: `cargo test -p apollosim-agc altitude_meter`.

- [X] T002 [US2] Tests: nothing before ignition or away from PGNCS; rate then altitude 250 ms apart; counts match the computed altitude and rate; altitude extrapolated between navigation updates and never negative; reset when disabled, in crates/apollosim-agc/src/simplified/r10.rs
- [X] T003 [US2] Implement the R10 state and pass in crates/apollosim-agc/src/simplified/r10.rs and wire it into `Lgc::step` in crates/apollosim-agc/src/simplified/mod.rs

## Phase 4: User Story 1 - Moving tapes and source switch (Priority: P1)

**Goal**: the `TapeMeter` widget.

**Independent Test**: `cargo test -p apollosim-tui tape_meter`.

- [X] T004 [US1] Tests: `TapeReading::select` for each switch position with good and bad radar data (data-model.md `TapeReading.altitude`, `TapeReading.rate`, `TapeReading.source`); graduation ladder (data-model.md `Graduation.step`, `Graduation.nautical`) across 40,000/5,000/100 ft and above 99,999 ft; tick offset moves by a fraction of the spacing; rate pinned at ±700 ft/s; altitude held at 400 nmi; OFF flag; tiny areas; determinism, in crates/apollosim-tui/src/widgets/tape_meter.rs
- [X] T005 [US1] Implement `ModeSelect`, `TapeReading`, `Graduation`, the graduation functions and `TapeMeter::render` in crates/apollosim-tui/src/widgets/tape_meter.rs; export in crates/apollosim-tui/src/widgets/mod.rs
- [X] T006 [US1] Snapshot test of the widget in crates/apollosim-tui/src/widgets/tape_meter.rs
- [X] T007 [P] [US1] Benchmark `tape_meter_30x20` in crates/apollosim-tui/benches/half_blocks.rs

## Phase 5: Polish

- [X] T008 [P] Docs: CHANGELOG.md, crates/apollosim-agc/README.md, crates/apollosim-tui/README.md, docs/sources.md (usage + gap row "Tape meter markings and scale changes"), docs/roadmap.md notes
- [X] T009 Gates: fmt, clippy, tests, scripts/check-layering.sh, cargo deny, scripts/coverage.sh (> 90%), screenshots unchanged

## Dependencies

T001 → T002 → T003; T001 → T004 → T005 → T006, T007; T008 and T009 last. US2 and US1 meet only
through the `AltitudeMeter` type.

## Parallel examples

T007 and T008 can run side by side once T005 is done.

## Implementation strategy

MVP: US2 (the computer output) then US1 (the instrument); one pull request.
