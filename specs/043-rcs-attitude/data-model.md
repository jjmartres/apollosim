# Data Model: Reaction control system and attitude dynamics

## Jet

| Field | Type | Rule |
| --- | --- | --- |
| number | u8 | 1–16, unique |
| name | &'static str | system letter, quad digit, direction letter (e.g. `B4U`) |
| system | System | A or B, from the name |
| quad | u8 | 1–4; jets 1–4 quad 4, 5–8 quad 3, 9–12 quad 2, 13–16 quad 1 |
| direction | Direction | firing direction; thrust is opposite |
| channel, bit | u8, u8 | 5 or 6, bit 1–8, as research R1 |

## Rcs

| Field | Type | Rule |
| --- | --- | --- |
| firing | Jets | latched once per step from the computer's commands |
| layout | MassLayout | centre-of-gravity positions |

Derived: `quantities` = 100 × `rcs[i]` / `LOAD`, never below 0.

## Masses (changed)

| Field | Type | Rule |
| --- | --- | --- |
| rcs | [f64; 2] | A, B propellant, kg, clamped at 0 by the integrator |

## Derivative (changed)

| Field | Type | Rule |
| --- | --- | --- |
| torque | Vec3 | N·m, body axes, about the centre of gravity; used only by `RigidBody` |

## Inertia

Principal moments (P, Q, R) in kg·m² = `ONE_JET_TORQUE` / 1JACC(m), m clamped to
[`MASS_MIN`, `MASS_MAX`].
