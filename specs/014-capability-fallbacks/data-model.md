# Data model: Font and colour capability fallbacks

## Theme (apollosim-tui)

| Field | Type | Rule |
| --- | --- | --- |
| `nerd_font` | `bool` | `true` from `Theme::new`. When false, `Pill` uses the plain caps |

## ColorDepth (apollosim-tui::color)

`TrueColor`, or `Palette256`: map RGB colours to entries 16–255. `Reset` and `Indexed` colours,
and the named ANSI colours, are kept.

## ColorMode (binary)

`Auto`, `TrueColor` or `Palette256`.
- Names: `auto`, `truecolor` (also `24bit`), `256`.
- `Auto` resolves through `detect(env)` to a `ColorDepth`.

## Settings (extends APS-13)

| Field | Type | Rule |
| --- | --- | --- |
| `theme` | `Option<Flavor>` | unchanged |
| `nerd_font` | `Option<bool>` | key `nerd_font`, a boolean; anything else makes the file invalid |
| `colors` | `Option<ColorMode>` | key `colors`, one of the names above; anything else makes the file invalid |

## Options (CLI → session)

`theme: Option<Flavor>`, `nerd_font: Option<bool>` (`Some(false)` from `--no-nerd-font`),
`colors: Option<ColorMode>`. Each value comes from the option first, then the file, then the
default (Mocha, `true`, `Auto`).

## Look (session → app)

`flavor`, `nerd_font`, `depth: ColorDepth`: everything the screen needs to draw.
