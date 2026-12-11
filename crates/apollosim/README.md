# apollosim

The **application**: the `apollosim` executable. It wires the layers together and owns the
terminal lifecycle (raw mode, alternate screen, event loop). It also owns the player's settings
file (`settings.toml` in the platform configuration folder; see the
[settings](../../README.md#settings)). Today it shows the cockpit shell with the pre-flight information.

| | |
| --- | --- |
| Layer | top |
| May depend on | `apollosim-tui`, `apollosim-sim`, `apollosim-agc`, `apollosim-rope` |
| Must not be depended on by | any other crate |

See the [workspace layout](../../README.md#workspace-layout) and the
[constitution](../../.specify/memory/constitution.md) (principle II).
