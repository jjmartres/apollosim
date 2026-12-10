# Contract: layering check

## Command

```sh
scripts/check-layering.sh
```

- Run from anywhere inside the repository; requires `cargo`.
- Exit `0` and print `layering: ok` when every rule holds.
- Exit `1` when any rule is broken, printing one line per violation:
  `layering: <crate> must not depend on <package>` followed by the inverted dependency tree
  showing how it is reached.

## Rules (forbidden, transitive, edges normal + build + dev)

| Crate | Forbidden packages |
| --- | --- |
| `apollosim-sim` | `ratatui`, `ratatui-*`, `crossterm`, `apollosim-tui`, `apollosim` |
| `apollosim-agc` | same as sim, plus `apollosim-sim` |
| `apollosim-rope` | same as agc, plus `apollosim-agc` |
| `apollosim-tui` | `apollosim` |

## CI

Job `Layering` (ubuntu-latest) in `.github/workflows/ci.yml` runs the command on every push to
`main` and every pull request.
