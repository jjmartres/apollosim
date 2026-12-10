# Contributing to apollosim

Thanks for your interest in flying with us. This guide takes you from a roadmap story to a merged
pull request.

- The **[constitution](.specify/memory/constitution.md)** is the source of truth: if this guide
  and the constitution ever disagree, the constitution wins.
- The **[roadmap](docs/roadmap.md)** lists every epic and story (Jira-style key `APS-n`).

## 1. Prerequisites

| Tool | Version | Notes |
| --- | --- | --- |
| Rust | ≥ 1.89 (edition 2024) | install with [rustup](https://rustup.rs), with `rustfmt` and `clippy` |
| git | ≥ 2.5 | worktree support |
| [spec-kit](https://github.com/github/spec-kit) | latest | `specify` CLI, drives specs, plans and tasks |
| [GitHub CLI](https://cli.github.com) | optional | convenient for pull requests |
| Terminal | true colour | a [Nerd Font](https://www.nerdfonts.com) is recommended |

All commands below run in a POSIX shell on Linux and macOS. On Windows, use **Git Bash** (shipped
with Git for Windows) or WSL; `cargo` and `git` commands are identical.

## 2. Pick a story

1. Choose a story or spike in the [roadmap](docs/roadmap.md) whose dependencies (`Depends on`)
   are done.
2. Open or comment on its issue (template **Story**) so nobody else picks it up.

Every user-visible or behavioural change needs a story. If none exists, propose one with the
**Story** issue template first. Small maintenance changes — dependency bumps, CI tweaks, typo
fixes — may go without a story, using the `chore`, `ci` or `docs` commit types.

## 3. One story = one worktree

Each story is developed on its own branch, in its own
[git worktree](https://git-scm.com/docs/git-worktree), never directly on `main`. The main checkout
stays on a clean `main`.

Branch and worktree are named `aps-<n>-<slug>`, where `<n>` is the story number and `<slug>` 2–4
lowercase kebab-case words:

```sh
git switch main && git pull
git worktree add ../apollosim.worktrees/aps-12-widget-library -b aps-12-widget-library main
cd ../apollosim.worktrees/aps-12-widget-library
```

- **Git-ignored local files** (tool or editor state you rely on) are not copied by git: copy them
  into the worktree yourself.
- **Resuming** a story: `git worktree list` shows existing worktrees; `cd` into it instead of
  creating a new one.

## 4. Specify, plan, implement

Stories follow the spec-driven sequence of [spec-kit](https://github.com/github/spec-kit). Run the
commands from the worktree root with your coding agent:

| Step | Command | Produces |
| --- | --- | --- |
| Specify | `/speckit-specify` | `specs/<nnn>-<slug>/spec.md` — user scenarios, requirements, success criteria |
| Clarify (optional) | `/speckit-clarify` | answers to open questions, folded into the spec |
| Plan | `/speckit-plan` | `plan.md` with the Constitution Check, `research.md`, `data-model.md`, `contracts/`, `quickstart.md` |
| Tasks | `/speckit-tasks` | `tasks.md` — ordered, per-user-story task list |
| Analyze (optional) | `/speckit-analyze` | consistency report across spec, plan and tasks |
| Implement | `/speckit-implement` | the code, tests and docs, ticking tasks off |

The spec folder is numbered after the story: APS-12 → `specs/012-<slug>`. Ask for it explicitly
when specifying (spec-kit's feature script accepts `--number 12 --short-name <slug>`).

Specs and code that model historical behaviour cite their primary sources with the identifiers of
[`docs/sources.md`](docs/sources.md#citing-sources), e.g. `[SRC-01 THE_LUNAR_LANDING.agc:120]` or
`[SRC-06 GET 102:38:22]`; a missing source is added there first.

The plan's **Constitution Check** must pass; any justified exception goes in its *Complexity
Tracking* table.

## 5. Where code goes

The workspace is split into crates under `crates/` (see the
[workspace layout](README.md#workspace-layout) and each crate's README):

- terminal rendering, widgets, theme, input → `apollosim-tui`;
- physics, environment, scenarios, clock → `apollosim-sim`;
- the computer (`Agc` trait and implementations) → `apollosim-agc`;
- rope assembly / loading → `apollosim-rope`;
- wiring and the terminal lifecycle → `apollosim`.

`apollosim-sim`, `apollosim-agc` and `apollosim-rope` must stay headless: never add `ratatui`,
`crossterm` or an upper crate to them, even as a dev-dependency. Check with
`scripts/check-layering.sh` (also run by CI). Shared versions, metadata and lints live in the root
`Cargo.toml` (`[workspace.package]`, `[workspace.dependencies]`, `[workspace.lints]`): declare a
dependency there and use `dep.workspace = true` in the crate.

## 6. Quality gates

Run these before every push; CI runs them on Linux, macOS and Windows and blocks the merge if any
fails:

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo +1.89 check --workspace --all-targets   # minimum supported Rust version
scripts/check-layering.sh                    # crate layering
cargo deny check                             # dependency policy (section 7)
scripts/coverage.sh                          # line coverage > 90% (see below)
cargo package --workspace --allow-dirty      # every crate packages and builds (CI: Package)
scripts/check-binstall.sh                    # binstall metadata = release archives
scripts/demo.sh                              # re-record assets/demo.gif (vhs, ttyd, ffmpeg, font)
```

- **Tests first** (constitution IV): unit tests for logic, snapshot tests for widgets, golden tests
  for flight scenarios; a bug fix starts with a failing test.
- **Widget snapshots** ([insta](https://insta.rs)): each widget is rendered in the four flavors.
  The references are committed under `crates/apollosim-tui/src/widgets/snapshots/`.
  - A new or changed snapshot makes `cargo test` fail and leaves a `.snap.new` file next to the
    reference. Review it with `cargo insta review` (`cargo install cargo-insta`), or compare the
    files and rename the `.snap.new`.
  - In CI (`CI=true`) unreviewed snapshots are rejected rather than written.
  - A change to the mock-ups must leave their HTML export identical, unless the change is
    intended:
    `cargo run -p apollosim-tui --example mockup -- --html <dir>` before and after, then `cmp`.
- **Coverage** (constitution X): workspace line coverage must stay **strictly above 90%**; the
  `Coverage` job fails otherwise, publishes the per-file table in the run summary and attaches the
  `lcov` report as the `coverage-lcov` artifact. The README badge shows the figure for `main`.
  Run the same measurement locally:

  ```sh
  cargo install cargo-llvm-cov              # or: brew install cargo-llvm-cov
  rustup component add llvm-tools-preview
  scripts/coverage.sh --html                # → target/coverage/html/index.html
  ```

  Without rustup (e.g. Homebrew Rust), point the tool at the LLVM matching `rustc -vV`:
  `export LLVM_COV=$(brew --prefix llvm)/bin/llvm-cov LLVM_PROFDATA=$(brew --prefix llvm)/bin/llvm-profdata`.

  Write tests rather than exclusions. The only accepted exclusions are whole files that just drive
  the real terminal and hold no logic (today: `crates/apollosim/src/main.rs`); they are listed in
  `IGNORE` in [`scripts/coverage.sh`](scripts/coverage.sh) and explain why in their header comment.
  Lowering the threshold requires amending the constitution.
- **Portability** (constitution IX): no platform-specific code outside `#[cfg(...)]` modules, no
  shelling out, paths through `std::path`.

## 7. Dependencies and supply chain

Every dependency must satisfy the policy in [`deny.toml`](deny.toml), checked by
[cargo-deny](https://github.com/EmbarkStudios/cargo-deny) in the **Dependencies** CI job (on each
pull request, each push to `main` and every Monday):

- **advisories** — no known vulnerability (RustSec) and no yanked version;
- **licences** — only permissive licences compatible with MIT OR Apache-2.0 (constitution VII);
- **bans** — no banned crate, no wildcard version; duplicate versions are reported as warnings;
- **sources** — crates.io only, no git or other registries.

Run it locally before pushing a dependency change:

```sh
cargo install --locked cargo-deny   # once
cargo deny check
scripts/check-deny-policy.sh        # after editing deny.toml: the policy still rejects bad deps
```

**Exceptions** go through a pull request and always carry a reason:

- an advisory with no fix yet: add `{ id = "RUSTSEC-YYYY-NNNN", reason = "…, issue #N, revisit by
  YYYY-MM-DD" }` to `[advisories] ignore`;
- a crate under another licence: add a `[[licenses.exceptions]]` entry for that crate only, with a
  comment explaining why it is compatible.

**Security scanning.** The **Trivy** job scans the repository for vulnerable dependencies, leaked
secrets and misconfigurations. Every finding is published in the Security tab (code scanning);
fixable HIGH or CRITICAL ones fail the check. Run it locally with
[Trivy](https://trivy.dev):

```sh
trivy fs --scanners vuln,secret,misconfig --severity HIGH,CRITICAL --ignore-unfixed --exit-code 1 .
```

A false positive (e.g. a test fixture that looks like a secret) goes in
[`.trivyignore`](.trivyignore): one finding id per line, preceded by a comment with the reason,
the tracking issue and a revisit-by date.

**Dependabot** opens grouped weekly update pull requests (`build(deps): …` for crates,
`ci(deps): …` for actions) and, for vulnerable dependencies, security update pull requests. Alerts
and security updates are enabled by [`scripts/repo-security.sh`](scripts/repo-security.sh).

**Pinned actions.** Every action in `.github/workflows` is referenced by a full commit SHA with its
version in a comment (`uses: owner/action@<sha> # vX.Y.Z`), so a moved or compromised tag cannot
change what runs in CI. Follow this form when adding an action; Dependabot keeps the pins current.

**Branch protection.** `main` only accepts pull requests whose required checks pass on an
up-to-date branch: Format, Clippy, Test (Linux, macOS, Windows), MSRV, Layering, Dependencies,
Trivy, Coverage and Site.
The settings live in [`scripts/protect-main.sh`](scripts/protect-main.sh). When you add or rename a
CI job, update its list in the same pull request; the maintainer re-runs the script after merge.

## 8. Documentation and website

Documentation is part of the change (constitution XI). In the **same pull request** as the
behaviour it describes, update:

- rustdoc on every public item (examples compile as doc tests);
- user documentation (`README.md`, `docs/`), architecture decisions and historical
  simplifications;
- the project website (`site/index.html`): the download targets (`site/install.js`) when
  packaging changes, the controls section when keys or flags change, the screens when the
  screenshots change;
- the screenshots (`scripts/screenshots.sh`) when the UI changes.

A story is not done until its documentation is written.

**Website.** The site at <https://jjmartres.github.io/apollosim/> is one hand-written page in
`site/`: `index.html`, `style.css` (Catppuccin Latte and Mocha), `replay.js` and `timeline.js`
(the Apollo 11 descent replay), `install.js` (download button under the title for the visitor's system, "Other platforms"
leading to the release page; `@VERSION@` becomes the latest release tag when the site is
assembled) and `fonts/` (Jost and JetBrains Mono, OFL, served with the page). No generator, no dependency, no third-party script, font service or
tracker; the page must stay readable without JavaScript. The screenshots are taken from
`assets/screenshots/` when the site is assembled, and the roadmap, changelog and sources are linked
on GitHub: edit those files, never a copy. Preview and check locally:

```sh
brew install lychee            # or: cargo install lychee --locked
scripts/site.sh serve          # http://localhost:8000 (re-run after edits); ?t=102:42:19 opens the replay at that GET
scripts/site.sh                # assemble + internal link and anchor check, as the Site CI job does
```

The replay follows constitution principle I: every event in `site/timeline.js` quotes the Apollo
Lunar Surface Journal or the mission report verbatim at its GET. After editing it, run
`scripts/check-timeline.py` (needs the network) to audit each quote against the Journal.

The `Site` job (`.github/workflows/site.yml`) assembles and checks the site on every pull request
and is required on `main`; external links are checked weekly. Pushes to `main` and release tags
deploy the site to GitHub Pages; pull requests never do. Pages itself is set up once by
[`scripts/enable-pages.sh`](scripts/enable-pages.sh).

## 9. Commits

Commits follow [Conventional Commits](https://www.conventionalcommits.org), in English, under your
own name:

```text
<type>(<optional scope>): <imperative summary, lower case, no period>

<optional body: what and why, wrapped at 72 columns>

Refs: APS-12
```

| Type | Use for |
| --- | --- |
| `feat` | a new user-visible capability |
| `fix` | a bug fix |
| `docs` | documentation only |
| `test` | tests only |
| `refactor` | code change without behaviour change |
| `perf` | performance improvement |
| `build` | build system, dependencies |
| `ci` | CI and release workflows |
| `chore` | maintenance that fits nowhere else |

Scopes are crate or area names (`dsky`, `agc`, `sim`, `tui`, `roadmap`…). Every commit tied to a
story carries a `Refs: APS-n` trailer. Commits must not carry tool or assistant attribution
trailers (such as `Co-Authored-By` lines added by tools).

## 10. Changelog

User-visible changes get a line under `## [Unreleased]` in [CHANGELOG.md](CHANGELOG.md), in the
right [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) section (`Added`, `Changed`,
`Fixed`, `Removed`…).

## 11. Pull requests

1. Push the branch: `git push -u origin aps-<n>-<slug>`.
2. Open a pull request against `main`. Title: a Conventional Commit summary ending with the story
   key, e.g. `feat(dsky): seven-segment register widget (APS-22)`.
3. Fill in the template: story key, summary, and the **constitution checklist** (I–XI) — tick each
   item or mark it N/A with a reason.
4. CI must be green on all platforms. Address review comments with new commits.
5. Pull requests are **squash-merged**; the PR title becomes the commit on `main`.

## 12. After merge

Remove the worktree and the branch from the main checkout:

```sh
cd ../../apollosim            # the main checkout
git switch main && git pull
git worktree remove ../apollosim.worktrees/aps-<n>-<slug>
git branch -D aps-<n>-<slug>
git fetch --prune
```

> **Warning:** `gh pr merge --delete-branch` run from the main checkout also deletes the worktree
> directory, including its git-ignored files. Save any local file you want to keep before merging,
> or merge without `--delete-branch` and clean up as above.

## 13. Releases

Versions follow [Semantic Versioning](https://semver.org).

1. In a pull request, rename `## [Unreleased]` in `CHANGELOG.md` to `## [X.Y.Z] - YYYY-MM-DD`,
   add a fresh empty `[Unreleased]` section and bump, in the root `Cargo.toml`, `version` in
   `[workspace.package]` and the `version` requirement of the internal crates in
   `[workspace.dependencies]`. Check the result with `scripts/check-release.sh vX.Y.Z`.
2. Once merged, tag `main` and push the tag:

   ```sh
   git switch main && git pull
   git tag -a vX.Y.Z -m "vX.Y.Z"
   git push origin vX.Y.Z
   ```

3. The release workflow:
   - runs the same pre-flight (tag = `v` + workspace version, changelog section present) and
     refuses tags on commits that are not on `main`;
   - creates the GitHub release with the changelog section as notes;
   - builds the five targets natively (Linux x86_64 and ARM64, macOS Intel and Apple Silicon,
     Windows x86_64) and attaches each archive with its `.sha256` file;
   - smoke-tests every published archive on its own platform: download, checksum, extract,
     `apollosim --version` must print the tag's version;
   - builds `.deb` and `.rpm` packages for Linux x86_64 and ARM64 from the archived binaries
     (`scripts/linux-packages.sh`), installs or unpacks each and runs it, then attaches them
     with their `.sha256` files;
   - for a stable tag, renders the Homebrew formula from the archives' checksums
     (`scripts/homebrew-formula.sh`, template `packaging/homebrew/apollosim.rb.in`) and pushes it
     to `jjmartres/homebrew-tap` (`Formula/apollosim.rb`). This needs the tap repository and a
     token that can push to it in the `HOMEBREW_TAP_TOKEN` secret; without it, the step is
     skipped with a notice;
   - records the demo from the tagged sources (`scripts/demo.sh`, `demo/landing.tape`, the
     reusable `demo.yml` workflow, with pinned VHS and font downloads) and attaches it as
     `apollosim-demo.gif`;
   - then publishes `apollosim-agc`, `apollosim-sim`, `apollosim-tui` and `apollosim` to
     crates.io, in that order (`cargo publish --workspace`; `apollosim-rope` has
     `publish = false` until it holds code). This needs a crates.io API token with the
     `publish-new` and `publish-update` scopes in the `CARGO_REGISTRY_TOKEN` repository secret;
     without it, the step is skipped with a notice. A crates.io version cannot be deleted, only
     yanked.

`cargo binstall apollosim` downloads the release archive named in the binstall metadata of
`crates/apollosim/Cargo.toml`; the CI `Package` job checks it against the release workflow
(`scripts/check-binstall.sh`) and packages every crate on each pull request.

Pre-releases use a suffix: `vX.Y.Z-rc.N`; they are published as GitHub pre-releases.

If a release run fails, delete the release and the tag, fix through a pull request, then tag
again:

```sh
gh release delete vX.Y.Z --cleanup-tag --yes
git tag -d vX.Y.Z
```

## 14. License

By contributing, you agree that your contributions are dual-licensed under the
[MIT](LICENSE-MIT) and [Apache-2.0](LICENSE-APACHE) licenses, like the rest of the project.
