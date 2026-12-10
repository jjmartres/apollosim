# Data Model: Contribution workflow

## Entities

| Entity | Identity | Fields | Rules |
| --- | --- | --- | --- |
| Story | `APS-n` | type (Story/Spike), epic, priority, points, labels, depends on, acceptance criteria | Lives in `docs/roadmap.md`; unit of work |
| Working copy | path `../apollosim.worktrees/aps-<n>-<slug>` | branch, copied ignored files | Exactly one per story in progress |
| Branch | `aps-<n>-<slug>` | base `main` | Lowercase kebab-case slug, 2–4 words |
| Spec folder | `specs/<nnn>-<slug>` | spec, plan, research, data-model, contracts, quickstart, tasks, checklists | `<nnn>` = n zero-padded to 3 digits |
| Pull request | GitHub number | title (Conventional Commit), story key, constitution checklist | Only way to change `main`; squash-merged |

## Story lifecycle

```text
Backlog ──pick──▶ In progress (worktree + branch)
  ──specify/plan/tasks──▶ Specified
  ──implement──▶ In review (PR open, CI running)
  ──green CI + approval──▶ Merged (squash) ──cleanup──▶ Done (worktree and branch removed)
```
