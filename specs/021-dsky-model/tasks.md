# Tasks: DSKY display model

**Tests**: test-first.

## Phase 1: Setup

- [X] T001 Add `pub mod dsky;` to `crates/apollosim-agc/src/lib.rs` and create `crates/apollosim-agc/src/dsky.rs` with the types of contracts/dsky.md (stubs)

## Phase 2: User Story 1 - Set and read the display (P1)

- [X] T002 [US1] Tests in `dsky.rs`:
  - `data-model.md` `Digit`: range and blank;
  - `data-model.md` `Pair`: number and text;
  - `data-model.md` `Register`: `from_value` with the exhaustive round-trip −99999..=99999, out of range refused, text, blank digit, blank sign;
  - `data-model.md` `Light`: 14 lights in panel order, labels and warnings;
  - `data-model.md` `Display`: blank default, each light alone, COMP ACTY separate.
- [X] T003 [US1] Implement them in `crates/apollosim-agc/src/dsky.rs`

## Phase 3: User Story 2 - Flashing (P2)

- [X] T004 [US2] Test: flashing set and cleared, digits unchanged; implement `Display.flashing` (`data-model.md` `Display`)

## Phase 4: Polish

- [X] T005 Crate doc in `lib.rs`, `crates/apollosim-agc/README.md`, CHANGELOG
- [X] T006 Gates: fmt, clippy, tests, layering, deny, coverage (dsky.rs 100%)
- [X] T007 Commit, PR, CI
