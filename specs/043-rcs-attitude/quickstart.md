# Quickstart: Reaction control system and attitude dynamics

From the worktree:

```sh
cargo test -p apollosim-sim rcs        # jet table, couples, plume loss, propellant, gauges
cargo test -p apollosim-sim attitude   # inertia fits, Euler equations, conservation
cargo test -p apollosim-sim simulation # LM model stepped with a computer firing jets, pinned bits
cargo test                             # everything else unchanged
scripts/screenshots.sh                 # screenshots identical (nothing visible changes)
```

Expected: every jet group (±U, ±V, ±P, ±X) produces the torque and force of the contract; one-jet
acceleration equals 1JACC within 0.1%; propellant drain matches thrust × time ÷ exhaust velocity;
torque-free spin conserves energy and momentum; golden values unchanged.
