# Data model: Altitude and altitude-rate tapes

## AltitudeMeter (agc `io`)

| Field | Type | Rule |
| --- | --- | --- |
| altitude | u16 | counts of `ALTITUDE_COUNT` (2.345 ft); never negative, saturates |
| rate | i16 | counts of `RATE_COUNT` (0.5 ft/s), signed, saturates |

`Commands::altitude_meter: Option<AltitudeMeter>`: `None` when R10 is not enabled.
`Crew::mode_select_pgncs: bool`: MODE SEL at PGNCS (channel 30 bit 6).

## ModeSelect (tui)

`LandingRadar` | `Pgncs` (default) | `Ags`.

## TapeReading (tui)

| Field | Type | Rule |
| --- | --- | --- |
| altitude | Option<f64> | feet; `None` shows OFF |
| rate | Option<f64> | ft/s; `None` shows OFF |
| source | ModeSelect | shown by name |

## Graduation (tui)

| Field | Type | Rule |
| --- | --- | --- |
| step | f64 | in the tape's unit (ft, nmi or ft/s) |
| nautical | bool | altitude above 99,999 ft |
