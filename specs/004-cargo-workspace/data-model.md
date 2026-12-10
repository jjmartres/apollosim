# Data Model: crates and layering

## Component (crate)

| Crate | Kind | Responsibility | May depend on (internal) | Must never depend on |
| --- | --- | --- | --- | --- |
| `apollosim` | bin | wiring, CLI, terminal lifecycle | tui, sim, agc, rope | — |
| `apollosim-tui` | lib | rendering, widgets, theme, input mapping | sim, agc | apollosim |
| `apollosim-sim` | lib | flight dynamics, environment, scenarios, clock | agc | apollosim, tui, terminal libs |
| `apollosim-agc` | lib | `Agc` trait and implementations | rope | apollosim, tui, sim, terminal libs |
| `apollosim-rope` | lib | AGC rope assembly / loading | — | every other internal crate, terminal libs |

Terminal libs = `ratatui`, any `ratatui-*`, `crossterm`.

## Layering rule

- Fields: source crate, target package (pattern), edge kinds (normal, build, dev), verdict
  (allowed / forbidden).
- Validation: evaluated by `scripts/check-layering.sh` over the full `cargo tree` (transitive).
