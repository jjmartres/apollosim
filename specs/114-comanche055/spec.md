# Feature Specification: Comanche055 and the command module (spike)

**Feature Branch**: `aps-114-comanche055`

**Created**: 2026-12-17

**Status**: Draft

**Input**: Roadmap APS-114 (epic APS-100, depends on APS-81): decide how the CM side is built and
write it down as ADR 0003. The decision covers three things. First, the Comanche055 rope and its
source map, built like Luminary099's. Second, the CSM's dynamics: the SPS engine, the SM RCS and
the CM RCS. Third, the CM's DSKY and panel, and how much of the front-end is shared with the LM.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - The CM's flown program, ready to run (Priority: P1)

A developer building a command-module phase gets Comanche055 from the workspace, with no external
tool. It is the program flown in Columbia on Apollo 11, word for word. The developer also gets the
listing line behind each word, and sees it run on the existing emulator.

**Independent Test**: load the rope, check every bank and the image checksum, and check every
source-map word against the rope. Then boot the emulator on it.

**Acceptance Scenarios**:

1. **Given** the workspace, **When** the Comanche055 rope is loaded, **Then** 36 banks of 1,024
   words are available, each passes its checksum, and the image matches the checksum recorded in
   the ADR.
2. **Given** the Comanche055 source map, **When** each of its words is compared with the rope,
   **Then** all match, and labels such as `P40CSM`, `P61` and `GOTOPOOH` resolve to listing lines.
3. **Given** the emulator with Comanche055, **When** it is cold started, **Then** it shows program
   alarm 1107. **When** RSET and `V37E00E` are keyed, **Then** P00 shows, and `V16N36` shows the
   mission clock counting.

---

### User Story 2 - A written plan for the CM side (Priority: P1)

A maintainer reads ADR 0003 and knows how each later CM story (APS-104, APS-112, APS-105) is
built: what is shared with the LM, what is new, in what order, and from which sources.

**Independent Test**: read the ADR and the roadmap. Every CM story names its phase, its
computers, its vehicle model, its instruments and its sources, or the gap that replaces a source.

**Acceptance Scenarios**:

1. **Given** ADR 0003, **When** a maintainer plans APS-104, **Then** the decisions on the
   emulator wiring, the simplified CMC, the central bodies, the coasts and the front-end apply
   without being reopened.
2. **Given** the roadmap, **When** the CM stories are listed, **Then** their order is
   APS-104 → APS-112 → APS-105, and each carries the spike's notes.

### Edge Cases

- A listing line whose address is in erasable memory, or that assembles no word, stays out of the
  source map.
- A map word that differs from the rope fails the crate's tests.
- Both ropes are loaded in one process: each source map stays separate.

## Requirements *(mandatory)*

- **FR-001**: The Comanche055 rope MUST be embedded unchanged, pinned to its upstream commit, with
  its file checksum and image checksum checked by tests.
- **FR-002**: The Comanche055 source map MUST give the file, line and source text behind every
  word it covers, and MUST be checked word for word against the rope.
- **FR-003**: A test MUST boot Comanche055 on the emulator and show 1107, then P00, then the clock
  counting.
- **FR-004**: ADR 0003 MUST decide the following, each with its rationale:
  - the emulator set-up and the CSM wiring;
  - the simplified CMC;
  - the central bodies and the coasts;
  - the CSM and CM vehicle models;
  - the shared front-end and the CM instruments;
  - the mission-select phases;
  - the order of the stories.
- **FR-005**: The sources registry MUST list the Comanche055 octal listing (SRC-40). The sources
  the CM stories still need MUST be listed as gaps.
- **FR-006**: The roadmap notes of APS-114, APS-112, APS-104 and APS-105 MUST carry the
  decisions.
- **FR-007**: The mission select screen MUST stay unchanged: every CM phase remains "coming soon".

## Success Criteria *(mandatory)*

- **SC-001**: All 36 Comanche055 banks pass their checksum, and every source-map word matches the
  rope.
- **SC-002**: Comanche055 reaches P00 on the emulator within 10 s of simulated time after a cold
  start.
- **SC-003**: Each of the three CM stories can be specified from the ADR without a new
  architecture decision.

## Assumptions

- The Virtual AGC octal listing of Comanche055 is the reference, as Luminary099's is (ADR 0002).
- The yaYUL listing is the source of the map. Its words are checked against the reference, so a
  transcription difference would show.
- No CM phase becomes flyable in this story.
