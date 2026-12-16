# UI contract: mission select

| Key | Effect |
| --- | --- |
| ↑ / k | previous phase (stops at 01) |
| ↓ / j | next phase (stops at 09) |
| Enter | launch the chosen phase if flyable, else nothing |
| t | next theme, saved |
| ? | help (lists these keys) |
| q / Esc | quit (Esc closes the help first) |
| anything else | nothing (no DSKY key, no pause, no warp) |

Footer: `↑↓ select · ⏎ launch · t theme · ? help · q quit`.

Header: APOLLOSIM pill, `mission select · v<version>`, flavor on the right.

Widget: `MissionSelect::new(&Theme, &[Phase], chosen)`, `Widget` impl over the main area.
