# Tasks: DSKY standalone sandbox mode

**Tests**: test-first. Each test task is written and seen failing first.

## Phase 1: Foundational (layout)

- [X] T001 Write tests in `crates/apollosim-tui/src/layout.rs`:
  - `sandbox()`: full, compact or `None` by size (61×36, 120×26), with the regions inside the area,
    the panel centred and the footer on the last row (data-model.md `Sandbox.dsky`,
    `Sandbox.footer`);
  - the `TooSmall::sandbox` text naming both sizes.
- [X] T002 Implement `sandbox()`, `Sandbox`, `SANDBOX_FULL`, `SANDBOX_COMPACT` and the sandbox
  variant of `TooSmall` in `crates/apollosim-tui/src/layout.rs`.

## Phase 2: User Story 1, practise on a full-screen DSKY (P1)

- [X] T003 [US1] Write CLI tests in `crates/apollosim/src/cli.rs`:
  - `dsky` sets `Options.screen` (data-model.md `Screen`), before or after the options;
  - `dsky dsky` and other words are rejected;
  - `--help` documents `dsky`.
- [X] T004 [US1] Implement in `crates/apollosim/src/cli.rs`, `crates/apollosim/src/settings.rs`
  and `crates/apollosim/src/app.rs`:
  - the positional `dsky`;
  - `Options.screen` and the `Screen` enum;
  - the usage text.
- [X] T005 [US1] Write app tests in `crates/apollosim/src/app.rs` for the sandbox:
  - the title is shown and no cockpit panel is;
  - with the real `Lgc`: V16 N36 shows the clock, V35 lights the lamps, V77 lights OPR ERR and
    RSET clears it;
  - clicks work in both layouts;
  - the help overlay blocks clicks.
- [X] T006 [US1] Implement in `crates/apollosim/src/app.rs`:
  - the `screen` parameter of `run`;
  - `App.screen`;
  - sandbox drawing, with the panel titled "DSKY SANDBOX · LGC";
  - `key_under` for the sandbox.

  Pass the screen in `crates/apollosim/src/main.rs`.

## Phase 3: User Story 2, every key goes to the DSKY (P2)

- [X] T007 [US2] Write tests in `crates/apollosim/src/app.rs`:
  - `+` reaches the DSKY;
  - `tab` changes nothing;
  - the footer has no tab entry.
- [X] T008 [US2] Implement the fixed focus and the footer filter in `crates/apollosim/src/app.rs`.

## Phase 4: User Story 3, any terminal size (P2)

- [X] T009 [US3] Write tests in `crates/apollosim/src/app.rs`:
  - the compact DSKY at 120×30;
  - the too-small message at 100×30.

  The implementation is covered by T002 and T006.

## Phase 5: Polish

- [X] T010 Update the docs: `README.md` (the sandbox), `CHANGELOG.md`, `crates/apollosim-tui/README.md`
  (the sandbox layout).
- [X] T011 Run the gates, run `quickstart.md` manually in tmux, and record the results.

## Dependencies

T001 → T002 → T003 → T004 → T005 → T006 → T007 → T008 → T009 → Polish.
