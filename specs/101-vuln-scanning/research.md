# Research: Vulnerability scanning and automated security updates

## R1 — Trivy invocation

- **Decision**: `aquasecurity/trivy-action` v0.36.0, `scan-type: fs`, `scanners:
  vuln,secret,misconfig`, two passes in one job: (1) SARIF, all severities, `exit-code: 0`,
  uploaded with `github/codeql-action/upload-sarif` (category `trivy`); (2) table,
  `severity: HIGH,CRITICAL`, `ignore-unfixed: true`, `exit-code: 1`. Ignore file `.trivyignore`.
- **Rationale**: FR-002 — everything visible in the Security tab, only actionable severe findings
  block; the vulnerability DB is cached between the passes.
- **Alternatives considered**: a single pass failing on SARIF (hides the upload on failure unless
  `if: always()`, harder to read); GitHub CodeQL (code analysis, not secrets/dependencies for Rust
  in the same way).

## R2 — Pinning actions

Release tags of `aquasecurity/trivy-action` were re-published in March 2026 (two `0.35.0` tags with
different dates), illustrating why mutable tags are a risk.

- **Decision**: pin every `uses:` to a 40-char SHA with `# vX.Y.Z` comment, at the latest release:

  | Action | Version | SHA |
  | --- | --- | --- |
  | actions/checkout | v7.0.1 | `3d3c42e5aac5ba805825da76410c181273ba90b1` |
  | dtolnay/rust-toolchain | master | `d915a31d3cb64096b97269d1c7dd6373c82e7d31` (toolchain via `toolchain:` input) |
  | Swatinem/rust-cache | v2.9.3 | `d1527c8f67ef9af357290475d4af4b0fab8f12e0` |
  | EmbarkStudios/cargo-deny-action | v2.1.5 | `bb119f768ea239e765aeaef5769558d4f21213aa` |
  | taiki-e/create-gh-release-action | v1.12.0 | `045e5c0ed9c50cc1f96de7e891a09ad3daea245f` |
  | taiki-e/upload-rust-binary-action | v1.30.2 | `f0d45ae91ee7b8ee928de7a9d04d893a08bcbec6` |
  | aquasecurity/trivy-action | v0.36.0 | `ed142fd0673e97e23eac54620cfb913e5ce36c25` |
  | github/codeql-action/upload-sarif | v4.39.6 | `819595899d1cfe1cc8699600736abce75d59edb3` |

- **Rationale**: FR-006; Dependabot updates SHA pins and their version comments.
- **Note**: `dtolnay/rust-toolchain@stable` becomes the master SHA with `toolchain: stable`.

## R3 — Dependabot security

- **Decision**: `scripts/repo-security.sh` → `PUT repos/{repo}/vulnerability-alerts`,
  `PUT repos/{repo}/automated-security-fixes`, ensure label `dependencies` exists, then read back
  both settings; idempotent.
- **Rationale**: FR-004; currently both are disabled (checked 2026-12-10).

## R4 — Dependabot version updates

- **Decision**: per ecosystem `groups` of `minor` + `patch` updates; `commit-message.prefix`
  `build` (cargo) / `ci` (actions) with `include: scope` → `build(deps): …`, `ci(deps): …`;
  `labels: [dependencies]`; weekly on Monday.
- **Rationale**: FR-005, SC-006; titles match Conventional Commits, squash commits stay clean.

## R5 — Required check

- **Decision**: add `Trivy` to `REQUIRED_CHECKS` in `scripts/protect-main.sh`; run it after merge.
- **Rationale**: same ordering constraint as APS-5.
