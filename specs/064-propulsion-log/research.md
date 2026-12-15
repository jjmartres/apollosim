# Research: Propulsion, caution & warning and event log

## Gauges

- **Decision**: FUEL and OXIDIZER show `Propellant::gauges()` of the selected set (tanks 1: fuel 1,
  oxidizer 1; set 2: fuel 2, oxidizer 2); `QuantityMonitor { Off, Des1, Des2 }`, OFF blanks.
- **Rationale**: SRC-10 §2.3.3.2.1: PQGS from 95% full; PRPLNT QTY MON selects tank set No. 1 or 2;
  OFF blanks the digital readouts.

## DES QTY

- **Decision**: the light follows the DPS low-level latch (`Dps::low_level`, 5.6%); no master alarm.
- **Rationale**: SRC-10 §2.3.3.2.1: "down to 9.4 inches (equivalent to 5.6% ...)"; MASTER ALARM and
  tone not activated; telemetry GQ4455X "116 seconds burn time at 25% thrust".

## Thrust

- **Decision**: CMD = the commanded thrust fraction, ENG = the engine's thrust over rated, both ×100.
- **Rationale**: SRC-10: dual-scale CMD THRUST / ENG THRUST indicator; ENG from chamber pressure,
  92.5% at FTP. The 10% bias of TTCA sharing is out of scope (no manual throttle yet).

## RCS

- **Decision**: `rcs::quantity(masses.rcs) -> [f64; 2]`, percent of `LOAD`, held in 0–100.
- **Rationale**: SRC-10 §2.4.3.3: QUANTITY indicator A and B scales, combined fuel and oxidizer
  percentage; telemetry 0–108.2% displayed 0–100%.

## Event log

- **Decision**: `Observation { program: Option<u8>, lights: [bool; 14], engine_on, des_qty, contact }`;
  `EventLog::observe(met, obs)` compares with the previous observation (initially all off, no
  program) and pushes one `Event { met: SimClock, kind }` per change; `VecDeque` bounded to 256.
  `Observation::new(&Display, engine_on, des_qty, contact)` reads PROG digits and `Light::ALL`.
- **Rationale**: deterministic, no allocation growth beyond the bound; the DSKY is what the crew
  sees, so program and alarms come from it.
- **Alternatives**: reading the computer's internal program/alarm words (not available through the
  `Agc` trait, and not what the crew sees).

## Log display

- **Decision**: `log_lines(&[Event]) -> Vec<LogLine { time, text, tone }>`, `LogLine::entry()` for
  `Timeline`; tones: PROG on and DES QTY Alarm, other DSKY caution lights on Warn, contact Good,
  program changes and engine Info, lights going off Normal.
