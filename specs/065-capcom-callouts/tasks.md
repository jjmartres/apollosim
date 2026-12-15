# Tasks: CAPCOM call-outs

**Input**: Design documents from `specs/065-capcom-callouts/`

**Tests**: test-first.

## Phase 1: Setup

None.

## Phase 2: Foundational

- [X] T001 Tests then `EventKind::Capcom` and `EventLog::record` in crates/apollosim-sim/src/events.rs (data-model.md `EventKind`)

## Phase 3: User Story 1 - Mission Control answers what happens (Priority: P1)

**Independent Test**: `cargo test -p apollosim-sim capcom`.

- [X] T002 [US1] Tests: each trigger and delay, other alarms ignored (data-model.md `Situation.alarm`), throttle down (data-model.md `Situation.thrust`), burn time and P64 (data-model.md `Situation.observation`), fuel cancelled by contact, once only, Apollo 11 replay within 5 s, in crates/apollosim-sim/src/capcom.rs
- [X] T003 [US1] Implement `Situation`, `Callout`, `latest_alarm`, `Capcom` in crates/apollosim-sim/src/capcom.rs; declare in crates/apollosim-sim/src/lib.rs

## Phase 4: User Story 2 - Call-outs in the mission log (Priority: P1)

- [X] T004 [US2] Tests then "CAPCOM: …" lines and tones in `log_lines`, snapshot update, in crates/apollosim-tui/src/widgets/propulsion.rs

## Phase 5: Polish

- [X] T005 [P] Docs: CHANGELOG.md, crates/apollosim-sim/README.md, crates/apollosim-tui/README.md, docs/sources.md (SRC-06 usage), docs/roadmap.md notes
- [X] T006 Gates: fmt, clippy, tests, scripts/check-layering.sh, cargo deny, scripts/coverage.sh, screenshots unchanged

## Dependencies

T001 → T002 → T003 → T004 → T005, T006.

## Implementation strategy

One pull request.
