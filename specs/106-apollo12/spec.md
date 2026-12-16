# Feature Specification: Apollo 12 pinpoint landing

**Feature Branch**: `aps-106-apollo12`

**Created**: 2026-12-16

**Status**: Draft

**Input**: Roadmap APS-106 (epic APS-100): "As a player, I want to fly Apollo 12's descent to the
Surveyor III crater, so that I can try the first pinpoint landing."

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Fly Apollo 12's descent to Surveyor III (Priority: P1)

On the mission select screen, the player switches the mission from Apollo 11 to Apollo 12 and
launches the powered descent. Intrepid starts ten minutes before powered descent initiation, over
the Ocean of Storms, with LM-6's masses. As on Apollo 12, the computer's navigation is wrong by
4,200 ft downrange. About a minute and a half after ignition, Houston corrects it with a landing
site update, and the computer flies on to land next to Surveyor III.

**Why this priority**: this is the story itself: the first pinpoint landing.

**Independent Test**: fly the Apollo 12 descent, answering only PRO at V99 and V06N64, with either
computer, and measure the landing's distance from the target.

**Acceptance Scenarios**:

1. **Given** the Apollo 12 descent with the simplified computer, **When** it is flown answering
   only PRO, **Then** it lands within 200 m of Surveyor III.
2. **Given** the same descent with Luminary099, **When** it is flown the same way, **Then** it
   lands within 200 m of Surveyor III.
3. **Given** the Apollo 12 descent, **When** it starts, **Then** the clock reads 110:10:38 GET
   (PDI − 10 min), and the state at PDI matches the mission report's: altitude, speed and
   flight-path angle at 110:20:38.
4. **Given** the Apollo 12 descent in P63, **When** the ground elapsed time reaches 110:22:27,
   **Then** CAPCOM announces the landing site update of +4,200 ft downrange, and the computer's
   landing site moves 4,200 ft downrange.

---

### User Story 2 - The navigation error matters (Priority: P2)

A player who wants to see why the update mattered can fly the Apollo 12 descent without the
update. The computer then lands about 1.3 km short of Surveyor III, as the ground had predicted.

**Why this priority**: it shows what the update fixed, and it proves that the error is really
modelled.

**Independent Test**: turn the update option off (`u`), fly the Apollo 12 descent and measure the
landing's shortfall.

**Acceptance Scenarios**:

1. **Given** the Apollo 12 descent without the update, **When** it is flown with no input,
   **Then** it lands between 1.0 and 1.6 km uprange of Surveyor III.

---

### User Story 3 - Mission choice, briefing and debrief (Priority: P3)

The mission select screen names the chosen mission, and the briefing describes the Apollo 12
descent: the Ocean of Storms, Surveyor III and the pinpoint landing. The status line and the
debrief name the mission. The debrief compares the flight with Apollo 12's sourced points and
gives the distance to Surveyor III. A saved Apollo 12 flight resumes and replays as Apollo 12, and
flights saved before this feature still load, as Apollo 11.

**Why this priority**: it is needed to use the feature, but it adds no new flight.

**Independent Test**: choose the mission on the select screen, fly, save, resume, then open the
debrief.

**Acceptance Scenarios**:

1. **Given** the mission select screen, **When** the player presses `m`, **Then** the mission
   switches between Apollo 11 and Apollo 12, and the subtitle and the descent briefing follow.
2. **Given** an Apollo 12 flight, **When** it is saved and resumed, **Then** it continues as
   Apollo 12, with the same state to the bit.
3. **Given** a flight saved by v0.1.0, which has no mission recorded, **When** it is loaded,
   **Then** it is an Apollo 11 flight.
4. **Given** a finished Apollo 12 flight, **When** the debrief opens, **Then** it is titled
   Apollo 12, charts the Apollo 12 reference points and shows the distance to Surveyor III.

### Edge Cases

- If the computer is no longer in P63 when the update is due (for example, P64 was selected by
  hand), the update is still applied, and the event log records when.
- If Luminary099 is halted in the debugger when the update is due, the update is applied when
  the flight resumes.
- If the player redesignates in P64, the redesignation moves the corrected site.
- The Apollo 11 descent is unchanged: same start, same landing and the same tests, to the bit.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The game MUST offer two missions for the powered descent, Apollo 11 and Apollo 12,
  chosen on the mission select screen with `m`. The other phases stay "coming soon" for both.
- **FR-002**: The Apollo 12 descent MUST start at PDI − 10 min. Its state at PDI (110:20:38 GET)
  MUST come from the Apollo 12 mission report (table 5-III): altitude, speed, flight-path angle
  and position relative to the target.
- **FR-003**: The Apollo 12 target MUST be Surveyor III, as flown. The descent MUST be flown on
  the same simulated surface model as Apollo 11, centred on the target.
- **FR-004**: The masses at the start MUST come from the mission report (table A-I and section
  8.13): the LM after DOI, its descent, ascent and RCS propellant.
- **FR-005**: Both computers MUST be given a state 4,200 ft off downrange, as Apollo 12's was.
- **FR-006**: At 110:22:27 GET, the ground MUST uplink a landing site update of +4,200 ft
  downrange to either computer, and CAPCOM MUST announce it. Apollo 12 flew Luminary116, whose
  Noun 69 let the crew key the update. Luminary099 has no Noun 69, so this adaptation MUST be
  stated in the briefing notes and the docs.
- **FR-006a**: The update MUST be a difficulty option, on by default. It is chosen on the mission
  select screen with `u`, shown for Apollo 12 only, and saved with the flight.
- **FR-007**: Luminary099 MUST be loaded with the Apollo 12 values: the state, the mass, the
  landing time and the clock.
- **FR-008**: A flight MUST record its mission when saved. A recording without a mission MUST load
  as Apollo 11.
- **FR-009**: The status line, the debrief title and the mission select subtitle MUST name the
  chosen mission. CAPCOM MUST use the mission's call sign: Eagle or Intrepid.
- **FR-010**: The debrief MUST chart the flight against the chosen mission's sourced reference
  points, and MUST show the distance to the target. For Apollo 12 that distance is labelled as
  the distance to Surveyor III.
- **FR-011**: Every Apollo 12 number MUST be registered in the sources document, with its table
  or page.
- **FR-012**: The Apollo 11 descent MUST stay bit-identical: its tests and its saved flights
  replay unchanged.

### Key Entities

- **Mission**: Apollo 11 or Apollo 12. It carries the name, the date, the LM's name and call sign,
  the landing site's name and the descent data.
- **Descent data**: the PDI time and state, the target, the masses, the planned landing time,
  the navigation error and its update (when and how much), and the debrief's reference points.
- **Landing site update**: a ground uplink at a set time that moves the computer's landing site
  downrange by a set distance.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: With PRO answers only, both computers land the Apollo 12 descent within 200 m of
  Surveyor III. Apollo 12 itself landed 163 m (535 ft) away.
- **SC-002**: Without the update, the landing falls 1.0–1.6 km short of Surveyor III.
- **SC-003**: The player switches the mission in one key press, and the briefing changes at once.
- **SC-004**: Apollo 11's descent tests and its replay of saved flights pass unchanged.
- **SC-005**: Every Apollo 12 figure in the simulation can be traced to a registered source.

## Assumptions

- Luminary099 flies both missions. The briefing and the docs say that Apollo 12 flew Luminary116.
- The surface stays procedural, as for Apollo 11: there is no Surveyor crater model and no
  Surveyor III spacecraft on the ground.
- The Moon keeps the simulation's landing-site sphere radius for both sites.
- The PDI latitude digit (6.76° S) is read from a degraded scan. Only the arc between the PDI
  point and the target is used, and it is checked against the burn time.
- The mission report has no mass at PDI. The DOI cutoff mass (33,719.3 lb) is used, as the RCS
  propellant used during the coast is not reported.
- The difficulty options (alarms, boulders, fuel margin) apply to both missions. The alarms
  option stays Apollo 11's computer load.
- Apollo 12's call-outs beyond the update (Go for landing, the fuel calls) use the words of the
  Apollo 12 transcript where the ALSJ gives them. Otherwise Apollo 11's wording is used with
  Intrepid's call sign, and the docs say so.
