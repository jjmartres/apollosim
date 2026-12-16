# apollosim

The **application**: the `apollosim` executable. It wires the layers together and owns the
terminal lifecycle (raw mode, alternate screen, event loop). It also owns the player's settings
file (`settings.toml` in the platform configuration folder; see the
[settings](../../README.md#settings)). It opens on the mission select screen; launching the
powered descent flies the Apollo 11 scenario (`apollosim_sim::scenario`) in the cockpit, every
instrument drawn from it, the crew's controls bound to keys (`keys.rs`); the debrief and the
replay follow the landing; `w` saves the flight (`flight.txt` next to the settings) and `l`
resumes it.

| | |
| --- | --- |
| Layer | top |
| May depend on | `apollosim-tui`, `apollosim-sim`, `apollosim-agc`, `apollosim-rope` |
| Must not be depended on by | any other crate |

See the [workspace layout](../../README.md#workspace-layout) and the
[constitution](../../.specify/memory/constitution.md) (principle II).
