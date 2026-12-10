# Contract: scripts/site.sh

```text
scripts/site.sh [build|serve|check]     (default: check)
```

- `build`: stage generated inputs (data-model.md Generated input), `mdbook build site`.
- `check`: `build`, then `lychee --offline --include-fragments --no-progress site/book`; exit
  non-zero on any broken internal link or anchor.
- `serve`: stage, then `mdbook serve site --open` for local preview (re-run to refresh included
  files).
- Requires `mdbook` 0.5.4 and, for `check`, `lychee`; prints install hints if missing.
