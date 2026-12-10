# Data Model: Project micro website on GitHub Pages

## Page

| Page | File | Source |
| --- | --- | --- |
| Home | `site/src/index.md` | written; hero `screenshots/descent-p64-mocha.png`, gallery of the 12 screenshots |
| Install | `site/src/install.md` | written |
| User guide | `site/src/guide.md` | written; only existing features, others marked *coming* with epic |
| Roadmap | `site/src/roadmap.md` | `{{#include generated/roadmap.md}}` ← `docs/roadmap.md` |
| Changelog | `site/src/changelog.md` | `{{#include generated/changelog.md}}` ← `CHANGELOG.md` |
| Historical sources | `site/src/sources.md` | `{{#include generated/sources.md}}` ← `docs/sources.md` |

## Generated input

| Field | Constraint |
| --- | --- |
| location | `site/src/generated/`, `site/src/screenshots/` — git-ignored, recreated on every build |
| link rewrite | repository-relative targets → `https://github.com/jjmartres/apollosim/blob/main/<path>`; `http(s):`, `#`, `mailto:` untouched |

## Theme

| Field | Constraint |
| --- | --- |
| flavors | latte, frappe, macchiato, mocha (picker shows exactly these) |
| defaults | light `latte`, dark `mocha` (system preference) |
| css | vendored catppuccin.css v4.0.0, checksum recorded in research.md R2 |

## Deployment

| Field | Constraint |
| --- | --- |
| triggers | push to `main`; tags `v*`; manual |
| never | pull requests (including forks) |
| url | `https://jjmartres.github.io/apollosim/` |
