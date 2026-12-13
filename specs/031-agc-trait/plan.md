# Implementation Plan: Agc trait and I/O contract

**Branch**: `aps-31-agc-trait` | **Date**: 2026-12-13 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `specs/031-agc-trait/spec.md`

## Summary

This story defines the object-safe `Agc` trait in `apollosim-agc`, with three methods:

- `key(Input)`: a keycode or PRO;
- `display() -> &Display`;
- `step(dt, &Sensors) -> Commands`.

It adds plain-data `Sensors` and `Commands` types in a new `io` module. Their fields are traced to
the Luminary099 channel bits. It adds a public `MockAgc` in `mock`.

The binary's `run` takes `&mut dyn Agc` in place of the APS-23 keypad closure:

- keys go to `agc.key`;
- each 20 ms step calls `agc.step(STEP, &Sensors::default())`;
- the DSKY panel draws a copy of `agc.display()` taken each frame.

`main` fits `MockAgc::p00()`.

The design is recorded in `docs/adr/0001-agc-trait.md`, indexed in `docs/adr/README.md`.

## Technical Context

**Language/Version**: Rust 2024, MSRV 1.89

**Primary Dependencies**: none new (`apollosim-agc` stays dependency-free)

**Storage**: N/A

**Testing**: `cargo test`, unit tests in `agc` (`io`, `mock`, trait object), app tests through
`MockAgc`

**Target Platform**: Linux, macOS, Windows terminals

**Project Type**: cargo workspace (library crates + binary)

**Performance Goals**: `step` of the mock is O(1) amortised. The step log grows at 50 entries per
simulated second, which is fine for tests and for the placeholder. `main`'s mock keeps no log
(see research R5).

**Constraints**:

- no terminal or simulation dependency in `agc`;
- the trait must be object-safe;
- no user-visible change.

**Scale/Scope**: about 400 lines of library code and tests, an ADR, and app wiring

## Constitution Check

| Principle | Status |
| --- | --- |
| I Historical fidelity | Every field cites its channel and bit (Luminary099 pp. 54–60) or SERVICER's PIPA scaling. The omissions and simplifications (thrust as a fraction, jet bit order) are documented in the ADR and in the doc comments |
| II Layering | The trait lives in `agc`, which has no dependency. The binary wires it. `sim` and `tui` are unaffected |
| III Determinism | `step` takes the fixed 20 ms step. Keys are delivered in event order before the next frame's steps |
| IV Test-first | Tests for the types, the mock and the trait object first, then the app tests through the mock |
| V Performance | Negligible: one virtual call per step |
| VI Accessibility | No UI change |
| VII Quality gates | fmt, clippy, tests, MSRV |
| VIII Conventions | Conventional commit, `Refs: APS-31` |
| IX Portability | Pure Rust |
| X Coverage | Stays above 90% |
| XI Documentation | ADR, crate README, CHANGELOG. No site change (nothing visible) |

Gate: pass.

## Project Structure

### Documentation (this feature)

```text
specs/031-agc-trait/
├── plan.md, research.md, data-model.md, quickstart.md
├── contracts/agc.md
└── tasks.md
```

### Source Code

```text
crates/apollosim-agc/src/
├── lib.rs        # trait Agc, re-exports
├── io.rs         # Sensors, Imu, Cdu, LandingRadar, Crew, ModeControl, Clicks, Commands, Engine, Trim, TrimDrive, Jets
└── mock.rs       # MockAgc, Step
crates/apollosim/src/
├── app.rs        # run(&mut dyn Agc …): keys → agc, steps → agc, display ← agc
└── main.rs       # MockAgc::p00()
docs/adr/
├── README.md
└── 0001-agc-trait.md
```

**Structure Decision**: the I/O types sit in their own module next to `dsky`, and the trait sits
at the crate root, so that `apollosim_agc::Agc` is the obvious entry point.

## Complexity Tracking

None.
