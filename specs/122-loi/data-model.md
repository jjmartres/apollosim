# Data model: Lunar orbit insertion

## FlightPhase::LunarOrbit (scenario)
- Phase 03 of Apollo 11.
- Command module: `command_module()` is true.
- Save name: `loi`.
- Start: 075:35:00.

## LOI plans (cruise::lunar, `ground::Plan`)
| Field | Meaning |
|---|---|
| `name` | "LOI-1" or "LOI-2" |
| `read_up` | GET of CAPCOM's PAD (072:51:24 and 078:58:58) |
| `tig` | 075:49:49.65 and 080:11:36.03 |
| `pad` | Apollo 11's N81, ft/s, local vertical about the Moon |
| `weight` | the PAD's CSM weight, lb (62,710 and 38,320) |
| `orbit` | table 7-V's apolune and perilune, n.mi. (169.7 × 60.0 and 66.1 × 54.5) |
| `flown` | table 7-V's ΔV (ft/s) and firing time (s) |

The two plans are the cruise's own `ground::Plan` (`lunar::LOI1`, `lunar::LOI2`,
`lunar::PLANS`), with a new `orbit` field, `Option<(f64, f64)>` (table 7-V's apolune and
perilune, n.mi.; `None` for the translunar plans); `Pad` gains the same `orbit` field in m.

Validation: |pad| matches the PAD's ΔVT within 0.2 ft/s.

## Orbit (cruise::lunar)
- `apsides_about_moon(state, get) -> (apolune, perilune)`, m above 1,737.4 km.
- An escape trajectory reports the apolune as infinite.

## Primary (agc simplified::cmc)
- `Earth | Moon`; it selects μ, the radius and J2 (Earth only).
- Set by `Cmc::uplink_about(clock, position, velocity, primary)`. `uplink` keeps the Earth.

## Comanche lunar uplink (agc emulator::comanche)
- `uplink_about(get, position, velocity, moon: bool)`.
- With the Moon: B27/B5 scaling, CMOONFLG and MOONFLAG set, average-G with μ_moon.

## Outcome (cruise::flight)
- `LunarOrbit { apolune, perilune }`: in orbit after LOI-2.
- `NoLoi`: the phase ended without LOI-1.
- `Impact`.

State transitions:

```text
start (075:35) ─ LOS 075:41:23 ─ LOI-1 burn ─ AOS 076:15:29 ─ jump → LOI-2 PAD 078:58:58
      ─ jump → 079:56:36 ─ LOI-2 burn ─ +10 min → LunarOrbit
any time: perilune < 0 → Impact; 080:35:00 → NoLoi | LunarOrbit
```

## Log events
- `EventKind::Los` and `EventKind::Aos` (or CAPCOM-free notes).
- Callouts: `LoiPad`, `BurnStatus` (AOS), `Loi2Pad`.
