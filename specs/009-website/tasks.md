# Tasks: Project micro website on GitHub Pages

**Input**: Design documents from `specs/009-website/`

**Prerequisites**: plan.md, spec.md, research.md, data-model.md, contracts/, quickstart.md

**Tests**: test-first for the gate — the offline link check is proven red on a planted broken link
before the content is written; the generated-page and theme checks of quickstart.md are run at the end.

## Format: `[ID] [P?] [Story] Description`

## Phase 1: Setup

- [X] T001 Create the mdBook skeleton `site/book.toml` (title, `src = "src"`, `build-dir = "book"`, `site-url = "/apollosim/"`, git-repository-url, edit-url-template) and `site/src/SUMMARY.md` listing the pages of data-model.md Page
- [X] T002 [P] Ignore build outputs in `.gitignore`: `site/book/`, `site/src/generated/`, `site/src/screenshots/` (data-model.md Generated input.location)

## Phase 2: Foundational

- [X] T003 Write `scripts/site.sh` per contracts/site-build.md: stage screenshots and the three generated pages with the link rewrite (data-model.md Generated input.link rewrite), `build`, `check` (lychee offline with fragments), `serve`; tool presence hints
- [X] T004 Prove the gate red: with a minimal `site/src/index.md` containing `[x](nope.md#missing)`, `scripts/site.sh` exits non-zero naming the link; then remove the planted link and get green

## Phase 3: User Story 1 - Discover the project and install it (Priority: P1) 🎯 MVP

**Goal**: home page and installation page, Catppuccin-themed.

**Independent Test**: quickstart §1, §5, §6.

- [X] T005 [US1] Vendor `site/theme/catppuccin.css` (v4.0.0, checksum per research.md R2) and `site/theme/index.hbs` from mdBook 0.5.4 with the theme list reduced to the four flavors (data-model.md Theme.flavors); set `default-theme`/`preferred-dark-theme` in `site/book.toml` (data-model.md Theme.defaults)
- [X] T006 [P] [US1] Write `site/theme/site.css`: hero image and responsive gallery grid, flavor-neutral (uses mdBook CSS variables)
- [X] T007 [US1] Write `site/src/index.md`: hero (descent P64 screenshot), short description, links to Install / User guide / GitHub / releases, gallery of the four flavors × three screens with alt text
- [X] T008 [US1] Write `site/src/install.md`: release archives per target (five targets of the release workflow), SHA-256 verification per OS, first run, build from source (MSRV 1.89), terminal and Nerd Font recommendations, pre-release note

## Phase 4: User Story 4 - The site cannot break silently (Priority: P1)

**Goal**: required Site check, scheduled external links, deploy on main and tags.

**Independent Test**: quickstart §2, §7.

- [X] T009 [US4] Write `.github/workflows/site.yml` per contracts/site-workflow.md with SHA-pinned actions (research.md R5); deploy never on pull_request (data-model.md Deployment.triggers, Deployment.never)
- [X] T010 [P] [US4] Write `scripts/enable-pages.sh` (research.md R6): idempotent Pages creation with workflow build, `github-pages` environment policies for `main` and `v*`, read-back verification (data-model.md Deployment.url)
- [X] T011 [P] [US4] Add `Site` to the required checks in `scripts/protect-main.sh`

## Phase 5: User Story 2 - Learn to fly (Priority: P2)

**Goal**: honest user guide.

**Independent Test**: every available control works in v0.1.0-rc.1; every *coming* item names its epic.

- [X] T012 [US2] Write `site/src/guide.md`: start, command-line flags (`--version`, `--help`), quit keys, theme flavors; DSKY basics (verb/noun principle) cited `[SRC-05]`; *coming* features each linked to its roadmap epic

## Phase 6: User Story 3 - Follow the project (Priority: P2)

**Goal**: roadmap, changelog and sources pages generated from the repository files.

**Independent Test**: quickstart §3, §4.

- [X] T013 [US3] Write `site/src/roadmap.md`, `site/src/changelog.md`, `site/src/sources.md` as `{{#include generated/…}}` wrappers (data-model.md Page)

## Phase 7: Polish & Cross-Cutting

- [X] T014 [P] Link the site from `README.md` (badge or link near the top) and add a CHANGELOG.md `[Unreleased]` entry
- [X] T015 [P] Rewrite CONTRIBUTING.md §8: local preview (`scripts/site.sh serve`), check, same-PR rule; replace "once it exists (APS-9)"; list `site.yml` in the CI section and `enable-pages.sh` with the repository scripts
- [X] T016 Run quickstart §1–§6 locally; verify the pin lint on all workflows
- [X] T017 Commit, push, open the PR, wait for green CI (Site included)
- [X] T018 Run `scripts/enable-pages.sh` just before merging (the merge's push deploys); after merge check the deploy and the published URL, run `scripts/protect-main.sh` (11 checks) — ticked in the next story's PR

## Dependencies & Execution Order

- T001 → T003 → T004 (gate red/green) → content tasks.
- T005 before T007 (theme), T006 parallel.
- T009–T011 independent files; T009 needs T003.
- T013 needs T003 (generated inputs).
- T016 after all content; T017 last before merge; T018 after merge.

## Parallel Example

```text
T006 site.css  |  T010 enable-pages.sh  |  T011 protect-main.sh  |  T014 README  |  T015 CONTRIBUTING
```

## Implementation Strategy

MVP = Phases 1–4 (home + install + CI/deploy); then the guide and generated pages; polish and PR.
