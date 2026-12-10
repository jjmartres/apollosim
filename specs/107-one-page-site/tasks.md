# Tasks: One-page website with descent replay

**Input**: Design documents from `specs/107-one-page-site/`

**Tests**: link check proven red before content; timeline audited against the ALSJ page; headless
renders (themes, reduced motion, no JS).

## Format: `[ID] [P?] [Story] Description`

## Phase 1: Setup

- [X] T001 Remove the mdBook site (`site/book.toml`, `site/src/`, `site/theme/`) and replace the `.gitignore` entries with `/site/_site/`
- [X] T002 Add the APS-107 story to `docs/roadmap.md` (epic APS-1, after APS-101) and tick T018 in `specs/009-website/tasks.md`

## Phase 2: Foundational

- [X] T003 Rewrite `scripts/site.sh` (contracts/page.md): assemble `site/*.html|css|js` and the Latte/Mocha screenshots into `site/_site/`, `check` with lychee offline, `serve` with `python3 -m http.server`
- [X] T004 Prove the gate red with a minimal `site/index.html` holding `href="#nope"`, then green
- [X] T005 [P] Update `.github/workflows/site.yml`: drop the mdBook install, build with `scripts/site.sh build`, check and upload `site/_site`

## Phase 3: User Story 1 - Watch the descent (P1) 🎯 MVP

- [X] T006 [US1] Write `site/timeline.js` from research.md R1/R2 (data-model.md TimelineEvent.get, TimelineEvent.who, TimelineEvent.text, TimelineEvent.src, TimelineEvent.set)
- [X] T007 [US1] Audit `site/timeline.js` against the ALSJ page: every `get` + `text` found verbatim with `scripts/check-timeline.py` (result in research.md R6)
- [X] T008 [US1] Write `site/replay.js`: clock and interpolation (data-model.md ReplayState.t, ReplayState.speed, ReplayState.playing, ReplayState.derived values), terminal rendering (DSKY, gauges, alarm lamps, log), controls and keyboard
- [X] T009 [US1] Write the replay markup in `site/index.html` (`#replay`, mock-up label, sources note, noscript still)

## Phase 4: User Story 2 - Light or dark (P1)

- [X] T010 [US2] Theme in `site/style.css` (Latte/Mocha variables) and the no-flash head script + toggle in `site/index.html` / `site/replay.js` (data-model.md Theme.value, Theme.source); screenshots per theme

## Phase 5: User Story 3 - Install and learn more (P2)

- [X] T011 [US3] Write sections `#about`, `#screens`, `#install`, `#controls`, `#learn` in `site/index.html`

## Phase 6: User Story 4 - The page stays correct (P2)

- [X] T012 [US4] Run `scripts/site.sh` green; headless renders: light, dark, reduced motion, no JS, phone width

## Phase 7: Polish

- [X] T013 [P] Update CONTRIBUTING.md §8, README.md and CHANGELOG.md (`[Unreleased]`)
- [X] T014 Quickstart §1–§7; pin lint
- [X] T015 Commit, push, open the PR, wait for green CI

## Dependencies

T001 → T003 → T004 → T006 → T007 → T008 → T009 → T010 → T011 → T012 → T014 → T015; T002, T005,
T013 independent.

## Implementation Strategy

MVP = replay (US1) with theme (US2); then sections, polish and PR.
