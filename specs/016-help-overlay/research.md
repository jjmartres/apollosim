# Research: Help overlay and key bindings

## Single source of truth

- **Decision**: a `const BINDINGS: &[Binding]` table in the binary, with:
  - `codes: &[KeyCode]` and `action: Action`, for handling keys;
  - `context`, `keys` and `text`, for the overlay and `--help`;
  - `hint`, `label` and `footer: Option<u8>` (priority), for the footer.
- **Rationale**: one table rules out drift (FR-007). Tests check that the key handler covers the
  table exactly (FR-008).
- **Alternatives**:
  - a keymap crate (e.g. `crokey`): a dependency for a ten-line table;
  - keeping three hand-written lists: they drift.

## Overlay modality

- **Decision**: not modal, except that `Esc` closes the overlay instead of quitting, and `?`
  closes it.
- **Rationale**: players can watch the effect of a key while reading its description. Quitting
  stays one key away.

## Footer fitting

- **Decision**: `KeyHints` takes entries in display order with a priority. While the total width
  (entries joined by three spaces, plus one leading space) exceeds the row, it removes the
  lowest-priority entry, the rightmost among equals. It never cuts an entry.
- **Rationale**: whole entries stay readable, and `? help` / `q quit` get the highest priority.

## Overlay size

- **Decision**: the width is the longest "keys  action" row plus padding, at most the area. The
  height is the number of headings and rows plus blank lines, plus the border. It is centred, and
  `Clear` is drawn behind it.
- **Rationale**: the content today is about 60×15, which fits 120×36. Clipping is handled by
  rendering into `area ∩ buffer`.
