# Contract: keys and screen

| Key | Effect |
| --- | --- |
| `space` | Pause / resume simulated time |
| `+` or `=` | Faster: ×1 → ×2 → ×5 → ×10 (stays at ×10) |
| `-` | Slower: ×10 → ×5 → ×2 → ×1 (stays at ×1) |
| `q` or `Esc` | Quit |

- Only presses and repeats count; releases are ignored. Other keys do nothing.
- The splash shows:
  - the title and the version;
  - `MISSION CLOCK hhh:mm:ss`;
  - the run state, `RUNNING` or `PAUSED`;
  - the warp, `×1` to `×10`;
  - a key line: `space pause · +/- time warp · q quit`.
- `apollosim --help` lists the same keys.
