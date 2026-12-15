# Tasks: Propulsion, caution & warning and event log

**Input**: Design documents from `specs/064-propulsion-log/`

**Tests**: test-first (requested): each story's tests are written before its code and must fail first.

## Phase 1: Setup

None (no new dependency).

## Phase 2: Foundational

- [X] T001 Tests then `rcs::quantity` (percent of each system's load, held in 0–100; data-model.md `PropulsionReading.rcs`) in crates/apollosim-sim/src/rcs.rs

## Phase 3: User Story 1 - Propulsion gauges and the DES QTY light (Priority: P1)

**Goal**: the `PropulsionPanel` widget.

**Independent Test**: `cargo test -p apollosim-tui propulsion`.

- [X] T002 [US1] Tests: the switch selects the tank set, OFF blanks (data-model.md `PropulsionReading.quantities`, `PropulsionReading.monitor`), 95% top, thrust CMD/ENG (data-model.md `PropulsionReading.thrust`), RCS A/B, DES QTY light (data-model.md `PropulsionReading.des_qty`), tiny areas, determinism, in crates/apollosim-tui/src/widgets/propulsion.rs
- [X] T003 [US1] Implement `QuantityMonitor`, `PropulsionReading` and `PropulsionPanel` in crates/apollosim-tui/src/widgets/propulsion.rs; export in crates/apollosim-tui/src/widgets/mod.rs; snapshot

## Phase 4: User Story 2 - The event log (Priority: P1)

**Goal**: `events::EventLog` and its display lines.

**Independent Test**: `cargo test -p apollosim-sim events` and `cargo test -p apollosim-tui log_lines`.

- [X] T004 [US2] Tests: program change logged once with its MET, blank program ignored (data-model.md `Observation.program`), light on/off (data-model.md `Observation.lights`), engine start/stop (data-model.md `Observation.engine_on`), DES QTY (data-model.md `Observation.des_qty`), contact (data-model.md `Observation.contact`), repeats ignored, bound of 256 (data-model.md `Event.met`, `Event.kind`), in crates/apollosim-sim/src/events.rs
- [X] T005 [US2] Implement `Observation`, `EventKind`, `Event`, `EventLog` in crates/apollosim-sim/src/events.rs; declare in crates/apollosim-sim/src/lib.rs
- [X] T006 [US2] Tests then `LogLine` and `log_lines` (data-model.md `LogLine.time`, `LogLine.text`, `LogLine.tone`) in crates/apollosim-tui/src/widgets/propulsion.rs; snapshot of a log through `Timeline`

## Phase 5: Polish

- [X] T007 [P] Benchmark `propulsion_32x10` in crates/apollosim-tui/benches/half_blocks.rs
- [X] T008 [P] Docs: CHANGELOG.md, crates/apollosim-sim/README.md, crates/apollosim-tui/README.md, docs/sources.md (SRC-10 usage), docs/roadmap.md notes
- [X] T009 Gates: fmt, clippy, tests, scripts/check-layering.sh, cargo deny, scripts/coverage.sh (> 90%), screenshots unchanged

## Dependencies

T001 → T002 → T003; T004 → T005 → T006; T007–T009 last.

## Parallel examples

T001 and T004 touch different files and can run side by side; T007 and T008 too.

## Implementation strategy

US1 then US2, one pull request.
