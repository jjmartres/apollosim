# Data Model: widget library

## Tone

`Normal | Good | Info | Warn | Alarm`. `Tone::color(&Theme)` returns, in order: subtext1, green,
sapphire, yellow, red.

## Widgets

All widgets borrow `theme: &Theme` and implement `ratatui::widgets::Widget`.

| Widget | Content | Options (default) | Rules |
| --- | --- | --- | --- |
| `Panel` | `title` | `accent` (blue), `focused` (false) | Rounded border: accent if focused, otherwise surface1. Title is ` ● ` in accent, then the title in bold text. Background base |
| `Pill` | `text` | `fg` (text), `bg` (surface1), `outside` (read from buffer) | Width = chars(text) + 4; body ` text ` in bold |
| `StatusLight` | `label` | `lit` (false), `warning` (false), `width` (9) | Unlit: overlay0 on surface0. Lit: crust on rosewater, or crust on yellow if warning. Label centred |
| `Register` | `text` (digits, `+`, `-`, space) | `background` (crust) | Glyphs 3×7 px, pitch 4 cells. A 6-char text has a sign in its first position. Lit segments in green, unlit as ghosts (mix of background and green at 0.07) |
| `HalfBlocks` | `pixel: Fn(f64, f64) -> Color` | — | One cell = 2 pixels (`▀`, fg top, bg bottom), 4× supersampled |
| `Gauge` | `label`, `ratio` | `color` (green) | Ratio clamped to [0, 1]. Bar starts 13 cells in and is width − 19 cells long. Value `{:>4.0}%` on the right |
| `Tape` | `value: i32`, `step: i32`, `unit` | `accent` (green) | Centre row = value; rows fade with distance; value pill at the left edge |
| `Timeline` | `entries: &[Entry { time, text, tone }]` | — | Two rows per entry; the last entry gets `◉` and bold; `│` joins the entries |
