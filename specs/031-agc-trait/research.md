# Research: Agc trait and I/O contract

## R1 · Shape of the interface

- **Decision**: three methods: `key(&mut self, Input)`, `display(&self) -> &Display` and
  `step(&mut self, Duration, &Sensors) -> Commands`. The trait is object-safe: no generics and no
  `Self` return.
- **Rationale**:
  - The LGC sees keys as interrupts (KEYRUPT1 on channel 15). The display is relay state the
    front-end reads at any time. Sensors are counters and channels sampled during a step.
    Commands are the output channels at the end of the step.
  - Separate methods keep each concern testable.
  - Object safety lets a CLI option choose the computer at run time later (simplified or
    emulator).
- **Alternatives considered**:
  - A single `exchange(inputs) -> outputs` taking keys and sensors together. Rejected: a key
    pressed while the clock is paused would have to wait for a step, whereas the real DSKY
    interrupts at once.
  - A channel-level interface (`read_channel`, `write_channel`, counters). Rejected for now: the
    simplified computer would have to bit-pack and unpack everything. The emulator can map the
    typed interface onto channels itself (ADR).

## R2 · Units versus counts

- **Decision**:
  - Physical units: gimbal angles in radians, radar altitude in m and velocity in m/s.
  - Hardware counts where the hardware delivered pulses or bits:
    - PIPA counts per axis since the previous step;
    - click counters for ROD and hand controller;
    - keycodes.
- **Rationale**:
  - The CDUs and the radar readings arrive in the LGC as scaled counters, but the scale (CDU
    2⁻¹⁵ revolution, radar ranges) is an internal LGC detail. Using units keeps the simplified
    computer simple.
  - The PIPAs, by contrast, are incremental pulse counts, and losing that would lose quantisation
    (one LM pulse = 1 cm/s, SERVICER: "ABDELV = CM/SEC*2(-14)"). The acceptance criteria also ask
    for accelerometer counts.
- **Alternatives considered**: all raw counters. Rejected, see R1.

## R3 · Commands that cannot contradict themselves

- **Decision**:
  - `Engine { NoCommand, On, Off }`, for channel 11 bits 13/14;
  - `Trim { Minus, Hold, Plus }` per axis, for channel 12 bits 9–12;
  - `Jets(u16)`, where bit n−1 is jet n.
- **Rationale**: the hardware has two bits per pair, and setting both is meaningless. Enums make it
  unrepresentable (spec edge case).
- **Jet bits**: the real LGC split the jets between channel 5 (PYJETS) and channel 6 (ROLLJETS),
  with a quad-specific bit order. Numbering jets 1–16 is enough for the dynamics. The emulator maps
  the channel bits (ADR).

## R4 · Throttle

- **Decision**: `thrust: f64`, the commanded thrust as a fraction of rated descent-engine thrust,
  0.0 to 1.0.
- **Rationale**: the LGC sent thrust increments (channel 14 bit 4 "thrust drive activity" with the
  THRUST counter). The throttle position is their integral. The simplified computer naturally
  computes the commanded fraction, and the emulator can integrate the pulses. Rated thrust and the
  throttleable range belong to the dynamics (APS-42), not to this contract.

## R5 · Mock and the running application

- **Decision**: `MockAgc` with public fields:
  - `display` and `commands`, set by the test;
  - `keys: Vec<Input>` and `steps: Vec<Step>` (dt and sensors), appended to.

  Logging can be turned off (`log: bool`). The constructor `p00()` shows PROG 00 with logging off,
  for `main`.
- **Rationale**:
  - Public fields make the double trivial to use from any crate's tests.
  - Logging off avoids an unbounded log in a long-running application (50 entries per second).
- **App**: `run` takes `&mut dyn Agc` and replaces the APS-23 keypad closure. The app keeps its
  `dsky: Display` copy, refreshed from `agc.display()` before each draw, so the drawing code and
  its tests stay unchanged. Cloning a `Display` (a few dozen bytes) per frame is negligible.

## R6 · ADRs

- **Decision**: `docs/adr/NNNN-title.md` in the Nygard format (Status, Context, Decision,
  Consequences), with `docs/adr/README.md` as the index.
- **Rationale**: this is the format the roadmap names, and it is the most common one.
