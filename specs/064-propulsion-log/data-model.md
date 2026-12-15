# Data model: Propulsion, caution & warning and event log

## Observation (sim `events`)

| Field | Type | Rule |
| --- | --- | --- |
| program | Option<u8> | DSKY PROG digits; `None` when blank |
| lights | [bool; 14] | `Light::ALL` order |
| engine_on | bool | descent engine burning |
| des_qty | bool | DES QTY light (low-level latch) |
| contact | bool | lunar contact |

## Event (sim `events`)

| Field | Type | Rule |
| --- | --- | --- |
| met | SimClock | when the change was observed |
| kind | EventKind | `Program(u8)`, `Light { light, on }`, `Engine(bool)`, `DescentQuantity`, `Contact` |

`EventLog`: the last `CAPACITY` (256) events, oldest first.

## QuantityMonitor (tui)

`Off` | `Des1` (default) | `Des2`.

## PropulsionReading (tui)

| Field | Type | Rule |
| --- | --- | --- |
| quantities | Option<[f64; 2]> | fuel, oxidizer of the selected set, percent ≤ 95; `None` at OFF |
| monitor | QuantityMonitor | switch position |
| thrust | [f64; 2] | CMD, ENG percent |
| rcs | [f64; 2] | A, B percent, 0–100 |
| des_qty | bool | warning light |

## LogLine (tui)

| Field | Type | Rule |
| --- | --- | --- |
| time | String | `hhh:mm:ss` |
| text | String | what happened |
| tone | Tone | see research |
