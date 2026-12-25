# apollosim — Roadmap

This roadmap breaks the project down into **epics** and **user stories** in a
Jira-compatible format. Each story is meant to be turned into a
[spec-kit](https://github.com/github/spec-kit) feature
(`/speckit.specify` → `/speckit.plan` → `/speckit.tasks` → `/speckit.implement`),
on its own branch, and governed by the project constitution (APS-2).

- **Project key:** `APS`
- **Issue types:** Epic, Story, Spike
- **Estimation:** story points (Fibonacci: 1, 2, 3, 5, 8, 13)
- **Priority:** Highest · High · Medium · Low
- **Definition of Done (all stories):** spec, plan and tasks committed under
  `specs/`; code reviewed; CI green (fmt, clippy, tests on Linux/macOS/Windows,
  MSRV); public items documented; `CHANGELOG.md` updated; screenshots
  regenerated when the UI changes.

## Releases

| Release | Theme | Epics |
| --- | --- | --- |
| **v0.1 — Pre-flight** | Foundations, TUI shell, interactive DSKY | APS-1, APS-10, APS-20 |
| **v0.2 — Eagle has wings** | Simplified LGC + flight dynamics: fly P63 → P66 | APS-30, APS-40, APS-50, APS-60 |
| **v0.3 — Tranquility Base** | Full descent scenario, scoring, debrief, packaging | APS-70, APS-90 |
| **v1.0 — Luminary099** | Real AGC emulator running the original flight software | APS-80 |
| **v1.1 — Return to orbit** | Apollo 12 and 14 landings, lunar ascent, rendezvous | APS-100 (LM side) |
| **Backlog** | CM phases: Comanche055, navigation, TLI, entry | APS-100 (CM side) |
| **v1.2 — The whole flight** | Launch, lunar orbit insertion, undocking and DOI, lunar surface | APS-120 |

## Epics overview

| Key | Epic | Release | Points |
| --- | --- | --- | --- |
| [APS-1](#aps-1--epic-project-foundations--spec-driven-workflow) | Project foundations & spec-driven workflow | v0.1 | 32 |
| [APS-10](#aps-10--epic-tui-shell--design-system) | TUI shell & design system | v0.1 | 40 |
| [APS-20](#aps-20--epic-dsky) | DSKY | v0.1 | 21 |
| [APS-30](#aps-30--epic-simplified-lunar-guidance-computer) | Simplified Lunar Guidance Computer | v0.2 | 52 |
| [APS-40](#aps-40--epic-lm-flight-dynamics) | LM flight dynamics | v0.2 | 37 |
| [APS-50](#aps-50--epic-out-the-window-view) | Out-the-window view | v0.2 | 29 |
| [APS-60](#aps-60--epic-flight-instruments) | Flight instruments | v0.2 | 21 |
| [APS-70](#aps-70--epic-powered-descent-scenario) | Powered descent scenario | v0.3 | 26 |
| [APS-80](#aps-80--epic-agc-emulation-luminary099) | AGC emulation (Luminary099) | v1.0 | 76 |
| [APS-90](#aps-90--epic-packaging--distribution) | Packaging & distribution | v0.3 | 13 |
| [APS-100](#aps-100--epic-further-mission-phases) | Further mission phases | v1.1 · Backlog | 73 |
| [APS-120](#aps-120--epic-the-remaining-apollo-11-phases) | The remaining Apollo 11 phases | v1.2 | 34 |

## Target architecture

The constitution (APS-2, principle II) locks in this layering; the workspace implements it since
APS-4 and `scripts/check-layering.sh` enforces it in CI.

```text
apollosim (binary)
 ├── apollosim-tui      ratatui front-end: layout, widgets, theme, input
 ├── apollosim-sim      flight dynamics, environment, scenario, clock (no I/O)
 ├── apollosim-agc      `Agc` trait + implementations
 │    ├── simplified    Rust re-implementation of the key programs (v0.2)
 │    └── emulator      cycle-level AGC running the Luminary099 rope (v1.0)
 └── apollosim-rope     build-time assembly / loading of the AGC source
```

The `Agc` trait is the seam that lets the simplified computer be replaced by the
real emulator without changing the TUI or the simulation.

---

## APS-1 · [Epic] Project foundations & spec-driven workflow

| Field | Value |
| --- | --- |
| Release | v0.1 |
| Priority | Highest |
| Labels | `foundations`, `process` |

**Goal:** set up the governance, tooling and quality gates every later story
relies on, starting with the spec-kit constitution.

### APS-2 · [Story] Establish the project constitution with spec-kit

| Field | Value |
| --- | --- |
| Epic | APS-1 |
| Priority | Highest |
| Story points | 3 |
| Labels | `spec-kit`, `governance` |
| Depends on | — |

**User story:** As the maintainer, I want a written project constitution, so
that every spec, plan and implementation follows the same non-negotiable
principles.

**Acceptance criteria**

- **Given** the repository, **when** spec-kit is initialised (`specify init --here`),
  **then** the `.specify/` scaffolding is committed, and agent-specific local
  files stay git-ignored.
- **Given** `/speckit.constitution` is run, **then**
  `.specify/memory/constitution.md` defines, at minimum:
  1. **Historical fidelity** — behaviour, values and procedures are traceable to
     primary sources (AGC source, Apollo 11 flight journal, LM handbooks); every
     deliberate simplification is documented.
  2. **Layered architecture** — the simulation and the AGC never depend on the
     TUI; the `Agc` trait is the only interface to the computer.
  3. **Deterministic simulation** — fixed time step, seedable randomness,
     reproducible runs.
  4. **Test-first** — unit tests for logic, snapshot tests for widgets, golden
     tests for flight scenarios.
  5. **Performance budget** — at least 30 FPS at 160×48 on a mid-range laptop,
     with the simulation decoupled from rendering.
  6. **Accessibility & theming** — Catppuccin flavors, a no-Nerd-Font fallback,
     no information conveyed by colour alone.
  7. **Quality gates** — rustfmt, clippy `-D warnings`, MSRV policy, no `unsafe`
     without a written justification.
  8. **Conventions** — English documentation, Conventional Commits, SemVer,
     Keep a Changelog.
  9. **Governance** — how the constitution is amended and versioned.
- **Given** the constitution, **then** it carries a version and a ratification
  date, and the spec/plan templates reference its principles.

**Notes:** first story of the project; everything else is specified against it.

### APS-3 · [Story] Contribution guide and spec-kit workflow documentation

| Field | Value |
| --- | --- |
| Epic | APS-1 |
| Priority | High |
| Story points | 2 |
| Labels | `docs`, `process` |
| Depends on | APS-2 |

**User story:** As a contributor, I want a documented workflow from a roadmap
story to a merged pull request, so that I can contribute without guesswork.

**Acceptance criteria**

- `CONTRIBUTING.md` describes the one-story-one-worktree workflow, branch naming
  (`aps-<n>-<slug>`), the spec-kit command sequence with spec folders numbered
  after the story (`specs/<nnn>-<slug>`), commit conventions and the release
  process.
- Issue and pull request templates exist under `.github/`.
- The README links to the roadmap and the contribution guide.

### APS-4 · [Story] Cargo workspace and crate layering

| Field | Value |
| --- | --- |
| Epic | APS-1 |
| Priority | High |
| Story points | 3 |
| Labels | `architecture` |
| Depends on | APS-2 |

**User story:** As a developer, I want the code split into the crates of the
target architecture, so that layering rules are enforced by the compiler.

**Acceptance criteria**

- The workspace contains `apollosim` (bin), `apollosim-tui`, `apollosim-sim` and
  `apollosim-agc`.
- `apollosim-sim` and `apollosim-agc` do not depend on `ratatui` or `crossterm`;
  a CI check fails if they do.
- The existing theme module and mock-ups build from their new location.

### APS-5 · [Story] Supply-chain quality gates

| Field | Value |
| --- | --- |
| Epic | APS-1 |
| Priority | Medium |
| Story points | 3 |
| Labels | `ci`, `security` |
| Depends on | APS-4 |

**User story:** As the maintainer, I want dependency checks in CI, so that
vulnerable or incompatible dependencies are caught early.

**Acceptance criteria**

- `cargo deny` checks advisories, licences (MIT/Apache-compatible allow-list)
  and duplicate dependencies.
- Branch protection on `main` requires the CI checks.

### APS-6 · [Story] Verify the release pipeline end to end

| Field | Value |
| --- | --- |
| Epic | APS-1 |
| Priority | Medium |
| Story points | 2 |
| Labels | `release`, `ci` |
| Depends on | — |

**User story:** As a user, I want downloadable binaries for my platform, so that
I can run apollosim without a Rust toolchain.

**Acceptance criteria**

- Pushing a `v0.1.0-rc.1` tag creates a GitHub pre-release with archives for the
  five targets, each with a SHA-256 checksum.
- Each archive's binary starts on its platform (smoke-tested on CI runners).
- The release notes come from the matching `CHANGELOG.md` section.

### APS-7 · [Spike] Historical source inventory

| Field | Value |
| --- | --- |
| Epic | APS-1 |
| Priority | High |
| Story points | 3 |
| Labels | `research`, `fidelity` |
| Depends on | — |

**Goal:** collect and reference the primary sources used to calibrate the
simulator.

**Acceptance criteria**

- `docs/sources.md` lists, with links and licences: Luminary099 / Comanche055
  source, the Apollo 11 Lunar Surface Journal timeline, LM Apollo Operations
  Handbook (DPS, RCS, LR), the DSKY verb/noun tables and the LPD procedure.
- Each source records which epics depend on it.

### APS-8 · [Story] Code coverage gate above 90%

| Field | Value |
| --- | --- |
| Epic | APS-1 |
| Priority | High |
| Story points | 3 |
| Labels | `ci`, `testing` |
| Depends on | APS-4 |

**User story:** As the maintainer, I want CI to measure code coverage and fail
below 90%, so that the constitution's coverage principle (X) is enforced rather
than hoped for.

**Acceptance criteria**

- A CI job runs `cargo llvm-cov --workspace` and fails when line coverage is
  at or below 90% (`--fail-under-lines`).
- The coverage summary is published on each pull request (job summary or
  comment) and an `lcov` report is uploaded as an artifact.
- Exclusions (e.g. the terminal event loop) are explicit, minimal and justified
  in code comments.
- The README shows a coverage badge, and `CONTRIBUTING.md` explains how to run
  coverage locally.
- Branch protection on `main` requires the coverage job.

### APS-9 · [Story] Project micro website on GitHub Pages

| Field | Value |
| --- | --- |
| Epic | APS-1 |
| Priority | Medium |
| Story points | 5 |
| Labels | `docs`, `website`, `ci` |
| Depends on | APS-3 |

**User story:** As a visitor, I want a small project website, so that I can see
what apollosim looks like, install it and learn to fly it without reading the
repository.

**Acceptance criteria**

- The site sources live in the repository (`site/`), built with a static site
  generator chosen in the plan (e.g. Zola or mdBook), themed with Catppuccin
  (light/dark flavors).
- Pages: landing page with the hero screenshot and theme gallery, installation
  (per platform, terminal and Nerd Font requirements), user guide (controls,
  DSKY basics), roadmap and changelog — the last two generated from
  `docs/roadmap.md` and `CHANGELOG.md`, not duplicated.
- A CI job builds the site on every pull request (link check included) and a
  workflow deploys it to GitHub Pages on push to `main` and on release tags.
- The README links to the site, and `CONTRIBUTING.md` explains how to preview
  it locally and that it is updated in the same pull request as the features it
  presents (constitution principle XI).

### APS-101 · [Story] Vulnerability scanning and automated security updates

| Field | Value |
| --- | --- |
| Epic | APS-1 |
| Priority | High |
| Story points | 3 |
| Labels | `ci`, `security` |
| Depends on | APS-5 |

> Keys are sequential: the APS-1 block (APS-2…APS-9) was full, so this follow-up of APS-5 takes
> the next free key.

**User story:** As the maintainer, I want the repository scanned for vulnerabilities, leaked
secrets and misconfigurations, and vulnerable dependencies fixed automatically, so that security
issues surface in GitHub's Security tab and get patched without manual watch.

**Acceptance criteria**

- A Trivy filesystem scan (vulnerabilities, secrets, misconfigurations) runs on pull requests,
  pushes to `main`, weekly and on demand; all findings go to code scanning (SARIF) and fixable
  HIGH/CRITICAL ones fail the `Trivy` check, which is required on `main`.
- Every action in the workflows is pinned to a full commit SHA with its version in a comment.
- Dependabot vulnerability alerts and automated security fixes are enabled by
  `scripts/repo-security.sh`; version updates are grouped (minor/patch), prefixed
  `build(deps)`/`ci(deps)` and labelled `dependencies`.

### APS-107 · [Story] One-page website with an animated descent replay

| Field | Value |
| --- | --- |
| Epic | APS-1 |
| Priority | Medium |
| Story points | 5 |
| Labels | `docs`, `website` |
| Depends on | APS-9 |

> Follow-up of APS-9, after the maintainer's review: the documentation-book site is replaced by a
> single page focused on the simulation. Keys APS-101…APS-106 are taken (APS-101 by the security
> story, APS-102…APS-106 by the APS-100 candidates), so this story takes APS-107.

**User story:** As a visitor, I want a single, fluid page that shows the simulation itself, so
that I understand apollosim in seconds and find how to install it without leaving the page.

**Acceptance criteria**

- One hand-written HTML page (no generator, no third-party script, font or tracker), light/dark
  toggle (Catppuccin Latte/Mocha) following the system by default and remembered.
- Centrepiece: an animated replay of the Apollo 11 powered descent in a simulated terminal
  (mission clock, DSKY, altitude/rate/fuel, 1202/1201 alarms, P63→P64→P66, mission log), every
  time and quote from the Lunar Surface Journal or the mission report, labelled as a mock-up;
  play/pause, restart, speed; reduced motion honoured.
- Short sections: about, screenshots, install, today's controls; roadmap, changelog, sources and
  contribution guide linked on GitHub. Readable without JavaScript.
- The `Site` check (assembly + internal link check) and the GitHub Pages deployment keep working.

---

## APS-10 · [Epic] TUI shell & design system

| Field | Value |
| --- | --- |
| Release | v0.1 |
| Priority | Highest |
| Labels | `tui` |

**Goal:** a robust application shell and a reusable widget library that turn
the mock-ups into production components.

### APS-11 · [Story] Application loop with fixed-rate simulation and rendering

| Field | Value |
| --- | --- |
| Epic | APS-10 |
| Priority | Highest |
| Story points | 5 |
| Labels | `tui`, `architecture` |
| Depends on | APS-4 |

**User story:** As a player, I want smooth, responsive screens, so that the
simulator feels alive.

**Acceptance criteria**

- The simulation ticks at a fixed rate, independently of the render rate.
- Input is handled without blocking; the UI redraws at least 30 times per second.
- Pause (`space`) and time acceleration (×1, ×2, ×5, ×10) are supported.
- The terminal is always restored on exit, including on panic.

### APS-12 · [Story] Widget library from the mock-ups

| Field | Value |
| --- | --- |
| Epic | APS-10 |
| Priority | High |
| Story points | 8 |
| Labels | `tui`, `design-system` |
| Depends on | APS-11 |

**User story:** As a developer, I want reusable widgets (panel, pill, status
light, seven-segment register, half-block canvas, gauge, tape, timeline), so
that screens are consistent and fast to build.

**Acceptance criteria**

- Each widget implements `ratatui::widgets::Widget` and takes a `Theme`.
- Each widget has snapshot tests (e.g. `insta`) in all four flavors.
- The mock-up example is rebuilt on top of the library.

### APS-13 · [Story] Theme selection and persistent settings

| Field | Value |
| --- | --- |
| Epic | APS-10 |
| Priority | Medium |
| Story points | 3 |
| Labels | `tui`, `settings` |
| Depends on | APS-12 |

**User story:** As a player, I want to choose my Catppuccin flavor and have it
remembered, so that the simulator matches my terminal.

**Acceptance criteria**

- `t` cycles Latte → Frappé → Macchiato → Mocha at runtime.
- The choice is saved to a config file in the platform config directory and
  restored at start-up; `--theme <flavor>` overrides it.

### APS-14 · [Story] Font and colour capability fallbacks

| Field | Value |
| --- | --- |
| Epic | APS-10 |
| Priority | Medium |
| Story points | 5 |
| Labels | `tui`, `accessibility` |
| Depends on | APS-12 |

**User story:** As a player without a Nerd Font or a true-color terminal, I want
a readable interface, so that I can still use the simulator.

**Acceptance criteria**

- `--no-nerd-font` (or auto-detection) replaces powerline caps with plain glyphs.
- On 256-colour terminals, colours are mapped to the nearest palette entries.
- Status is never conveyed by colour alone (labels or symbols accompany it).

### APS-15 · [Story] Responsive layout and minimum terminal size

| Field | Value |
| --- | --- |
| Epic | APS-10 |
| Priority | Medium |
| Story points | 5 |
| Labels | `tui` |
| Depends on | APS-12 |

**User story:** As a player, I want the layout to adapt to my terminal size, so
that it works on a laptop as well as on a large screen.

**Acceptance criteria**

- Layouts are defined for 120×36 (compact) and 160×48 (full).
- Below the minimum size, a clear "terminal too small" screen shows the
  required size.
- `tab` switches the main view (window / DSKY focus) in compact mode.

### APS-16 · [Story] Help overlay and key bindings

| Field | Value |
| --- | --- |
| Epic | APS-10 |
| Priority | Low |
| Story points | 3 |
| Labels | `tui`, `ux` |
| Depends on | APS-12 |

**User story:** As a new player, I want an in-app help screen, so that I can
learn the controls without leaving the simulator.

**Acceptance criteria**

- `?` toggles an overlay listing every key binding by context.
- The footer bar always shows the most relevant bindings for the current screen.

### APS-115 · [Story] Next-action hints

| Field | Value |
| --- | --- |
| Epic | APS-10 |
| Priority | Medium |
| Story points | 8 |
| Labels | `tui`, `ux`, `scenario` |
| Depends on | APS-16, APS-72, APS-87, APS-102, APS-103, APS-104, APS-105, APS-106, APS-113 |

**User story:** As a player, I want the cockpit to suggest the next expected action with the
exact keys, so that every mission is fun to fly without knowing the checklists by heart.

**Acceptance criteria**

- A one-line NEXT hint above the key bar, in every flight screen and the DSKY sandbox, gives the
  action, why the crew did it and the exact keys.
- Every flyable phase is covered, on every computer: the Apollo 11, 12 and 14 descents, the
  ascent, the rendezvous, the translunar coast and the entry.
- An operator error (OPR ERR) or a program alarm turns the hint into how to recover; the end of a
  flight points to the debrief.
- Hints are drawn from what the player sees only and never change the flight.
- On by default; `h` toggles them, the settings file keeps the choice (`hints`), `--no-hints`
  wins over the file.
- At the minimum terminal sizes the hint shares the key bar row; one row more gives it its own.
- The scripted crews' tests check that the hint names the keys they press at each decision.

**Delivered** (specs/115-next-hints): as noted. The hints are drawn by `apollosim_sim::hints` from
a `Situation` the flight builds, so they read only what the player sees; every scripted crew
checks, before each PRO, ENTR, load, ABORT STAGE, jump or MARK, that the hint names it. The
mission select footer lists `h hints`; the cockpit's key bar leaves it to the help.

### APS-116 · [Bug] Display fixes: round art, wrapped mission log, engine names

| Field | Value |
| --- | --- |
| Epic | APS-10 |
| Priority | Medium |
| Story points | 3 |
| Labels | `tui`, `bug` |
| Depends on | APS-13, APS-70, APS-104 |

**Bug:** reported on v0.3.0 (2026-12-23). The half-block art assumed cells twice as tall as wide,
so on a terminal with taller cells (about 2.57 there) the Moon and the Earth looked stretched; the
mission log cut CAPCOM's call-outs at the panel's edge; the translunar and entry logs said
"Descent engine on" for the S-IVB and SPS burns.

**Acceptance criteria**

- The terminal's cell ratio is read at start and on resize from its size in pixels; without a
  usable report (zero, or outside 1 to 4) the ratio is 2, the old look.
- The Earthrise art, the translunar map, the sextant view and the window's terrain view draw round
  things round at any ratio; nothing changes at the default ratio.
- Long log entries wrap under their text; the newest entries that fit are shown, the newest whole.
- The cruise log names the S-IVB for TLI and the SPS for the command module's burns.

**Delivered** (specs/116-display-fixes): as noted. The ratio is measured with the terminal's
window size in pixels (crossterm), only by the program itself, so tests draw at the default; it
reaches the widgets through `Theme::cell_ratio`, and the art scales its rows by
`Theme::pixel_aspect`. The `Timeline` widget wraps and picks the entries itself.

---

### APS-125 · [Story] Fast-forward to the next step

| Field | Value |
| --- | --- |
| Epic | APS-10 |
| Priority | Medium |
| Story points | 5 |
| Labels | `tui`, `ux`, `scenario` |
| Depends on | APS-115, APS-121 |

**User story:** As a player, I want to fast-forward the flight to just before the next step, so
that long waits pass quickly while the simulation, the computer, CAPCOM's calls and the mission
log keep running for real.

Asked by the player on 2026-12-25, after v0.4.0. `j` jumps instantly (the coast propagated
without the computer); `>` runs the flight itself, as fast as the machine allows.

**Acceptance criteria**

- `>` runs the flight as fast as the machine allows to two minutes before the phase's next step
  (an ignition, a PAD read-up, a call, the entry interface…), then returns to ×1 with a notice
  naming the step; every flight of every mission has its steps.
- It stops earlier when something needs the player: a program alarm, a flashing display, a PAD
  read-up, the engine lighting, the end of the flight.
- Space, `+`, `-`, `>`, `j` and Esc interrupt it; during a burn, the boost, a P52 or P57, or with
  no step more than two minutes ahead, `>` says why it is refused.
- The header shows the fast-forward and the time left; the frame rate holds.
- It is not recorded: save, resume, replay and scores are unchanged; `j` is unchanged.
- The NEXT hints that offer `j` offer `>` too; the help, the README and the site list it.

**Delivered** (specs/125-fast-forward): as noted. Each flight gives its steps and what needs the
player (`apollosim_sim::fast`: `Step`, `Refusal`, `Attention`); the app runs steps for 24 ms of
each frame while a fast-forward is set, so the speed follows the machine and the computer (about
×770 for the simplified CMC, ×380 for Comanche055, ×2550 and ×550 in the descent) and the frame
rate holds. The lunar surface's steps are its calls up to the next alignment to fly.

## APS-20 · [Epic] DSKY

| Field | Value |
| --- | --- |
| Release | v0.1 |
| Priority | Highest |
| Labels | `dsky` |

**Goal:** a faithful, fully interactive Display & Keyboard, independent of the
computer behind it.

### APS-21 · [Story] DSKY display model

| Field | Value |
| --- | --- |
| Epic | APS-20 |
| Priority | Highest |
| Story points | 3 |
| Labels | `dsky`, `core` |
| Depends on | APS-4 |

**User story:** As a developer, I want a UI-independent model of the DSKY
display, so that any computer implementation can drive it.

**Acceptance criteria**

- The model holds PROG, VERB, NOUN, R1–R3 (sign + five digits, each digit
  individually blankable) and the 14 status lights plus COMP ACTY.
- VERB/NOUN flashing (operator input requested) is represented.
- The model is covered by unit tests.

### APS-22 · [Story] DSKY widget

| Field | Value |
| --- | --- |
| Epic | APS-20 |
| Priority | Highest |
| Story points | 5 |
| Labels | `dsky`, `tui` |
| Depends on | APS-12, APS-21 |

**User story:** As a player, I want the DSKY rendered as in the mock-ups, so that
it looks and reads like the real panel.

**Acceptance criteria**

- Seven-segment registers with ghost segments, EL labels, status lights and
  keypad match the mock-up layout in all four flavors.
- Flashing VERB/NOUN blink at about 1.5 Hz; lit lights follow the model.

### APS-23 · [Story] Keyboard and mouse input for the keypad

| Field | Value |
| --- | --- |
| Epic | APS-20 |
| Priority | High |
| Story points | 3 |
| Labels | `dsky`, `input` |
| Depends on | APS-22 |

**User story:** As a player, I want to key verbs and nouns from my keyboard or
by clicking, so that I can operate the computer naturally.

**Acceptance criteria**

- Keys map to DSKY keys: `v` VERB, `n` NOUN, `0-9`, `+`, `-`, `Enter` ENTR,
  `c` CLR, `p` PRO, `k` KEY REL, `r` RSET.
- Clicking a keypad key presses it; the key shows a pressed state.
- Key codes are delivered to the `Agc` as 5-bit keycodes, as on channel 15.

### APS-24 · [Story] DSKY standalone sandbox mode

| Field | Value |
| --- | --- |
| Epic | APS-20 |
| Priority | Medium |
| Story points | 5 |
| Labels | `dsky`, `ux` |
| Depends on | APS-23, APS-31 |

**User story:** As a curious user, I want a sandbox where I can practise
verb/noun entry, so that I can learn the DSKY before flying.

**Acceptance criteria**

- `apollosim dsky` opens a full-screen DSKY connected to the simplified AGC.
- V16N36 shows the mission clock; V35 runs the lamp test; invalid entries light
  OPR ERR.

### APS-25 · [Story] DSKY verb/noun reference panel

| Field | Value |
| --- | --- |
| Epic | APS-20 |
| Priority | Low |
| Story points | 5 |
| Labels | `dsky`, `docs` |
| Depends on | APS-22 |

**User story:** As a player, I want a searchable verb/noun cheat sheet, so that
I do not need external documentation during a flight.

**Acceptance criteria**

- A side panel lists the verbs, nouns and programs supported by the active
  `Agc`, with units and register formats.
- The list is generated from the same table the computer uses (single source of
  truth).

---

## APS-30 · [Epic] Simplified Lunar Guidance Computer

| Field | Value |
| --- | --- |
| Release | v0.2 |
| Priority | High |
| Labels | `agc` |

**Goal:** a Rust re-implementation of the descent-relevant LGC behaviour,
behind the `Agc` trait, good enough to fly a credible descent.

### APS-31 · [Story] `Agc` trait and I/O contract

| Field | Value |
| --- | --- |
| Epic | APS-30 |
| Priority | Highest |
| Story points | 5 |
| Labels | `agc`, `architecture` |
| Depends on | APS-4, APS-21 |

**User story:** As a developer, I want a single interface between the computer
and the rest of the simulator, so that implementations can be swapped.

**Acceptance criteria**

- The trait covers DSKY I/O, IMU (attitude, accelerometer counts), landing radar
  (altitude, velocity, data good), engine commands (DPS throttle, gimbal, RCS jet
  requests), discretes (abort, mode switches) and time stepping.
- A mock implementation enables tests of the TUI and the simulation.
- An ADR in `docs/adr/` records the design.

### APS-32 · [Story] Executive, waitlist and restart behaviour

| Field | Value |
| --- | --- |
| Epic | APS-30 |
| Priority | High |
| Story points | 8 |
| Labels | `agc`, `fidelity` |
| Depends on | APS-31 |

**User story:** As a player, I want program alarms to occur for the right
reasons, so that the 1201/1202 alarms of Apollo 11 can be re-lived.

**Acceptance criteria**

- Jobs are scheduled with priorities and a limited number of core sets (and VAC
  areas); overflow raises 1202 (no core sets) or 1201 (no VAC areas).
- A software restart preserves the guidance state, lights PROG (the RESTART lamp
  is lit only by a hardware restart), and shows the alarm through V05N09, as in
  the flight software.
- A scenario option reproduces the rendezvous-radar cycle-stealing load that
  caused the Apollo 11 alarms.

### APS-33 · [Story] Verb/noun processor (PINBALL subset)

| Field | Value |
| --- | --- |
| Epic | APS-30 |
| Priority | High |
| Story points | 8 |
| Labels | `agc`, `dsky` |
| Depends on | APS-31 |

**User story:** As a player, I want the standard verbs and nouns to behave as in
the flight software, so that procedures from the flight plan work.

**Acceptance criteria**

- Display verbs V01–V06 and monitor verbs V11–V16; load verbs V21–V25; V32,
  V34, V35, V36, V37 (change program), V57 (landing radar update).
- Nouns needed for descent: N09, N36, N60, N63, N64, N68, N69 (with correct
  scaling and units).
- Invalid sequences light OPR ERR; KEY REL and flashing behave as on the real
  DSKY.

### APS-34 · [Story] P63 braking phase guidance

| Field | Value |
| --- | --- |
| Epic | APS-30 |
| Priority | High |
| Story points | 8 |
| Labels | `agc`, `guidance` |
| Depends on | APS-33, APS-42, APS-44, APS-109, APS-110 |

**User story:** As a commander, I want P63 to fly the braking phase
automatically from PDI, so that I reach high gate on a correct trajectory.

**Acceptance criteria**

- P63 runs ignition sequencing (ullage, V99 "go to ignite" flashing) and
  quadratic-acceleration guidance towards high gate targets.
- Throttle stays at the fixed throttle position until the commanded thrust
  falls inside the throttleable range.
- Landing radar data are incorporated after V57; N68 shows range, time to go and
  velocity.
- Automatic transition to P64 at high gate.

> In Luminary099, N68's third register is ΔH (landing radar minus computed altitude); the
> velocity is on N63, refreshed during the burn.

### APS-109 · [Story] LGC navigation: IMU readings and state vector

| Field | Value |
| --- | --- |
| Epic | APS-30 |
| Priority | High |
| Story points | 5 |
| Labels | `agc`, `navigation` |
| Depends on | APS-32, APS-108 |

> Keys are sequential: the APS-30 block (APS-31…APS-36) has no free key left before APS-40, so
> this prerequisite of P63, split out of APS-34, takes the next free key.

**User story:** As the guidance computer, I want to know my attitude and to keep my state vector
from the IMU, so that the landing programs can guide.

**Acceptance criteria**

- The computer reads the CDU angles into its body-to-stable-member transformation and the PIPA
  counts into velocity increments, as SERVICER does every 2 seconds (average-G integration with
  the lunar gravity model).
- A state vector (position, velocity, time) can be loaded, as by an uplink, and is propagated.
- Elementary functions are deterministic (same bits on every platform).

### APS-110 · [Story] LGC digital autopilot

| Field | Value |
| --- | --- |
| Epic | APS-30 |
| Priority | High |
| Story points | 5 |
| Labels | `agc`, `dap` |
| Depends on | APS-43, APS-109 |

> Keys are sequential: split out of APS-34 like APS-109.

**User story:** As the guidance computer, I want an attitude autopilot that fires the RCS jets and
trims the descent engine, so that the landing programs can point the thrust.

**Acceptance criteria**

- Attitude hold and automatic attitude maneuvers to a commanded thrust direction, with rate
  limits, firing the jet groups of the flight software (P, U, V axes) through channels 5 and 6.
- The descent engine gimbal trim keeps the thrust through the centre of gravity (replacing the
  simulation's stand-in).
- Rate command from the hand controller is left to APS-36.

### APS-35 · [Story] P64 approach and Landing Point Designator redesignation

| Field | Value |
| --- | --- |
| Epic | APS-30 |
| Priority | High |
| Story points | 8 |
| Labels | `agc`, `guidance`, `lpd` |
| Depends on | APS-34 |

**User story:** As a commander, I want to read the LPD angle on the DSKY and
redesignate the landing site with the hand controller, so that I can avoid
hazardous terrain.

**Acceptance criteria**

- N64 shows LPD time remaining and LPD angle in R1, altitude rate in R2 and
  altitude in R3.
- Each hand-controller click moves the landing site (2° in elevation, 0.5° in
  azimuth) and updates the LPD angle.
- Automatic transition to P65/P66 according to the crew selection.

Note (APS-35): the flight software's steps are the other way round, 2° in azimuth (AZEACH) and
0.5° in elevation (ELEACH); they are followed. The crew's P66 selection comes with APS-36.

### APS-36 · [Story] P66 rate-of-descent and P68 landing confirmation

| Field | Value |
| --- | --- |
| Epic | APS-30 |
| Priority | High |
| Story points | 5 |
| Labels | `agc`, `guidance` |
| Depends on | APS-35 |

**User story:** As a commander, I want to take manual control in P66 and land,
so that I can fly the final metres like Armstrong did.

**Acceptance criteria**

- The ROD switch changes the commanded descent rate by 1 ft/s per click.
- Attitude follows the hand controller in rate-command / attitude-hold mode.
- On touchdown, P68 is selected and the landing is confirmed on the DSKY.

Note (APS-36): the flight software's P68 is selected by the crew (V37E68E) after touchdown;
touchdown detection and the LUNAR CONTACT light came with APS-45 (the light and the outcome are
in the simulation; showing them is for APS-64 and APS-72). The crew's controls (mode
control, ROD switch, hand controller) are read by the computer but not yet bound to keys.

---

## APS-40 · [Epic] LM flight dynamics

| Field | Value |
| --- | --- |
| Release | v0.2 |
| Priority | High |
| Labels | `sim` |

**Goal:** a deterministic physical model of the Lunar Module in descent.

### APS-41 · [Story] Simulation clock and deterministic integrator

| Field | Value |
| --- | --- |
| Epic | APS-40 |
| Priority | Highest |
| Story points | 5 |
| Labels | `sim`, `core` |
| Depends on | APS-4 |

**User story:** As a developer, I want a fixed-step, reproducible integrator, so
that runs can be replayed and tested.

**Acceptance criteria**

- State: position, velocity, attitude (quaternion), angular rates, masses.
- RK4 at a fixed step; the same inputs and seed produce bit-identical results.
- The mission elapsed time is the single source of time for every subsystem.

### APS-42 · [Story] Descent propulsion system model

| Field | Value |
| --- | --- |
| Epic | APS-40 |
| Priority | High |
| Story points | 8 |
| Labels | `sim`, `propulsion` |
| Depends on | APS-41, APS-7 |

**User story:** As a player, I want the descent engine to behave like the real
DPS, so that fuel management is a real challenge.

**Acceptance criteria**

- Throttleable range and fixed throttle position as documented in the sources;
  thrust and specific impulse from the LM handbook.
- Propellant consumption updates the mass; fuel and oxidizer quantities are
  exposed, and the low-level light comes on at the documented threshold.
- Engine gimbal trim follows the centre of gravity.

### APS-43 · [Story] Reaction control system and attitude dynamics

| Field | Value |
| --- | --- |
| Epic | APS-40 |
| Priority | High |
| Story points | 8 |
| Labels | `sim`, `rcs` |
| Depends on | APS-41 |

**User story:** As a commander, I want the hand controller to rotate the LM
realistically, so that piloting feels authentic.

**Acceptance criteria**

- Sixteen RCS jets in four quads, A/B systems, with propellant usage.
- Rigid-body attitude dynamics with the vehicle inertia changing as mass
  changes.
- RCS quantities feed the propulsion panel.

### APS-44 · [Story] Lunar environment and landing radar

| Field | Value |
| --- | --- |
| Epic | APS-40 |
| Priority | High |
| Story points | 5 |
| Labels | `sim`, `sensors` |
| Depends on | APS-41 |

**User story:** As the guidance computer, I want gravity, terrain and radar
measurements, so that navigation and display values are realistic.

**Acceptance criteria**

- Spherical Moon with central gravity; terrain height map along the ground
  track (matching the window renderer).
- The landing radar provides slant range and velocity with noise, beam
  geometry and "data good" flags, within its operating limits.

### APS-45 · [Story] Touchdown detection and landing assessment

| Field | Value |
| --- | --- |
| Epic | APS-40 |
| Priority | Medium |
| Story points | 8 |
| Labels | `sim`, `scoring` |
| Depends on | APS-42, APS-43, APS-44 |

**User story:** As a player, I want to know whether my landing was safe, so that
I can improve.

**Acceptance criteria**

- Probe contact lights LUNAR CONTACT; touchdown is evaluated on vertical and
  horizontal velocity, attitude, slope and boulders.
- Outcomes: nominal, hard landing, tip-over, crash, abort, fuel exhausted.

### APS-108 · [Story] Inertial measurement unit model

| Field | Value |
| --- | --- |
| Epic | APS-40 |
| Priority | High |
| Story points | 3 |
| Labels | `sim`, `imu` |
| Depends on | APS-41, APS-44 |

> Keys are sequential: the APS-40 block (APS-41…APS-45) has no free key left before APS-50, so
> this prerequisite of P63 takes the next free key.

**User story:** As the guidance computer, I want gimbal angles and accelerometer pulses from the
IMU, so that I can navigate like the real one.

**Acceptance criteria**

- The CDU angles (outer, inner, middle) follow the vehicle attitude relative to the stable member,
  in the flight software's gimbal order, at the CDU resolution.
- The PIPAs count the velocity change from non-gravitational forces in 1 cm/s pulses, remainders
  carried.
- The simulation fills the IMU sensor data every step; runs stay bit-identical.

---

## APS-50 · [Epic] Out-the-window view

| Field | Value |
| --- | --- |
| Release | v0.2 |
| Priority | High |
| Labels | `rendering` |

**Goal:** the commander's window with the LPD reticle, driven by the simulation.

### APS-51 · [Story] Half-block rendering engine

| Field | Value |
| --- | --- |
| Epic | APS-50 |
| Priority | High |
| Story points | 5 |
| Labels | `rendering`, `performance` |
| Depends on | APS-12 |

**User story:** As a developer, I want a pixel canvas over half-block cells with
supersampling, so that every view can render smooth images.

**Acceptance criteria**

- Two pixels per cell, true-colour, 2×2 supersampling, overlay text that keeps
  the underlying pixel colour.
- Rendering the 100×36 window takes less than 8 ms in release builds
  (benchmarked with `criterion`).

### APS-52 · [Story] Procedural lunar terrain in perspective

| Field | Value |
| --- | --- |
| Epic | APS-50 |
| Priority | High |
| Story points | 8 |
| Labels | `rendering`, `terrain` |
| Depends on | APS-51, APS-44 |

**User story:** As a commander, I want to see the surface and its craters move
as I descend, so that I can pick a landing site visually.

**Acceptance criteria**

- Terrain is shared with the radar model and rendered from the LM attitude and
  position, with the horizon dip computed from altitude.
- Crater shading follows the actual sun elevation and azimuth; aliasing is
  controlled according to the pixel footprint.
- A "West crater"-like boulder field exists near the nominal landing site.

**Notes:** the view is a widget (`TerrainView`), not yet in the cockpit: it joins it with the
descent scenario (APS-72). Field of view 70° until APS-53.

### APS-53 · [Story] LPD reticle and window geometry

| Field | Value |
| --- | --- |
| Epic | APS-50 |
| Priority | High |
| Story points | 5 |
| Labels | `rendering`, `lpd` |
| Depends on | APS-52, APS-35 |

**User story:** As a commander, I want the LPD scale on the window to match the
angle shown on the DSKY, so that I can see where the computer is taking me.

**Acceptance criteria**

- The window mask and the graduated scale follow the commander's line of sight.
- The landing site marker sits at the LPD angle shown in N64, within one
  graduation.

**Notes:** the window outline comes from SRC-29 (figure 25); the graduations every 5° are a
placeholder until the reticle's etching is documented. `CommanderWindow` joins the cockpit with
the descent scenario (APS-72).

### APS-54 · [Story] Sky, Earth and lighting

| Field | Value |
| --- | --- |
| Epic | APS-50 |
| Priority | Medium |
| Story points | 3 |
| Labels | `rendering` |
| Depends on | APS-51 |

**User story:** As a player, I want the sky and the Earth in the right place
when the LM is windows-up, so that the yaw-around is meaningful.

**Acceptance criteria**

- The Earth position and phase are computed for the mission date and site.
- Stars are shown only when the surface is out of view.

**Notes:** the Sun, the Earth and the stars come from the flown computer's ephemeris (LSPOS), lunar
orientation (MOONMX) and star catalogue (SRC-01) at the mission time, from the pad-loaded epoch
TEPHEM (SRC-26). The Moon's physical libration is left out.

### APS-55 · [Story] Low-altitude effects

| Field | Value |
| --- | --- |
| Epic | APS-50 |
| Priority | Low |
| Story points | 8 |
| Labels | `rendering`, `polish` |
| Depends on | APS-52 |

**User story:** As a commander, I want blowing dust and the LM shadow near the
ground, so that the final approach is as hard as in reality.

**Acceptance criteria**

- Dust sheets appear below about 100 ft and obscure surface texture
  proportionally to thrust.
- The LM shadow is projected on the terrain according to the sun position.

**Notes:** the dust's onset and behaviour come from SRC-08 (§4.10, §11.2.1) and the crew debrief
(SRC-06); its opacity, reach and streaks are placeholders. The shadow is cast from the LM's outer
shape (SRC-29 figure 1, SRC-28 footpads), the split between stages a placeholder.

---

## APS-60 · [Epic] Flight instruments

| Field | Value |
| --- | --- |
| Release | v0.2 |
| Priority | Medium |
| Labels | `instruments` |

### APS-61 · [Story] FDAI attitude indicator

| Field | Value |
| --- | --- |
| Epic | APS-60 |
| Priority | High |
| Story points | 5 |
| Labels | `instruments` |
| Depends on | APS-51, APS-43 |

**User story:** As a commander, I want an FDAI ball with rate and error needles,
so that I can fly attitude precisely.

**Acceptance criteria**

- The ball shows pitch, roll and yaw from the IMU; rate needles and attitude
  error needles are displayed.
- Numeric read-outs accompany the ball.

**Notes:** the sources and scales come from SRC-10 (pp. 3-20, 3-23) and the error needle drive from
SRC-01 (NEEDLER: full deflection 5 1/16°, refreshed every 200 ms); the rate gyros are taken as
perfect. The ball's markings and the needle layout are placeholders. The instrument is not yet in
the cockpit (APS-72).

### APS-62 · [Story] Altitude and altitude-rate tapes

| Field | Value |
| --- | --- |
| Epic | APS-60 |
| Priority | High |
| Story points | 3 |
| Labels | `instruments` |
| Depends on | APS-12, APS-44 |

**User story:** As a commander, I want moving altitude and altitude-rate tapes,
so that I can follow the descent at a glance.

**Acceptance criteria**

- Tapes scroll smoothly; scales change with altitude; the source (radar or
  computed) is selectable, as with the real tape meter switch.

**Notes:** the computer's output follows SRC-01 R10 (altitude rate then altitude every 250 ms,
2.345 ft and 0.5 ft/s counts, from descent ignition with MODE SEL at PGNCS); the tape range comes
from SRC-16 and the MODE SEL switch from SRC-10. The graduation ladder is a placeholder; AGS is not
simulated. The instrument is not yet in the cockpit (APS-72).

### APS-63 · [Story] Cross-pointer horizontal velocity indicator

| Field | Value |
| --- | --- |
| Epic | APS-60 |
| Priority | Medium |
| Story points | 3 |
| Labels | `instruments` |
| Depends on | APS-12, APS-44 |

**User story:** As a commander, I want the cross-pointer to show forward and
lateral velocity, so that I can null drift before touchdown.

**Acceptance criteria**

- Forward and lateral velocities are shown with low and high scale ranges.

**Notes:** the computer's output follows SRC-01 R10 (LATFWDV, VMONITOR: velocity on UHYP/UHZP turned
by the outer gimbal angle, 0.5571 ft/s counts limited to 199.9989 ft/s); the scales and sources come
from SRC-10. UHYP comes from the LM's own orbit (the software used the CSM's); the face is a
placeholder. The instrument is not yet in the cockpit (APS-72).

### APS-64 · [Story] Propulsion, caution & warning and event log

| Field | Value |
| --- | --- |
| Epic | APS-60 |
| Priority | Medium |
| Story points | 5 |
| Labels | `instruments`, `caution-warning` |
| Depends on | APS-42 |

**User story:** As a commander, I want propellant gauges, caution lights and a
timeline of events, so that I am aware of the vehicle state.

**Acceptance criteria**

- DPS fuel/oxidizer, throttle and RCS A/B gauges; DESCENT QTY low-level light.
- Every significant event (program change, alarm, light) is logged with its MET.

**Notes:** gauges, switch and DES QTY light from SRC-10 §2.3.3.2.1 and §2.4.3.3; the log watches what
the crew sees (DSKY PROG display and lights) plus engine, DES QTY and contact. The PQGS
uncertainty, the TTCA thrust bias and the RCS helium measurement are not modelled; the panel and
the log reach the cockpit with APS-72.

### APS-65 · [Story] CAPCOM call-outs

| Field | Value |
| --- | --- |
| Epic | APS-60 |
| Priority | Low |
| Story points | 5 |
| Labels | `instruments`, `immersion` |
| Depends on | APS-64 |

**User story:** As a player, I want Mission Control call-outs ("60 seconds",
"30 seconds", "We're GO on that alarm"), so that the flight feels like the real
mission.

**Acceptance criteria**

- Call-outs are triggered by simulation state, not by fixed times, and appear
  in the mission log.

**Notes:** words and delays from SRC-06 (alarm Go 27 s then 6 s, Go for landing 26 s after P64,
fuel calls on the 94 s countdown to Bingo from the DES QTY light, shutdown 12 s). Voice, the
pre-PDI calls and "30 seconds to P64" are out of scope.

---

## APS-70 · [Epic] Powered descent scenario

| Field | Value |
| --- | --- |
| Release | v0.3 |
| Priority | High |
| Labels | `scenario` |

### APS-71 · [Story] Mission select screen

| Field | Value |
| --- | --- |
| Epic | APS-70 |
| Priority | High |
| Story points | 5 |
| Labels | `scenario`, `tui` |
| Depends on | APS-12 |

**User story:** As a player, I want to choose a mission phase from a title
screen, so that I can start where I like.

**Acceptance criteria**

- Matches the mock-up: phase list, briefing, difficulty and duration.
- Phases not yet implemented are shown as "coming soon" and cannot be launched.

**Notes:** `apollosim` opens the screen; the phases come from `apollosim_sim::mission::PHASES`
(only 05 Powered descent can be flown: 12 min from PDI to contact per SRC-06, difficulty 3 and
alarms 1201 · 1202 as in the mock-up; no figures are given for the phases coming soon). Enter
opens the pre-flight cockpit, which the descent scenario fills (APS-72), and going back to the
screen from the cockpit comes with it (both done in APS-72). The Earthrise art takes 12 ms to paint, so it is cached.

### APS-72 · [Story] Apollo 11 powered descent scenario

| Field | Value |
| --- | --- |
| Epic | APS-70 |
| Priority | Highest |
| Story points | 8 |
| Labels | `scenario`, `fidelity` |
| Depends on | APS-36, APS-45, APS-53 |

**User story:** As a player, I want to fly the Apollo 11 descent from PDI to
touchdown, so that I can live the real landing.

**Acceptance criteria**

- The initial state matches the Apollo 11 PDI state vector and masses from the
  sources.
- With no input, the simplified AGC lands within 1 km of the nominal target.
- Difficulty options: alarms on/off, landing site boulder field, fuel margin.

**Notes:** `apollosim_sim::scenario::Flight::apollo11` starts at GET 102:23:05 (PDI − 10 min)
on the orbit through the SRC-08 best-estimate PDI point, with LM-5's masses (table B-1 less the
loads; the DOI propellant by the rocket equation) and the computer in P63; the descent
configuration sets AUTO, the computer in control, auto throttle and the engine armed. Answering
PRO at V99 and V06N64 only, it lands within 1 km of the target (P64 at 102:41:27, flown
102:41:32); every option combination still lands. The options are chosen on the select screen
(`a`, `b`, `f`); the cockpit draws every instrument live; `Esc` returns to the select screen.
The crew's controls, proposed as APS-111, are bound to keys here: without them the descent
could not be flown by hand. A flying frame takes about 1.5 ms at 160×48 in release.

### APS-73 · [Story] Flight recorder, replay and debrief

| Field | Value |
| --- | --- |
| Epic | APS-70 |
| Priority | Medium |
| Story points | 8 |
| Labels | `scenario`, `analysis` |
| Depends on | APS-72 |

**User story:** As a player, I want to replay and analyse my flight, so that I
can compare it with Apollo 11.

**Acceptance criteria**

- Inputs and the seed are recorded; a run can be replayed exactly.
- The debrief shows altitude/velocity/fuel charts against the Apollo 11 profile,
  plus a score.

**Notes:** the flight records its options, seed, DSKY keys and crew-control changes by step;
`Flight::replaying` flies them again bit for bit (tested with PRO answers, redesignation, ATT
HOLD and ROD clicks). The one-second trace is charted against the sourced Apollo 11 points
(`apollosim_sim::debrief`): SRC-08 at PDI, the ALSJ commentary's altitudes (placed at the line
they follow, up to 20 s early) and the crew's call-outs. The score is a game rule. Recordings are
not yet saved to disk: that is for APS-74.

### APS-74 · [Story] Save and resume

| Field | Value |
| --- | --- |
| Epic | APS-70 |
| Priority | Low |
| Story points | 5 |
| Labels | `scenario` |
| Depends on | APS-72 |

**User story:** As a player, I want to save a flight and resume it later, so
that I can practise a specific phase.

**Acceptance criteria**

- Snapshots capture the full simulation and AGC state; loading restores it
  exactly.

**Notes:** the snapshot is the flight's recording (APS-73): options, seed and the crew's inputs by
step, as versioned text in `flight.txt` next to the settings. Because the simulation and the
simplified computer are deterministic, flying it again (`Flight::resume`) restores their whole
state to the bit (tested against the saved flight, and flying on alike); this cannot miss a field
as the structures grow. A 20-minute flight resumes in about 0.5 s in release. One slot: `w`
saves, `l` resumes from the mission select screen.

---

## APS-80 · [Epic] AGC emulation (Luminary099)

| Field | Value |
| --- | --- |
| Release | v1.0 |
| Priority | Medium |
| Labels | `agc`, `emulator` |

**Goal:** run the original Luminary099 flight software, from the
[jjmartres/Apollo-11](https://github.com/jjmartres/Apollo-11) source, on a Rust
AGC emulator behind the same `Agc` trait.

### APS-81 · [Spike] Rope build strategy

| Field | Value |
| --- | --- |
| Epic | APS-80 |
| Priority | High |
| Story points | 5 |
| Labels | `research`, `emulator` |
| Depends on | APS-7 |

**Goal:** decide how to obtain the Luminary099 core-rope image.

**Acceptance criteria**

- Options compared: assembling with yaYUL (Virtual AGC), writing a Rust
  assembler, or using the published binaries; licences and reproducibility
  assessed.
- The decision is recorded as an ADR, with the checksum of the reference rope.

**Notes:** [ADR 0002](adr/0002-rope-from-octal-listing.md): the proofed octal listing
`Luminary099.binsource` (Virtual AGC, public domain, SRC-30) is the reference. Virtual AGC itself
checks yaYUL's assembly against it, and a Rust assembler would only reproduce it. `apollosim-rope`
embeds the listing and reads it with its own parser, checking every bank's sum. The reference rope
image has SHA-256 `a6492da9…5181`.

### APS-82 · [Story] AGC CPU core

| Field | Value |
| --- | --- |
| Epic | APS-80 |
| Priority | High |
| Story points | 13 |
| Labels | `emulator` |
| Depends on | APS-81 |

**User story:** As a developer, I want a correct AGC instruction set
implementation, so that the flight software executes faithfully.

**Acceptance criteria**

- 15-bit words with ones'-complement arithmetic, overflow handling and the
  16-bit accumulator.
- All basic and extracode instructions, with memory-cycle-accurate timing.
- Unit tests cover every instruction, including edge cases (−0, overflow).

**Notes:** `apollosim-agc::emulator` follows the Virtual AGC assembly language manual (SRC-04):
- A and Q are 16 bits; L is 15 (as corrected in the manual).
- Like the hardware's B register, INDEX forms the next instruction ahead, and an interrupt may
  come between them (it waits in BRUPT). yaAGC delays the interrupt instead.
- DV follows the manual's ten worked examples; a divisor not larger than the dividend gives ±37777.
- A smoke test checks that Luminary099 executes its GOJAM entry from the rope (SRC-30) and settles
  into its idle loop.

### APS-83 · [Story] Memory banking, counters and interrupts

| Field | Value |
| --- | --- |
| Epic | APS-80 |
| Priority | High |
| Story points | 8 |
| Labels | `emulator` |
| Depends on | APS-82 |

**User story:** As a developer, I want erasable/fixed memory banking, the
TIME1–TIME6 counters, counter instructions and interrupts, so that the Executive
and Waitlist run.

**Acceptance criteria**

- Erasable and fixed banks, superbank switching; counter increments (PINC,
  MINC, DINC, SHINC…) steal cycles as on the hardware.
- Interrupt vectors and priorities are implemented, including RUPT locks.

**Notes:** the scaler (1/3200 s) times the counters and the alarms as in the Virtual AGC engine
(SRC-31): TIME1 and TIME3 every 10 ms, TIME5 and TIME4 5 and 7.5 ms out of phase, TIME6 every
1/1600 s while enabled; LOSCALAR and HISCALAR on channels 4 and 3. Counter sequences (PINC, MINC,
PCDU, MCDU, DINC, SHINC, SHANC) queue and steal one memory cycle each. The TC trap (5 ms of only
transfers or none), the rupt lock (140 ms in one interrupt or in none) and the night watchman
(NEWJOB untouched for 0.64 s) GOJAM the computer, latch their bit in channel 77 and light RESTART.
Checking the CPU against SRC-31 also fixed: sign-extended reads of FB, EB, BB and Z (a bank from
20 on was lost by LXCH FBANK), a +0 zero quotient in DV, TS Z with overflow, DAS on L,Q, re-editing
on read, indexed RELINT/INHINT/EXTEND/RESUME, EDRUPT, the channel 13, 33 and 77 writes, and no
interrupt just before INHINT, RELINT or EXTEND. Luminary099 now runs its waitlist, T4RUPT and DAP
idler for 1,000 simulated seconds without a restart. Remaining deviation: an overflowing DV gives
±37777 with the dividend in L, not the hardware's bit-by-bit result.

### APS-84 · [Story] I/O channels and DSKY wiring

| Field | Value |
| --- | --- |
| Epic | APS-80 |
| Priority | High |
| Story points | 8 |
| Labels | `emulator`, `dsky` |
| Depends on | APS-83, APS-22 |

**User story:** As a player, I want the emulated AGC to drive the same DSKY
widget, so that the real software can be operated from the keyboard.

**Acceptance criteria**

- Channel 10 relay words update the display model; channel 11/13 drive lights;
  keystrokes raise KEYRUPT through channel 15.
- Luminary099 boots, and V35 (lamp test) and V16N36 work interactively.

**Notes:** `apollosim-agc::emulator::Computer` puts the CPU behind the `Agc` interface. Relay
words on channel 10 set the digits, signs and row-12 lamps; channels 11 and 13 and the GOJAM latch
drive the other lamps (SRC-04, SRC-31); keycodes go to channel 15 with KEYRUPT1 and PRO holds
channel 32 bit 14 for 0.25 s. Luminary099 boots to the cold-start alarm 1107 (V05N09), and V35 and
V16N36 work (tested). Choosing it in the application comes with APS-87.

### APS-85 · [Story] Self-check validation

| Field | Value |
| --- | --- |
| Epic | APS-80 |
| Priority | High |
| Story points | 8 |
| Labels | `emulator`, `testing` |
| Depends on | APS-84 |

**User story:** As the maintainer, I want the emulator validated against the
AGC self-check programs and reference traces, so that its accuracy is proven.

**Acceptance criteria**

- The AGC self-check (SELF-CHECK / Validation suite) runs to completion.
- Instruction traces match a reference emulator on recorded scenarios.

**Notes:** Luminary099's own checks run on the emulator, through the DSKY (tests in
`emulator/computer_tests.rs`). Self-check option 10 (V21N27E 00010E: erasable and fixed memory)
makes two full passes on the flown rope with no error. A single flipped bit in bank 37 is caught
after about 64 s (alarm 01102, one error in V05N08). SHOW-BANKSUM (V91, V33) shows every bank's
sum equal to ± its number. The Virtual AGC Validation suite needs yaYUL to assemble, and trace
comparison needs yaAGC built and run locally; neither is done yet. APS-83's instruction-by-
instruction review against the yaAGC engine (SRC-31) stands in for them.

### APS-86 · [Story] Spacecraft interfaces for the emulator

| Field | Value |
| --- | --- |
| Epic | APS-80 |
| Priority | High |
| Story points | 13 |
| Labels | `emulator`, `sim` |
| Depends on | APS-85, APS-42, APS-43, APS-44 |

**User story:** As a developer, I want the emulator connected to the IMU,
landing radar, engines and RCS of the simulation, so that Luminary099 can fly
the LM.

**Acceptance criteria**

- CDU angle counters, PIPA counts, radar counters, throttle and gimbal
  commands, and RCS jet channels are mapped to the simulation.
- Cycle stealing from the rendezvous radar CDUs can be enabled to reproduce the
  Apollo 11 alarms.

**Notes:** `apollosim-agc::emulator::Spacecraft` wires every `Sensors` and `Commands` field to
the counters and channel bits Luminary099 uses (SRC-01, SRC-31), each tested on an idle rope:

- Inputs:
  - CDU pulses are paced at 6,400 a second; there is one PIPA pulse per count.
  - Landing radar reads complete 90 ms after channel 13 bit 4, with RNRAD in radar counts and
    RADARUPT.
  - The crew switches and clicks go to channels 30, 31 and 16, and hand-controller reads to the
    RHC counters.
- Outputs:
  - ENGINE ON/OFF, and THRUST pulses at 12.5338 N above the minimum throttle.
  - Trim, LR position 2, and the jets from channels 5 and 6.
  - The FDAI needles, ALTM and the X-pointer.
- `Computer::set_radar_cdu_jitter` makes CDUT and CDUS steal 12,800 cycles a second, as on
  Apollo 11.
- Output counters are emptied at once, and coarse alignment, gyro torquing and the rendezvous
  radar are not wired. The module doc lists these simplifications.

### APS-87 · [Story] Fly the descent with Luminary099

| Field | Value |
| --- | --- |
| Epic | APS-80 |
| Priority | High |
| Story points | 13 |
| Labels | `emulator`, `scenario` |
| Depends on | APS-86, APS-72 |

**User story:** As a player, I want to select "Luminary099" as the computer and
fly the full descent, so that I am flying with the real flight software.

**Acceptance criteria**

- A setting selects the simplified AGC or the emulator, per scenario.
- P63 → P64 → P66 → P68 run from the original code, with a successful landing.
- Program alarms 1201/1202 occur when cycle stealing is enabled.

**Notes:** `c` on the mission select screen chooses the computer (`Options::computer`, saved
with the flight); `apollosim-agc::emulator::Luminary` sets Luminary099 up for the descent:

- Start: a cold start, RSET, then V48 (DAP data, no CSM docked).
- LM-5's prelaunch erasable load (SRC-26), without the IMU compensation: the simulated IMU is
  perfect.
- Uplinks:
  - the LM state vector from the simulation (just rectified), and a CSM 60 NM up, overhead;
  - the landing REFSMMAT (identity: the stable member is the simulation frame, site on +X,
    downrange on +Z);
  - the mass, TLAND (PDI + 12:35) and the clock (TIME2/TIME1 at the ground elapsed time).
- The simulated Moon does not rotate (APS-41): once GUIDINIT has run, LAND goes back on +X at
  its radius and WM stays zero while P63–P68 run.

Flown in `crates/apollosim-sim/tests/luminary099.rs`:

- Nominal flight: P63 (N61, R60's V50N18, V99N62, N63), P64 (N64), P65, P66 (ATT HOLD, a ROD
  click and the hand controller), then P68 (N43), to a nominal landing with no alarm and no
  restart.
- With the rendezvous radar's cycle stealing, V16N68 in P63 raises 1202 as on Apollo 11; the
  computer recovers and flies on.

Emulator fixes found on the way:

- EDRUPT taken for a pending interrupt keeps its own word in BRUPT, so it runs again on RESUME;
  this is Luminary's MAKERUPT, at the end of every DAP pass.
- The throttle command stops at FMAXODD.
- DOWNRUPT every 20 ms brings the load to about 80% in P63, near the flight's.

### APS-88 · [Story] Emulator debugging tools

| Field | Value |
| --- | --- |
| Epic | APS-80 |
| Priority | Low |
| Story points | 8 |
| Labels | `emulator`, `tooling` |
| Depends on | APS-84 |

**User story:** As a developer or enthusiast, I want to inspect the running AGC,
so that I can understand the flight software.

**Acceptance criteria**

- A debug panel shows registers, the current bank and the source line from the
  Luminary099 listing; supports breakpoints and single-stepping.

**Notes:** `g` opens the debugger in flight; it needs Luminary099 (`c` on the mission select
screen).

- `apollosim-rope::SourceMap` maps each rope word to its listing line: file, line, label and
  text. It is taken from the Virtual AGC yaYUL listing (SRC-04), and every listed word is checked
  against the rope.
- `Computer`: breakpoints on fixed-memory words (`emulator::Location`, written `32,2776` or
  `4020` as in the listing), `halt`, `resume` and `single_step`.
  - A halted computer runs nothing, and its mission time waits.
  - A single step runs one instruction, with the counter cycles and interrupt entry before it;
    the steps run ahead of the mission time.
- `Flight` holds still while its computer is halted.
- The panel shows:
  - halted or running, and the current location;
  - FB, EB and the instruction count;
  - A, L, Q, Z, B, and EXTEND, INHINT and RUPT;
  - the file and line, and the listing around the instruction (`▶`) with its breakpoints (`●`).
- Keys:
  - `s` steps; `space` halts or runs;
  - `b` toggles a breakpoint here; `:` toggles one at an address or label; `x` clears them;
  - `Esc` closes the panel and lets the computer run.
  - A breakpoint reached opens the panel.

---

## APS-90 · [Epic] Packaging & distribution

| Field | Value |
| --- | --- |
| Release | v0.3 |
| Priority | Medium |
| Labels | `release` |

### APS-91 · [Story] Publish to crates.io and cargo-binstall

| Field | Value |
| --- | --- |
| Epic | APS-90 |
| Priority | Medium |
| Story points | 3 |
| Labels | `release` |
| Depends on | APS-6 |

**User story:** As a Rust user, I want `cargo install apollosim` and
`cargo binstall apollosim`, so that I can install it in one command.

**Acceptance criteria**

- Crates are published by the release workflow; binstall metadata points at the
  GitHub release assets.

**Notes:** `cargo publish --workspace` in a `publish-crates` job after the smoke tests, gated on
the `CARGO_REGISTRY_TOKEN` secret (skipped with a notice without it); `apollosim-rope` is
`publish = false` until APS-81. The binstall metadata names `apollosim-v<version>-<target>.tar.gz`
(`.zip` on Windows); `scripts/check-binstall.sh` and `cargo package --workspace` run in CI. The
first publication happens at the next release tag.

### APS-92 · [Story] Homebrew tap and Linux packages

| Field | Value |
| --- | --- |
| Epic | APS-90 |
| Priority | Low |
| Story points | 5 |
| Labels | `release` |
| Depends on | APS-6 |

**User story:** As a macOS or Linux user, I want to install apollosim with my
package manager, so that updates are easy.

**Acceptance criteria**

- A Homebrew tap formula is updated automatically on release.
- `.deb` and `.rpm` packages are attached to each release.

**Notes:** cargo-deb and cargo-generate-rpm metadata in the application crate;
`scripts/linux-packages.sh` packages the release archive's own binary (pre-releases become
`0.1.0~rc.1`, which sorts first), the release job smoke-tests and attaches them. The formula
(pre-built binaries for macOS and Linux, Intel and ARM) is rendered from the archives' `.sha256`
files and pushed to `jjmartres/homebrew-tap` on stable tags, given `HOMEBREW_TAP_TOKEN`; the tap
repository and the token are the maintainer's to create.

### APS-93 · [Story] Demo recordings

| Field | Value |
| --- | --- |
| Epic | APS-90 |
| Priority | Low |
| Story points | 5 |
| Labels | `docs`, `marketing` |
| Depends on | APS-72 |

**User story:** As a visitor, I want an animated demo in the README, so that I
understand the project in seconds.

**Acceptance criteria**

- A reproducible script (for example VHS or asciinema) records a short landing,
  regenerated in CI on release.

**Notes:** VHS 2.0.0 plays `demo/landing.tape`; the flight is a saved flight (APS-74) written by
the `demo_flight` example 20 s into P64, so the 36-second recording shows the approach, the
landing at ×10 and the debrief. `scripts/demo.sh` uses a scratch settings folder. The reusable
`demo.yml` workflow pins VHS and JetBrainsMono Nerd Font by checksum.

---

## APS-100 · [Epic] Further mission phases

| Field | Value |
| --- | --- |
| Release | v1.1 (LM side) · Backlog (CM side) |
| Priority | Medium (LM side) · Low (CM side) |
| Labels | `scenario`, `fidelity` |

**Goal:** fly more of the mission than the Apollo 11 descent: other landings first, then Eagle's
way back to Columbia, then the command module's phases.

Refined after v0.1.0 shipped. The candidates listed before are kept, with one change of key:
APS-101 is the security story, so CM navigation takes APS-112, and the Apollo 14 variant, split
out of APS-106, takes APS-113.

- **LM side (v1.1)**: these phases run on the LM, with Luminary099's own programs. Each one comes,
  as the descent does, with the simplified computer by default and Luminary099 on `c`. A
  full-flight test with Luminary099 validates it.
- **CM side (Backlog)**: these phases need a second rope (Comanche055), a CSM model and a CM
  panel. They wait for the APS-114 spike.

Rules for every story:

- Numbers come from the sources registry (`docs/sources.md`); a value not found there is called
  a placeholder.
- A phase's flight can be saved, resumed, replayed and debriefed like the descent.
- Phases still to come stay "coming soon" on the mission select screen.

### APS-106 · [Story] Apollo 12 pinpoint landing

| Field | Value |
| --- | --- |
| Epic | APS-100 |
| Priority | Medium |
| Story points | 8 |
| Labels | `scenario`, `fidelity` |
| Depends on | APS-72, APS-87 |

**User story:** As a player, I want to fly Apollo 12's descent to the Surveyor III crater, so
that I can try the first pinpoint landing.

**Acceptance criteria**

- The mission select screen chooses the mission (Apollo 11 or Apollo 12) as well as the phase.
- The scenario starts from Apollo 12's PDI state, LM-6's masses and the Ocean of Storms
  landing site, taken from the Apollo 12 mission report.
- A navigation error in the downrange position is corrected in P63 by a landing site update from
  the ground, as on Apollo 12. Both computers take this update.
- With no input, either computer lands within 200 m of the target. The debrief shows the
  distance to Surveyor III.

**Notes:** this runs on Luminary099, not on Apollo 12's Luminary116, and the debrief and the
docs say so. Luminary099's Noun 69 is a spare (SRC-01), so the crew cannot key the update as
Conrad and Bean did (V21N69, plus 04200 ft); the ground uplinks it instead, to either computer, at
110:22:27, when it was entered on the day (SRC-32, SRC-33). Settled in `specs/106-apollo12`.

### APS-113 · [Story] Apollo 14 abort-switch workaround

| Field | Value |
| --- | --- |
| Epic | APS-100 |
| Priority | Low |
| Story points | 5 |
| Labels | `scenario`, `fidelity` |
| Depends on | APS-106 |

**User story:** As a player, I want to face Apollo 14's faulty abort switch before PDI, so that
I can live the workaround that saved the landing.

**Acceptance criteria**

- An Apollo 14 descent to Fra Mauro, from the Apollo 14 mission report, in which the ABORT
  discrete comes on by itself before PDI.
- If nothing is done, both computers start the abort programs at PDI, as Luminary would have
  done.
- The workaround keyed on the DSKY lets the descent go on. It is adapted to Luminary099, and the
  same keys work with the simplified computer. After it, the abort switch is ignored until the
  crew asks for it again.
- The briefing and CAPCOM lead the crew through the keys. A test flies the workaround to a
  landing.

**Notes:** Apollo 14 flew Luminary178. Luminary099's `LETABORT` flag and the P70/P71 checks
(`P70-P71.agc`, SRC-01) are the parts the workaround must defeat. The spec writes down the exact
keys, from the listing. Settled in `specs/113-apollo14`: Luminary099 keeps MODREG at 1011 and
schedules the throttle-up at TIG only in P63, so the adapted keys wait at the flashing V99 until
TIG has passed (`V21N01E 1011E 107E`, then PRO), then `V25N07E 105E 400E 0E` and
`V21N01E 1011E 77E` after ignition; the simplified computer gains nouns 01 and 07 to take them.

### APS-102 · [Story] Lunar ascent and orbit insertion

| Field | Value |
| --- | --- |
| Epic | APS-100 |
| Priority | Medium |
| Story points | 13 |
| Labels | `scenario`, `dynamics`, `fidelity` |
| Depends on | APS-72, APS-87 |

**User story:** As a player, I want to lift off from Tranquility Base and fly back to lunar
orbit, so that Eagle can go home.

**Acceptance criteria**

- Phase 07 "Ascent to orbit" can be flown. It starts on the surface before lift-off, with the
  ascent stage's masses and the ascent engine's thrust from the sources.
- Staging leaves the descent stage on the surface. The ascent engine has no throttle, and the
  out-the-window view and instruments follow the ascent.
- P12 flies the vertical rise, the pitch-over and the insertion. With no input, it reaches the
  Apollo 11 insertion orbit within the sources' tolerances (SRC-08).
- With Luminary099, its own P12 flies the same ascent. A full-flight test checks it.
- The debrief compares the ascent with Apollo 11's.

**Notes:** the ascent's numbers (lift-off time, burn time, insertion orbit) come from SRC-08.
The ascent stage's mass properties are a known gap to fill first. Settled in `specs/102-ascent`:
the lift-off mass (10,776.6 lb) less the ascent propellant (5,238 lb) and the RCS left after the
landing gives the ascent dry mass; the descent stage left behind is the landed mass less the
lift-off mass; the PAD (SRC-38) gives TIG 124:22:00 and N76 55349 00322 +0017, keyed by the crew
at the flashing V06N76. Luminary099's P12 runs with the LM's state vector uplinked at rest, its
epoch 29.9 s before TIG, and WM held at zero; both computers reach the insertion within the
tolerances.

### APS-103 · [Story] Rendezvous with Columbia

| Field | Value |
| --- | --- |
| Epic | APS-100 |
| Priority | Medium |
| Story points | 13 |
| Labels | `scenario`, `dynamics`, `fidelity` |
| Depends on | APS-102 |

**User story:** As a player, I want to chase Columbia from insertion to station-keeping, so that
I fly the whole way back to the command module.

**Acceptance criteria**

- Phase 08 "Rendezvous & docking" can be flown. It starts after insertion, with Columbia in its
  Apollo 11 orbit.
- P20 tracks Columbia with the rendezvous radar.
- The coelliptic sequence (CSI, CDH, TPI, the midcourse corrections, then braking) is computed
  by P32–P35 and flown with the RCS. The instruments and the DSKY show what the crew used.
- With no input, either computer brings Eagle within station-keeping distance of Columbia. With
  Luminary099, a full-flight test checks it.
- The debrief compares the burns with Apollo 11's (SRC-08).

**Notes:** docking itself was flown by Columbia's pilot, so it is left to the CM side. The
manoeuvre values come from SRC-08's rendezvous tables. Settled in `specs/103-rendezvous`: the LM
is phased to be at its apolune at the CSI PAD's TIG (the insertion then about 64,800 ft instead
of 60,300; Luminary's P32 does not converge otherwise) and Columbia's perilune and lead fitted on
the nominal solutions; for the rendezvous Luminary's reference frame is the simulation's turned
a quarter about X, its Lambert routine taking lunar orbits about −Z; the crew keys the N55 and
N37 loads with V25 and calls P35 right after TPI and after the first midcourse; the braking is
flown on the gates. Both computers reach station-keeping, CSI 51.5 and 51.6 ft/s, CDH 13 and
12 ft/s (Apollo 11: 19.9), TPI 24.5 and 24.2 ft/s.

### APS-114 · [Spike] Comanche055 and the command module

| Field | Value |
| --- | --- |
| Epic | APS-100 |
| Priority | Low |
| Story points | 5 |
| Labels | `emulator`, `spike` |
| Depends on | APS-81 |

**Goal:** decide how the CM side is built, and write it down as an ADR:

- the Comanche055 rope and its source map, built like Luminary099's (APS-81, APS-88);
- the CSM's dynamics: the SPS engine and the CM's RCS;
- the CM's DSKYs and panel, and what of the TUI is shared with the LM.

**Notes:** settled in `specs/114-comanche055` and
[ADR 0003](adr/0003-command-module.md).

- **Rope**: `apollosim-rope` embeds Comanche055 (SRC-40) and its source map, checked word for
  word.
- **Emulator**: Comanche055 runs on the same emulator unchanged. It cold starts with 1107,
  selects P00, counts the clock, and its self-check runs clean.
- **CM side**: each story gets the following:
  - a `comanche` set-up and a CSM wiring: optics on CDUS/CDUT, SPS on channel 11 bit 13, TVC
    through CDUSCMD/CDUTCMD, the SM and CM RCS on channels 5 and 6, and the CM DSKY's ten lamps;
  - a simplified CMC sharing PINBALL and the executive, with only the programs the story needs;
  - a central body (Earth or Moon, the Moon on an SRC-08 ephemeris), with long coasts jumped
    event to event while the ground uplinks the state;
  - the shared cockpit widgets, plus the CM's entry monitor system and the optics views.
- **Order**: APS-104 → APS-112 → APS-105.

### APS-112 · [Story] CM navigation: sextant and star sightings

| Field | Value |
| --- | --- |
| Epic | APS-100 |
| Priority | Low |
| Story points | 8 |
| Labels | `scenario`, `emulator` |
| Depends on | APS-114 |

**User story:** As a player, I want to sight stars with the sextant and telescope, so that I can
align the platform as Collins did.

**Acceptance criteria**

- Sextant and telescope views show the star catalogue.
- P52 aligns the IMU from two sightings, on Comanche055 and on a simplified CMC.

**Notes:** after APS-104 (ADR 0003).

- P52 is flown in the cruise phase.
- The optics count into CDUT (trunnion) and CDUS (shaft), and MARK goes in on channel 16.
- The gyro torquing is wired for the fine alignment.
- The catalogue: the 37 stars of `STAR_TABLES.agc`, over a bright-star background.

**Delivered** (specs/112-sextant): as noted. P52 option 3 on both computers, on Vega and Nunki
(codes 36 and 37, octal) at a P52 event at 24:02:00 where the spacecraft is placed (the
manoeuvre is not flown); the platform drift is a placeholder fitted to Apollo 11's noun 93
[SRC-41]. The attitude is computed from the two stars on the simulation's REFSMMAT rather than
Apollo 11's roll 330.5, pitch 86.3, which was on its PTC REFSMMAT. The optics rates are
placeholders; the shaft is driven with `B`/`N` (`L` is the THC's). Out of scope as planned:
P23, the optics calibration, options 1, 2 and 4, P51, the landmark line of sight.

### APS-104 · [Story] Translunar injection and midcourse corrections

| Field | Value |
| --- | --- |
| Epic | APS-100 |
| Priority | Low |
| Story points | 8 |
| Labels | `scenario`, `dynamics` |
| Depends on | APS-114 |

**User story:** As a player, I want to leave Earth orbit and correct my way to the Moon, so that
I fly the cruise.

**Acceptance criteria**

- The S-IVB's TLI burn is watched with P15. External ΔV midcourse corrections are flown with
  P30/P40.
- The trajectory reaches lunar orbit insertion within the sources' tolerances.

**Notes:** the first CM story (ADR 0003), so it builds:

- the CSM (SPS 20,500 lbf, 63.8 lb/s; SM RCS);
- the Earth–Moon system, with the Moon on an ephemeris fitted to SRC-08;
- long coasts jumped to the next event, the ground uplinking the state;
- Comanche055's set-up and the CSM wiring;
- the simplified CMC (P00, P15, P30, P40, P41, P47);
- the CM cockpit (the DSKY with the CM lamps, the entry monitor system's ΔV counter).

Mission select phase 02 becomes flyable.

**Delivered** (specs/104-translunar): as noted, with one deviation. Comanche055 has no P15
(Colossus' P15 is the TLI monitor of later versions); on Apollo 11 the Instrument Unit flew TLI
and the crew watched it in P00 with V16N62 and the EMS ΔV counter [SRC-41], so the phase does the
same. The simplified CMC has P00, P30, P40 and P47; the SPS thrust line carries its mechanical
bias [SRC-02 `P40-P47` PBIAS, YBIAS]; short burns are not steered, as Comanche055's impulsive
burns are not.

### APS-105 · [Story] Entry and splashdown

| Field | Value |
| --- | --- |
| Epic | APS-100 |
| Priority | Low |
| Story points | 13 |
| Labels | `scenario`, `dynamics` |
| Depends on | APS-114 |

**User story:** As a player, I want to fly the entry from the entry interface to splashdown, so
that the crew comes home.

**Acceptance criteria**

- P61–P67 fly the entry with lift steering. The g-load, the blackout and the drogue and main
  parachutes are shown.
- With no input, the splashdown is within the sources' distance of Apollo 11's.

**Notes:** after APS-112 (ADR 0003).

- **Vehicle**: the Earth's atmosphere and rotation, the CM alone (CM RCS, the trimmed L/D
  pad-loaded as LAD and LOD, the drogue and main parachutes).
- **Computers**: P61–P67 on the simplified CMC and on Comanche055.
- **Cockpit**: the entry monitor system's g-meter and range to go.
- **Mission select**: phase 09 becomes flyable.

**Delivered** (specs/105-entry): as noted. Phase 09 starts at 194:40:00 on the coast home; P61
and P62 with the separation on PRO at V50N25 00041, P63 to P67 on both computers to drogues and
splashdown. With the scripted crew Comanche055 lands 1.6 n.mi. from the target at 6.4 g, the
simplified CMC 1.0 n.mi. LADPAD
0.30 and LODPAD 0.18 are the lexicon's nominals and EMSALT 297,431 ft the CMC data's nominal
(Apollo 11's pad loads unverified); the blackout's end is a game rule fitted to the PAD's EI+3:51;
the Earth's J2 acts in the entry only. Jumps stop at entry interface (the coast propagator has no
drag): the descent under the parachutes runs at the time warp. Out of scope as planned: the
transearth injection and coast, P37, the EMS backup mode, the recovery.

---

## APS-120 · [Epic] The remaining Apollo 11 phases

| Field | Value |
| --- | --- |
| Release | v1.2 |
| Priority | Medium |
| Labels | `scenario`, `fidelity` |

**Goal:** no phase of Apollo 11 stays "coming soon": the player can fly the whole mission, from
the launch pad to splashdown, one phase after another.

Opened on 2026-12-23 at the player's request, after v0.3.0: four of the nine phases on the
mission select screen (01, 03, 04, 06) could not be launched. Each story reuses what the other
phases built: the CM's cruise world, Comanche055 and the P30/P40 manoeuvres (APS-104), the LM's
descent world and Luminary099 (APS-72, APS-87), the sextant and P52 (APS-112), the NEXT hints
(APS-115).

Rules for every story:

- Numbers come from the sources registry (`docs/sources.md`); a value not found there is called
  a placeholder.
- The phase runs on the simplified computer by default and on the flight rope (Comanche055 for
  the CM, Luminary099 for the LM) on `c`, like the phases already flown.
- It starts from the state where the previous phase ends and ends where the next one starts; it
  can be saved, resumed, replayed and debriefed, it has NEXT hints, and `j` jumps between its
  events.
- The mission select screen, the README and the website list it as flyable.

Suggested order, easiest first: APS-122, APS-123, APS-124, APS-121.

**Delivered** (2026-12-23): the four stories, in the suggested order. Every phase of Apollo 11 can
be flown, from the launch pad to splashdown.

### APS-121 · [Story] Launch and Earth orbit

| Field | Value |
| --- | --- |
| Epic | APS-120 |
| Priority | Medium |
| Story points | 13 |
| Labels | `scenario`, `cm`, `fidelity` |
| Depends on | APS-104, APS-112, APS-115 |

**User story:** As a player, I want to ride the Saturn V to Earth orbit with the command module
computer monitoring the boost, then check out the spacecraft in orbit, so that the mission starts
where it really started.

**Acceptance criteria**

- Phase 01 of Apollo 11 can be flown, from lift-off (GET 000:00:00) to the start of phase 02
  (GET 002:34:00), from the Apollo 11 Flight Plan, Mission Report and Flight Journal.
- The boost follows the Saturn V's staging events and trajectory to orbit insertion within the
  sources' tolerances; the CMC runs P11 (Earth orbit insertion monitor) and its displays.
- In orbit the crew checks the orbit (V82: apogee and perigee) and realigns the platform (P52),
  as in the flight plan; `j` jumps between the events.
- The end state matches phase 02's start.

**Delivered** (specs/121-launch-earth-orbit): phase 01 starts at GET 000:00:00 on pad 39A, the CMC
in P02, and ends at 2:34:00, where phase 02 starts. The Saturn V flies itself: thrust, flow and
masses per stage, a drag table, the roll and pitch programmes and an iterative (linear tangent)
guidance from 204 s to the insertion in phase 02's plane; the events come at the flight evaluation
report's times and the insertion within 1 n.mi., 15 ft/s and 0.1° of Apollo 11's [SRC-51]. The
lift-off discrete starts P11 on both computers (V06N62 every 2 s, V75 as the backup):
Comanche055 runs its own P01, P02 and P11 on the emulator from the pad loads (latitude, azimuths,
longitude). V82 (R30) shows V16N44 in orbit. CAPCOM's and the crew's calls and the stations' AOS
and LOS come at Apollo 11's times [SRC-50]. The platform starts with the gyrocompassing's error,
calibrated so that the P52 on Menkent and Nunki at 0:45 measures Apollo 11's N93 (+0.016 +0.033
+0.152 within 0.02°). The S-IVB's venting is four constant accelerations solved at the cutoff (at
most 2.7 mm/s²) so that the coast reaches phase 02's start; the full-flight tests end 0.2 km and
0.3 m/s from it. The prelaunch countdown, aborts and the escape tower's use, the S-IVB's takeover
by the CMC, the ΔAZ's use, the TLI and abort PADs and the SM RCS hot fire are left out.

### APS-122 · [Story] Lunar orbit insertion

| Field | Value |
| --- | --- |
| Epic | APS-120 |
| Priority | Medium |
| Story points | 8 |
| Labels | `scenario`, `cm`, `fidelity` |
| Depends on | APS-104, APS-115 |

**User story:** As a player, I want to fly LOI-1 and LOI-2 behind the Moon, so that Columbia and
Eagle reach lunar orbit.

**Acceptance criteria**

- Phase 03 of Apollo 11 can be flown, from the approach to the Moon to the circular orbit after
  LOI-2, from the Apollo 11 Flight Plan, Mission Report and Flight Journal.
- LOI-1 (about six minutes of SPS) and LOI-2 are loaded from CAPCOM's PADs in P30 and flown in P40
  on both computers; the burns happen behind the Moon, out of contact with Houston.
- The resulting orbits match the mission report within the sources' tolerances.

**Delivered** (specs/122-loi): as noted. Phase 03 starts at 075:35:00 on table 7-II's LOI
ignition state coasted back, the LOI-1 PAD read up [SRC-47]; the loss and acquisition of signal
and McCandless's calls come at Apollo 11's times. The ground solves each PAD's magnitude and
in-plane pitch over the finite burn, the thrust turned forward by half the angle swept as
Comanche's S40.1 does [SRC-02 `P40-P47`]; with that turn Apollo 11's own LOI-1 PAD reaches table
7-II's cutoff. Both computers fly LOI-1 and LOI-2 to within 5 n.mi. of table 7-V's orbits
(169.7 × 60.0 and 66.1 × 54.5 n.mi.) in the full-flight tests. The simplified CMC navigates about
the Moon; Comanche055 holds a Moon-centred state vector (CMOONFLG, MOONFLAG, B27/B5). The phase
ends at 080:35:00, past the acquisition of signal after LOI-2. The TEI contingency PADs, P52 in
lunar orbit and the mascons are left out.

### APS-123 · [Story] Undocking and descent orbit insertion

| Field | Value |
| --- | --- |
| Epic | APS-120 |
| Priority | Medium |
| Story points | 8 |
| Labels | `scenario`, `lm`, `fidelity` |
| Depends on | APS-72, APS-87, APS-115 |

**User story:** As a player, I want to undock Eagle from Columbia and fly the DOI burn, so that
the powered descent starts from the orbit I flew.

**Acceptance criteria**

- Phase 04 of Apollo 11 can be flown, from undocking to PDI (where phase 05 starts), from the
  Apollo 11 Flight Plan, Mission Report and Flight Journal.
- The CSM's separation manoeuvre, the LM's DOI burn with the descent engine (loaded from its PAD
  and flown on both computers) and the coast to PDI are flown.
- The orbit after DOI matches the mission report within the sources' tolerances, and the state at
  PDI matches phase 05's start.

**Delivered** (specs/123-undock-doi): as noted. Phase 04 starts at 100:12:00, Eagle undocked 40 ft
from Columbia, on phase 05's start state flown back; CAPCOM's calls and the PADs come at Apollo
11's times [SRC-48]. Columbia flies its separation by itself (1.4 ft/s radially down at
100:39:52.9). The ground solves the DOI PAD on the flight's orbit; DOI is loaded in P30 and flown
in P40 with the descent engine behind the Moon on both computers, the throttle raised by hand to
40% 15 s after ignition as the crew did. In the full-flight tests both reach the PAD's orbit
(57.2 × 8.5 n.mi.) within 5 and 2 n.mi., the burn within 3 ft/s and 5 s of table 7-V's
(76.4 ft/s, 30.0 s), and end within 2 km and 2 m/s of phase 05's start at 102:23:05. The LM's P52,
the AGS, the radar checks, Collins's landing-site tracking, the rescue PADs and the mascons are
left out.

### APS-124 · [Story] Lunar surface

| Field | Value |
| --- | --- |
| Epic | APS-120 |
| Priority | Medium |
| Story points | 5 |
| Labels | `scenario`, `lm`, `fidelity` |
| Depends on | APS-72, APS-87, APS-102, APS-115 |

**User story:** As a player, I want to live Eagle's stay at Tranquility Base on the computer's
side, so that the landing and the lift-off are joined.

**Acceptance criteria**

- Phase 06 of Apollo 11 can be flown, from touchdown to the ascent's start (where phase 07
  starts), from the Apollo 11 Flight Plan, Mission Report and Lunar Surface Journal.
- The stay/no-stay decisions after touchdown, the lunar surface alignment (P57), the CSM tracking
  passes and the ascent preparations are flown on both computers; the EVA is a timeline of events
  that `j` jumps through.
- The end state matches phase 07's start.

**Delivered** (specs/124-lunar-surface): phase 06 starts at 102:46:00, Eagle at rest at
Tranquility Base, and ends at 124:18:00, where phase 07 starts; CAPCOM's calls, the EVA's timeline
and the ascent and CSI PADs come at Apollo 11's times [SRC-49], `j` jumping between them. The three
P57s of the mission report's table 9.6-I are flown on both computers with the alignment optical
telescope, a new instrument (six detents, the reticle's cursor and spiral, MARK X and Y): two stars,
the drift check on one star and gravity, and the lift-off alignment. The platform is inertial and
drifts with the gyros (Apollo 11's 0.7° per axis over 18 h). In the full-flight tests both reach
star angle differences under 0.1°, torque the drift within 0.1° of Apollo 11's, and end within 0.1°
of the lift-off orientation. The stay/no-stay choice (Houston always says Stay), the CSM tracking
passes and the LM's P22, the AGS alignment, the self-test, the EVA itself (only its timeline) and
the gravity-only and Rigel-plus-gravity P57s are left out.
