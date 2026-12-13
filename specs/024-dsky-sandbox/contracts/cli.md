# Contract: command line

```text
Usage: apollosim [dsky] [OPTIONS]

Commands:
  dsky                  Open a full-screen DSKY to practise verbs and nouns
```

| Arguments | Result |
| --- | --- |
| `dsky` | Sandbox |
| `dsky --theme latte` or `--theme latte dsky` | Sandbox in Latte |
| `dsky dsky` | `error: unexpected argument 'dsky'`, exit status 2 |
| `foo` | `error: unexpected argument 'foo'`, exit status 2 (unchanged) |
