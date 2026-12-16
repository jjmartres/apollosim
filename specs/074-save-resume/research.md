# Research: Save and resume

## R1. What a snapshot is
- **Decision**: the recording (options, seed, inputs by step, steps flown); loading flies it again.
- **Rationale**: the simulation and the simplified computer are deterministic and the replay is
  bit-exact (APS-73), so the recording determines the full state; it cannot miss a field when
  structures grow, and stays small (a few hundred lines).
- **Alternatives**: serializing every structure of the simulation and computer (dozens of types,
  a new dependency, and every future field a risk of an inexact restore).

## R2. Format
- **Decision**: plain text lines, `apollosim-flight 1` first; unknown versions are refused.

## R3. Cost
- Resuming re-flies at most about 70,000 steps; measured in release (see quickstart).
