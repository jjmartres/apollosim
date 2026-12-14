# Feature Specification: Half-block rendering engine

**Feature Branch**: `aps-51-half-block-engine`

**Created**: 2026-12-14

**Status**: Draft

**Input**: Roadmap APS-51 (epic APS-50): "As a developer, I want a pixel canvas over half-block
cells with supersampling, so that every view can render smooth images."

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Draw an image into a pixel canvas (Priority: P1)

A view that draws (the terrain, the window frame, the reticle) writes colours into a pixel canvas
sized from its screen area, then puts it on screen. Each screen cell shows two square pixels, one
above the other, in true colour. Each displayed pixel is the average of four samples (2×2), so
edges and fine detail look smooth. Text written over the image keeps the image's colour behind
each character.

**Why this priority**: the window view of the epic is built on it.

**Independent Test**: fill a canvas with known samples, draw it, and read back the cells.

**Acceptance Scenarios**:

1. **Given** a canvas for an area of W×H cells, **Then** it holds 2W×4H samples, and it shows W×2H
   pixels.
2. **Given** four samples of a 2×2 block, **When** the canvas is drawn, **Then** the pixel is their
   average, rounded to the nearest value.
3. **Given** a drawn canvas, **When** text is written over it, **Then** each character keeps the
   pixel colour behind it.
4. **Given** a canvas partly outside the screen, **When** it is drawn, **Then** only the visible
   cells change.
5. **Given** a canvas, **When** it is resized to the same or a smaller area, **Then** no new memory
   is taken.

---

### User Story 2 - Know the frame budget is met (Priority: P1)

A developer runs the benchmark and sees the time to render the 100×36-cell window, both with a
pixel function (the existing painter) and with the canvas (fill and draw), in release builds.

**Why this priority**: the acceptance criterion of the story; the window renders every frame.

**Independent Test**: run the benchmark.

**Acceptance Scenarios**:

1. **Given** a release build, **When** the benchmark renders the 100×36 window with a representative
   procedural image, **Then** each path takes less than 8 ms per frame.

### Edge Cases

- An empty area (zero width or height) gives an empty canvas and draws nothing.
- Samples written outside the canvas are ignored.
- Non-RGB colours cannot be averaged: the canvas stores RGB only.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The canvas MUST be sized from a cell area: two samples across and four down per cell.
- **FR-002**: Samples MUST be settable one by one (out-of-range ignored), and the whole canvas
  fillable from a function of the sample position in displayed-pixel units.
- **FR-003**: Drawing MUST average each 2×2 sample block into one pixel, rounded to nearest, and put
  two pixels per cell (upper and lower), clipped to the screen.
- **FR-004**: Text over a drawn canvas MUST keep the pixel colour behind each character (the existing
  overlay helper).
- **FR-005**: Resizing to an area no larger than the largest so far MUST NOT take new memory.
- **FR-006**: A benchmark MUST measure the 100×36 window with the function painter and with the
  canvas; both MUST stay below 8 ms per frame in release builds; the measured times MUST be
  recorded in the documentation.
- **FR-007**: The existing painter, its snapshots and the screenshots MUST stay unchanged.

### Key Entities

- **Canvas**: its cell size, its samples (RGB), drawn as half-block pixels.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: The canvas tests pass: sizes, rounded 2×2 averaging, two pixels per cell, clipping,
  overlay colour, no reallocation on resize to a smaller or equal area.
- **SC-002**: Both render paths of the 100×36 window measure below 8 ms per frame in release builds.
- **SC-003**: Snapshots and screenshots are unchanged; the dependency policy check passes with the
  benchmark tool added.

## Assumptions

- The existing function painter (APS-12) already meets two pixels per cell, true colour, 2×2
  supersampling and the overlay; it is kept as it is (its truncating average included) so its
  snapshots stay valid.
- The representative image is procedural and costs about as much per sample as a simple shaded
  terrain; the real terrain (APS-52) is measured with its own story.
- The benchmark is run by developers, not as a timed CI gate (CI machines vary).
