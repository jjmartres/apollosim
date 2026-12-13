# Implementation Plan: DSKY verb/noun reference panel

**Branch**: `aps-25-verb-noun-reference` | **Date**: 2026-12-13 | **Spec**: [spec.md](spec.md)

## Summary

- **`apollosim-agc`**:
  - A public `reference` module: `Reference`, `Verb`, `Noun`, `Component`, `Format` (with its
    layout and unit) and `Program`.
  - `Agc::reference()`, which returns an empty `Reference` by default.
  - The simplified computer keeps static `VERBS`, `NOUNS` and `PROGRAMS` tables. PINBALL looks
    verbs, nouns and programs up in them before doing anything, so a number missing from a table
    lights OPR ERR.
- **`apollosim-tui`**: a `ReferencePanel` widget, which draws a `Reference` filtered by a query and
  scrolled by an offset. Also `layout::side(area)`.
- **App**:
  - `/` opens the panel; the filter, scroll and close keys work while it is open;
  - clicks under the panel are ignored;
  - the footer and help list the keys.

## Technical Context

**Language/Version**: Rust 2024, MSRV 1.89

**Dependencies**: none added. The TUI already depends on the computer crate.

**Testing**:
- agc: table ↔ behaviour equivalence, for every number from 0 to 99;
- tui: widget tests for the filter, scroll and empty states;
- app: key routing and clicks.

**Constraints**: the computer crate stays headless. The reference is plain data.

## Constitution Check

| Principle | Status |
| --- | --- |
| I | Names cited from Luminary099 |
| II | Data in agc, drawing in tui, routing in the binary |
| III–V | Static tables, no allocation in the step |
| VI | Keys in footer and help; works in every theme and without colour |
| VII–X | Gates; coverage above 90% |
| XI | README, crate READMEs, CHANGELOG, site after validation |

Gate: pass.

## Project Structure

```text
crates/apollosim-agc/src/reference.rs        # public types
crates/apollosim-agc/src/lib.rs              # Agc::reference
crates/apollosim-agc/src/simplified/{mod,nouns,pinball}.rs  # tables drive behaviour
crates/apollosim-tui/src/widgets/reference.rs
crates/apollosim-tui/src/layout.rs           # side()
crates/apollosim/src/{app,keys}.rs
```
