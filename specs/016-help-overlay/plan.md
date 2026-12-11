# Implementation Plan: Help overlay and key bindings

**Branch**: `aps-16-help-overlay` | **Date**: 2026-12-11 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `specs/016-help-overlay/spec.md`

## Summary

- **Library**: two reusable widgets in `apollosim-tui`:
  - `HelpOverlay`: a centred panel with context headings and key/action rows, clipped to its
    area;
  - `KeyHints`: a footer of `key label` entries that drops whole entries, lowest priority first,
    when the row is too narrow.
- **Binary**: a new `keys` module holds the single binding table: context, keys as shown, footer
  hint and label, action text, footer priority, key codes and action. Three things are derived
  from it:
  - the key handling in `app.rs` (`keys::action(code)`);
  - the overlay sections and the footer entries;
  - the Keys section of `--help`.
- `?` toggles the overlay. While it is open, `Esc` closes it instead of quitting.

## Technical Context

**Language/Version**: Rust 2024, MSRV 1.89

**Primary Dependencies**: no new dependency (ratatui `Clear`, existing widgets)

**Storage**: none

**Testing**:
- overlay snapshots in the four flavors, the edge test (`stays_inside`) and a fit test at 120×36;
- `KeyHints` tests: exact fit, dropping by priority, never a partial entry, every width from 0 to
  200;
- `keys` tests: every binding has keys, codes and an action; no code is bound twice; every action
  is reachable; the help text has one line per binding;
- app tests: `?` toggles, `Esc` closes without quitting, other keys work underneath, the footer
  per state, the overlay on the too-small screen;
- CLI test: the Keys section comes from the table.

**Target Platform**: Linux, macOS, Windows

**Project Type**: TUI library + binary

**Performance Goals**: trivial

**Constraints**: the overlay fits at 120×36

**Scale/Scope**: ~450 lines with tests

## Constitution Check

| Principle | Status | Note |
| --- | --- | --- |
| I Historical fidelity | N/A | |
| II Layered architecture | PASS | Widgets in `apollosim-tui`; bindings and actions in the binary |
| III Deterministic simulation | PASS | The overlay does not touch time |
| IV Test-first | PASS | |
| V Performance budget | PASS | |
| VI Accessibility & theming | PASS | Text-only help; theme roles; keys bold, actions plain |
| VII Quality gates | PASS | |
| VIII Conventions | PASS | |
| IX Portability | PASS | `?` arrives with or without the Shift modifier |
| X Coverage | PASS | |
| XI Documentation | PASS | README controls, `--help` generated from the table, crate README, CHANGELOG, website via PR #13 |

No violations. Post-design re-check: PASS.

## Project Structure

```text
crates/apollosim-tui/src/widgets/help.rs    # HelpOverlay, Section (new)
crates/apollosim-tui/src/widgets/hints.rs   # KeyHints, Hint (new)
crates/apollosim-tui/src/widgets/mod.rs     # re-exports
crates/apollosim/src/keys.rs                # binding table, Action, derived views (new)
crates/apollosim/src/app.rs                 # help state, overlay, footer from keys
crates/apollosim/src/cli.rs                 # Keys section from keys::help_text()
```

## Complexity Tracking

None.
