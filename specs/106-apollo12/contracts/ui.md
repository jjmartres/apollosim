# UI contract: Apollo 12 pinpoint landing

## Mission select screen

- `m`: cycles the mission (Apollo 11 → Apollo 12 → Apollo 11).
  - The subtitle reads `<mission> · <date> · Luminary099 / Comanche055`.
  - The phase list and the descent briefing are the mission's.
- `u`: toggles the landing site update (Apollo 12 only). The option list shows
  `u site update on|off`, for Apollo 12 only.
- The existing keys stay as they are: `a`, `b`, `f`, `c`, Enter and `l`.

## Flight

- Status line: `<mission> · powered descent · P63 …`.
- Event log: the CAPCOM line for the update, in Apollo 12.

## Debrief

- Title: `<mission> · powered descent · debrief`.
- Chart legend: the mission's name.
- Distance row: `FROM TARGET` for Apollo 11, `FROM SURVEYOR III` for Apollo 12.

## Saved flight

- `options alarms=… boulders=… fuel=… computer=… mission=apollo12 site_update=true`. Both new keys
  are optional when reading.
