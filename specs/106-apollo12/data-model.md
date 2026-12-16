# Data Model: Apollo 12 pinpoint landing

## Mission (`apollosim_sim::mission::Mission`)

| Field / method | Apollo 11 | Apollo 12 |
| --- | --- | --- |
| `name()` | "Apollo 11" | "Apollo 12" |
| `date()` | "July 1969" | "November 1969" |
| `lm()` (call sign) | "Eagle" | "Intrepid" |
| `phases()` | `PHASES` (unchanged) | same nine; 05's heading/briefing name the Ocean of Storms and Surveyor III |
| `descent()` | `&APOLLO11` | `&APOLLO12` |
| `word()` (saved) | `apollo11` | `apollo12` |
| `next()` | Apollo 12 | Apollo 11 |

## Descent (`apollosim_sim::mission::Descent`)

- `pdi`: Duration (GET).
- `altitude`: m above the site sphere.
- `speed`: m/s.
- `flight_path`: degrees.
- `pdi_point`: (lat, lon) in degrees.
- `target`: (lat, lon) in degrees.
- `masses`: either
  - Apollo 11: docked mass, ascent load and DOI ΔV; or
  - Apollo 12: total, descent remaining, descent loaded, ascent and RCS.
- `landing`: TLAND as an offset from PDI.
- `update`: `Option<SiteUpdate { at: Duration GET, downrange: f64 m }>`. The navigation error
  equals the update's distance.
- `target_name`: "the target" or "Surveyor III", for the debrief.
- `profile`: the debrief reference points: altitude, rate and fuel.

Validation:

- the PDI is inside the start window (start = PDI − 10 min);
- the update falls after PDI and before the planned landing;
- the masses are positive.

## Options (scenario)

- `mission: Mission`, default Apollo 11.
- `site_update: bool`, default true. It is ignored for missions without an update.
- Saved as `mission=apollo12 site_update=true` in the `options` line. Missing keys keep their
  defaults.

## State transitions

`Flight::step`:

1. When `get ≥ update.at`, the update has not been applied yet, `site_update` is on and the
   computer is not halted, it uplinks the update.
2. It records `EventKind::Capcom(Callout::SiteUpdate)`.
3. It marks the update as applied. The flag is replayed implicitly, because the update is
   time-driven.
