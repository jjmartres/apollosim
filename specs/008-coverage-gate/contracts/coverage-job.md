# Contract: CI job `Coverage` (.github/workflows/ci.yml)

- Name `Coverage` (required check), `ubuntu-latest`, on `push` to `main` and `pull_request`.
- Steps: checkout → toolchain stable + `llvm-tools-preview` → rust-cache → install cargo-llvm-cov →
  `scripts/coverage.sh` (id `cov`) → upload `target/coverage/lcov.info` as `coverage-lcov`
  (`if: always()`).
- Badge step only `if: github.event_name == 'push' && github.ref == 'refs/heads/main'`: render
  `scripts/coverage-badge.sh "${{ steps.cov.outputs.percent }}"`, commit as the sole commit of orphan
  branch `badges`, `git push --force`. Job permissions: `contents: write` (needed only for this step).
- The badge reflects the last measured value even if below threshold (step `if: always()` with a
  percent present).
