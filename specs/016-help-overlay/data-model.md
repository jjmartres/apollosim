# Data model: Help overlay and key bindings

## Binding (binary, `keys.rs`)

| Field | Type | Rule |
| --- | --- | --- |
| `context` | `&str` | Mission, View or General |
| `keys` | `&str` | As shown in the overlay and `--help`, e.g. `+ or =, -` |
| `text` | `&str` | What it does |
| `hint` / `label` | `&str` | The footer entry, e.g. `+/-` and `warp` |
| `footer` | `Option<u8>` | Footer priority; `None` means not in the footer |
| `codes` | `&[KeyCode]` | Non-empty; no code bound twice in the whole table |
| `action` | `Action` | `Pause`, `Faster`, `Slower`, `View`, `Theme`, `Help`, `Quit` |

`+` and `-` are two bindings that share a footer entry: only the `Faster` binding carries `+/-`,
and `Slower` has `footer: None`.

## Section (library)

`heading: &str`, `rows: Vec<(&str, &str)>` (keys, action).

## Hint (library)

`key: &str`, `label: &str`, `priority: u8` (higher is kept longer).

## App state

`help: bool`. `?` toggles it; `Esc` sets it to false when it is true, and quits otherwise.
