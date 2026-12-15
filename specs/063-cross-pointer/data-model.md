# Data model: Cross-pointer horizontal velocity indicator

## CrossPointerDrive (agc `io`)

| Field | Type | Rule |
| --- | --- | --- |
| forward | i16 | counts of `VELOCITY_COUNT` (0.5571 ft/s), within ±`VELOCITY_LIMIT` (359) |
| lateral | i16 | same; positive to the right (body +Y) |

`Commands::cross_pointer: Option<CrossPointerDrive>`: `None` when R10 is not enabled.

## PointerScale (tui)

`Hi` (200 ft/s, X10 placard) | `Lo` (default, 20 ft/s).

## CrossPointerReading (tui)

| Field | Type | Rule |
| --- | --- | --- |
| forward | Option<f64> | ft/s; `None` shows OFF |
| lateral | Option<f64> | ft/s; `None` shows OFF |
| source | ModeSelect | shown by name |
| scale | PointerScale | full scale and placard |
