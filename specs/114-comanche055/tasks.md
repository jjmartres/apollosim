# Tasks: Comanche055 and the command module (spike)

**Input**: specs/114-comanche055/ (plan.md, spec.md, research.md, data-model.md, quickstart.md)

**Tests**: test-first, as requested.

## Phase 1: Setup

- [X] T001 Add the upstream listing and the extracted map as crates/apollosim-rope/data/Comanche055.binsource and crates/apollosim-rope/data/Comanche055.map (research R1)

## Phase 2: Foundational

- [X] T002 Add the sources entry SRC-40 (Comanche055 octal listing) and the CM gaps in docs/sources.md

## Phase 3: User Story 1 — The CM's flown program, ready to run (P1)

**Goal**: Comanche055 loads, is checked, and boots on the emulator.

**Independent test**: `cargo test -p apollosim-rope` and the emulator boot test.

- [X] T003 [P] [US1] Write the tests in crates/apollosim-rope/src/tests.rs:
  - the file's SHA-256;
  - every bank's sum;
  - the image's SHA-256;
  - every map word against the rope, and the labels P40CSM, P61 and GOTOPOOH;
  - the map files kept apart from Luminary099's.
- [X] T004 [P] [US1] Write the boot test in crates/apollosim-agc/src/emulator/tests.rs: 1107 after a cold start, P00 after RSET and `V37E00E`, and the clock counting on `V16N36`.
- [X] T005 [US1] Implement `Rope::comanche055`, the `COMANCHE055` constant and the image checksum constant in crates/apollosim-rope/src/lib.rs, and `SourceMap::comanche055` in crates/apollosim-rope/src/source.rs (data-model.md Rope, SourceMap).
- [X] T006 [US1] Document both data files in crates/apollosim-rope/data/README.md.

## Phase 4: User Story 2 — A written plan for the CM side (P1)

**Goal**: ADR 0003 and the roadmap carry the decisions.

**Independent test**: each CM story's notes name its phase, computers, vehicle, instruments and sources.

- [X] T007 [US2] Write docs/adr/0003-command-module.md from research R1–R8 and list it in docs/adr/README.md.
- [X] T008 [US2] Update the APS-114, APS-112, APS-104 and APS-105 notes, and the CM-side order, in docs/roadmap.md.

## Phase 5: Polish

- [X] T009 [P] Update the READMEs of crates/apollosim-rope and crates/apollosim-agc, and CHANGELOG.md.
- [X] T010 Run the gates: fmt, clippy, tests, layering, deny, coverage and package (check the crate size).

## Dependencies

- T001 → T003, T004 → T005 → T006.
- T007 → T008.
- Everything → T010.
- US1 and US2 are independent.

## Parallel example

T003 and T004 can be written together; T009 can run beside T007.

## Implementation strategy

US1 first, since it proves the rope runs. Then the ADR, which records the proof.
