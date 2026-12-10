# Feature Specification: Historical source inventory

**Feature Branch**: `aps-7-source-inventory`

**Created**: 2026-12-10

**Status**: Draft

**Input**: Roadmap spike APS-7: "collect and reference the primary sources used to calibrate the
simulator." Acceptance criteria: `docs/sources.md` lists, with links and licences, the
Luminary099 / Comanche055 source, the Apollo 11 Lunar Surface Journal timeline, the LM Apollo
Operations Handbook (DPS, RCS, landing radar), the DSKY verb/noun tables and the LPD procedure;
each source records which epics depend on it.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Find the authoritative source for a behaviour (Priority: P1)

A contributor specifying a story (e.g. the P64 landing phase or the descent engine throttle) opens
one document, finds the primary source that covers it, follows a working link to it, and knows
whether its content may be quoted or reproduced.

**Why this priority**: constitution principle I requires every modelled behaviour to be traceable
to a primary source; without an inventory each contributor searches alone and may cite weak sources.

**Independent Test**: pick five behaviours from the roadmap (throttle range, PROG alarm 1202, V16N68,
LPD use in P64, landing radar acquisition); for each, the inventory names a source and a working link.

**Acceptance Scenarios**:

1. **Given** the inventory, **When** a contributor looks up any of the required source families
   (flight software, mission timeline, LM handbook, DSKY verbs/nouns, LPD procedure), **Then** at
   least one entry covers it with a link that answers successfully and a rights statement.
2. **Given** an entry, **When** it is read, **Then** it states the rights status in plain words
   (public domain U.S. government work, site terms, or unknown) without overstating it.

---

### User Story 2 - Know which work depends on which source (Priority: P1)

The maintainer sees, for each source, the epics that rely on it, and for each epic, its sources,
to plan research before starting an epic.

**Why this priority**: required by the acceptance criteria; it turns the inventory into a planning
tool.

**Independent Test**: every epic from APS-10 to APS-100 appears in at least one source's dependency
list, and the dependency matrix is consistent with the per-source lists.

**Acceptance Scenarios**:

1. **Given** any epic APS-10…APS-100, **When** it is looked up in the matrix, **Then** its sources
   are listed, or the gap is stated.

---

### User Story 3 - Cite sources the same way everywhere (Priority: P2)

Spec authors and code reviewers use one short, stable identifier per source (e.g. `SRC-03`), plus a
location inside it (page, section, file/line, mission time), in specs and code comments.

**Why this priority**: makes citations checkable and greppable; the inventory alone is enough to
start.

**Independent Test**: the convention is documented with examples for a spec and a code comment, and
CONTRIBUTING points to it.

**Acceptance Scenarios**:

1. **Given** the convention, **When** a contributor cites a value, **Then** the citation names the
   source identifier and a location precise enough to find the value again.

### Edge Cases

- A source moves or disappears: entries record the access date and, when available, an archived
  copy, so a citation stays verifiable.
- Rights are unclear (scans hosted by third parties): the entry says "unknown" and the project
  links rather than copies.
- Several versions exist (e.g. LM handbook volumes, Luminary revisions): the entry names the exact
  version used for Apollo 11.
- A needed source is missing: it is listed as a gap with the epics it blocks, not silently omitted.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: `docs/sources.md` MUST list at least: the Luminary099 and Comanche055 source code, the
  Apollo 11 Lunar Surface Journal (timeline and transcripts of the landing), the LM Apollo
  Operations Handbook sections for the descent engine, RCS and landing radar, the DSKY verb and noun
  tables, and the LPD procedure.
- **FR-002**: Each entry MUST have a stable identifier, title, author/publisher, date or revision,
  link(s), rights status, what it is used for, and dependent epics.
- **FR-003**: Every link MUST be checked during the spike; the inventory records the check date.
- **FR-004**: The rights status MUST be one of: public domain (U.S. government work), open licence
  (named), site terms (linked), unknown — never asserted beyond what the source states.
- **FR-005**: A dependency matrix MUST map each epic APS-10…APS-100 to its sources and gaps.
- **FR-006**: A "gaps" section MUST list sources still needed, with the epics they block.
- **FR-007**: A citation convention (identifier + precise location) MUST be documented in the
  inventory and referenced from CONTRIBUTING and the PR template checklist for principle I.
- **FR-008**: The APS-6 task list MUST record that `v0.1.0-rc.1` was published and smoke-tested
  (T014).

### Key Entities

- **Source**: identifier, title, author/publisher, version/date, links, archive link, rights, usage,
  dependent epics, check date.
- **Gap**: description, why it matters, blocked epics.
- **Citation**: source identifier + location.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: 100% of the five required source families are covered by at least one entry.
- **SC-002**: 100% of links answer successfully at check time.
- **SC-003**: 100% of epics APS-10…APS-100 appear in the dependency matrix.
- **SC-004**: A contributor finds the source for a given roadmap behaviour in under 2 minutes.

## Assumptions

- Primary sources are preferred; secondary sources (books, articles) are listed only as context
  and marked as such.
- Documents produced by NASA or its contractors under contract are generally U.S. government works,
  but scans hosted by third parties may carry site terms; the inventory states what each host says.
- The project links to sources and quotes short excerpts with attribution; it does not redistribute
  scans.
- Link checking is done once in this spike; automated link checking is out of scope.
