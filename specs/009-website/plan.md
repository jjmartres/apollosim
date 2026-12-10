# Implementation Plan: Project micro website on GitHub Pages

**Branch**: `aps-9-website` | **Date**: 2026-12-10 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `specs/009-website/spec.md`

## Summary

Build the site with **mdBook 0.5.4** in `site/`, themed with the official Catppuccin mdBook CSS
(v4.0.0, vendored) and a theme picker limited to Latte/Frappé/Macchiato/Mocha (Latte by default,
Mocha when the system prefers dark). `scripts/site.sh` stages the generated inputs — screenshots
from `assets/screenshots/`, and roadmap/changelog/sources pages produced from the repository files
with repository-relative links rewritten to GitHub — then builds and checks internal links and
anchors offline with lychee. A `site.yml` workflow runs the **Site** check on every pull request and
push, checks external links weekly, and deploys to GitHub Pages on pushes to `main` and release
tags. `scripts/enable-pages.sh` turns Pages on (workflow build) and allows tag deployments after
merge; `Site` joins the required checks.

## Technical Context

**Language/Version**: Markdown + mdBook templates; POSIX sh build script with an embedded Python 3
link rewriter (Python 3 is present on all GitHub runners and dev machines)

**Primary Dependencies**: mdBook 0.5.4 (pinned), catppuccin/mdBook v4.0.0 CSS (MIT, vendored with
checksum), lychee 0.24.2 (link checker); actions `taiki-e/install-action`,
`lycheeverse/lychee-action`, `actions/upload-pages-artifact`, `actions/deploy-pages` (SHA-pinned)

**Storage**: built site in `site/book/` (git-ignored); generated inputs in `site/src/generated/` and
`site/src/screenshots/` (git-ignored)

**Testing**: offline link + fragment check of the built HTML (blocking); external link check
(scheduled); red test with a planted broken link; build reproducibility

**Target Platform**: GitHub Pages, `https://jjmartres.github.io/apollosim/`

**Project Type**: static documentation site + CI

**Performance Goals**: Site check < 2 min; deploy < 10 min after merge

**Constraints**: no duplicated content in git; no third-party scripts/analytics; fork PRs never
deploy

**Scale/Scope**: 7 pages, 12 screenshots

## Constitution Check

| Principle | Status | Note |
| --- | --- | --- |
| I Historical fidelity | PASS | DSKY basics cite [SRC-05]; Sources page from `docs/sources.md` |
| II–IV, X | N/A | No Rust code |
| V TUI / Catppuccin | PASS | Site uses the same four flavors as the TUI |
| VI Accessibility & theming | PASS | Light and dark defaults follow the system; images have alt text |
| VII Quality gates | PASS | New required check `Site` |
| VIII Conventions | PASS | English, Conventional Commits, CHANGELOG |
| IX Portability | PASS | Install page covers the five release targets |
| XI Documentation | PASS | This story builds the website required by XI; CONTRIBUTING updated |

Post-design re-check: PASS.

## Project Structure

### Documentation (this feature)

```text
specs/009-website/
├── plan.md  research.md  data-model.md  quickstart.md
├── contracts/site-build.md
├── contracts/site-workflow.md
└── tasks.md
```

### Source Code (repository root)

```text
site/
├── book.toml
├── src/
│   ├── SUMMARY.md
│   ├── index.md          # home: hero, gallery, description
│   ├── install.md
│   ├── guide.md          # user guide (today's controls, DSKY basics, coming features)
│   ├── roadmap.md        # {{#include generated/roadmap.md}}
│   ├── changelog.md      # {{#include generated/changelog.md}}
│   └── sources.md        # {{#include generated/sources.md}}
└── theme/
    ├── index.hbs         # mdBook 0.5.4 template, theme list = 4 Catppuccin flavors
    ├── catppuccin.css    # catppuccin/mdBook v4.0.0 (MIT)
    └── site.css          # gallery and hero layout
scripts/site.sh           # stage + build + offline link check (+ serve)
scripts/enable-pages.sh   # one-time Pages setup (after merge)
scripts/protect-main.sh   # + Site
.github/workflows/site.yml
.gitignore                # site/book, site/src/generated, site/src/screenshots
README.md  CONTRIBUTING.md  CHANGELOG.md
```

**Structure Decision**: generated inputs are staged into git-ignored folders so that mdBook sees a
plain book and nothing is duplicated in git.

## Complexity Tracking

None.
