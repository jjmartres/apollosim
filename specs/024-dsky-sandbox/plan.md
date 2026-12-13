# Implementation Plan: DSKY standalone sandbox mode

**Branch**: `aps-24-dsky-sandbox` | **Date**: 2026-12-13 | **Spec**: [spec.md](spec.md)

## Summary

- **Command line**: `cli` accepts a positional `dsky`, once, and sets `Options.screen =
  Screen::Dsky`. `main` passes the screen to `app::run`.
- **Layout**: `apollosim-tui::layout::sandbox(area)` returns the DSKY panel and the footer:
  - full (61×35 panel) at 61×36 and above;
  - compact (120×25 panel) at 120×26 and above;
  - `None` otherwise.

  `TooSmall` gains a variant, `TooSmall::sandbox`, that names those sizes.
- **App**: `App.screen` fixes the view to the DSKY:
  - `tab` is ignored in the sandbox, and the footer drops it;
  - `draw` and `key_under` use the sandbox layout.

## Technical Context

**Language/Version**: Rust 2024, MSRV 1.89

**Primary Dependencies**: ratatui (existing)

**Testing**: layout unit tests, CLI tests, app tests (a `MockAgc` for keys and clicks, the real
`Lgc` for the acceptance behaviours)

**Constraints**: the TUI holds no guidance logic. The sandbox only routes keys to the computer.

**Scale/Scope**: about 300 lines with tests

## Constitution Check

| Principle | Status |
| --- | --- |
| I | The DSKY behaviour is the APS-33 computer's; nothing new to cite |
| II | Layout in `tui`, wiring in the binary, computer in `agc` |
| III–V | Unchanged loop and costs |
| VI | Every key is in the footer and help; the mouse stays optional; the theme applies |
| VII–X | Usual gates; coverage above 90% |
| XI | README (sandbox), `--help`, CHANGELOG, and the site after validation |

Gate: pass.

## Project Structure

```text
crates/apollosim-tui/src/layout.rs  # sandbox(), SANDBOX_FULL, SANDBOX_COMPACT, TooSmall::sandbox
crates/apollosim/src/cli.rs         # positional dsky, usage text
crates/apollosim/src/settings.rs    # Options.screen
crates/apollosim/src/app.rs         # Screen, sandbox drawing, keys, clicks
crates/apollosim/src/main.rs        # passes the screen
```
