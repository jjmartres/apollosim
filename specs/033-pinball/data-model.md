# Data Model: PINBALL subset

## Lgc (pub)

| Field | Meaning |
| --- | --- |
| `clock: Duration` | Computer time (TIME2), advanced by `step`; loaded by V25 N36 |
| `alarms: [u16; 3]` | N09 alarm codes (FAILREG), octal words ≤ 0o77777 |
| `guidance: Guidance` | Quantities shown by N60, N63, N64 and N68 |
| `program: u8` | The current major mode (PROG) |
| `lr_updates: bool` | V57 sets it (`true`), V36 clears it |
| private `display`, `pinball` | DSKY state |

Methods:

- `new()`: P00, PROG 00;
- `request_display(verb, noun)`: a program display request.

## Guidance (pub, SI units, all default 0)

| Field | Unit | Noun |
| --- | --- | --- |
| `horizontal_velocity` | m/s | N60 R1 |
| `speed` | m/s | N63 R1 (absolute velocity) |
| `altitude_rate` | m/s | N60, N63, N64 R2 |
| `altitude` | m | N60, N63, N64 R3 (computed altitude) |
| `lpd_time` | s | N64 R1 D1D2 (time left for redesignation) |
| `lpd_angle` | deg | N64 R1 D4D5 (LPD angle) |
| `slant_range` | m | N68 R1 |
| `time_to_go` | s | N68 R2 (braking phase) |
| `delta_h` | m | N68 R3 (LR altitude − computed altitude) |

## Pinball state (private)

| Element | Meaning |
| --- | --- |
| `verb`, `noun` | The last executed pair |
| `entry` | What the keys are filling: nothing, verb, noun, data register k, or V37 program |
| `typed` | The characters typed for the current field |
| `load` | A pending load: verb, noun, current component, values entered |
| `monitor` | A running monitor: verb, noun, and the next refresh time |
| `test` | A running V35 light test and when it ends |
| `crew_has_dsky` | Whether the crew holds the DSKY |
| `waiting` | A program display request held behind the crew |

## Formats

`Octal`, `Hours`, `Minutes`, `Centiseconds`, `Vel3`, `CompAlt`, `Pos7`, `MinSec`, `TwoInt`.
Each format can render a value into a `Register`, and parse a typed value back.
