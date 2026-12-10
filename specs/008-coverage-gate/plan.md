# Implementation Plan: Code coverage gate above 90%

**Branch**: `aps-8-coverage-gate` | **Date**: 2026-12-10 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `specs/008-coverage-gate/spec.md`

## Summary

Add a `Coverage` CI job that measures workspace line coverage with `cargo llvm-cov`, fails unless it
is strictly above 90%, publishes a per-file summary in the job summary and the lcov report as an
artifact, and, on `main`, refreshes a self-hosted SVG badge on a `badges` branch. Coverage is
computed by one script (`scripts/coverage.sh`) shared by CI and contributors. The baseline is
80.77% (research R1): it is raised by testing the theme helpers and by extracting the splash event
loop from `main.rs` into a testable module, leaving only the terminal set-up `main()` as the single
justified exclusion.

## Technical Context

**Language/Version**: Rust 2024, MSRV 1.89; coverage measured on stable

**Primary Dependencies**: `cargo-llvm-cov` 0.9 (+ `llvm-tools-preview` in CI), ratatui `TestBackend`
for tests; actions `taiki-e/install-action`, `actions/upload-artifact` (SHA-pinned, APS-101 rule)

**Storage**: badge SVG on an orphan `badges` branch (force-pushed by the workflow)

**Testing**: `cargo test`; new unit tests in `apollosim-tui` (theme) and `apollosim` (app loop)

**Target Platform**: GitHub Actions `ubuntu-latest` for the measurement; tests still run on 3 OSes

**Project Type**: CI / developer tooling + small Rust refactor of the bootstrap binary

**Performance Goals**: coverage job < 3 minutes (SC-003)

**Constraints**: stable toolchain only (no `#[coverage(off)]`, nightly-only); threshold > 90 strictly;
no third-party coverage service; `main` accepts PRs only

**Scale/Scope**: 5 crates, ~160 instrumented lines today

## Constitution Check

| Principle | Status | Note |
| --- | --- | --- |
| I Historical fidelity | N/A | No simulation code |
| II Layered architecture | PASS | Refactor stays inside the `apollosim` bin crate; `scripts/check-layering.sh` unchanged |
| III Deterministic sim | N/A | |
| IV Test-first | PASS | Gate is first proven red at 80.77%; new tests written before the refactor |
| V TUI / Catppuccin | PASS | Splash rendering unchanged (existing test kept) |
| VI Performance | N/A | |
| VII Quality gates | PASS | New required check `Coverage` |
| VIII Conventions | PASS | Conventional Commits, CHANGELOG |
| IX Portability | PASS | POSIX `sh` scripts; measurement on Linux, tests on 3 OSes |
| X Coverage | PASS | This story implements it: > 90%, report per run, one justified exclusion |
| XI Documentation | PASS | CONTRIBUTING, README badge, crate docs for the new module |

No violations. Post-design re-check: PASS (unchanged).

## Project Structure

### Documentation (this feature)

```text
specs/008-coverage-gate/
├── plan.md  research.md  data-model.md  quickstart.md
├── contracts/coverage-script.md
├── contracts/coverage-job.md
└── tasks.md   (/speckit-tasks)
```

### Source Code (repository root)

```text
crates/apollosim/src/main.rs        # terminal set-up only; excluded file, justified
crates/apollosim/src/app.rs         # splash draw + event loop, generic over backend/events, tested
crates/apollosim-tui/src/theme.rs   # + tests for name/slug and non-RGB mix
scripts/coverage.sh                 # measure, summarise, enforce > 90 (CI + local)
scripts/coverage-badge.sh           # percentage → SVG badge
scripts/protect-main.sh             # + Coverage
.github/workflows/ci.yml            # + Coverage job (and badge on main)
CONTRIBUTING.md  README.md  CHANGELOG.md
specs/101-vuln-scanning/tasks.md    # tick T016
```

**Structure Decision**: extend the existing CI workflow with one job; keep threshold and exclusion
regex in `scripts/coverage.sh` only.

## Complexity Tracking

None.
