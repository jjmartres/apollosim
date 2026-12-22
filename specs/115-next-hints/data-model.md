# Data Model: Next-action hints

## Situation (`apollosim_sim::hints::Situation`)

What the player can see, rebuilt every frame from the flight or the sandbox.

| Field | Type | Meaning |
| --- | --- | --- |
| `context` | `Context` | `Descent(Mission)`, `Ascent`, `Rendezvous`, `Translunar`, `Entry` or `Sandbox` |
| `display` | `Display` | The DSKY: program, verb, noun, flashing, R1–R3, lights |
| `program` | `u8` | The major mode (also shown in PROG) |
| `alarm` | `Option<u16>` | The latest program alarm code (e.g. 1202), `None` when clear |
| `get` | `Duration` | Ground elapsed time |
| `pad` | `Option<PadLoads>` | Cruise only: the PAD in hand, as the N33 and N81 words |
| `jump` | `bool` | A `j` jump is available now |
| `events` | `Events` | Phase facts: `tli_over`, `burning`, `burns_flown`, `separated`, `landed`, `at_rest`, `inserted`, `site_update` (Apollo 12 uplink on), `over` (an outcome exists) |

Validation: `display` is the copy the app already shows. No field is read back into the flight.

## PadLoads

| Field | Type | Meaning |
| --- | --- | --- |
| `n33` | `[String; 3]` | TIG hours, minutes, seconds×100 as `+000hh`, `+000mm`, `+0sscc` |
| `n81` | `[String; 3]` | ΔV X, Y, Z in tenths of ft/s, signed |

## Hint (`apollosim_sim::hints::Hint`)

| Field | Type | Meaning |
| --- | --- | --- |
| `kind` | `Kind` | `Act` (answer the computer or load), `Watch` (nothing to key), `Fix` (OPR ERR, alarm), `Done` (flight over) |
| `text` | `String` | One line, keys first, at most about 110 characters |

The widget writes the kind as a badge: `NEXT` for Act and Watch, `FIX` and `DONE`. It never
relies on colour alone.

## Guide (`apollosim_sim::hints::Guide`)

| Field | Type | Meaning |
| --- | --- | --- |
| `targeted` | `Option<u8>` | Rendezvous: the targeting program finished since the last burn |
| `loaded` | `bool` | Translunar: the P30 loads were keyed for the PAD in hand |
| `last` | `Hint` | The current hint (reallocated only when it changes) |

State transitions:
- **`targeted`**: set when the program leaves 32–35 with V37 flashing; cleared when
  `burns_flown` grows.
- **`loaded`**: set once V06N81 has been answered; cleared when the PAD changes.

## Hints setting

| Where | Name | Default |
| --- | --- | --- |
| settings file | `hints = true` or `false` | `true` |
| command line | `--no-hints` | off; when given, wins for the session and is never saved |
| key | `h` | toggles; saved unless `--no-hints` was given |
