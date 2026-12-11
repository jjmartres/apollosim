# Implementation Plan: Keyboard and mouse input for the keypad

**Branch**: `aps-23-dsky-keypad` | **Date**: 2026-12-11 | **Spec**: [spec.md](spec.md)

## Summary

- **`apollosim_agc::dsky`**: `Key` (19 keys, `ALL`, `label`, `input`) and `Input` (`Keycode(u8)` for
  channel 15, or `Pro`).
- **`apollosim_tui::widgets::Dsky`**:
  - `.pressed(Option<Key>)` draws a key pressed;
  - `key_at(area, column, row)` finds the key under a point in either arrangement, using the same
    geometry as the drawing.
- **Binary**:
  - the binding table gains a focus condition (`Any`, `Window` or `Dsky`) and a DSKY context;
  - `+` and `-` are bound twice, once per focus;
  - `run` takes a `keypad` receiver for the computer inputs (a no-op in `main` until APS-31);
  - the app keeps the last pressed key with its time, and the terminal area for hit tests;
  - mouse left clicks press keys;
  - `main` enables mouse capture, and disables it on exit and in the panic hook.

## Technical Context

- **Language/Version**: Rust 2024, MSRV 1.89.
- **Dependencies**: no new one; crossterm's mouse events.
- **Testing**:
  - agc: the keycodes of all 19 keys;
  - tui:
    - pressed snapshot;
    - `key_at` hits each key's centre in both arrangements, and misses gaps and lamps;
    - pressed differs only in that key's cells;
  - keys table:
    - no code bound twice for one focus;
    - `+` resolves by focus;
    - DSKY section;
    - footers for both focuses;
  - app:
    - V16N36 Enter delivers the codes;
    - `+` by focus;
    - pressed state timing;
    - clicks in the full and compact cockpits;
    - clicks with the help open;
    - clicks on a too-small terminal.

## Constitution Check

| Principle | Status | Note |
| --- | --- | --- |
| I Historical fidelity | PASS | Channel-15 keycodes; PRO is a separate discrete (channel 32) |
| II Layered architecture | PASS | Keys in agc, geometry in tui, bindings in the binary |
| III Deterministic simulation | PASS | Inputs are delivered in event order; the pressed state is screen only |
| IV Test-first | PASS | |
| V Performance | PASS | Hit test is O(19) |
| VI Accessibility | PASS | Everything is available from the keyboard; the mouse is optional |
| VII–X | PASS | |
| XI Documentation | PASS | README controls, `--help` (generated), crate READMEs, CHANGELOG, website via PR #13 |
