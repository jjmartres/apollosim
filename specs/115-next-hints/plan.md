# Implementation Plan: Next-action hints

**Branch**: `aps-115-next-hints` | **Date**: 2026-12-22 | **Spec**: [spec.md](spec.md)

## Summary

A NEXT line above the key bar tells the player the next expected action with its keys, in every
flyable phase of every mission and on every computer.

- **Hint engine** (`apollosim-sim::hints`, new): a pure, deterministic function of a
  `Situation`, which is what the player can see. The situation covers:
  - the mission and phase;
  - the DSKY display (program, verb, noun, flashing, registers, lights);
  - the latest program alarm;
  - the GET;
  - the PAD in hand;
  - the jump available;
  - the phase's events (TLI over, burning, separated, landed, at rest, inserted, burns flown,
    outcome).

  The engine returns a `Hint` (a kind and a text). A small `Guide` keeps the little memory a
  few hints need (the last targeting program in the rendezvous, whether the PAD's loads were
  made) without touching the flight. `Flight::situation()` and `Cruise::situation()` build the
  situation, and `Situation::sandbox(&Display)` serves the DSKY sandbox (R1, R2).
- **Texts** (R3): one table per phase, written from the scripted crews of the test suite and
  the phases' briefings. Keys are named as the key bar names them.
- **Front-end** (`apollosim-tui`):
  - a `NextLine` widget: a `NEXT` badge, then the text, styled by kind;
  - `layout::cockpit` gains an optional NEXT row when the terminal is at least one row taller
    than the layout's minimum. Otherwise the NEXT text shares the footer row (R4).
- **App** (`apollosim`):
  - `h` toggles the hints (`Action::Hints`, focus Any, and on the mission select screen);
  - `hints` in `Settings`, saved on toggle, and `--no-hints` (R5);
  - the cockpit and sandbox draw the line;
  - help, `--help` and the settings text list it.

## Technical Context

- **Language/Version**: Rust 2024, MSRV 1.89
- **Primary Dependencies**: ratatui. No new crates.
- **Storage**: the settings file gains `hints = true|false`. Saved flights are unchanged: hints
  are not part of a flight.
- **Testing**:
  - unit tests of the hint tables, one per decision point and per recovery case;
  - widget and layout tests at both sizes, with and without the row;
  - settings, CLI and key tests;
  - assertions added to the existing scripted crews at the moments they act: the hint must name
    the key or load the crew is about to press (SC-001), on both computers.
- **Target Platform**: Linux, macOS and Windows terminals
- **Project Type**: Cargo workspace (bin + libraries)
- **Performance Goals**: one table lookup per frame, and the text is allocated only when the
  situation changes.
- **Constraints**:
  - with hints off, the screens are identical cell for cell;
  - minimum sizes unchanged;
  - the flight is never touched (replays identical).
- **Scale/Scope**: 7 flyable phase variants (descent ×3 missions, ascent, rendezvous,
  translunar, entry) plus the sandbox, about 45 situations ([contracts/hints.md](contracts/hints.md)).

## Constitution Check

- **I. Historical fidelity**: texts follow the sourced procedures already in the code and
  docs:
  - the Apollo 11 descent and ascent (SRC-05, SRC-06, SRC-38);
  - the rendezvous (SRC-39);
  - TLI, the MCC and the P52 (SRC-08 and the APS-104/APS-112 sources);
  - the entry (SRC-43);
  - Apollo 12 (SRC-32) and Apollo 14 (SRC-35 to SRC-37);
  - the 1202 call ("We're go on that alarm", SRC-06).

  No new numbers are invented: the PAD loads are read from the PAD in hand.
- **II. Layered architecture**:
  - the situation and the hints live in the simulation crate, with no I/O;
  - the widget lives in `tui`, which receives the badge and text;
  - the key and the setting live in the bin;
  - rope → agc → sim → tui → bin.
- **III. Determinism**: the hints are a pure function of the situation and are never fed back
  into the flight.
- **IV. Test-first**: the hint tables' tests and the crew assertions are written before the
  tables.
- **V. Performance**: negligible.
- **VI. Accessibility**: Catppuccin roles. The kind is also written as a badge ("NEXT", "FIX",
  "DONE"), not shown by colour alone.
- **VII–X**: the usual gates, conventions, portability and coverage. The new module is fully
  unit-tested.
- **XI. Documentation**: README (controls, settings), CHANGELOG, the roadmap (APS-115 added
  and Delivered), site (controls table), help and `--help`, all in the PR.

Result: PASS.

## Project Structure

```text
crates/apollosim-sim/src/hints.rs                   # new: Situation, Hint, Guide, the tables
crates/apollosim-sim/src/hints/tests.rs             # new: unit tests per situation
crates/apollosim-sim/src/scenario.rs                # + Flight::situation()
crates/apollosim-sim/src/cruise/flight.rs           # + Cruise::situation()
crates/apollosim-sim/src/lib.rs                     # pub mod hints
crates/apollosim-sim/tests/{luminary099,apollo12,apollo14,ascent,rendezvous,translunar,entry}.rs
                                                    # + hint assertions where the crew acts
crates/apollosim-tui/src/widgets/next.rs            # new: NextLine widget (+ snapshot)
crates/apollosim-tui/src/layout.rs                  # optional NEXT row / shared footer
crates/apollosim/src/{app.rs,keys.rs,settings.rs,cli.rs}  # h, hints setting, --no-hints, drawing
docs/roadmap.md, README.md, CHANGELOG.md, site/index.html, crate READMEs
```

## Complexity Tracking

None.
