# Data model: APS-116

## Cell ratio (`Theme.cell_ratio`)

- f64, height over width of a terminal cell. Default 2.0.
- Valid: finite, 1.0 ≤ ratio ≤ 4.0; any other measured value is replaced by 2.0.
- `pixel_aspect = cell_ratio / 2`: the height of a half-block pixel over its width.
- Source: the terminal's window size in pixels and in cells, read at start and on resize; held by
  the application (`App.cell_ratio`) and copied into the theme every frame.

## Log entry (`Entry`)

- `time` (fixed-width, 9 characters), `text` (any length), `tone`.
- Drawn on `1 + continuation` rows: continuation rows hold the rest of the text wrapped to the
  text column (panel width − 13); entries are separated by one connector row.
