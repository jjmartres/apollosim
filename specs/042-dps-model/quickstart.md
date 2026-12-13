# Quickstart: Descent propulsion system model

From the worktree root:

1. `cargo test -p apollosim-sim dps` — throttle mapping and response, FTP thrust and flow (SC-001),
   full burn: low-level light at ~529 s and fuel out at ~561 s (SC-002), lag (SC-003), gimbal
   rate and limit (SC-004), stand-in trim through the c.g. (SC-005).
2. `cargo test` — the APS-41 golden run is unchanged (SC-006).
3. `cargo run` — the cockpit looks and behaves as before; `scripts/screenshots.sh` shows no change.
