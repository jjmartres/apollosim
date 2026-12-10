# Contract: scripts/coverage.sh

```text
scripts/coverage.sh [--html]
```

- Runs `cargo llvm-cov --workspace --all-targets` with the exclusion regex, writes
  `target/coverage/lcov.info`, prints the per-file summary table and `coverage: NN.NN% (threshold > 90%)`.
- `--html`: also writes `target/coverage/html/index.html`.
- When `GITHUB_STEP_SUMMARY` is set, appends a Markdown section (total + table in a code block).
- When `GITHUB_OUTPUT` is set, writes `percent=NN.NN`.
- Exit 0 iff total line coverage > 90; 1 otherwise (or if the tool fails).
