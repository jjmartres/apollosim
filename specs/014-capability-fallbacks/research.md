# Research: Font and colour capability fallbacks

## Plain caps

- **Decision**: `▐` (U+2590, right half block) on the left and `▌` (U+258C, left half block) on
  the right. Their foreground is the pill colour and their background the colour outside.
- **Rationale**: these block elements are in every common monospace font, and the project
  already relies on them for the half-block canvas. They give a square half-cell end of the same
  width, so the layout does not move.
- **Alternatives**:
  - `(` `)` or `[` `]`: they read as text and break the filled look;
  - a space with the pill colour: it makes the pill a cell wider on each side visually.

## Nerd Font detection

- **Decision**: none; on by default, with an explicit opt-out.
- **Rationale**: a terminal program cannot query which glyphs the font has. Heuristics (font
  names in terminal config files) are unreliable and platform-specific.

## Colour depth detection

- **Decision**: 24-bit colour when:
  - `COLORTERM` is `truecolor` or `24bit` (the de facto standard);
  - `WT_SESSION` is set (Windows Terminal does not set `COLORTERM`);
  - `TERM_PROGRAM` is `iTerm.app`, `WezTerm`, `vscode` or `ghostty`;
  - or `TERM` contains `kitty`, `alacritty`, `foot`, `ghostty`, `wezterm`, or ends in `-direct`.

  Otherwise 256 colours.
- **Rationale**: these signals cover the terminals the README recommends. Defaulting to 256 is
  safe: a 24-bit terminal shows palette colours correctly, while the reverse gives wrong colours
  (macOS Terminal before macOS 26, GNU screen).
- **Alternatives**:
  - querying the terminal (DECRQSS): slow, needs raw-mode round trips, unsupported in many
    terminals;
  - terminfo `RGB`/`Tc` flags: needs a terminfo parser, and is often absent.

## Nearest 256-colour entry

- **Decision**:
  - For each channel, take the nearest level of the 6-level cube (0, 95, 135, 175, 215, 255) to
    get the cube candidate.
  - Take the nearest of the 24 greys (8 + 10·i) to the channel mean as the grey candidate.
  - Keep whichever is closer in squared RGB distance; ties go to the cube.
- **Rationale**: O(1) per colour. The cube's per-channel nearest is exact for Euclidean distance
  because the cube is separable. Comparing with the best grey covers the only other candidates
  in 16–255.

  The grey candidate is exact too: for a grey g, the distance Σ(cᵢ−g)² is a convex function of g
  with its minimum at the mean, so the grey level nearest to the mean is the nearest grey. The
  tests confirm both against brute force.
- **Alternatives**: perceptual distance (CIELAB): more faithful, but costlier, and the gain on
  pastel Catppuccin colours is small. The tests compare with brute force in the same metric.

## Where to reduce

- **Decision**: after drawing, on the whole frame buffer (`reduce(frame.buffer_mut(), depth)`).
- **Rationale**: computed colours (mixes, shades, canvases) are covered too, and no widget needs
  to know about depth. Cost: two O(1) mappings per cell.

## Status audit

| Widget | Status | Non-colour cue |
| --- | --- | --- |
| StatusLight | lit / unlit / warning | lit labels bold, unlit dim. Warning versus status is the lamp's identity (its label), as on the real DSKY |
| Panel | focused | `◆` marker instead of `●` |
| Splash | running / paused | the word, in a pill |
| Register, Gauge, Tape | values | digits, percentage, value |
| Timeline | tone | the message text |
