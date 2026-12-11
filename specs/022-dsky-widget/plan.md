# Implementation Plan: DSKY widget

**Branch**: `aps-22-dsky-widget` | **Date**: 2026-12-11 | **Spec**: [spec.md](spec.md)

## Summary

A `Dsky` widget in `apollosim-tui` (`widgets/dsky.rs`) draws an `apollosim_agc::dsky::Display`
into a panel's inner area, in one of two arrangements:
- **full** (59×33): the mock-up's, moved over from `examples/mockup.rs`;
- **compact** (118×23).

`blink_on(elapsed)` gives the 1.5 Hz phase. The widget draws into a scratch buffer of the
arrangement's size and copies back only the cells inside the area, so clipping is exact.

The mock-up example and the app both use the widget:
- the app keeps an `elapsed` real time for the blink phase;
- the app shows an idle display (PROG 00).

`apollosim-tui` gains a dependency on `apollosim-agc`, which the layering rules allow.

## Technical Context

- **Language/Version**: Rust 2024, MSRV 1.89.
- **Dependencies**: `apollosim-agc` (workspace).
- **Testing**:
  - snapshots in four flavors for both arrangements;
  - lit lamps follow the model;
  - blink phase timing, and the two phases differing only on VERB/NOUN;
  - arrangement selection;
  - `stays_inside`;
  - app tests: PROG 00 and keypad in the cockpit, the compact DSKY view;
  - mock-up export diff;
  - timing.
- **Performance Goals**: under 1 ms per draw (constitution V).

## Constitution Check

| Principle | Status | Note |
| --- | --- | --- |
| I Historical fidelity | PASS | Real lamp labels; keypad layout of the Block II DSKY; 1.5 Hz flashing |
| II Layered architecture | PASS | Widget in tui; model in agc; tui → agc is allowed |
| III Deterministic simulation | PASS | The blink comes from real time and is screen only; no effect on the simulation |
| IV Test-first | PASS | |
| V Performance | PASS | Measured |
| VI Accessibility | PASS | Lit lamps are BOLD, unlit DIM (existing widget); flashing does not carry information alone (the verb/noun stays readable half the time) |
| VII–X | PASS | |
| XI Documentation | PASS | tui README, CHANGELOG; screenshots regenerated (the lamp labels change) |

## Project Structure

```text
Cargo.toml                                    # workspace dep apollosim-agc
crates/apollosim-tui/Cargo.toml               # depends on apollosim-agc
crates/apollosim-tui/src/widgets/dsky.rs      # Dsky, blink_on, FULL, COMPACT (new)
crates/apollosim-tui/src/widgets/mod.rs       # re-exports
crates/apollosim-tui/examples/mockup.rs       # dsky_panel uses the widget
crates/apollosim/src/app.rs                   # DSKY panel with the widget, elapsed time
```
