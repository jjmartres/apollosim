# Contract: command line and settings file

## Command line

```text
apollosim [--theme <flavor>]
apollosim --theme=<flavor>
apollosim -h | --help
apollosim -V | --version
```

- `<flavor>`: `latte`, `frappe` (`frappé`), `macchiato` or `mocha`, in any letter case.
- An unknown flavor gives `error: invalid flavor '<x>' (expected latte, frappe, macchiato or
  mocha)`.
- A missing flavor gives `error: '--theme' needs a flavor (latte, frappe, macchiato or mocha)`.
- In both cases the usage text follows on stderr and the exit status is 2.
- A repeated `--theme` is reported as `error: unexpected argument '<arg>'`.
- `--help` lists `--theme <flavor>` under Options and `t` under Keys.

## Keys

| Key | Action |
| --- | --- |
| `t` | Next flavor (Latte → Frappé → Macchiato → Mocha → Latte), saved |

## Settings file

Path: `<platform config dir>/settings.toml` (see plan.md). Example:

```toml
theme = "latte"
```

- Written with the flavor slug.
- Unknown keys are kept; comments are not.
- After the session, stderr can show:
  - `warning: ignored <path>: <reason>`;
  - `warning: could not save settings to <path>: <reason>`.
