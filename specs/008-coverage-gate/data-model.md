# Data Model: Code coverage gate above 90%

## Coverage measurement

| Field | Constraint |
| --- | --- |
| total_lines_percent | from `cargo llvm-cov report --json`, `data[0].totals.lines.percent` |
| threshold | `90`, defined once in `scripts/coverage.sh`; pass iff total > threshold (strict) |
| per_file | table printed by `--summary-only`, published to the job summary |
| lcov | `target/coverage/lcov.info`, uploaded as artifact `coverage-lcov` |

## Exclusion

| Field | Constraint |
| --- | --- |
| regex | single `IGNORE` value in `scripts/coverage.sh`; today only `apollosim/src/main\.rs$` |
| justification | comment at the top of each excluded file and next to the regex |
| content | terminal set-up/teardown only, no branching logic |

## Badge

| Field | Constraint |
| --- | --- |
| label / value | `coverage` / `NN.N%` |
| colour | green `> 90`, yellow `> 75`, red otherwise |
| location | `coverage.svg` on orphan branch `badges`, updated from pushes to `main` only |

## Required check

`Coverage` appended to `REQUIRED_CHECKS` in `scripts/protect-main.sh` (10 checks), applied after merge.
