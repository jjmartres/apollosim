# Implementation Plan: One-page website with descent replay

**Branch**: `aps-107-one-page-site` | **Date**: 2026-12-10 | **Spec**: [spec.md](spec.md)

## Summary

Replace the mdBook site with one hand-written page: `site/index.html` + `site/style.css` +
`site/replay.js` + `site/timeline.js`. The hero is a terminal-style replay of the Apollo 11
powered descent driven by a sourced timeline (ALSJ [SRC-06], mission report [SRC-08]); a theme
toggle switches Latte/Mocha (system default, remembered). `scripts/site.sh` assembles `site/` and
the screenshots into git-ignored `site/_site/`, checks internal links offline (lychee) and serves
a local preview; `site.yml` keeps the `Site` check and the Pages deploy, now without mdBook.

## Technical Context

**Language/Version**: HTML5, CSS (custom properties, `prefers-color-scheme`,
`prefers-reduced-motion`), plain JavaScript (ES2020, no build, no dependency)

**Primary Dependencies**: none at runtime; lychee 0.24.2 for the link check; Python 3 `http.server`
for local preview

**Storage**: `localStorage` key `apollosim-theme` (optional; failure tolerated)

**Testing**: offline link/anchor check (blocking, proven red); timeline check script comparing
every quote/time with the ALSJ page (`scripts/site.sh` does not fetch; done once in research and
recorded); headless renders in both themes; no-JS render

**Target Platform**: evergreen browsers, desktop and mobile; GitHub Pages

**Project Type**: static single page + CI

**Performance Goals**: < 1.5 MB transferred (images lazy, only the active theme's shots shown),
60 fps replay with `requestAnimationFrame`

**Constraints**: no third-party request; usable without JS; reduced motion honoured; background
tab safe (frame delta clamped)

**Scale/Scope**: 1 page, ~70 timeline events, 6 screenshots shown (Latte + Mocha)

## Constitution Check

| Principle | Status | Note |
| --- | --- | --- |
| I Historical fidelity | PASS | Every replay event cites SRC-06/SRC-08; interpolation declared on the page |
| II–IV, X | N/A | No Rust code |
| V / VI TUI style, theming, accessibility | PASS | Catppuccin Latte/Mocha; contrast from the palette; reduced motion; keyboard controls; alt text |
| VII Quality gates | PASS | `Site` check kept (assemble + link check) |
| VIII Conventions | PASS | English, Conventional Commits, CHANGELOG |
| XI Documentation | PASS | Overview, screenshots, installation and today's controls on the page; roadmap, changelog, sources linked to the repository files (single source, decided with the maintainer) |

Post-design re-check: PASS.

## Project Structure

```text
site/
├── index.html      # the page (static content, noscript-safe)
├── style.css       # Latte/Mocha variables, layout, terminal + DSKY styling
├── timeline.js     # sourced descent events (data only)
└── replay.js       # clock, interpolation, rendering, controls, theme toggle
scripts/site.sh     # assemble into site/_site (+ screenshots), check, serve
.github/workflows/site.yml   # mdBook install removed; path site/_site
```

Removed: `site/book.toml`, `site/src/`, `site/theme/`. `.gitignore`: `/site/_site/` replaces the
mdBook entries.

## Complexity Tracking

None.
