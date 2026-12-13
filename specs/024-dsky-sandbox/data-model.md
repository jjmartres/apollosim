# Data Model: DSKY sandbox

## Screen

| Value | Meaning |
| --- | --- |
| `Cockpit` (default) | The cockpit screen |
| `Dsky` | The sandbox |

- `Options.screen` is set by the command line.
- `App.screen` is set by `run`.

## Sandbox

The regions `layout::sandbox` returns:

| Field | Meaning |
| --- | --- |
| `dsky` | The DSKY panel, 61×35 or 120×25, centred |
| `footer` | The last row |

The size constants are `SANDBOX_FULL = 61×36` and `SANDBOX_COMPACT = 120×26`.
