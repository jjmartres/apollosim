# Implementation Plan: Executive, waitlist and restart behaviour

**Branch**: `aps-32-executive-restart` | **Date**: 2026-12-13 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `specs/032-executive-restart/spec.md`

## Summary

The simplified LGC gains an executive modelled on Luminary099:

- jobs with priorities, held in at most 7 core sets and 5 VAC areas;
- a waitlist of at most 9 timed tasks;
- an alarm path (BAILOUT) that records the code as FAILREG does, lights PROG and restarts the
  computer in software.

The model is a budget of computer time. Each step gives the jobs `dt` minus the share the
rendezvous radar steals, and the jobs use it in priority order.

Two workloads (idle and descent) and the cost of the crew's monitor verb reproduce the Apollo 11
overload. A `--apollo11-alarms` flag turns it on until the landing programs exist.

## Technical Context

**Language/Version**: Rust 2024, MSRV 1.89

**Primary Dependencies**: none new. `apollosim-agc` stays dependency-free.

**Storage**: N/A

**Testing**: `cargo test`, with unit tests in `apollosim-agc` and CLI tests in `apollosim`.
Coverage stays above 90%.

**Target Platform**: Linux, macOS, Windows terminals

**Project Type**: cargo workspace (library crates and a binary)

**Performance Goals**: a step stays O(jobs), with at most 7 jobs and 9 tasks. This is negligible
against the 20 ms step.

**Constraints**:
- **Deterministic**: integer `Duration` arithmetic, with no floats in the scheduler.
- **Layering**: the agc crate depends on nothing.

**Scale/Scope**:
- one new module, `crates/apollosim-agc/src/simplified/executive.rs`;
- hooks in `mod.rs` and `pinball.rs`;
- one CLI flag;
- docs.

## Constitution Check

| Principle | Status |
| --- | --- |
| I. Historical Fidelity | Pass. The limits (7/5/9), the alarm codes, the FAILREG rules, the RSET clearing FAILREG, the priorities 20 and 32 and the absence of the RESTART lamp are cited from SRC-01. The tuned workload costs are flagged as simplifications in the spec and the docs. |
| II. Layered Architecture | Pass. The executive lives in `apollosim-agc`. The binary only picks a constructor. |
| III. Deterministic Simulation | Pass. The scheduler uses integer time and fixed ordering (priority, then scheduling order). |
| IV. Test-First | Pass. The tasks write the failing tests first. |
| V. Performance Budget | Pass. |
| VI. Accessibility & Theming | N/A. The lamps already exist. |
| VII. Quality Gates | Pass. Every gate runs before the PR. |
| VIII. Conventions | Pass. English docs and Conventional Commits. |
| IX. Portability | Pass. |
| X. Code Coverage | Pass. Target above 90%. |
| XI. Documentation | README (flag), agc README, CHANGELOG, roadmap wording, `apollosim --help`. The site is updated after the merge, in PR #13. |

Post-design re-check: unchanged, all pass.

## Project Structure

### Documentation (this feature)

```text
specs/032-executive-restart/
├── plan.md
├── research.md
├── data-model.md
├── quickstart.md
├── contracts/
│   ├── agc-api.md
│   └── cli.md
└── tasks.md
```

### Source Code (repository root)

```text
crates/apollosim-agc/src/simplified/
├── executive.rs   # new: Executive, Job, Task, Workload, CycleSteal, alarm and restart
├── mod.rs         # Lgc: owns the executive; step() runs it; apollo11_alarms(); accessors
└── pinball.rs     # RSET zeroes alarms; the monitor refresh schedules its job; V36 resets the executive
crates/apollosim/src/
├── settings.rs    # Options.apollo11_alarms
├── cli.rs         # --apollo11-alarms, usage text
└── main.rs        # picks Lgc::apollo11_alarms() or Lgc::new()
docs/roadmap.md    # APS-32 acceptance: PROG, not RESTART
README.md, CHANGELOG.md, crates/apollosim-agc/README.md
```

**Structure Decision**: the existing workspace layout. The executive is a private-state module of
the simplified LGC, and a read-only view is exposed for tests and later stories.

## Complexity Tracking

None.
