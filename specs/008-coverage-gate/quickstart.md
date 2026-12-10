# Quickstart: validate the coverage gate

Prerequisites: `cargo-llvm-cov` and LLVM tools (see CONTRIBUTING §Coverage).

1. **Red baseline** (before the new tests): `scripts/coverage.sh` → prints ~80.77% and exits 1.
2. **Green**: after the tests and the `app.rs` extraction, `scripts/coverage.sh` → > 90%, exit 0.
3. **Gate bites**: add an untested public function of ~40 lines to `apollosim-sim`, re-run → exit 1;
   remove it.
4. **Strictness**: `THRESHOLD` comparison uses `>`; check with `awk 'BEGIN{exit !(90.0 > 90)}'` → 1.
5. **Exclusions**: `grep -n IGNORE scripts/coverage.sh` lists only `main.rs`; its header comment
   explains why.
6. **Badge**: `scripts/coverage-badge.sh 93.4 > /tmp/b.svg` → valid SVG with `93.4%`, green.
7. **CI**: on the PR, `Coverage` passes, job summary shows the table, artifact `coverage-lcov` exists.
8. **After merge**: the `badges` branch holds `coverage.svg`; README badge renders;
   `scripts/protect-main.sh` lists 10 checks including `Coverage`.
