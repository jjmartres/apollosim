# Quickstart: Lunar environment and landing radar

From the worktree root:

1. `cargo test -p apollosim-sim` — gravity (orbit closes, SC-001), terrain (pinned bits, clear disc),
   radar (flat-ground geometry, limits, antenna transit, pinned bits).
2. `cargo test -p apollosim-agc` — interface defaults stay neutral.
3. `cargo test --release -p apollosim-sim radar_reading_is_fast -- --ignored` — SC-006 timing.
4. `cargo test` and `CI=true cargo test` — whole workspace; the APS-41 golden run unchanged.
5. `scripts/screenshots.sh` then compare with `HEAD` — identical (SC-007).

Expected: all green; no visible change in the application.
