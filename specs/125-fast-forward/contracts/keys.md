# Contract: keys and header

| Key | In a flight, no fast-forward | During a fast-forward |
| --- | --- | --- |
| `>` | starts it, or notice "no fast-forward now: <reason>" | stops it (×1) |
| Space | pause/resume | stops it (×1) and pauses |
| `+` / `-` | warp up/down | stops it (×1), then warp up/down |
| `j` | jump | stops it (×1), then jumps |
| Esc | leaves the flight | stops it and leaves |

Header pill during a fast-forward: `▶▶ <step name> −2:00 · HHH:MM:SS` (time left to the stop
point). Notices: "<step name> in 2:00", "fast-forward stopped:
<reason>", "no fast-forward now: <reason>".
