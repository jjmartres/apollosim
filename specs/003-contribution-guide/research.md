# Research: Contribution guide

## R1 — Issue templates format

- **Decision**: GitHub issue forms (YAML) with required fields; blank issues disabled via
  `config.yml`, with a contact link to the roadmap.
- **Rationale**: forms enforce required information (acceptance criteria, platform, terminal),
  which Markdown templates cannot.
- **Alternatives considered**: Markdown issue templates (free text, easy to skip sections).

## R2 — Branch and spec folder naming

- **Decision**: branch and worktree `aps-<n>-<slug>`; spec folder `specs/<nnn>-<slug>` with
  `<nnn>` = story number zero-padded (APS-3 → `003`), created with spec-kit's
  `--number <n> --short-name <slug>`.
- **Rationale**: one key traces story → branch → spec → PR; spec-kit numbering stays sequential-
  compatible.
- **Alternatives considered**: spec-kit's default `NNN-short-name` branches (loses the story key,
  conflicts with roadmap numbering).

## R3 — Worktree lifecycle and cleanup

- **Decision**: create with `git worktree add ../apollosim.worktrees/aps-<n>-<slug> -b
  aps-<n>-<slug> main`; copy needed git-ignored local files in; after merge, save git-ignored files
  you want to keep, then `git worktree remove` and `git branch -D`.
- **Rationale**: observed that `gh pr merge --delete-branch` run from the main checkout deletes
  the worktree directory together with its git-ignored files; the guide warns about it.
- **Alternatives considered**: branches in a single checkout (conflicts between parallel stories).

## R4 — Commit conventions

- **Decision**: Conventional Commits with types `feat`, `fix`, `docs`, `test`, `refactor`,
  `perf`, `build`, `ci`, `chore`; optional scope = crate or area; `Refs: APS-n` trailer; squash
  merge with the PR title as the final commit subject.
- **Rationale**: matches the existing history and enables changelog/SemVer reasoning.
- **Alternatives considered**: free-form messages; gitmoji.

## R5 — Changes without a story

- **Decision**: dependency bumps, CI tweaks and typo fixes may use `chore`/`ci`/`docs` without a
  story; anything user-visible or behavioural needs a roadmap story first.
- **Rationale**: keeps the roadmap meaningful without bureaucracy for trivial changes.

## R6 — Release process

- **Decision**: move `[Unreleased]` to `[x.y.z] - date` in `CHANGELOG.md` via a PR, then tag
  `vX.Y.Z` on `main`; the release workflow builds five targets with checksums and takes notes from
  the changelog. Pre-releases use `-rc.N`.
- **Rationale**: matches `.github/workflows/release.yml` (tags `v[0-9]+.[0-9]+.[0-9]+*`).

## R7 — Cross-platform commands

- **Decision**: all commands are `git`, `cargo`, `gh` and spec-kit invocations, valid in a POSIX
  shell; Windows contributors use Git Bash (or WSL). spec-kit scripts are Bash.
- **Rationale**: principle IX; avoids maintaining PowerShell variants.
