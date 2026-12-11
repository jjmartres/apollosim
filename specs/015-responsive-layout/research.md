# Research: Responsive layout and minimum terminal size

## Thresholds

- **Decision**: Full when width ≥ 160 **and** height ≥ 48; Compact when width ≥ 120 and
  height ≥ 36; TooSmall otherwise.
- **Rationale**: these are the roadmap's sizes. Both dimensions must fit, otherwise panels would
  be cut.

## Region sizes

- **Full**: the same constraints as the mock-up's `cockpit` function, so the regions match it
  exactly at 160×48:
  - header 1, main (min), instruments 11, footer 1;
  - main: window (min), DSKY 61;
  - instruments: 34, 34, 36, min.
- **Compact**:
  - header 1, main (min), instruments 9, footer 1;
  - the main view takes the full width;
  - instruments: 28, 30, 30, min (32 at 120 columns).
- **Rationale**: at 120×36 the main view gets 120×25. That is enough for the DSKY (it needs about
  59×25 in the mock-up), and the window is the widest content.
- **Alternatives**:
  - squeezing the DSKY to 45 columns in compact mode, side by side: the seven-segment registers
    no longer fit;
  - dropping the instruments in compact mode: they carry the flight data during descent.

## Focus versus view

- **Decision**: a single `View` state. In compact mode it is the view drawn; in full mode it is
  the focused panel.
- **Rationale**: one key, one state. Growing or shrinking the terminal keeps what the player
  chose (spec US2 scenario 4).

## Too-small screen

- **Decision**: a widget that centres these lines:
  - "Terminal too small";
  - "<w>×<h>";
  - "needs at least 120×36";
  - "160×48 for the full cockpit";
  - "q to quit".

  Lines that do not fit are clipped, never wrapped into each other.
- **Rationale**: the player learns how much to grow the window. Keys still work because only the
  drawing changes.
