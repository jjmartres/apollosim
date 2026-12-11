# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

- Theme selection: `t` cycles the Catppuccin flavor (Latte → Frappé → Macchiato → Mocha). The
  screen names the current flavor.
  - The choice is saved in `settings.toml` in the platform configuration folder and restored at
    start-up.
  - `--theme <flavor>` overrides it for one session.
  - A damaged settings file or a failed save never stops the simulator; a warning is printed
    after the session.
- Widget library in `apollosim_tui::widgets`, taken from the mock-ups:
  - `Panel`, `Pill`, `StatusLight`, a seven-segment `Register`, a half-block canvas
    (`HalfBlocks`), `Gauge`, `Tape` and `Timeline`;
  - a shared `tone::Tone` that gives each meaning (normal, good, info, warning, alarm) its theme
    colour.

  Every widget is drawn with the theme and has snapshot tests in the four flavors. The mock-up
  example is rebuilt on top of them, and its output is unchanged.
- Live mission clock: simulated time advances in fixed 20 ms steps, independently of the redraw
  rate (about 60 frames per second), with input handled without blocking. `space` pauses and
  resumes; `+`/`=` and `-` set the time warp (×1, ×2, ×5, ×10). After a stall (suspended process,
  frozen terminal) the clock catches up at most 0.25 s instead of jumping. `apollosim --help` lists
  the keys.
- Historical source inventory (`docs/sources.md`): 24 primary sources with verified links, rights,
  usage and dependent epics, an epic matrix, known gaps and the `[SRC-nn location]` citation
  convention, referenced from CONTRIBUTING and the pull request template.
- Project website (<https://jjmartres.github.io/apollosim/>): one page in Catppuccin Latte or
  Mocha (system preference, toggle remembered) whose centrepiece is an animated replay of the
  Apollo 11 powered descent — mission clock, DSKY, gauges, 1202/1201 alarms, P63 to P66 and the
  crew and CAPCOM callouts, every time and quote from the Lunar Surface Journal — followed by the
  screens, install guide and today's controls. The `Site` check assembles it and verifies its links
  on every pull request; pushes to `main` and release tags deploy it to GitHub Pages.

## [0.1.0-rc.1] - 2026-12-10

### Added

- Project bootstrap: Rust crate, splash screen, CI and release pipelines.
- Catppuccin theming (Latte, Frappé, Macchiato, Mocha) in `apollosim_tui::theme`.
- Roadmap with epics and user stories in `docs/roadmap.md`.
- UI mock-ups (`crates/apollosim-tui/examples/mockup.rs`) and their screenshots in `assets/screenshots/`.
- spec-kit scaffolding and project constitution v1.0.0 in `.specify/memory/constitution.md`.
- Contribution guide (`CONTRIBUTING.md`), Story and Bug issue forms, and a pull request
  template with the constitution checklist.
- Cargo workspace of five layered crates (`apollosim`, `apollosim-tui`, `apollosim-sim`,
  `apollosim-agc`, `apollosim-rope`) with shared metadata and lints, and a layering check
  (`scripts/check-layering.sh`) run in CI.
- Supply-chain policy (`deny.toml`) checked by cargo-deny on every pull request and weekly,
  and reproducible branch protection for `main` (`scripts/protect-main.sh`).
- Trivy scan (vulnerabilities, secrets, misconfigurations) with results in code scanning,
  Dependabot security updates (`scripts/repo-security.sh`), grouped Dependabot updates, and
  every CI action pinned to a commit SHA.
- Coverage gate: CI fails unless workspace line coverage is above 90% (`scripts/coverage.sh`),
  with a per-file summary, an lcov artifact and a self-hosted README badge; the splash event loop
  moved to a tested `app` module.
- `apollosim --version` / `--help` command-line flags.
- Release pipeline checks: tag/version/changelog pre-flight, native build of every target
  (Intel macOS runner) and smoke test of each published archive.
