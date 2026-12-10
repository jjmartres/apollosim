# Contract: apollosim command line

| Invocation | stdout | stderr | Exit |
| --- | --- | --- | --- |
| `apollosim` | — (interactive splash) | — | 0, or 1 on terminal error |
| `apollosim --version` / `-V` | `apollosim <version>\n` | — | 0 |
| `apollosim --help` / `-h` | usage | — | 0 |
| `apollosim <anything else>` | — | `error: unexpected argument '<arg>'` + usage | 2 |

Only the first argument is considered; extra arguments after a valid flag are an error (exit 2).
`<version>` is `CARGO_PKG_VERSION`.
