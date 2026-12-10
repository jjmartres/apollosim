# Research: Supply-chain quality gates

## R1 — Tool

- **Decision**: cargo-deny (checks `advisories`, `bans`, `licenses`, `sources`) with a root
  `deny.toml`; CI uses `EmbarkStudios/cargo-deny-action@v2`.
- **Rationale**: single tool covering all four concerns, RustSec database built in, standard in
  the Rust ecosystem, runs locally identically.
- **Alternatives considered**: `cargo audit` (advisories only), GitHub dependency review (no
  licence allow-list per ecosystem semantics, no sources check).

## R2 — Licence allow-list

Survey of the current tree (`cargo deny list`): Apache-2.0, MIT, Apache-2.0 WITH LLVM-exception,
Zlib, Unicode-3.0, BSL-1.0, 0BSD, Unlicense (mostly as alternatives in `OR` expressions).

- **Decision**: allow `MIT`, `Apache-2.0`, `Apache-2.0 WITH LLVM-exception`, `BSD-2-Clause`,
  `BSD-3-Clause`, `ISC`, `Zlib`, `Unicode-3.0`, `BSL-1.0`, `0BSD`, `Unlicense`, `CC0-1.0`;
  `confidence-threshold = 0.93`; no copyleft.
- **Rationale**: all permissive and compatible with redistribution under MIT OR Apache-2.0
  (constitution VII); pre-allowing common permissive licences avoids churn on Dependabot updates.
- **Alternatives considered**: allowing MPL-2.0 (weak copyleft, file-level obligations — rejected
  until a concrete need, then as a per-crate exception).

## R3 — Advisories

- **Decision**: fail on vulnerabilities (default in cargo-deny 0.22: all advisories except
  `unmaintained`/`unsound` scoping as configured); `unmaintained = "workspace"` scope, `yanked =
  "deny"`; exceptions in `ignore = [{ id, reason }]`.
- **Rationale**: spec FR-002 and edge case "unmaintained warns"; reasons mandatory (FR-009).

## R4 — Bans and duplicates

Current duplicates: `itertools` (0.14, 0.15), `memchr`, `syn` (pulled by ratatui/derive crates).

- **Decision**: `multiple-versions = "warn"`, `wildcards = "deny"` (but `allow-wildcard-paths =
  true` for internal path dependencies), empty `deny` list ready for future bans.
- **Rationale**: duplicates come from upstream; failing would block every update (FR-004).

## R5 — Sources

- **Decision**: `unknown-registry = "deny"`, `unknown-git = "deny"`, only crates.io allowed.
- **Rationale**: FR-002; supply-chain integrity.

## R6 — Workflow layout and schedule

- **Decision**: new `.github/workflows/supply-chain.yml`, job name `Dependencies`, triggers
  `pull_request`, `push: main`, `schedule: cron "0 6 * * 1"` (Monday 06:00 UTC),
  `workflow_dispatch`; permissions `contents: read`.
- **Rationale**: weekly run re-checks only dependencies; GitHub notifies the maintainer of failed
  scheduled runs (FR-005, SC-003).
- **Alternatives considered**: adding the job to `ci.yml` (the schedule would re-run the whole
  matrix).

## R7 — Branch protection

- **Decision**: `scripts/protect-main.sh` calls
  `gh api -X PUT repos/{owner}/{repo}/branches/main/protection` with: required status checks
  (strict, the eight contexts), `enforce_admins: true`, `required_pull_request_reviews` with
  `required_approving_review_count: 0` (PR mandatory, no approval needed), `restrictions: null`,
  `allow_force_pushes: false`, `allow_deletions: false`, `required_linear_history: true`
  (squash merges). Run after this PR is merged; idempotent.
- **Rationale**: FR-006/FR-007; free for public repositories; versioned and reviewable.
- **Alternatives considered**: repository rulesets (newer, but the classic API is simpler to
  script and read back); manual UI configuration (not reproducible).
- **Risk**: applying before `Dependencies` exists on `main` would block every merge — hence the
  post-merge step.
