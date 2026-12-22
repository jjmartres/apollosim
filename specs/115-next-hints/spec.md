# Feature Specification: Next-action hints

**Feature Branch**: `aps-115-next-hints`

**Created**: 2026-12-22

**Status**: Draft

**Input**: New roadmap story APS-115 (epic APS-10, depends on APS-16 and on the flyable phases of
APS-72, APS-87, APS-102, APS-103, APS-104, APS-105, APS-106, APS-113): "As a player, I want the
cockpit to suggest the next expected action with the exact keys, so that every mission is fun to
fly without knowing the checklists by heart." User decisions of 2026-12-22: one "NEXT" line above
the key bar; each hint gives the action, the reason and the exact keys; on by default, `h`
toggles it in flight, and the choice is kept in the settings file.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Know what to do next in any phase (Priority: P1)

A player launches a phase they have never flown, for example Apollo 11's translunar injection.
Above the key bar a line reads what the crew is expected to do now and which keys do it: "NEXT ·
Watch the S-IVB's TLI burn: V16N62E (v 16 n 62 ⏎) shows it; j jumps to the next event once it is
over". When the computer flashes a display that wants an answer, the line changes to the answer,
for example "NEXT · PRO (p) at the flashing V06N61 — accept the landing site". When the
procedure needs a load, the line gives the keystrokes, for example "NEXT · Load the ascent PAD:
V25N76E +55349E +00322E +00017E, then PRO (p)". When nothing is expected, the line says what to
watch and how to skip ahead.

**Why this priority**: it is the story's purpose. A first-time player stalls or keys at random
(the screenshot that motivated the story shows OPR ERR lit during TLI).

**Independent Test**: launch each flyable phase, follow only the NEXT line, and reach the
phase's end (touchdown, orbit insertion, station-keeping, the MCC-2 trajectory, splashdown).

**Acceptance Scenarios**:

1. **Given** any flyable phase on any computer, **When** the flight is running, **Then** a NEXT
   line is shown and is never empty.
2. **Given** the computer flashes a display that expects PRO, ENTR or a load, **When** the line
   is read, **Then** it names that action and its keys.
3. **Given** the player follows the line at each step, **When** the phase ends, **Then** the
   outcome is the nominal one (the same as the scripted crews in the tests).
4. **Given** no action is expected, **Then** the line says what is happening, what to watch
   and how to go faster (time acceleration, or `j` where a jump exists).

---

### User Story 2 - Recover from a mistake (Priority: P1)

The player keys a wrong verb and the OPR ERR light comes on, or a program alarm flashes. The
NEXT line explains what happened and how to recover: "NEXT · OPR ERR: the computer rejected the
keys — RSET (r), then key the verb again". For the 1202 and 1201 alarms of Apollo 11's descent it
says what Houston said: the computer is overloaded but still flying, keep going.

**Why this priority**: the mistake is where a new player gives up.

**Independent Test**: key an invalid verb in each phase and read the line; trigger a 1202 in the
descent and read the line.

**Acceptance Scenarios**:

1. **Given** OPR ERR is lit, **Then** the line tells the player to press RSET (r) and key again.
2. **Given** a 1202 or 1201 program alarm in the descent, **Then** the line says it is a known
   overload, that the landing goes on, and which keys show the alarm code (V05N09E) and clear it
   (RSET).
3. **Given** the player recovered, **When** the light goes out, **Then** the line returns to the
   procedure.

---

### User Story 3 - Fly without help (Priority: P2)

An experienced player wants the challenge back. Pressing `h` hides the NEXT line in flight and
shows it again; the choice is remembered for the next session. A `--no-hints` command-line flag
starts without hints whatever the settings file says.

**Why this priority**: the help must not spoil the simulator for players who know the
procedures.

**Independent Test**: toggle `h`, quit, restart and check the line's state; start with
`--no-hints`.

**Acceptance Scenarios**:

1. **Given** hints are on, **When** the player presses `h`, **Then** the line disappears and the
   cockpit is drawn as before this story; pressing `h` again shows it.
2. **Given** the player turned hints off and quit, **When** apollosim starts again, **Then**
   hints stay off.
3. **Given** the settings file says hints are on, **When** apollosim starts with `--no-hints`,
   **Then** hints are off for that session and the file is left unchanged.
4. **Given** the help overlay (`?`) or `--help`, **Then** `h` is listed with its meaning, and the
   settings documentation lists `hints`.

---

### User Story 4 - Every mission, every computer (Priority: P2)

The hints cover every phase that can be flown: Apollo 11's descent, ascent, rendezvous,
translunar injection and midcourse corrections, and entry; Apollo 12's pinpoint landing with the
landing site update; Apollo 14's descent with the failed ABORT switch. They read the same
whether the player flies the simplified computer or the original flight software (Luminary099,
Comanche055), because they follow what the player sees on the DSKY and the panels.

**Why this priority**: the user asked for hints "for each mission".

**Independent Test**: run every scripted crew of the test suite with both computers and check
the hint at each step where the crew acts.

**Acceptance Scenarios**:

1. **Given** Apollo 14's descent at the flashing V99, **Then** the line tells the player to let
   TIG pass and key V21N01E 1011E 107E then PRO, and after ignition the two other loads, or the
   computer will start P70.
2. **Given** Apollo 11's entry at the flashing V50N25 00041, **Then** the line tells the player
   that PRO (p) separates the service module.
3. **Given** the translunar cruise with a PAD in hand, **Then** the line tells the player to load
   it in P30 (TIG on V06N33, ΔV on V06N81) and burn in P40; during the P52 it explains the
   sextant keys (e window, y optics mode, M mark).
4. **Given** the same display state on the simplified computer and on the original flight
   software, **Then** the line is the same.

### Edge Cases

- The terminal is exactly at a layout's minimum height (120×36 or 160×48): the NEXT line shares
  the key bar's row, the hint on the left and the key bindings trimmed by priority; the minimum
  sizes do not change.
- A hint longer than the row: it is cut with an ellipsis, keeping the keys at its start.
- A paused flight, time acceleration, the debugger open, the help overlay open: the line keeps
  its last hint; the debugger and the overlay draw over it as they do over the cockpit.
- The flight is over (landed, in orbit, docked, splashed down, crashed, lost): the line points
  to the debrief (`d`) and to `Esc` for the mission select screen.
- A saved flight is resumed or a replay runs: the line follows the restored state; hints never
  change the flight, so a replay is identical with hints on or off.
- The DSKY sandbox: a line suggests a few verbs to try.
- The mission select screen, the debriefs and the help overlay show no NEXT line.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: Every flight screen MUST show one NEXT line above the key bar while hints are on.
  It MUST hold a hint at every moment of every flyable phase.
- **FR-002**: Each hint MUST state the expected action and the exact keys that do it, using the
  key names of the key bar (`p` PRO, `⏎` ENTR, `r` RSET, `v`/`n` VERB/NOUN, `j`, `S`…). Where it
  helps, it MUST also say why in a few words.
- **FR-003**: The hint MUST be chosen from what the player can see: the program, verb, noun,
  flashing state, registers and lights of the DSKY, the PAD in hand, whether a jump exists, and
  the phase's events (ignition, staging, separation, touchdown, splashdown). It MUST therefore be
  the same for the simplified computers and for Luminary099 and Comanche055 in the same state.
- **FR-004**: Hints MUST be advisory only: they MUST NOT press keys, change the flight, the
  score, a saved flight or a replay.
- **FR-005**: When OPR ERR is lit, the hint MUST tell how to recover (RSET, then key again).
  When a program alarm is shown, the hint MUST explain it; for the 1202 and 1201 alarms of the
  descent it MUST say the landing goes on, as Houston said.
- **FR-006**: When no action is expected, the hint MUST say what to watch and how to go faster
  (time acceleration, `j` when a jump exists).
- **FR-007**: When the flight is over, the hint MUST point to the debrief (`d`) and to `Esc`.
- **FR-008**: The hints MUST cover: Apollo 11's descent (P63, P64 with the landing point
  designator, P66 and touchdown), ascent (P12 with the N76 PAD and ABORT STAGE), rendezvous (P20,
  P32–P35, P41 burns and braking), translunar injection and midcourse corrections (TLI, the
  evasive burn and MCC-2 in P30/P40, the P52 with the sextant) and entry (P61–P67 with the
  separation); Apollo 12's descent with the landing site update; Apollo 14's descent with the
  ABORT switch workaround; and the DSKY sandbox.
- **FR-009**: `h` MUST toggle the hints in flight and in the sandbox. When off, the screen MUST
  be laid out exactly as without this feature.
- **FR-010**: The hints' state MUST be kept in the settings file as `hints = true` or `false`,
  `true` when absent, and saved when `h` changes it.
- **FR-011**: A `--no-hints` command-line flag MUST turn the hints off for the session without
  changing the settings file.
- **FR-012**: When the terminal is at least one row taller than the layout's minimum, the NEXT
  line MUST have its own row above the key bar. At the minimum height it MUST share the key
  bar's row, on the left, the key bindings trimmed by their priority. The minimum terminal sizes
  MUST NOT change.
- **FR-013**: The help overlay and `--help` MUST list `h`; the settings documentation (README,
  `--help`) MUST list `hints` and `--no-hints`.
- **FR-014**: The hint texts MUST be traceable to the procedures already sourced for each phase
  (flight plans, Apollo Flight and Lunar Surface Journals, mission reports, the flight software's
  displays in docs/sources.md) and MUST agree with the phases' briefings.

### Key Entities

- **Hint**: one line of text for the current moment: the action, its keys and, optionally, the
  reason. It has a kind (answer the computer, load data, watch and wait, recover, flight over)
  that the line's style may show.
- **Flight situation**: what the player can see that a hint depends on: phase and mission, the
  DSKY state (program, verb, noun, flashing, registers, lights), the PAD in hand, the jump
  available, and the phase's events.
- **Hints setting**: on or off, from the settings file, overridden by `--no-hints`, toggled by
  `h`.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: In every flyable phase, on both computers, the NEXT line is non-empty at 100% of the
  steps where a scripted crew acts, and at each of the key decision points listed in FR-008 its
  keys match the action the crew takes next.
- **SC-002**: A player who follows only the NEXT line completes each flyable phase with the
  nominal outcome, with no OPR ERR caused by following it.
- **SC-003**: With hints off, every cockpit screen is identical, cell for cell, to the screen
  without this feature.
- **SC-004**: At the minimum terminal sizes (120×36, 160×48) every panel keeps its size; above
  them the NEXT line has a row of its own.
- **SC-005**: The hints setting survives a restart in 100% of cases, and `--no-hints` never
  writes the settings file.

## Assumptions

- English only, like the rest of the interface.
- The mission select screen, the debriefs and the help overlay need no NEXT line: their own key
  bars already say what to do. The plan may add `h` to the mission select key bar.
- The sandbox hint suggests a few classic verbs and nouns (e.g. the mission clock); no
  procedure is expected there.
- At the minimum height the shared row is a trade-off chosen so that the documented minimum
  sizes do not change; a taller terminal gives the hint its own row.
- Hints come from a fixed table of situations, written from the scripted crews of the test suite
  and the phases' briefings, so their order and keys match the procedures already proven by the
  tests.
- Out of scope: voice or sound, a full scrollable checklist panel, translations, automatic
  flying, hints in the debugger.
