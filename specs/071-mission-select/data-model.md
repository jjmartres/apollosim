# Data model: Mission select screen

## Phase (`apollosim_sim::mission::Phase`)

| Field | Type | Rule |
| --- | --- | --- |
| `number` | `&'static str` | two digits, `"01"`–`"09"`, in mission order |
| `name` | `&'static str` | as in the mock-up |
| `programs` | `&'static str` | vehicle and programs, e.g. `"LM · P63 → P66"` |
| `heading` | `&'static str` | briefing heading |
| `briefing` | `&'static str` | briefing text, wrapped by the widget |
| `flight` | `Option<Flight>` | `Some` only for phases that can be flown (05) |

## Flight

| Field | Type | Rule |
| --- | --- | --- |
| `difficulty` | `u8` | 1–5 |
| `minutes` | `u16` | duration |
| `alarms` | `&'static [u16]` | program alarm codes met, may be empty |

`PHASES: [Phase; 9]`; `Phase::flyable()`; `FIRST: usize` = the index of the first flyable phase (4).

## App state

`Screen::{Missions, Cockpit, Dsky}`; `App::chosen: usize` (starts at `FIRST`). Transitions:
Missions —Enter on flyable→ Cockpit. No transition back (APS-72).
