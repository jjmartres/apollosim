# apollosim Constitution

apollosim is a terminal (TUI) simulator of the Apollo missions written in Rust, built around the
original Apollo Guidance Computer software (Comanche055 for the Command Module, Luminary099 for the
Lunar Module). This constitution defines the non-negotiable rules every specification, plan, task
and change MUST follow.

## Core Principles

### I. Historical Fidelity

- Behaviour, numerical values, procedures, alarms, verbs/nouns and displays MUST be traceable to a
  primary source: the AGC source code (Comanche055, Luminary099), the Apollo 11 flight journals and
  transcripts, the LM/CSM handbooks and the AGC/GSOP documentation.
- Every specification that models historical behaviour MUST cite its sources.
- Every deliberate simplification or deviation MUST be documented (in the spec and in code
  comments) with what the real system did and why the simulator differs.
- Invented behaviour MUST NOT be presented as historical.

**Rationale**: the project's value is authenticity; undocumented approximations silently erode it.

### II. Layered Architecture

- The codebase is split into layers: `apollosim-rope` (AGC binaries), `apollosim-agc` (computer),
  `apollosim-sim` (flight dynamics and scenarios), `apollosim-tui` (rendering and input) and the
  `apollosim` binary that wires them.
- Dependencies MUST point downwards only: the simulation and the AGC MUST NOT depend on the TUI,
  ratatui, crossterm or any terminal concern.
- The `Agc` trait is the only interface between the rest of the system and the computer; the
  simplified AGC and the AGC emulator MUST both implement it and be interchangeable without changes
  to other crates.
- The TUI renders state; it MUST NOT contain simulation or guidance logic.

**Rationale**: a headless, swappable core enables testing, a future real AGC emulator and other
front-ends.

### III. Deterministic Simulation

- The simulation MUST advance with a fixed time step, independent of the frame rate.
- All randomness MUST come from an explicit, seedable generator; no wall-clock time or global RNG
  in simulation code.
- Given the same scenario, seed and input sequence, a run MUST be bit-for-bit reproducible on every
  supported platform.
- Input MUST be recordable and replayable.

**Rationale**: determinism makes golden tests, bug reports and replays possible.

### IV. Test-First (NON-NEGOTIABLE)

- Tests MUST be written before or with the code they cover, and MUST fail before the
  implementation makes them pass.
- Logic (AGC, executive, guidance, dynamics) MUST have unit tests.
- Widgets MUST have snapshot tests rendered against ratatui's `TestBackend`.
- Flight scenarios MUST have golden tests (recorded inputs → expected trajectory/display
  checkpoints within stated tolerances).
- A bug fix MUST start with a test that reproduces the bug.

**Rationale**: a simulator of a safety-critical system must be verifiably correct; tests are the
specification that runs.

### V. Performance Budget

- The TUI MUST sustain at least 30 FPS at 160×48 cells on a mid-range laptop in release builds.
- Simulation and rendering MUST be decoupled: a slow frame MUST NOT slow down or change simulated
  time.
- Rendering MUST NOT allocate unboundedly per frame; expensive procedural content (terrain, stars)
  MUST be cached or bounded.
- Performance-sensitive changes MUST be measured (benchmarks or frame-time instrumentation) before
  and after.

**Rationale**: a sluggish cockpit breaks immersion and real-time procedures such as P64/P66.

### VI. Accessibility & Theming

- All colours MUST come from the theme layer; the four Catppuccin flavors (Latte, Frappé,
  Macchiato, Mocha) MUST be supported, switchable at runtime.
- The UI MUST remain usable without a Nerd Font (plain Unicode fallback for powerline glyphs and
  icons) and MUST degrade gracefully on 256-colour terminals.
- Information MUST NOT be conveyed by colour alone: alarms, states and warnings also carry text,
  symbols or blinking.
- Every action MUST be reachable from the keyboard, with keys documented in an in-app help.

**Rationale**: the simulator must work in real terminals for real people, not only in screenshots.

### VII. Quality Gates

- `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test` MUST pass on
  Linux, macOS and Windows before merge.
- The MSRV is Rust 1.89 (edition 2024); it is enforced in CI and raised only with a CHANGELOG entry.
- `unsafe` code is forbidden unless accompanied by a written `// SAFETY:` justification and a test;
  crates without `unsafe` MUST declare `#![forbid(unsafe_code)]`.
- Library crates MUST NOT `panic!`/`unwrap()` on recoverable errors; errors are typed.
- New dependencies MUST be justified in the plan and licence-compatible with MIT OR Apache-2.0.

**Rationale**: automated gates keep the codebase healthy without relying on memory or goodwill.

### VIII. Conventions

- All repository content (code, comments, documentation, commits, pull requests) MUST be in
  English.
- Commits MUST follow Conventional Commits; releases follow Semantic Versioning; user-visible
  changes MUST be recorded in `CHANGELOG.md` (Keep a Changelog).
- Commits and pull requests are authored in the maintainer's name and MUST NOT carry tool or
  assistant attribution trailers.

**Rationale**: consistent conventions make history readable and releases automatable.

### IX. Portability

- The simulator MUST build, run and behave identically on Windows, macOS and Linux (x86_64 and
  aarch64 where released).
- Terminal I/O MUST go through crossterm; platform-specific code MUST be isolated behind
  `#[cfg(...)]` in a dedicated module and exercised by CI on the affected platform.
- Code MUST NOT shell out to platform tools, hard-code path separators or assume a Unix terminal;
  paths use `std::path`, configuration and data directories use the platform conventions.
- The CI test matrix MUST cover the three operating systems, and every release MUST ship binaries
  for all of them; a story is not done until it works on all three.
- Supported terminals (Windows Terminal, macOS Terminal and iTerm2, common Linux terminals) are
  documented, with known limitations.

**Rationale**: a mission simulator is only useful if anyone can fly it, whatever their machine.

### X. Code Coverage

- Line coverage of the workspace MUST stay above 90%, measured in CI with `cargo llvm-cov`.
- A pull request MUST NOT lower coverage below the threshold; CI fails if it does, and the coverage
  report is published with each run.
- Exclusions (e.g. the terminal event loop in `main`, generated code) MUST be explicit, minimal and
  justified in the code with a comment.
- Coverage complements, and never replaces, meaningful assertions: tests without assertions do not
  count as coverage.

**Rationale**: a high, enforced threshold keeps the test-first principle measurable.

### XI. Documentation

- Every public item MUST have rustdoc comments; library crates MUST deny `missing_docs`, and
  examples in docs MUST compile as doc tests.
- User documentation (installation, terminal requirements, controls, mission procedures) MUST live
  in the repository and be updated in the same pull request as the behaviour it describes.
- Architecture decisions and deliberate historical simplifications MUST be recorded in `docs/`.
- The project micro website (GitHub Pages: overview, screenshots, installation, user guide,
  changelog) is part of the documentation: it MUST be built from the repository and updated in the
  same pull request as the user-visible changes and documentation it presents, and its build MUST
  pass in CI.
- Each crate MUST have a README describing its role and position in the layering.
- A story is not done until its documentation is written.

**Rationale**: documentation and the website are how users discover and fly the simulator, and how
contributors understand it; stale docs are a defect.

## Technical Constraints

- Language and stack: Rust (edition 2024), ratatui, crossterm, color-eyre, catppuccin.
- Target platforms: Linux (x86_64, aarch64), macOS (x86_64, aarch64), Windows (x86_64); release
  binaries are built by the release workflow from `v*` tags.
- Reference terminal: 160×48 true-colour; the UI MUST still render (with reduced detail) at 120×36.
- AGC rope images and historical sources keep their original licences and attribution.

## Development Workflow

- Work is planned in `docs/roadmap.md` (Jira-style key `APS`); every change traces to a story.
- One user story = one git worktree: each story is implemented on its own branch in its own
  worktree (`aps-<n>-<slug>`), never directly on `main`.
- Stories follow the spec-kit sequence: specify → (clarify) → plan → tasks → implement; the plan's
  Constitution Check MUST pass, and any violation MUST be justified in its Complexity Tracking.
- A story lands on `main` only through a pull request with green CI; the worktree and branch are
  removed after merge.

## Governance

- This constitution supersedes any other practice or guideline in the repository.
- Amendments are made through a pull request that updates this file, states the version bump and
  its rationale, and updates any dependent template or document in the same change.
- Versioning: MAJOR for removing or redefining a principle, MINOR for a new principle or materially
  expanded guidance, PATCH for clarifications and wording.
- Every plan and pull request MUST be checked against these principles; reviewers MUST reject
  changes that violate them without a documented justification.

**Version**: 1.0.0 | **Ratified**: 2026-12-10 | **Last Amended**: 2026-12-10
