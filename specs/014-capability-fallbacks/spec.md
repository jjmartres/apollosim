# Feature Specification: Font and colour capability fallbacks

**Feature Branch**: `aps-14-fallbacks`

**Created**: 2026-12-11

**Status**: Draft

**Input**: Roadmap story APS-14 (epic APS-10, depends on APS-12): "As a player without a Nerd Font
or a true-color terminal, I want a readable interface, so that I can still use the simulator."
Acceptance criteria:
- `--no-nerd-font` (or auto-detection) replaces powerline caps with plain glyphs;
- on 256-colour terminals, colours are mapped to the nearest palette entries;
- status is never conveyed by colour alone (labels or symbols accompany it).

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Readable without a Nerd Font (Priority: P1)

A player whose terminal font has no Nerd Font glyphs sees empty boxes or question marks where
the rounded ends of labels ("pills") should be. They start the simulator with `--no-nerd-font`,
or write `nerd_font = false` once in their settings file. From then on every pill ends with
plain half-block glyphs that every common monospace font has, and the layout does not move.

**Why this priority**: missing glyphs make the screen look broken. The fallback is cheap and
benefits every screen built on the widget library.

**Independent Test**: start with `--no-nerd-font`; no character from the Nerd Font private range
is on screen, and every pill keeps its width.

**Acceptance Scenarios**:

1. **Given** `--no-nerd-font`, **When** the splash is drawn, **Then** its state pill uses `▐` and
   `▌` for its ends, and nothing on screen comes from the Nerd Font private range.
2. **Given** `nerd_font = false` in the settings file and no option, **When** the simulator
   starts, **Then** it behaves as with `--no-nerd-font`.
3. **Given** neither, **When** the simulator starts, **Then** the rounded Nerd Font ends are
   used, as today.
4. **Given** a pill drawn with either set of ends, **When** compared, **Then** both are the same
   width.

---

### User Story 2 - Faithful colours on a 256-colour terminal (Priority: P2)

A player whose terminal cannot show 24-bit colour (for example macOS Terminal before version 26,
or a session through `screen`) would see wrong or garish colours. The simulator detects this from
the environment, or the player says so with `--colors 256` or `colors = "256"`. Every colour is
then replaced by the closest entry of the standard 256-colour palette, so the theme stays
recognisable.

**Why this priority**: wrong colours hurt readability but rarely make the screen unusable; US1
fixes a more visible breakage.

**Independent Test**: start with `--colors 256`; every colour sent to the terminal is one of
palette entries 16 to 255, and each is the closest of them to the colour asked for.

**Acceptance Scenarios**:

1. **Given** the environment declares 24-bit colour (`COLORTERM=truecolor` or `24bit`, Windows
   Terminal, or a known 24-bit terminal), **When** the simulator starts with `--colors auto` or
   no option, **Then** colours are sent unchanged.
2. **Given** an environment that does not declare it, **When** the simulator starts in auto
   mode, **Then** colours are mapped to the 256-colour palette.
3. **Given** `--colors truecolor` or `--colors 256`, **When** the simulator starts, **Then** that
   mode is used whatever the environment says; the option wins over the settings file, which wins
   over detection.
4. **Given** any colour, **When** mapped, **Then** the result is the palette entry from 16 to 255
   nearest to it. Entries 0 to 15 are never used, because each terminal defines its own.
5. **Given** an unknown value (`--colors 16`), **When** the simulator starts, **Then** it is a
   usage error listing `auto`, `truecolor` and `256`.

---

### User Story 3 - Status never by colour alone (Priority: P3)

A colour-blind player, or a player on a terminal with poor colours, can still tell every state
apart:
- a lit DSKY light from an unlit one;
- a focused panel from the others;
- a running clock from a paused one.

**Why this priority**: an accessibility rule from the constitution (VI). Most widgets already
carry text; this closes the two remaining gaps.

**Independent Test**: render each state pair, remove all colours from the result, and check that
the two renderings still differ.

**Acceptance Scenarios**:

1. **Given** a lit and an unlit light with the same label, **When** rendered without colours,
   **Then** they differ: lit labels are bold, unlit ones dim and not bold.
2. **Given** a focused and an unfocused panel, **When** rendered without colours, **Then** they
   differ: the focused title starts with `◆`, the others with `●`.
3. **Given** the clock running or paused, **When** the splash is drawn, **Then** the state is
   written as a word (RUNNING or PAUSED) in a pill.
4. **Given** the other widgets (register, gauge, tape, timeline, pill), **When** audited, **Then**
   each carries its meaning in text: digits, a percentage, a value, or a message.

### Edge Cases

- `--no-nerd-font` together with `nerd_font = true` in the file: the option wins.
- The settings file has `nerd_font = "no"` (not true/false) or `colors = "16"`: the file is
  ignored with a warning, as for any invalid value (APS-13 behaviour).
- A colour exactly between two palette entries: either is acceptable, but the choice is always
  the same.
- Default terminal colours ("reset") are left as they are in 256-colour mode.
- The `t` key saves the theme without removing the other keys of the settings file.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: When Nerd Font glyphs are off, every pill MUST use `▐` and `▌` as its ends instead
  of the Nerd Font rounded caps, with the same width and colours.
- **FR-002**: Nerd Font glyphs MUST be on by default, off with `--no-nerd-font` or
  `nerd_font = false` in the settings file; the option wins over the file.
- **FR-003**: The colour mode MUST be one of auto, truecolor, 256, chosen by `--colors <mode>` (or
  `--colors=<mode>`), else by `colors = "<mode>"` in the settings file, else auto.
- **FR-004**: Auto MUST mean truecolor when:
  - `COLORTERM` is `truecolor` or `24bit`;
  - `WT_SESSION` is set (Windows Terminal);
  - `TERM_PROGRAM` is iTerm.app, WezTerm, vscode or ghostty;
  - or `TERM` names kitty, alacritty, foot, ghostty, wezterm, or ends in `-direct`.

  Otherwise auto MUST mean 256.
- **FR-005**: In 256 mode, every colour of every frame MUST be replaced by the nearest palette
  entry from 16 to 255, the 6×6×6 cube or the grey ramp. Terminal default colours and colours
  already given as palette entries MUST be kept.
- **FR-006**: A lit DSKY light MUST have a bold label; an unlit one MUST have a dim, non-bold
  label.
- **FR-007**: A focused panel's title marker MUST be `◆`; an unfocused one `●`.
- **FR-008**: The splash MUST show the run state as a pill, and a line naming the display mode
  ("24-bit colour" or "256 colours", "Nerd Font" or "plain glyphs").
- **FR-009**: `--help` and the documentation MUST describe `--no-nerd-font`, `--colors` and the
  two settings keys. An unknown `--colors` value MUST be a usage error (exit 2).

### Key Entities

- **Display capabilities**: glyph set (Nerd Font or plain) and colour depth (24-bit or 256).
- **Settings**: gains `nerd_font` (true/false) and `colors` (auto, truecolor, 256), edited by
  hand; the `t` key still only writes `theme`.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: With plain glyphs, 0 characters from the Nerd Font private range appear on any
  screen or widget.
- **SC-002**: In 256 mode, 100% of colours sent are palette entries 16–255 or terminal defaults.
- **SC-003**: For every theme colour, the 256-colour result is the nearest entry of the 16–255
  range (checked exhaustively against a brute-force search).
- **SC-004**: Every status pair (lit/unlit, focused/unfocused, running/paused) differs when
  colours are removed.
- **SC-005**: The colour reduction keeps a frame within the 60 frames per second budget: under
  1 ms for a full 160×48 screen in a release build.

## Assumptions

- Nerd Font presence cannot be detected from a terminal program, so it is an explicit choice.
- Terminals with only 16 colours, monochrome terminals and the `NO_COLOR` convention are out of
  scope; they may come with a later story.
- The mock-up example gains `--no-nerd-font` and `--colors 256` for visual checks in a terminal;
  its HTML export stays in 24-bit colour with Nerd Font caps.
- The bold and dim changes to lights and the `◆` marker change the mock-up exports slightly;
  the screenshots are regenerated.
