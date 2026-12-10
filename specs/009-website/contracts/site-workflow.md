# Contract: .github/workflows/site.yml

| Job | Name (check) | Runs on | Does |
| --- | --- | --- | --- |
| build | `Site` (required) | PR, push `main`, tags `v*`, schedule, manual | install mdBook 0.5.4 + lychee, `scripts/site.sh check`, upload Pages artifact (non-PR only) |
| external-links | `External links` | schedule (weekly), manual | online lychee on `site/book` |
| deploy | `Deploy` | push `main`, tags `v*`, manual — never PR | `actions/deploy-pages` to environment `github-pages` |

Permissions: `contents: read` by default; deploy job `pages: write`, `id-token: write`.
