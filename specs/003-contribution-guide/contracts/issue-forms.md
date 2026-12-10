# Contract: issue forms

## `.github/ISSUE_TEMPLATE/config.yml`

- `blank_issues_enabled: false`
- contact link "Roadmap" → `docs/roadmap.md` on GitHub.

## `story.yml` — "Story"

Labels: `story`. Title prefix: `[Story] `.

| Field | Type | Required |
| --- | --- | --- |
| Roadmap key (APS-n, or "new") | input | yes |
| Epic | input | no |
| User story (As a… I want… so that…) | textarea | yes |
| Acceptance criteria | textarea | yes |
| Story points (1, 2, 3, 5, 8, 13) | dropdown | no |
| Historical sources (principle I) | textarea | no |

## `bug.yml` — "Bug"

Labels: `bug`. Title prefix: `[Bug] `.

| Field | Type | Required |
| --- | --- | --- |
| What happened | textarea | yes |
| Steps to reproduce (scenario, seed, keys) | textarea | yes |
| Expected behaviour | textarea | yes |
| apollosim version | input | yes |
| Operating system | dropdown (Linux, macOS, Windows) | yes |
| Terminal and font | input | yes |
| Theme flavor | dropdown | no |
| Logs or screenshot | textarea | no |
