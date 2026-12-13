# Implementation Plan: Verb/noun processor (PINBALL subset)

**Branch**: `aps-33-pinball` | **Date**: 2026-12-13 | **Spec**: [spec.md](spec.md)

## Summary

This story adds the first real computer, `apollosim_agc::simplified::Lgc`, which implements `Agc`.

- It holds:
  - a computer clock (TIME2);
  - the alarm codes (FAILREG);
  - the guidance quantities (`Guidance`, SI units, zero until P63);
  - the current program;
  - the radar-update flag;
  - the PINBALL state.
- **Keys** run a state machine that follows the Luminary099 PINBALL subset: verb/noun entry,
  ENTR, data loads, CLR, RSET, KEY REL, PRO.
- **Steps** advance the clock, refresh monitors on whole seconds since the monitor began, and end
  the V35 light test after 5 s.
- **Nouns** are a table: each component has a format (octal, hours, minutes, centiseconds,
  XXXX.X ft/s, XXXXX. ft, XXXX.X nmi, MM SS, two integers) and a load rule.
- The binary fits `Lgc::new()`.

## Technical Context

**Language/Version**: Rust 2024, MSRV 1.89

**Primary Dependencies**: none (`apollosim-agc` stays dependency-free)

**Testing**: unit tests per module, plus key-sequence tests through the `Agc` trait

**Project Type**: cargo workspace

**Performance Goals**: a key or a step costs microseconds

**Constraints**:

- no terminal dependency;
- deterministic (time only from `step`);
- historical behaviour cited.

**Scale/Scope**: about 900 lines in three modules, plus tests

## Constitution Check

| Principle | Status |
| --- | --- |
| I | Each verb, noun, format and timing cites Luminary099. The deviations (N69 spare, the restricted verb/noun/program sets, V32 load-only) are listed in the spec, the code and the crate README |
| II | Everything is in `agc`; the binary only swaps the computer |
| III | The clock, the monitor refreshes and V35 follow `step` only |
| IV | Tests first, for each user story |
| V | Trivial cost |
| VI | No UI change beyond what the DSKY displays |
| VII–IX | Usual gates; pure Rust |
| X | Target above 95% on the new modules |
| XI | Crate README, README (keying the computer), CHANGELOG, and the site after validation |

Gate: pass.

## Project Structure

```text
crates/apollosim-agc/src/simplified/
├── mod.rs      # Lgc, Guidance, Program; Agc impl; request_display; fresh start
├── pinball.rs  # key state machine, verbs, loads, monitors, light test
└── nouns.rs    # noun table, formats, SI → display conversion, load validation
crates/apollosim/src/main.rs   # fits Lgc::new()
```

## Complexity Tracking

None.
