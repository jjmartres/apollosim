# Tasks: Mission select screen

**Input**: Design documents from `specs/071-mission-select/`

**Tests**: test-first (constitution IV): each story's tests come before its code.

## Phase 1: Setup

- [X] T001 Register the new modules: `pub mod mission;` in crates/apollosim-sim/src/lib.rs and `mod mission_select;` with its re-export in crates/apollosim-tui/src/widgets/mod.rs

## Phase 2: Foundational

- [X] T002 Write tests for the catalogue (nine phases in order 01–09, exactly one flyable = 05, `FIRST` = 4, flyable phases have difficulty 1–5 and non-zero minutes, others have no `flight`) in crates/apollosim-sim/src/mission.rs
- [X] T003 Implement `Phase` (data-model.md `Phase.number`, `Phase.name`, `Phase.programs`, `Phase.heading`, `Phase.briefing`, `Phase.flight`), `Flight` (data-model.md `Flight.difficulty`, `Flight.minutes`, `Flight.alarms`), `PHASES`, `Phase::flyable` and `FIRST` in crates/apollosim-sim/src/mission.rs

## Phase 3: User Story 1 - Choose and launch the powered descent (P1)

**Goal**: `apollosim` opens the screen; ↑↓/k j move; Enter on 05 opens the cockpit.

**Independent test**: start, Enter, cockpit with MET 000:00:00.

- [X] T004 [P] [US1] Write widget tests and snapshots (160×48 full in the four flavors, 120×36 compact, chosen row highlighted, briefing pills for 05) in crates/apollosim-tui/src/widgets/mission_select.rs
- [X] T005 [US1] Implement `MissionSelect` (Earthrise art via `HalfBlocks`, pixel title, subtitle, phase list, briefing with wrapped text and pills; layout rules of research.md R5) in crates/apollosim-tui/src/widgets/mission_select.rs
- [X] T006 [P] [US1] Write CLI/settings tests: no command gives `Screen::Missions`, `dsky` gives `Screen::Dsky` in crates/apollosim/src/cli.rs and crates/apollosim/src/settings.rs
- [X] T007 [US1] Add `Screen::Missions` as the default in crates/apollosim/src/settings.rs and adapt crates/apollosim/src/cli.rs
- [X] T008 [US1] Write app tests: first frame shows the select screen with 05 chosen; down/up/k/j move without wrapping; Enter launches into the cockpit in crates/apollosim/src/app.rs
- [X] T009 [US1] Implement the screen in the app (state `chosen`, header, footer, drawing through `MissionSelect`, navigation, launch) in crates/apollosim/src/app.rs

## Phase 4: User Story 2 - Coming soon (P1)

- [X] T010 [US2] Write tests: coming-soon rows and briefing without pills (widget), Enter on 06 keeps the screen (app) in crates/apollosim-tui/src/widgets/mission_select.rs and crates/apollosim/src/app.rs
- [X] T011 [US2] Implement the "coming soon" rendering and the Enter guard in crates/apollosim-tui/src/widgets/mission_select.rs and crates/apollosim/src/app.rs

## Phase 5: User Story 3 - Consistent keys and frozen clock (P2)

- [X] T012 [US3] Write tests: DSKY keys/space/+ do nothing and reach no computer; MET 000:00:00 after 10 s then launch; `t` saves the flavor; help lists the "Mission select" section; `--help` lists it; footer hints in crates/apollosim/src/app.rs and crates/apollosim/src/keys.rs
- [X] T013 [US3] Implement the key filtering, the frozen clock, `keys::SELECT_FOOTER` and the help section in crates/apollosim/src/app.rs and crates/apollosim/src/keys.rs
- [X] T014 [US3] Too-small terminal on the select screen shows the cockpit's message (test then code) in crates/apollosim/src/app.rs

## Phase 6: Polish

- [X] T015 [P] Add a `mission_select_160x48` criterion benchmark in crates/apollosim-tui/benches/
- [X] T016 [P] Update CHANGELOG.md, README.md, crates/apollosim-tui/README.md, docs/roadmap.md (APS-71 note)
- [X] T017 Run the gates: fmt, clippy, `CI=true cargo test`, scripts/check-layering.sh, cargo deny, scripts/coverage.sh, scripts/screenshots.sh (AE 0)

## Dependencies

T001 → T002 → T003 → US1 (T004–T009) → US2 (T010–T011) → US3 (T012–T014) → Polish. T004 and T006
can run in parallel.

## Implementation strategy

MVP = US1 (screen + launch); US2 and US3 complete the acceptance criteria in the same PR.
