# Implementation Plan: Verify the release pipeline end to end

**Branch**: `aps-6-release-check` | **Date**: 2026-12-10 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `specs/006-release-check/spec.md`

## Summary

Make the release workflow verifiable and verify it: add a non-interactive command line
(`--version`, `--help`) to the binary, a pre-flight script that checks tag ⇔ workspace version ⇔
changelog section, an Intel macOS runner for `x86_64-apple-darwin`, and a smoke-test job that
downloads every archive from the published release, verifies its SHA-256 and runs
`apollosim --version` on the matching platform. Prepare `0.1.0-rc.1` in the same PR; push the tag
after merge and check the resulting pre-release.

## Technical Context

**Language/Version**: Rust 2024, MSRV 1.89; POSIX sh / bash in workflows

**Primary Dependencies**: none added (argument parsing with `std::env::args`, two flags only);
`taiki-e/create-gh-release-action` (pre-release auto-detection, `branch` guard, changelog notes),
`taiki-e/upload-rust-binary-action` (archives + `sha256`), `gh` CLI on runners for downloads

**Storage**: N/A

**Testing**: unit tests for the CLI module (all branches, writers injected); script self-test for
the pre-flight (red/green with wrong/right tags); the real tag run is the end-to-end test

**Target Platform**: `x86_64-unknown-linux-gnu` (ubuntu-latest), `aarch64-unknown-linux-gnu`
(ubuntu-24.04-arm), `x86_64-apple-darwin` (macos-15-intel), `aarch64-apple-darwin` (macos-latest),
`x86_64-pc-windows-msvc` (windows-latest)

**Project Type**: CLI binary + CI workflow

**Performance Goals**: pre-flight < 1 min; full release < 20 min

**Constraints**: coverage stays > 90% (`main.rs` stays logic-free); no new dependency; actions pinned
by SHA

**Scale/Scope**: 1 new module, 1 script, 1 workflow, version bump

## Constitution Check

| Principle | Status | Note |
| --- | --- | --- |
| I Historical fidelity | N/A | |
| II Layered architecture | PASS | CLI lives in the `apollosim` application crate |
| III Deterministic sim | N/A | |
| IV Test-first | PASS | CLI tests and pre-flight red cases before implementation |
| V TUI / Catppuccin | PASS | No-argument behaviour unchanged |
| VI Performance | N/A | |
| VII Quality gates | PASS | Release gated by pre-flight + smoke tests |
| VIII Conventions | PASS | SemVer pre-release `0.1.0-rc.1`, Keep a Changelog section |
| IX Portability | PASS | Binaries built and smoke-tested natively on all 5 targets |
| X Coverage | PASS | CLI module fully tested; `main.rs` remains the only exclusion, no branching |
| XI Documentation | PASS | CONTRIBUTING §13, README usage of `--version`/`--help` |

Post-design re-check: PASS.

## Project Structure

### Documentation (this feature)

```text
specs/006-release-check/
├── plan.md  research.md  data-model.md  quickstart.md
├── contracts/cli.md
├── contracts/release-workflow.md
└── tasks.md
```

### Source Code (repository root)

```text
crates/apollosim/src/cli.rs        # argument handling, tested with injected writers
crates/apollosim/src/main.rs       # passes args, stdout/stderr and the TUI closure to cli::main
scripts/check-release.sh           # pre-flight: tag ⇔ version ⇔ changelog section
.github/workflows/release.yml      # pre-flight, branch guard, Intel macOS, smoke-test job
Cargo.toml / Cargo.lock            # version 0.1.0-rc.1
CHANGELOG.md                       # [Unreleased] → [0.1.0-rc.1] - 2026-12-10
CONTRIBUTING.md  README.md
specs/008-coverage-gate/tasks.md   # tick T018
```

**Structure Decision**: keep all decisions in `cli.rs` so `main.rs` stays a branch-free, excluded
shim.

## Complexity Tracking

None.
