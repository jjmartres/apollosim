# Data Model: One-page website with descent replay

## TimelineEvent (`site/timeline.js`)

| Field | Constraint |
| --- | --- |
| get | `"hhh:mm:ss"` string, strictly non-decreasing along the array, within 102:32:55–102:46:06 |
| who | `Armstrong`, `Aldrin`, `Duke` (CAPCOM), or `—` for the Journal's own notes |
| text | verbatim quote from the source (may be empty for state-only events) |
| src | `"SRC-06"` or `"SRC-08"` |
| set | optional state changes: `prog`, `verb`, `noun`, `alarm` (`1201`/`1202`/null), `lamps` (array), `alt` (ft), `hdot` (ft/s, negative down), `fwd` (ft/s), `lpd` (deg), `fuel` (%), `dh` (ft), `contact` (bool) |

## ReplayState

| Field | Rule |
| --- | --- |
| t | seconds since replay start; 0 … end |
| speed | 1, 4 or 16 |
| playing | false at load if reduced motion, else true |
| derived values | `alt`, `hdot`, `fwd` interpolated linearly between the two surrounding events defining them; `fuel`, `lpd`, `dh` hold the last value |

## Theme

| Field | Rule |
| --- | --- |
| value | `light` (Latte) / `dark` (Mocha) |
| source | stored choice, else system preference |
