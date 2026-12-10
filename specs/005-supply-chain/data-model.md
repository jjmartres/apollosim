# Data Model: supply-chain policy

## Dependency policy (`deny.toml`)

| Field | Values | Rule |
| --- | --- | --- |
| advisories.yanked | `deny` | yanked versions fail |
| advisories.unmaintained | `workspace` | only direct workspace deps reported |
| advisories.ignore | list of `{ id, reason }` | every exception has a reason (FR-009) |
| licenses.allow | SPDX ids (research R2) | only permissive, MIT/Apache-compatible |
| licenses.confidence-threshold | `0.93` | |
| licenses.exceptions | `{ name, allow = [...] }` | per-crate, justified in a comment |
| bans.multiple-versions | `warn` | duplicates reported, not fatal |
| bans.wildcards | `deny` (+ `allow-wildcard-paths = true`) | |
| bans.deny | list of `{ name, reason }` | empty initially |
| sources.unknown-registry / unknown-git | `deny` | crates.io only |

## Required check

| Context | Workflow |
| --- | --- |
| `Format`, `Clippy`, `Test (ubuntu-latest)`, `Test (macos-latest)`, `Test (windows-latest)`, `MSRV`, `Layering` | `ci.yml` |
| `Dependencies` | `supply-chain.yml` |

## Branch protection (`main`)

strict = true · enforce_admins = true · PR required, 0 approvals · linear history · no force
push · no deletion.
