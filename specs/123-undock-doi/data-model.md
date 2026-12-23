# Data model: Undocking and descent orbit insertion

## FlightPhase::Undocking (scenario)
- LM flight (`command_module()` false); save name `doi`; start 100:12:00.

## DOI plan (sim `doi`)
| Field | Meaning |
|---|---|
| `tig` | 101:36:14.07 |
| `read_up` | 100:20:32 |
| `pad` | Apollo 11's N81, ft/s, LV (−75.8, 0, +9.8) |
| `orbit` | the PAD's HA, HP, n.mi. (57.2 × 8.5) |
| `flown` | table 7-V: 76.4 ft/s, 30.0 s |
| `attitude` | 000, 293 |

`DoiPad { dv (LV, m/s), orbit (m), burn_time (s) }`: the ground's solved PAD.

## Timeline (sim `doi`)
Constants per research R9: `START`, `AOS1`, `WINGS`, `LOADS`, `PDI_PAD`, `GO_SEP`, `SEPARATION`,
`GO_DOI`, `TWELVE_MINUTES`, `LOS_CALL`, `LOS`, `AOS2`, `END` (= phase 05's start), `NO_DOI_AFTER`
(600 s).

## Crew.throttle (agc io)
- f64 in 0..=1; 0 by default; the DPS thrust is max(computer, manual), clamped to its range.

## Outcome (touchdown)
- `DescentOrbit`: in orbit at the end; the debrief carries apolune, perilune (m), the position and
  velocity misses to phase 05's start (m, m/s).
- `NoDoi`: DOI not flown 10 min past its TIG.

## LGC P30/P40 (agc simplified)
- `Target { tig, dv_lv }` loaded by N33/N81; N42 (HA, HP, ΔV); N40 (TGO, VG, ΔV measured);
  N85 (VG body); `Burn` phases Attitude → Countdown → Enable → Burning → Trim → Done.
