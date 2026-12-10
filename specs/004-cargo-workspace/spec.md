# Feature Specification: Cargo workspace and crate layering

**Feature Branch**: `aps-4-cargo-workspace`

**Created**: 2026-12-10

**Status**: Draft

**Input**: Roadmap story APS-4: "As a developer, I want the code split into the crates of the
target architecture, so that layering rules are enforced by the compiler." Acceptance criteria:
the workspace contains the binary plus the TUI, simulation and computer components (and the rope
component as an empty skeleton); the simulation and computer components do not depend on terminal
libraries and an automated check fails if they do; the existing theme and mock-ups build from their
new location. Constitution II, VII, IX, X and XI apply.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Layering enforced by the build (Priority: P1)

A developer working on the flight simulation or the guidance computer cannot, even by accident,
make that code depend on the terminal user interface: the build structure only exposes the layers
below, and an automated check in continuous integration rejects any terminal dependency in those
components.

**Why this priority**: this is the purpose of the story and the foundation of constitution
principle II; every later epic (AGC, dynamics, emulator) relies on it.

**Independent Test**: add a terminal-library dependency to the simulation component on a throwaway
branch and observe the CI check fail; remove it and observe it pass.

**Acceptance Scenarios**:

1. **Given** the repository, **When** it is built, **Then** it consists of five components:
   the application (binary), the TUI, the simulation, the computer (AGC) and the rope (empty
   skeleton), each building on its own.
2. **Given** the dependency graph, **When** it is inspected, **Then** dependencies only point
   downwards: application → TUI → (simulation, computer); simulation → computer is allowed;
   computer → rope; nothing depends on the application, and simulation, computer and rope never
   depend on the TUI.
3. **Given** a change that makes the simulation, computer or rope component depend — directly or
   transitively — on a terminal library, **When** CI runs, **Then** a dedicated check fails with a
   message naming the offending component and library.

---

### User Story 2 - Existing features keep working from their new home (Priority: P1)

The splash screen, the Catppuccin theme and the UI mock-ups behave exactly as before; only their
location changes.

**Why this priority**: a refactoring that breaks the existing deliverables is not acceptable.

**Independent Test**: run the application, the mock-up browser and the screenshot script; compare
with the current behaviour and images.

**Acceptance Scenarios**:

1. **Given** the reorganised repository, **When** the application is launched, **Then** the splash
   screen renders and quits on `q`/`Esc` as before.
2. **Given** the theme now lives in the TUI component, **When** tests run, **Then** all existing
   theme tests pass unchanged in substance.
3. **Given** the mock-up browser, **When** it is run (interactive or HTML export), **Then** it
   produces the same scenes, and the screenshot script regenerates identical images.
4. **Given** a release tag, **When** the release workflow runs, **Then** it still publishes an
   `apollosim` executable for every target.

---

### User Story 3 - Each component is documented and held to the quality gates (Priority: P2)

A contributor opening any component finds a short README explaining its role and its place in the
layering; library components refuse undocumented public items and unsafe code.

**Why this priority**: constitution VII and XI; cheap to add now, expensive to retrofit.

**Independent Test**: remove a doc comment from a public item of a library component and observe
the build fail; read each component README.

**Acceptance Scenarios**:

1. **Given** any component, **When** a contributor opens it, **Then** a README states its
   responsibility, what it may depend on and what it must not.
2. **Given** a library component, **When** a public item lacks documentation or unsafe code is
   added, **Then** the build fails.
3. **Given** the whole repository, **When** the quality gates run (format, lint with warnings as
   errors, tests, minimum toolchain 1.89, three operating systems), **Then** they all pass.

### Edge Cases

- A terminal library reaching the simulation through a transitive dependency (e.g. a utility crate
  that itself pulls it in) must also be caught.
- Development-only dependencies (used only by tests) of the simulation or computer must not pull a
  terminal library either, so that their tests stay headless.
- The rope component is empty: it must still build, be documented and pass all gates.
- Contributors' existing commands (`cargo run`, `cargo test`, `cargo run --example mockup`) keep
  working from the repository root.
- Version and metadata (licence, authors, repository, MSRV) stay consistent across components.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The repository MUST be organised as one workspace of five components: application
  (`apollosim`, executable), `apollosim-tui`, `apollosim-sim`, `apollosim-agc`, `apollosim-rope`.
- **FR-002**: Dependencies MUST follow the layering of constitution II: application → TUI →
  simulation / computer; simulation → computer allowed; computer → rope; no upward or TUI
  dependency from simulation, computer or rope.
- **FR-003**: An automated check, run in CI on every pull request, MUST fail if simulation, computer
  or rope depends (normal, dev or build dependency, direct or transitive) on a terminal library
  (`ratatui`, `crossterm` or any `ratatui-*` crate), and MUST report the offending path.
- **FR-004**: The theme MUST move to the TUI component with its public behaviour and tests
  unchanged; the mock-up browser MUST move with it and remain runnable from the repository root
  under the same name.
- **FR-005**: The screenshot script MUST keep regenerating the same images.
- **FR-006**: The application MUST keep its name, behaviour, version and the `apollosim`
  executable; the release workflow MUST keep producing it for all five targets.
- **FR-007**: Shared metadata (version, edition, MSRV 1.89, licence, authors, repository) MUST be
  defined once and inherited by every component.
- **FR-008**: Every library component MUST forbid unsafe code and deny undocumented public items;
  the application MUST forbid unsafe code.
- **FR-009**: Every component MUST have a README describing its responsibility and allowed
  dependencies; the root README and CONTRIBUTING describe the layout.
- **FR-010**: The `Agc` trait and any simulation or computer logic are out of scope (APS-31 and
  later); simulation, computer and rope contain only a documented, tested placeholder.
- **FR-011**: All existing CI jobs (format, lint, tests on Linux/macOS/Windows, MSRV) MUST pass on
  the whole workspace.

### Key Entities

- **Component (crate)**: name, kind (executable or library), responsibility, allowed dependencies.
- **Layering rule**: an allowed or forbidden dependency edge between components or onto terminal
  libraries.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: 5 components exist and each builds and tests on its own.
- **SC-002**: Introducing a terminal dependency into the simulation, computer or rope component
  makes CI fail in 100% of cases (direct and transitive), within the existing CI run time.
- **SC-003**: 100% of existing tests still pass; the mock-up screenshots regenerate with no
  visual difference.
- **SC-004**: The release workflow produces the executable for 5 of 5 targets.
- **SC-005**: 5 of 5 components have a README; 0 undocumented public items in library components.

## Assumptions

- Components live in a `crates/` directory; the root manifest is a virtual workspace (exact layout
  decided in the plan).
- A single version is shared by all components (released together); components are not
  published to crates.io for now.
- The simulation may depend on the computer component to exchange data in later stories; this
  story only allows the edge, it does not create it.
- The terminal-dependency check is implemented with standard toolchain commands, no paid service.
- Coverage enforcement itself is APS-8; this story keeps all existing tests and adds tests for the
  placeholders.
