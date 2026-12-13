# Tasks: Verb/noun processor (PINBALL subset)

**Tests**: test-first (constitution IV). Each test task is written and seen failing first.

## Phase 1: Setup

- [X] T001 Create `crates/apollosim-agc/src/simplified/{mod.rs,pinball.rs,nouns.rs}` with
  documented stubs, and declare `pub mod simplified` in `crates/apollosim-agc/src/lib.rs`.

## Phase 2: Foundational (noun formats)

- [X] T002 Write tests in `crates/apollosim-agc/src/simplified/nouns.rs`:
  - rendering of each format: octal; hours, minutes and centiseconds; VEL3, COMP ALT and POS7
    from SI; MIN/SEC limited to 59 59; 2INT with D3 blank;
  - rounding and ±99999 limits;
  - the N36 load validation (minutes and seconds below 60, no negatives);
  - the noun attributes (data-model.md `Formats`; research R1 and R2).
- [X] T003 Implement in `crates/apollosim-agc/src/simplified/nouns.rs`:
  - the noun table N09, N36, N60, N63, N64 and N68;
  - the formats;
  - the reading from the `Lgc` state (data-model.md `Lgc.alarms`, `Lgc.clock`, `Guidance.*`);
  - the storing of loaded values.

## Phase 3: User Story 1, display and monitor (P1)

- [X] T004 [US1] Write key-sequence tests in `crates/apollosim-agc/src/simplified/pinball.rs`,
  through the `Agc` trait:
  - V06 N36 at 1 h 2 min 3.45 s;
  - V05 N09 with the codes 1202, 0 and 1202;
  - V06 N63 from SI values;
  - V01 to V04 register placement, with the unused registers blanked;
  - V16 N36 refreshing on whole seconds only;
  - N then V order;
  - ENTR alone repeating the pair;
  - extra digits ignored;
  - a new VERB ending the monitor.
- [X] T005 [US1] Implement in `crates/apollosim-agc/src/simplified/pinball.rs` and `mod.rs`:
  - `Lgc` (data-model.md `Lgc.*`);
  - verb/noun entry;
  - display and monitor verbs;
  - the clock in `step`.

## Phase 4: User Story 2, loads (P1)

- [X] T006 [US2] Write tests in `crates/apollosim-agc/src/simplified/pinball.rs`:
  - V21 N09 octal;
  - V25 N36 decimal;
  - a short decimal value: OPR ERR, still pending;
  - octal into N36, and 8 or 9 in octal: OPR ERR;
  - minutes of 60: OPR ERR and recycle;
  - CLR;
  - V34, a new VERB, and PRO/V33 ending the load;
  - V32 restarting the load;
  - V21 N36 (partial HMS) and loads of display-only nouns: OPR ERR.
- [X] T007 [US2] Implement loads in `crates/apollosim-agc/src/simplified/pinball.rs`
  (research R3).

## Phase 5: User Story 3, errors, RSET and KEY REL (P1)

- [X] T008 [US3] Write tests in `crates/apollosim-agc/src/simplified/pinball.rs`:
  - unknown verb or noun;
  - a one-digit verb or noun;
  - an octal verb on a decimal-only noun, and V06 N09;
  - RSET;
  - `request_display` shown at once when the crew does not hold the DSKY, and held with KEY REL
    lit when it does;
  - KEY REL showing the waiting display, and ending a crew monitor.
- [X] T009 [US3] Implement the errors, RSET, KEY REL and `Lgc::request_display` in
  `crates/apollosim-agc/src/simplified/pinball.rs` and `mod.rs` (research R5).

## Phase 6: User Story 4, special verbs (P2)

- [X] T010 [US4] Write tests in `crates/apollosim-agc/src/simplified/pinball.rs`:
  - V35 after 1 s and after 6 s;
  - V36 fresh start, keeping the clock;
  - V37 to 00, with one digit, and to 99;
  - V57 setting `lr_updates`, and V36 clearing it.
- [X] T011 [US4] Implement V35, V36, V37 and V57 in
  `crates/apollosim-agc/src/simplified/pinball.rs` (research R4 and R6).

## Phase 7: User Story 5, the cockpit runs the computer (P2)

- [X] T012 [US5] Fit `Lgc::new()` in `crates/apollosim/src/main.rs`, and check the idle display
  is unchanged (PROG 00) with a test in `crates/apollosim-agc/src/simplified/mod.rs`.

## Phase 8: Polish

- [X] T013 Update the docs:
  - `crates/apollosim-agc/README.md`: the simplified computer, its verbs and nouns, the
    deviations;
  - `README.md`: a "Keying the computer" note with V16 N36 and V35;
  - `CHANGELOG.md`.
- [X] T014 Run the gates:
  - fmt, clippy, tests, `CI=true`, layering, deny, coverage;
  - the manual run from `quickstart.md`, with its results recorded;
  - the screenshots (expected unchanged).

## Dependencies

- T001 → T002/T003 → US1 → US2 and US3 → US4 → US5 → Polish.
- Every task touches `pinball.rs`, so they run one after the other.

## Implementation strategy

- **MVP**: US1, the displays and V16 N36.
- **Then**: loads, errors, special verbs, and fitting the computer in the cockpit.
