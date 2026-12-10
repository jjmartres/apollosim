# Implementation Plan: Supply-chain quality gates

**Branch**: `aps-5-supply-chain` | **Date**: 2026-12-10 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `specs/005-supply-chain/spec.md`

## Summary

Add a `deny.toml` dependency policy (advisories, licences, bans, sources) checked by
[cargo-deny](https://github.com/EmbarkStudios/cargo-deny) in a new `Supply chain` workflow whose
job **Dependencies** runs on pull requests, pushes to `main`, weekly and on demand. Make branch
protection of `main` reproducible with `scripts/protect-main.sh` (GitHub REST API through `gh`),
applied once this pull request is merged so that the new required check already exists. Document
the policy, the local command and the exception process in CONTRIBUTING. Decisions in
[research.md](research.md); interfaces in [contracts/](contracts/).

## Technical Context

**Language/Version**: TOML (cargo-deny config), GitHub Actions YAML, POSIX sh

**Primary Dependencies**: cargo-deny 0.22 (local), `EmbarkStudios/cargo-deny-action@v2` (CI),
GitHub CLI `gh` (protection script)

**Storage**: N/A

**Testing**: `cargo deny check` passes on the current tree; negative checks with an injected
GPL-licensed crate and a git-sourced crate fail (quickstart); protection verified through the API
after merge

**Target Platform**: GitHub Actions (ubuntu-latest); local check on Linux, macOS, Windows

**Project Type**: CI / repository governance

**Performance Goals**: Dependencies job < 2 minutes

**Constraints**: required-check names must match job names exactly (`Format`, `Clippy`,
`Test (ubuntu-latest)`, `Test (macos-latest)`, `Test (windows-latest)`, `MSRV`, `Layering`,
`Dependencies`); protection applied only after the `Dependencies` check exists on `main`

**Scale/Scope**: 1 config, 1 workflow, 1 script, CONTRIBUTING/README/CHANGELOG updates

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

| Principle | Status | How |
| --- | --- | --- |
| I. Historical Fidelity | N/A | |
| II. Layered Architecture | N/A | No crate change |
| III. Deterministic Simulation | N/A | |
| IV. Test-First | ✅ | Negative dependency checks run and must fail before the policy is considered done |
| V. Performance Budget | N/A | |
| VI. Accessibility & Theming | N/A | |
| VII. Quality Gates | ✅ | Implements "new dependencies licence-compatible" and makes all gates mandatory on `main` |
| VIII. Conventions | ✅ | Conventional Commits, CHANGELOG |
| IX. Portability | ✅ | `cargo deny` runs on every OS; script is POSIX sh + `gh` |
| X. Code Coverage | N/A | No Rust code |
| XI. Documentation | ✅ | CONTRIBUTING: local command, exception process, required checks |

**Result**: PASS. Post-design re-check: PASS.

## Project Structure

### Documentation (this feature)

```text
specs/005-supply-chain/
├── spec.md · plan.md · research.md · data-model.md · quickstart.md · tasks.md
├── contracts/
│   ├── dependency-policy.md   # deny.toml content contract
│   └── branch-protection.md   # protect-main.sh behaviour and settings
└── checklists/requirements.md
```

### Source Code (repository root)

```text
deny.toml                               # new: dependency policy
.github/workflows/supply-chain.yml      # new: job "Dependencies" (PR, push main, weekly, manual)
scripts/protect-main.sh                 # new: applies branch protection to main via gh api
CONTRIBUTING.md · README.md · CHANGELOG.md
```

**Structure Decision**: separate workflow so that the weekly schedule re-runs only the dependency
check, not the whole CI.

## Complexity Tracking

No violations to justify.
