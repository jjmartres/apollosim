# Data model: CAPCOM call-outs

## Situation (sim `capcom`)

| Field | Type | Rule |
| --- | --- | --- |
| observation | events::Observation | program, lights, engine, DES QTY, contact |
| alarm | Option<u16> | latest FAILREG code (`latest_alarm`), octal, without the repeat bit |
| thrust | f64 | commanded thrust, fraction of rated |

## Callout (sim `capcom`)

`GoOnThatAlarm`, `SameType(u16)`, `ThrottleDown`, `LookingGreat(u8)` (7, 8, 9),
`GoForLanding`, `Fuel(u8)` (60, 30), `CopyYouDown`, `Tranquility`; `text()` gives the words.

## Capcom

Previous situation, ignition time, whether an alarm was answered, the call-outs already scheduled,
and the pending queue `(due, Callout)` sorted by due time.

## EventKind (sim `events`)

Adds `Capcom(Callout)`; `EventLog::record(met, kind)` appends one event.
