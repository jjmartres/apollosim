# Tasks: Agc trait and I/O contract

**Input**: the design documents in `specs/031-agc-trait/`

**Tests**: test-first (constitution IV). Each test task is written and seen failing before its
implementation.

## Phase 1: Setup

- [X] T001 Declare the modules `io` and `mock` in `crates/apollosim-agc/src/lib.rs`, with
  documented empty stubs, so that tests compile against them

## Phase 2: Foundational

- [X] T002 [P] Write tests for the I/O types in `crates/apollosim-agc/src/io.rs`:
  - neutral defaults (data-model.md `Sensors`, `Commands`);
  - `Jets` methods `with`, `fires` and `count`, with jets outside 1..=16 ignored
    (data-model.md `Commands.jets`).
- [X] T003 Implement in `crates/apollosim-agc/src/io.rs`, citing in doc comments each channel and
  bit given in data-model.md:
  - `Sensors`, `Imu`, `Cdu`, `LandingRadar`, `Crew`, `ModeControl` and `Clicks` (data-model.md
    `Sensors.*`);
  - `Commands`, `Engine`, `Trim`, `TrimDrive` and `Jets` (data-model.md `Commands.*`).

## Phase 3: User Story 1, one interface (P1)

**Goal**: an object-safe `Agc` trait.

**Independent test**: one function drives two implementations through `&mut dyn Agc`.

- [X] T004 [US1] Write a test in `crates/apollosim-agc/src/lib.rs`: a function taking
  `&mut dyn Agc` keys V16 and steps once. Run it on a local `Echo` implementation (whose display
  counts keys) and on `MockAgc`, and check that `Box<dyn Agc>` builds.
- [X] T005 [US1] Define the trait `Agc` (`key`, `display`, `step`) in
  `crates/apollosim-agc/src/lib.rs`, documented per `contracts/agc.md`.

## Phase 4: User Story 2, stand-in computer (P1)

**Goal**: a public `MockAgc`.

**Independent test**: the mock records keys and steps, and returns the preset commands and display.

- [X] T006 [US2] Write tests in `crates/apollosim-agc/src/mock.rs`:
  - recording when `log` is set, and none with `p00()` (data-model.md `MockAgc.log`);
  - preset `commands` and `display` returned;
  - `p00()` shows PROG 00.
- [X] T007 [US2] Implement `MockAgc` and `Step` in `crates/apollosim-agc/src/mock.rs`
  (data-model.md `MockAgc.*`).

## Phase 5: User Story 3, the application on the interface (P2)

**Goal**: `run` holds a `&mut dyn Agc`.

**Independent test**: app tests through `MockAgc`.

- [X] T008 [US3] Adapt and extend the tests in `crates/apollosim/src/app.rs`:
  - the harness passes a logging `MockAgc` and returns it;
  - the keypad tests read `agc.keys`;
  - 1 s at ×1 gives 50 steps of 20 ms with `Sensors::default()`;
  - a paused clock gives no steps;
  - a mock display (V16 N36) is drawn in the DSKY panel.
- [X] T009 [US3] Change `run` in `crates/apollosim/src/app.rs` to take `agc: &mut dyn Agc` in
  place of the keypad closure. In it:
  - step the agc with each clock step;
  - send `Flow::Keypad` inputs to `agc.key`;
  - copy `agc.display()` into `app.dsky` before each draw;
  - remove `idle()`.
- [X] T010 [US3] Fit `MockAgc::p00()` in `crates/apollosim/src/main.rs`.

## Phase 6: User Story 4, design record (P2)

- [X] T011 [P] [US4] Write `docs/adr/0001-agc-trait.md` and the index `docs/adr/README.md`. The
  record covers the context, the decision (R1–R6), the channel table, the omissions and the
  consequences.

## Phase 7: Polish

- [X] T012 Update `crates/apollosim-agc/README.md`, the crate docs in `lib.rs`, `CHANGELOG.md`,
  and `docs/roadmap.md` if it mentions ADRs.
- [X] T013 Run the gates:
  - fmt, clippy, tests (also with `CI=true`);
  - layering, `cargo deny`, coverage;
  - `scripts/screenshots.sh` with no diff;
  - the manual run from `quickstart.md`, with its results recorded.

## Dependencies

- Setup → Foundational → US1 → US2 → US3.
- US4 can be done at any time.
- T011 runs in parallel with everything else.
- T002 is parallel with nothing else in the same file.

## Implementation strategy

- **MVP**: US1 and US2, the library seam.
- **Then**: US3 wires the application, and US4 records the design.
