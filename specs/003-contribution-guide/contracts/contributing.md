# Contract: CONTRIBUTING.md

`CONTRIBUTING.md` at the repository root MUST contain these sections, in this order:

1. **Introduction** — link to the constitution (`.specify/memory/constitution.md`) as source of
   truth and to the roadmap (`docs/roadmap.md`).
2. **Prerequisites** — Rust ≥ 1.89 (rustup, rustfmt, clippy), git ≥ 2.5, GitHub CLI (optional),
   spec-kit CLI, a true-colour terminal with a Nerd Font (recommended); Windows: Git Bash or WSL.
3. **Pick a story** — stories, spikes, dependencies; when a change needs no story (R5).
4. **One story = one worktree** — exact `git worktree add` command, naming `aps-<n>-<slug>`,
   copying git-ignored local files, resuming an existing worktree.
5. **Specify, plan, implement** — the spec-kit sequence (specify, clarify, plan, tasks, analyze
   optional, implement), what each produces, `specs/<nnn>-<slug>` numbering with
   `--number <n> --short-name <slug>`.
6. **Quality gates** — commands for fmt, clippy `-D warnings`, tests, MSRV 1.89, the 3-OS CI
   matrix, coverage > 90% (enforced from APS-8).
7. **Documentation and website** — principle XI: docs and website updated in the same PR.
8. **Commits** — Conventional Commits types, scope, `Refs: APS-n` trailer, English, own identity,
   no tool or assistant attribution trailers; example.
9. **Changelog** — Keep a Changelog, `[Unreleased]` entry for user-visible changes.
10. **Pull requests** — template, constitution checklist, green CI, squash merge, PR title format.
11. **After merge** — save ignored files, `git worktree remove`, `git branch -D`, warning about
    `gh pr merge --delete-branch` deleting the worktree.
12. **Releases** — SemVer, changelog section, `vX.Y.Z` tag, automated binaries, `-rc.N`.
13. **License** — contributions dual-licensed MIT OR Apache-2.0.
