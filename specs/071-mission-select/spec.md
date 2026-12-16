# Feature Specification: Mission select screen

**Feature Branch**: `aps-71-mission-select`

**Created**: 2026-12-16

**Status**: Draft

**Input**: Roadmap APS-71 (epic APS-70): "As a player, I want to choose a mission phase from a
title screen, so that I can start where I like." Acceptance: matches the mock-up (phase list,
briefing, difficulty and duration); phases not yet implemented are shown as "coming soon" and
cannot be launched.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Choose and launch the powered descent (Priority: P1)

Starting the simulator without a command opens a title screen instead of the cockpit. It shows,
as in the mock-up (`mission-select` scene of the mock-up example):

- the Earthrise art (the Moon close by, the Earth rising behind it, stars) with its caption
  "Earthrise · Apollo 8 · 24 Dec 1968";
- the APOLLOSIM title in the pixel font, then "Apollo 11 · July 1969 · Luminary099 / Comanche055";
- the "Mission phases" list: the nine phases of Apollo 11, each with its number, its name and the
  vehicle and programs it flies (01 Launch & Earth orbit, CM · P11 … 09 Transearth & entry,
  CM · P61 → P67), the chosen one highlighted;
- the "Briefing" of the chosen phase: a heading, a short text, then pills for the difficulty
  (five dots), the duration and the program alarms met.

Up and down (or `k` and `j`) move the choice; Enter on "05 Powered descent" opens the cockpit.

**Why this priority**: it is the story: the entry point of every flight from now on.

**Independent Test**: start the simulator, see the screen with Powered descent chosen, press
Enter, see the cockpit with the mission clock at 000:00:00.

**Acceptance Scenarios**:

1. **Given** the simulator started with no command, **When** the first frame is drawn, **Then**
   the mission select screen is shown with 05 Powered descent chosen and its briefing:
   "Powered descent — Sea of Tranquility", difficulty 3 of 5, 12 min, alarms 1201 · 1202.
2. **Given** the screen, **When** the player presses down then up, **Then** the choice moves to
   06 then back to 05, and the briefing follows.
3. **Given** the choice on 01 or 09, **When** the player presses up on 01 or down on 09, **Then**
   the choice stays (no wrap-around).
4. **Given** 05 chosen, **When** Enter is pressed, **Then** the cockpit opens, pre-flight, and its
   mission clock starts from 000:00:00.

---

### User Story 2 - Phases not built yet are "coming soon" (Priority: P1)

Every phase other than the powered descent is listed, dimmed, with "coming soon" in place of its
programs; its briefing says what the phase is and that it is coming soon, without difficulty,
duration or alarm pills. Enter on it does nothing.

**Why this priority**: required by the acceptance criteria.

**Independent Test**: choose 01, press Enter: the screen stays.

**Acceptance Scenarios**:

1. **Given** 06 Lunar surface chosen, **When** Enter is pressed, **Then** the mission select
   screen stays and nothing starts.
2. **Given** any phase but 05, **Then** its row reads "coming soon" and its briefing has no pills.

---

### User Story 3 - The screen behaves like the rest of the simulator (Priority: P2)

On this screen `t` changes the theme (and it is remembered), `?` opens the help, which lists the
mission select keys, and `q` or Esc quits (Esc closes the help first). The DSKY keys, pause and
warp do nothing here, and the mission clock does not run until a phase is launched. The footer
shows the screen's keys: ↑↓ select, ⏎ launch, t theme, ? help, q quit.

**Why this priority**: consistency; the screen must not drive a computer it does not show.

**Independent Test**: on the screen, type `v`, `3`, space, then launch: the computer received no
key, and the clock starts from zero.

**Acceptance Scenarios**:

1. **Given** the screen, **When** `t` is pressed, **Then** the next flavor is drawn and saved.
2. **Given** the screen for 10 s, **When** the descent is launched, **Then** the mission clock
   reads 000:00:00.
3. **Given** the screen, **When** DSKY keys are typed, **Then** the computer receives nothing.

---

### Edge Cases

- Terminal narrower than the full layout (160 columns): the art is dropped, the menu takes the
  width.
- Terminal shorter than the full layout (48 rows): the phases are listed one per row instead of
  every other row, and the pixel title gives way to a one-line title when needed.
- Terminal below the cockpit's minimum (120×36): the "Terminal too small" message, as for the
  cockpit.
- `apollosim dsky` still opens the DSKY sandbox directly; the select screen is not shown.
- The colour depth (256 colours) and plain glyphs apply as on every screen.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The simulator MUST open the mission select screen when started without a command.
- **FR-002**: The screen MUST show the art, title, subtitle, phase list and briefing laid out as in
  the mock-up at 160×48.
- **FR-003**: The phase list MUST hold the nine Apollo 11 phases with number, name, vehicle and
  programs, in mission order, from one catalogue that is the single source of phase data.
- **FR-004**: The catalogue MUST say which phases can be flown; only 05 Powered descent can now.
- **FR-005**: Up/`k` and down/`j` MUST move the choice by one, without wrapping.
- **FR-006**: Enter MUST open the cockpit when the chosen phase can be flown, and do nothing
  otherwise.
- **FR-007**: Phases that cannot be flown MUST be shown as "coming soon" in the list and the
  briefing, with no difficulty, duration or alarms.
- **FR-008**: The briefing of a flyable phase MUST show its heading, text, difficulty (1–5 dots out
  of 5), duration in minutes and the program alarms it meets.
- **FR-009**: Theme, help and quit MUST work on the screen; DSKY keys, pause and warp MUST do
  nothing; the mission clock MUST not advance until launch.
- **FR-010**: The help overlay and `--help` MUST list the mission select keys.
- **FR-011**: The screen MUST adapt to compact and too-small terminals as described in the edge
  cases.
- **FR-012**: The DSKY sandbox and the mock-up example MUST be unchanged.

### Key Entities

- **Mission phase**: number, name, vehicle and programs, briefing heading and text, and, when it
  can be flown, difficulty (1–5), duration (minutes) and program alarms.
- **Mission select**: the catalogue and the chosen phase.

## Success Criteria *(mandatory)*

- **SC-001**: From start, the powered descent is reached with a single key (Enter), as it is the
  phase chosen first.
- **SC-002**: All nine phases are listed; exactly one can be launched; 8 read "coming soon".
- **SC-003**: The screen at 160×48 matches the mock-up's regions (art 82 columns, menu beside it)
  and stays readable from 120×36 upwards in every flavor.
- **SC-004**: No DSKY key reaches the computer and the clock stays at 000:00:00 while the screen
  is shown.
- **SC-005**: Existing screenshots of the mock-ups are pixel-identical.

## Assumptions

- The duration of the powered descent is 12 min (PDI 102:33:05 to touchdown 102:45:40, SRC-06),
  its difficulty 3 of 5 as in the mock-up, its alarms 1201 and 1202 (SRC-06).
- The coming-soon phases get no invented durations or difficulties.
- Launching opens the existing pre-flight cockpit; the Apollo 11 scenario that fills it is APS-72,
  as is going back to the select screen from the cockpit.
- The "s settings" entry of the mock-up footer is left out: there is no settings screen.
