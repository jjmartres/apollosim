# Quickstart: validate the widget library

1. Run `cargo test -p apollosim-tui`. All snapshot, edge and doc tests pass. There are 32 or more
   `.snap` files in `crates/apollosim-tui/src/widgets/snapshots/`.
2. Run `CI=true cargo test -p apollosim-tui` after deleting one `.snap`: the test fails instead of
   writing the snapshot. Restore the file.
3. Check the mock-up regression:

   ```sh
   cargo run -p apollosim-tui --example mockup -- --html /tmp/after
   for f in <baseline>/*.html; do cmp "$f" /tmp/after/$(basename "$f"); done
   ```

   No output means the 12 exports are identical.
4. `grep -nE '^fn (pill|panel|paint|bitmap|seven_seg|status_light|bar|overlay|under)\b' crates/apollosim-tui/examples/mockup.rs`
   lists only the thin `pill` adapter over the library `Pill`.
5. Run the gates:

   ```sh
   cargo fmt --check
   cargo clippy --all-targets -- -D warnings
   scripts/check-layering.sh
   scripts/coverage.sh        # > 90%
   cargo deny check           # if installed
   ```
