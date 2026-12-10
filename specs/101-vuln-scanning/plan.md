# Implementation Plan: Vulnerability scanning and automated security updates

**Branch**: `aps-101-vuln-scanning` | **Date**: 2026-12-10 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `specs/101-vuln-scanning/spec.md`

## Summary

Add a **Trivy** job to the `Supply chain` workflow (filesystem scan: vulnerabilities, secrets,
misconfigurations) that uploads every finding as SARIF to code scanning and fails on fixable HIGH
and CRITICAL ones; pin every action in every workflow to a full commit SHA with a version comment;
enable Dependabot vulnerability alerts and automated security fixes through
`scripts/repo-security.sh`; group and prefix Dependabot updates; add `Trivy` to the required
checks (re-applied after merge). Decisions in [research.md](research.md), interfaces in
[contracts/](contracts/).

## Technical Context

**Language/Version**: GitHub Actions YAML, POSIX sh, Dependabot v2 config

**Primary Dependencies**: `aquasecurity/trivy-action` v0.36.0, `github/codeql-action/upload-sarif`
v4.39.6, `gh` CLI; Trivy locally (brew) for validation

**Storage**: N/A

**Testing**: local `trivy fs` on the repository (clean), planted fake AWS key detected (then
removed), SHA-pin lint (`grep` for non-SHA `uses:`), `repo-security.sh` read-back, CI green

**Target Platform**: GitHub Actions (ubuntu-latest)

**Project Type**: CI / repository security

**Performance Goals**: Trivy job < 2 minutes (vulnerability DB cached by the action)

**Constraints**: required-check name `Trivy`; SARIF upload needs `security-events: write` and is
skipped for fork pull requests; protection updated only after merge

**Scale/Scope**: 3 workflows touched, 2 scripts, 1 ignore file, Dependabot config, docs

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

| Principle | Status | How |
| --- | --- | --- |
| I–III, V, VI | N/A | No simulator code |
| IV. Test-First | ✅ | Planted-secret detection and SHA-pin lint run before/after the change |
| VII. Quality Gates | ✅ | New mandatory gate; pinned actions harden the gates themselves |
| VIII. Conventions | ✅ | Dependabot titles follow Conventional Commits; CHANGELOG |
| IX. Portability | ✅ | No platform-specific change; scripts POSIX sh |
| X. Code Coverage | N/A | No Rust code |
| XI. Documentation | ✅ | CONTRIBUTING (scan, ignores, security settings, pinning), roadmap APS-101 |

**Result**: PASS. Post-design re-check: PASS.

## Project Structure

### Documentation (this feature)

```text
specs/101-vuln-scanning/
├── spec.md · plan.md · research.md · data-model.md · quickstart.md · tasks.md
├── contracts/
│   ├── trivy-job.md          # job name, triggers, thresholds, outputs
│   └── repo-security.md      # repo-security.sh behaviour
└── checklists/requirements.md
```

### Source Code (repository root)

```text
.github/workflows/supply-chain.yml   # + job "Trivy"; actions pinned
.github/workflows/ci.yml             # actions pinned
.github/workflows/release.yml        # actions pinned
.github/dependabot.yml               # groups, commit prefixes, labels
.trivyignore                         # new, empty with documented format
scripts/repo-security.sh             # new: Dependabot alerts + security fixes + label
scripts/protect-main.sh              # + "Trivy" required check
CONTRIBUTING.md · README.md · CHANGELOG.md · docs/roadmap.md
specs/005-supply-chain/tasks.md      # tick T013
```

**Structure Decision**: Trivy lives in the existing `Supply chain` workflow (same triggers and
weekly schedule as the dependency check).

## Complexity Tracking

No violations to justify.
