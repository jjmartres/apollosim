# Implementation Plan: Font and colour capability fallbacks

**Branch**: `aps-14-fallbacks` | **Date**: 2026-12-11 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `specs/014-capability-fallbacks/spec.md`

## Summary

- **Glyphs**: `Theme` gains a `nerd_font` flag, on by default. `Pill` draws `▐`/`▌` instead of
  the powerline caps when it is off.
- **Colours**: a new `apollosim_tui::color` module maps any RGB colour to the nearest xterm
  palette entry from 16 to 255 in O(1) (nearest cube level per channel, compared with the nearest
  grey). `reduce` applies it to a whole buffer after the frame is drawn.
- **Status**:
  - `StatusLight` labels are bold when lit, dim and not bold when unlit;
  - focused `Panel` titles start with `◆`.
- **Binary**:
  - `--no-nerd-font` and `--colors <auto|truecolor|256>` options;
  - `nerd_font` and `colors` settings keys;
  - environment detection of 24-bit colour (`caps.rs`);
  - the splash shows the state as a pill and a DISPLAY line.
- **Mock-up**: the example accepts `--no-nerd-font` and `--colors 256` in terminal mode. The
  screenshots are regenerated.

## Technical Context

**Language/Version**: Rust 2024, MSRV 1.89

**Primary Dependencies**: no new dependency

**Storage**: `settings.toml` gains two hand-edited keys (APS-13 file)

**Testing**:
- unit tests for the colour mapping (exhaustive check against brute force for every theme colour,
  plus a random grid) and buffer reduction;
- pill and light snapshots (new plain-glyph snapshots, light snapshots updated);
- colour-stripped status-pair tests;
- detection with a fake environment;
- CLI, settings and session tests;
- app tests (pill, display line, reduced frame).

**Target Platform**: Linux, macOS, Windows

**Project Type**: TUI library + binary

**Performance Goals**: reduction under 1 ms for 160×48 cells in release (SC-005), measured once
with a timed test in release mode

**Constraints**: widget widths unchanged; no colour literal outside the theme except the fixed
xterm palette definition

**Scale/Scope**: ~400 lines with tests

## Constitution Check

| Principle | Status | Note |
| --- | --- | --- |
| I Historical fidelity | PASS | DSKY lights keep their labels; bold and dim mimic lamp brightness |
| II Layered architecture | PASS | Glyphs and colour mapping in `apollosim-tui`; environment detection and settings in the binary |
| III Deterministic simulation | N/A | |
| IV Test-first | PASS | Tests first for each part |
| V Performance budget | PASS | O(1) per cell, measured (SC-005) |
| VI Accessibility & theming | PASS | This story implements it: glyph fallback, 256 colours, no status by colour alone |
| VII Quality gates | PASS | |
| VIII Conventions | PASS | |
| IX Portability | PASS | Detection covers Windows Terminal, macOS terminals and Linux terminals |
| X Coverage | PASS | Detection is a pure function of an injected environment |
| XI Documentation | PASS | README (display options and settings), `--help`, CHANGELOG, screenshots regenerated, website controls via PR #13 |

No violations. Post-design re-check: PASS.

## Project Structure

### Source Code

```text
crates/apollosim-tui/src/theme.rs            # nerd_font flag, with_nerd_font
crates/apollosim-tui/src/color.rs            # ColorDepth, nearest_256, reduce (new)
crates/apollosim-tui/src/widgets/pill.rs     # plain caps, modifier
crates/apollosim-tui/src/widgets/light.rs    # bold / dim
crates/apollosim-tui/src/widgets/panel.rs    # ◆ when focused
crates/apollosim-tui/examples/mockup.rs      # --no-nerd-font, --colors 256
crates/apollosim/src/caps.rs                 # ColorMode, detect (new)
crates/apollosim/src/settings.rs             # nerd_font, colors keys; session → Look
crates/apollosim/src/cli.rs                  # options
crates/apollosim/src/app.rs                  # Look, pill, DISPLAY line, reduce
assets/screenshots/*.png                     # regenerated
```

## Complexity Tracking

None.
