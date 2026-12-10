# apollosim-sim

The **simulation**: deterministic flight dynamics of the spacecraft (fixed time step, seedable
randomness), the lunar environment and the mission scenarios. No I/O, no terminal.

| | |
| --- | --- |
| Layer | core |
| May depend on | `apollosim-agc` (through the `Agc` trait) |
| Must never depend on | `apollosim`, `apollosim-tui`, `ratatui`, `ratatui-*`, `crossterm` |

The rule is enforced in CI by `scripts/check-layering.sh`. Placeholder until the LM flight
dynamics epic (APS-40).
