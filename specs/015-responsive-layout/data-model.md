# Data model: Responsive layout

## Mode

`Full`, `Compact` or `TooSmall`, from a `Size` (see research.md, Thresholds).

## View

`Window` (default) or `Dsky`; `toggle()` swaps them.

## Cockpit

| Field | Type | Rule |
| --- | --- | --- |
| `mode` | `Mode` | `Full` or `Compact`; never `TooSmall` (no cockpit then) |
| `header`, `footer` | `Rect` | 1 row each, full width |
| `window` | `Option<Rect>` | `Some` in full mode, or in compact mode with `View::Window` |
| `dsky` | `Option<Rect>` | `Some` in full mode, or in compact mode with `View::Dsky` |
| `fdai`, `tapes`, `propulsion`, `log` | `Rect` | the instrument row |

Invariants: every region lies inside the area, and no two regions overlap.

## App state (binary)

`App` gains `view: View`, toggled by `tab`.
