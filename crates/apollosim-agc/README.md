# apollosim-agc

The **Apollo Guidance Computer**: the `Agc` trait — the only interface between the simulator and
the computer (APS-31) — and its implementations, a simplified Lunar Guidance Computer (APS-30)
and a cycle-level emulator running Luminary099 (APS-80).

| | |
| --- | --- |
| Layer | core |
| May depend on | `apollosim-rope` |
| Must never depend on | `apollosim`, `apollosim-tui`, `apollosim-sim`, `ratatui`, `ratatui-*`, `crossterm` |

The rule is enforced in CI by `scripts/check-layering.sh`. Placeholder until APS-31.
