# Quickstart: Apollo 12 pinpoint landing

## Automated checks

```sh
cargo test -p apollosim-sim --test apollo12      # simplified + Luminary099 within 200 m, short without update
cargo test -p apollosim-sim --test luminary099   # Apollo 11 unchanged
CI=true cargo test --workspace
scripts/coverage.sh
```

## By hand

1. Run `cargo run --release`, then press `m` on the mission select screen. The subtitle should
   read "Apollo 12 · November 1969", and the descent briefing should name Surveyor III.
2. Press Enter, answer PRO at V99 and V06N64, and warp. At 110:22:27, CAPCOM should announce the
   update. The landing should come within 200 m. The debrief should be titled Apollo 12 and
   give the distance from Surveyor III.
3. Press `u` to turn the update off, then fly again. The landing should fall about 1.3 km short.
4. Press `c` to choose Luminary099, then fly again. The landing should come within 200 m.
