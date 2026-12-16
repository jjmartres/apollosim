# Data model: Apollo 11 powered descent scenario

## Options (`apollosim_sim::scenario::Options`)

| Field | Type | Rule |
| --- | --- | --- |
| `alarms` | `bool` | Apollo 11 computer load and radar cycle stealing |
| `boulders` | `bool` | default `true` |
| `fuel` | `FuelMargin` | `Apollo11` (default), `Tight` (−300 lb), `VeryTight` (−600 lb) |

## Flight

| Field | Type |
| --- | --- |
| `sim` | `Simulation<Lm>` |
| `lgc` | `Lgc` |
| `events` | `EventLog` |
| `capcom` | `Capcom` |

Methods: `apollo11(Options)`, `step()`, `key(Input)`, `crew_mut()`, `rod(i32)`, `rhc(Clicks)`.

## Constants

`START` (GET 102:23:05), `PDI` (GET 102:33:05), PDI altitude/velocity/flight-path angle, target
latitude/longitude, masses — each with its SRC-08 table.
