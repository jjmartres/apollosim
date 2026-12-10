# Implementation Plan: Cargo workspace and crate layering

**Branch**: `aps-4-cargo-workspace` | **Date**: 2026-12-10 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `specs/004-cargo-workspace/spec.md`

## Summary

Turn the single `apollosim` package into a virtual Cargo workspace of five crates under `crates/`
(`apollosim`, `apollosim-tui`, `apollosim-sim`, `apollosim-agc`, `apollosim-rope`) with shared
metadata, dependencies and lints inherited from the root. Move the theme and the mock-up example
into `apollosim-tui`; give sim/agc/rope a documented, tested placeholder. Enforce the layering with
a portable script (`scripts/check-layering.sh`) built on `cargo tree`, run by a new CI job. See
[research.md](research.md) for decisions and [contracts/layering.md](contracts/layering.md) for
the dependency rules.

## Technical Context

**Language/Version**: Rust, edition 2024, MSRV 1.89 (local toolchain 1.100)

**Primary Dependencies**: ratatui 0.30, crossterm 0.29, catppuccin 2.9, color-eyre 0.6 (unchanged
versions; now declared once in `[workspace.dependencies]`)

**Storage**: N/A

**Testing**: `cargo test --workspace` (unit tests, TestBackend splash test, theme tests,
placeholder tests); layering script tested by a negative check in quickstart

**Target Platform**: Linux, macOS, Windows (CI matrix); release targets unchanged (5)

**Project Type**: Cargo workspace — one binary, four libraries

**Performance Goals**: N/A (no runtime change); CI wall time increase < 1 minute

**Constraints**: no runtime behaviour change; release workflow untouched or minimally changed;
`cargo run`, `cargo test`, `cargo run --example mockup` keep working from the root

**Scale/Scope**: ~1,600 lines moved, 5 manifests, 5 READMEs, 1 script, 1 CI job

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

| Principle | Status | How |
| --- | --- | --- |
| I. Historical Fidelity | N/A | No historical behaviour |
| II. Layered Architecture | ✅ | Five crates; downward-only edges; CI layering check ([contract](contracts/layering.md)); `Agc` trait deferred to APS-31 |
| III. Deterministic Simulation | N/A | No simulation code yet |
| IV. Test-First | ✅ | Placeholder tests and layering negative check written before the move; existing tests kept |
| V. Performance Budget | N/A | No runtime change |
| VI. Accessibility & Theming | ✅ | Theme moved unchanged |
| VII. Quality Gates | ✅ | Workspace lints: `unsafe_code = "forbid"`, `missing_docs = "deny"`; fmt/clippy/test/MSRV over the workspace |
| VIII. Conventions | ✅ | Conventional Commits, CHANGELOG entry |
| IX. Portability | ✅ | Layering script in POSIX sh, runs on the Linux CI job; workspace tests on 3 OSes |
| X. Code Coverage | ✅ | Every new crate has tests; no test removed |
| XI. Documentation | ✅ | README per crate, crate-level rustdoc, root README and CONTRIBUTING layout section |

**Result**: PASS. Post-design re-check: PASS.

## Project Structure

### Documentation (this feature)

```text
specs/004-cargo-workspace/
├── spec.md
├── plan.md
├── research.md
├── data-model.md
├── quickstart.md
├── contracts/
│   ├── layering.md        # allowed / forbidden dependency edges and the check's interface
│   └── workspace.md       # manifest inheritance and per-crate surface
├── checklists/requirements.md
└── tasks.md
```

### Source Code (repository root)

```text
Cargo.toml                      # virtual workspace: members, [workspace.package|dependencies|lints]
Cargo.lock
crates/
├── apollosim/                  # binary (was src/main.rs)
│   ├── Cargo.toml
│   ├── README.md
│   └── src/main.rs
├── apollosim-tui/              # ratatui front-end
│   ├── Cargo.toml
│   ├── README.md
│   ├── src/lib.rs
│   ├── src/theme.rs            # was src/theme.rs
│   └── examples/mockup.rs      # was examples/mockup.rs
├── apollosim-sim/              # flight dynamics (placeholder)
│   ├── Cargo.toml · README.md · src/lib.rs
├── apollosim-agc/              # AGC trait + implementations (placeholder)
│   ├── Cargo.toml · README.md · src/lib.rs
└── apollosim-rope/             # AGC rope assembly/loading (placeholder)
    ├── Cargo.toml · README.md · src/lib.rs
scripts/
├── check-layering.sh           # new
└── screenshots.sh              # updated to `-p apollosim-tui`
.github/workflows/ci.yml        # new "Layering" job; existing jobs cover the workspace
README.md · CONTRIBUTING.md · CHANGELOG.md · docs/roadmap.md (architecture note)
```

**Structure Decision**: virtual workspace with every crate under `crates/`, so the root holds only
workspace configuration and no crate is privileged.

## Complexity Tracking

No violations to justify.
