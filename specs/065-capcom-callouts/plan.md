# Implementation Plan: CAPCOM call-outs

**Branch**: `aps-65-capcom-callouts` | **Date**: 2026-12-15 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `specs/065-capcom-callouts/spec.md`

## Summary

A new simulation module `capcom`: `Capcom::step(met, &Situation) -> Vec<Callout>` detects the
trigger edges, schedules each call-out with its transcript delay and returns those due. The event
log gains `EventKind::Capcom(Callout)` and `EventLog::record`; the TUI's `log_lines` shows them as
"CAPCOM: …".

## Technical Context

**Language/Version**: Rust 2024, MSRV 1.89

**Primary Dependencies**: none new.

**Testing**: sim unit tests per trigger and delay, cancellation at contact, once only, a replay of
the Apollo 11 events against transcript times; tui log line test and snapshot.

**Target Platform**: Windows, macOS, Linux

**Project Type**: cargo workspace, library change

**Performance Goals**: negligible (a few comparisons a step).

**Constraints**: deterministic; no clock reads.

**Scale/Scope**: `sim/src/capcom.rs` (new), `sim/src/events.rs`, `sim/src/lib.rs`,
`tui/src/widgets/propulsion.rs`; docs.

## Constitution Check

| Principle | Status |
| --- | --- |
| I. Historical Fidelity | Pass: words and delays from SRC-06; simplifications listed. |
| II. Layered Architecture | Pass: sim decides, TUI formats. |
| III. Deterministic Simulation | Pass. |
| IV. Test-First | Pass. |
| V–X | Pass. |
| XI. Documentation | CHANGELOG, READMEs, sources, roadmap; the site's "Flight instruments" line moves to done once the epic closes. |

Post-design re-check: unchanged.

## Project Structure

```text
crates/apollosim-sim/src/capcom.rs
crates/apollosim-sim/src/events.rs
crates/apollosim-sim/src/lib.rs
crates/apollosim-tui/src/widgets/propulsion.rs
```

## Complexity Tracking

None.
