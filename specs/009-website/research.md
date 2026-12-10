# Research: Project micro website on GitHub Pages

## R1 — Generator

- **Decision**: mdBook 0.5.4.
- **Rationale**: Rust ecosystem tool, single binary (Homebrew, `taiki-e/install-action`), built-in
  search, `{{#include}}`, sidebar navigation fit for a guide; an official Catppuccin theme exists.
  Prototype (2026-12-10): including `docs/roadmap.md` builds cleanly and all 93 links/anchors pass
  `lychee --offline --include-fragments`.
- **Alternatives**: Zola (better for a marketing landing page, but includes outside `content/`
  need shortcodes and there is no maintained Catppuccin theme); plain HTML (no search, manual nav).

## R2 — Catppuccin theme

catppuccin/mdBook v4.0.0 (2026-01-16, MIT) targets mdBook 0.5 ("functionality now built-in with
mdbook v5" alerts). Usage: keep only `theme/index.hbs` from `mdbook init --theme`, replace the
theme list with `latte`, `frappe`, `macchiato`, `mocha` (ids `mdbook-theme-<name>` in 0.5), add
`catppuccin.css` as `additional-css`, `default-theme = "latte"`, `preferred-dark-theme = "mocha"`.
Verified in the prototype: mdBook's `book.js` accepts the custom ids and applies the dark default.
**Decision**: vendor `catppuccin.css` (sha256
`e08be6a90adf39229cc7a3c08460f91bb238e14376e7de87102085cf3affa7ff`) with its licence header note,
and pin mdBook to 0.5.4 because `index.hbs` is version-specific.

## R3 — Generated content, not duplicated

mdBook only reads `site/src/`. **Decision**: `scripts/site.sh` stages, before building:
- `assets/screenshots/*.png` → `site/src/screenshots/`;
- `docs/roadmap.md`, `CHANGELOG.md`, `docs/sources.md` → `site/src/generated/`, rewriting links that
  are relative to the repository (not `http(s):`, `#…`, `mailto:`) to
  `https://github.com/jjmartres/apollosim/blob/main/<resolved path>`.
Both folders are git-ignored; site pages `{{#include}}` the generated files.
**Alternative**: symlinks (break on Windows checkouts, IX) — rejected.

## R4 — Link checking

- Blocking (every PR/push): `lychee --offline --include-fragments site/book` — internal links and
  anchors only, deterministic.
- External: weekly + manual job `External links` (not required), `lychee` online with retries;
  failures are visible without blocking unrelated PRs.

## R5 — Deployment

`site.yml`: `build` job (name **Site**) uploads the book with `actions/upload-pages-artifact`;
`deploy` job (environment `github-pages`, permissions `pages: write`, `id-token: write`) runs only
for `push` to `main` or tags `v*`, never for pull requests. Concurrency group `pages`, no
cancellation of in-progress deploys.

| Action | Version | SHA |
| --- | --- | --- |
| actions/upload-pages-artifact | v5.0.0 | fc324d3547104276b827a68afc52ff2a11cc49c9 |
| actions/deploy-pages | v5.0.1 | 368f82528645a54fb793d4d04e342629a3f51346 |
| lycheeverse/lychee-action | v2.9.0 | e7477775783ea5526144ba13e8db5eec57747ce8 |
| taiki-e/install-action | v2.90.18 | ddbdb3c12fbe943b2930a6348dda5ca57d70454f (tool `mdbook@0.5.4`) |

## R6 — Enabling Pages

Pages is off (`GET /repos/…/pages` → 404). **Decision**: `scripts/enable-pages.sh` (idempotent):
create or update the Pages site with `build_type=workflow`; configure environment `github-pages`
with custom deployment policies `main` (branch) and `v*` (tag); read back and fail if not as
expected. Run just before merging this story, so that the deploy triggered by the merge commit succeeds.
Theme check (2026-12-10): the menu keeps mdBook's *Auto* entry, which follows the system
preference between the two defaults.

## R7 — Link check in CI

lychee is not in `taiki-e/install-action`'s manifests; the workflow uses `lycheeverse/lychee-action`
(lychee 0.24.2, same as local) with the same arguments as `scripts/site.sh check`. The 404 page is
excluded: mdBook writes it with root-relative links to the deployed path (`site-url`), which an
offline check cannot resolve.
