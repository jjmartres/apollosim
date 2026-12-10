# Feature Specification: Project micro website on GitHub Pages

**Feature Branch**: `aps-9-website`

**Created**: 2026-12-10

**Status**: Draft

**Input**: Roadmap story APS-9: "As a visitor, I want a small project website, so that I can see what
apollosim looks like, install it and learn to fly it without reading the repository." Acceptance
criteria: sources in `site/`, Catppuccin-themed (light/dark); landing page with hero screenshot and
theme gallery, installation, user guide, roadmap and changelog generated from the repository files,
not duplicated; a build with link check on every pull request; deployment to GitHub Pages on push to
`main` and on release tags; README and CONTRIBUTING updated (constitution XI).

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Discover the project and install it (Priority: P1)

A visitor lands on the site, sees what the simulator looks like (hero screenshot, the four
Catppuccin flavors), understands what it is, then follows the installation page for their platform:
download, checksum verification, terminal and font requirements.

**Why this priority**: it is the site's reason to exist; the first release candidate is already
published and needs a front door.

**Independent Test**: open the deployed site, reach the installation page from the landing page in
one click, follow it on one platform to a running `apollosim --version`.

**Acceptance Scenarios**:

1. **Given** the landing page, **When** it loads, **Then** it shows the hero screenshot, a gallery of
   the four flavors, a one-paragraph description and links to Install, User guide and GitHub.
2. **Given** the installation page, **When** a visitor follows it, **Then** they find, per platform
   (Linux x86_64/ARM64, macOS Intel/Apple Silicon, Windows), the archive to download, how to verify
   its SHA-256, how to run it, the build-from-source alternative and the terminal / Nerd Font
   recommendations.
3. **Given** the site, **When** the visitor's system prefers dark mode, **Then** a dark Catppuccin
   flavor is used; the visitor can switch among Latte, Frappé, Macchiato and Mocha.

---

### User Story 2 - Learn to fly (Priority: P2)

A user reads the guide: how to start, the controls that exist today (quit keys, command-line
flags), and the DSKY basics (verb/noun principle), with features that do not exist yet clearly
marked as coming and linked to their roadmap epic.

**Why this priority**: the simulator is still a splash screen; the guide must be honest and grow
with each epic.

**Independent Test**: every control listed in the guide works in the released binary; every
"coming" item names its epic.

**Acceptance Scenarios**:

1. **Given** the user guide, **When** a control is listed as available, **Then** it works in the
   current release; **When** a feature is not built, **Then** it is marked *coming* with its epic.

---

### User Story 3 - Follow the project (Priority: P2)

A visitor reads the roadmap, the changelog and the historical sources on the site, always identical
to the repository files.

**Why this priority**: no duplicated content to drift; the files already exist.

**Independent Test**: change a line in `CHANGELOG.md`, rebuild: the site's changelog page changes
with no other edit.

**Acceptance Scenarios**:

1. **Given** `docs/roadmap.md`, `CHANGELOG.md` and `docs/sources.md`, **When** the site is built,
   **Then** its Roadmap, Changelog and Sources pages render their content without a copy in `site/`.

---

### User Story 4 - The site cannot break silently (Priority: P1)

Every pull request builds the site and checks its links; merging to `main` or tagging a release
redeploys it.

**Why this priority**: constitution XI requires the site to be updated with each user-visible change;
a broken build or dead link must block the merge.

**Independent Test**: a pull request introducing a broken internal link fails the site check; a push
to `main` updates the published site.

**Acceptance Scenarios**:

1. **Given** a pull request, **When** CI runs, **Then** a required "Site" check builds the site and
   fails on a broken internal link or a build error.
2. **Given** a push to `main` or a release tag, **When** the workflow runs, **Then** the site is
   published to GitHub Pages.

### Edge Cases

- Content included from repository files contains links relative to the repository (e.g.
  `CONTRIBUTING.md`, `specs/...`): on the site they must resolve (to the GitHub file) instead of
  becoming dead links.
- External links: checked in the scheduled/manual run rather than blocking every pull request, to
  avoid failures caused by third-party sites (the sources inventory alone has 40+ external links).
- Screenshots live in `assets/screenshots/`: the site uses them without a second copy in git.
- Pages not enabled yet: the first deployment needs a one-time repository setting, applied by a
  script after merge.
- Fork pull requests: build and link check run; deployment never does.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The site sources MUST live in `site/` and build with a single documented command.
- **FR-002**: The site MUST offer the four Catppuccin flavors, a light default and a dark default
  following the visitor's system preference.
- **FR-003**: Pages: Home (hero + gallery + description), Install, User guide, Roadmap, Changelog,
  Historical sources, plus links to GitHub and releases.
- **FR-004**: Roadmap, Changelog and Sources pages MUST be generated from `docs/roadmap.md`,
  `CHANGELOG.md` and `docs/sources.md` at build time; screenshots MUST come from
  `assets/screenshots/` at build time.
- **FR-005**: Repository-relative links inside included files MUST resolve on the site.
- **FR-006**: A "Site" CI job MUST build the site and check internal links on every pull request
  and push; it MUST be a required check on `main` (applied after merge).
- **FR-007**: External links MUST be checked weekly and on demand, without blocking pull requests.
- **FR-008**: A workflow MUST deploy the site to GitHub Pages on push to `main` and on release tags,
  never from pull requests.
- **FR-009**: A script MUST enable GitHub Pages (built by workflow) and allow deployments from
  release tags; it is run after merge.
- **FR-010**: README MUST link to the site; CONTRIBUTING MUST explain local preview and the same-PR
  update rule, replacing "once it exists (APS-9)".
- **FR-011**: The user guide MUST only describe what exists, marking the rest as coming with its
  epic.

### Key Entities

- **Page**: title, source (written in `site/` or included from a repository file).
- **Generated page**: included repository file + link rewriting.
- **Deployment**: trigger (main push or tag), published URL.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: A visitor reaches installation instructions from the home page in one click.
- **SC-002**: 0 broken internal links at merge; external links checked weekly.
- **SC-003**: The site build check takes under 2 minutes in CI.
- **SC-004**: 0 duplicated copies of roadmap, changelog, sources or screenshots in `site/`.
- **SC-005**: The published site is updated within 10 minutes of a merge to `main`.

## Assumptions

- The site is served at the default project Pages URL (`https://jjmartres.github.io/apollosim/`);
  no custom domain.
- English only, like all project documentation.
- No analytics, cookies or third-party scripts.
- Search provided by the generator, if built in, is acceptable.
