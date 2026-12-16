# Feature Specification: One-page website with descent replay

**Feature Branch**: `aps-107-one-page-site`

**Created**: 2026-12-10

**Status**: Draft

**Input**: Roadmap story APS-107 (epic APS-1, follow-up of APS-9). The maintainer finds the
documentation-book site too heavy: "a simple HTML page with dark/light, a fluid experience, more
based on the simulation itself". Decisions taken with the maintainer: one page, documentation
reached through links to the repository; centrepiece = an animated replay of the Apollo 11
powered descent.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Watch the descent (Priority: P1)

A visitor opens the site and immediately sees a simulated terminal replaying the last minutes
of the Apollo 11 powered descent: the mission clock runs in ground elapsed time (GET), the DSKY
shows the program and the registers, altitude, descent rate and fuel fall, the 1202 and 1201
alarms light up at the moments they did, the program goes from P63 to P64 then P66, and the
mission log scrolls with the real crew and CAPCOM callouts until the contact light and "The
Eagle has landed". The visitor can pause, restart and change the speed.

**Why this priority**: it shows what the project is about in seconds; it is the reason for the
redesign.

**Independent Test**: open the page, watch the replay to touchdown at the highest speed, compare
each log line and time with the Apollo Lunar Surface Journal.

**Acceptance Scenarios**:

1. **Given** the page loads, **When** the replay is visible, **Then** it starts by itself (unless
   the visitor asks for reduced motion) and is labelled as a mock-up of the target interface.
2. **Given** the replay runs, **When** GET reaches an event of the timeline, **Then** the log,
   DSKY, alarm lamp and gauges show it at that GET, with the historical wording.
3. **Given** the controls, **When** the visitor pauses, restarts or picks a speed (1×, 4×, 16×),
   **Then** the replay obeys immediately; at touchdown it stops on the final state.
4. **Given** the visitor's system asks for reduced motion, **When** the page loads, **Then** the
   replay does not start by itself and no decorative animation runs.

---

### User Story 2 - Light or dark, smoothly (Priority: P1)

The page follows the system's light/dark preference (Catppuccin Latte / Mocha); a toggle
switches it, the choice is remembered, and the screenshots and replay follow the theme.

**Independent Test**: toggle, reload: the choice persists; screenshots change flavor.

**Acceptance Scenarios**:

1. **Given** a first visit, **When** the system prefers dark, **Then** the page is Mocha;
   otherwise Latte, with no flash of the wrong theme.
2. **Given** the toggle, **When** pressed, **Then** the whole page, screenshots included,
   switches with a short transition, and the choice survives a reload.

---

### User Story 3 - Install and learn more (Priority: P2)

Below the replay, short sections: what apollosim is, screenshots, install (per platform,
checksum, terminal requirements), the controls that work today, and links to the roadmap,
changelog, historical sources and contribution guide on GitHub.

**Independent Test**: from the top of the page, reach the install commands in one click; every
link resolves.

**Acceptance Scenarios**:

1. **Given** the page, **When** read without JavaScript, **Then** every section is readable and
   the replay is replaced by a still screenshot.

---

### User Story 4 - The page stays correct (Priority: P2)

The Site check still builds the page and checks its internal links on every pull request; Pages
deploys on main and release tags.

**Acceptance Scenarios**:

1. **Given** a pull request breaking an anchor or an image path, **When** CI runs, **Then** Site
   fails.

### Edge Cases

- Narrow screens (phones): the simulated terminal scales down and stays legible or scrolls
  horizontally; sections stack.
- Background tab: the replay must not jump or speed up when the tab regains focus.
- Restart during an alarm: all lamps and gauges return to the initial state.
- Unavailable storage (private mode): the toggle still works for the visit.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The site MUST be a single page, written by hand, with no generator.
- **FR-002**: The replay MUST cover from powered descent initiation (GET 102:33:05) to engine stop
  after contact (102:45:44) and "The Eagle has landed" (102:45:58); every event time and quote
  MUST come from the ALSJ [SRC-06] or the mission report [SRC-08], cited on the page.
- **FR-003**: Values between callouts (altitude, rate, fuel) MAY be interpolated between the
  values called out; the page MUST say so.
- **FR-004**: The replay MUST be labelled as a mock-up of the target interface, not the
  simulator running.
- **FR-005**: Controls: play/pause, restart, speed 1×/4×/16×; keyboard accessible.
- **FR-006**: Theme: system default, toggle, remembered; screenshots follow the theme.
- **FR-007**: Reduced motion honoured; page usable without JavaScript.
- **FR-008**: No third-party scripts, fonts, trackers or analytics.
- **FR-009**: Sections: about, screenshots, controls today, links (roadmap, changelog,
  sources, contributing, releases).
- **FR-009a**: Under the title, one download button for the visitor's detected system (latest
  release archive) and an "Other platforms" link to the release page; the header shows the
  latest release and a GitHub icon. No separate install section (review: "as simple and
  intuitive as possible"); checksum and source-build details stay in the README and the release
  notes. Without JavaScript or on a phone the button leads to the release page.
- **FR-009b**: Typography in keeping with the subject: Jost (Futura-like, the typeface of the
  Apollo 11 lunar plaque) and JetBrains Mono for the terminal, both OFL and served with the page.
- **FR-010**: The documentation-book site and its generated pages are removed; the Site check and
  Pages deployment keep working on the new page.
- **FR-011**: CONTRIBUTING, README, CHANGELOG and the roadmap (APS-107 entry) are updated; APS-9
  T018 is ticked.

### Key Entities

- **Timeline event**: GET, speaker, quote, source, effects (program, verb/noun, alarm, lamp,
  altitude, rate, fuel).
- **Theme**: light (Latte) / dark (Mocha), source (system or visitor choice).

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: The replay is visible without scrolling on a 1366×768 screen.
- **SC-002**: 100% of replay quotes and times match the cited sources.
- **SC-003**: The page weighs under 1.5 MB including images, and is interactive in under
  2 seconds on a typical connection.
- **SC-004**: 0 broken internal links; 0 third-party requests.
- **SC-005**: The full replay lasts about 12.5 minutes at 1× (real time) and under 1 minute at 16×.

## Assumptions

- Published screenshots remain the mock-ups from `assets/screenshots/`; the replay is a web
  rendition in the same style, not the Rust TUI.
- English only. Same URL as today.
- The replay starts a few seconds before ignition to show the setup, not the full 102:33 hours.
