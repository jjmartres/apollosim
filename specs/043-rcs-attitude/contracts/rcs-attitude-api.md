# Contract: RCS and attitude API (`apollosim-sim`)

## `state`

- `Masses { dry, descent, ascent, rcs: [f64; 2] }` — `rcs[0]` system A, `rcs[1]` system B, kg.
- `MassLayout { dry, descent, ascent, rcs }` (moved from `dps`), `Default`,
  `centre_of_gravity(&self, &Masses) -> Vec3` (zero for a massless vehicle).

## `dynamics`

- `Derivative { acceleration, angular_acceleration, torque, flow }`; `Add`.
- `impl<A: Model, B: Model> Model for (A, B)`: derivatives summed; `advance` forwarded to both, in
  order.

## `dps`

- `Dps::derivative` reports `torque` = `Dps::torque(state)`.
- `Dps::layout`/`set_layout` use `state::MassLayout`.

## `rcs`

- `System { A, B }`, `Direction { Up, Down, Forward, Aft, Left, Right }`.
- `Jet { number, name, system, quad, direction, channel, bit }`; `JETS: [Jet; 16]` in number order;
  `Jet::position() -> Vec3` (body, from the gimbal pivot), `Jet::thrust() -> Vec3` (body, N).
- Constants: `THRUST`, `PLUME_LOSS`, `LEVER_ARM`, `QUAD_HEIGHT`, `EXHAUST_VELOCITY`,
  `MIXTURE_RATIO`, `LOAD` (kg per system).
- `Rcs` (`Default`, `Clone`, `Debug`): `firing() -> Jets`, `layout()/set_layout()`,
  `loaded() -> [f64; 2]`, `quantities(&State) -> [f64; 2]` (percent of `LOAD`),
  `force(&State) -> Vec3` and `torque(&State) -> Vec3` (body axes).
- `impl Model for Rcs`: `advance` latches `commands.jets`; `derivative` gives the inertial
  acceleration, body torque about the centre of gravity, and the flow of each system. Jets of a dry
  system do nothing; nothing for a massless vehicle.

## `attitude`

- `MASS_MIN`, `MASS_MAX`, `ONE_JET_TORQUE`; `one_jet_acceleration(mass) -> Vec3` (1JACC P, Q, R);
  `inertia(mass) -> Vec3`.
- `RigidBody<M>`: `new`, `inner`, `inner_mut`, `Default`; `impl Model`: adds
  `I⁻¹(τ − ω × Iω)` to the inner angular acceleration; zero for a massless vehicle.

## `simulation`

- `pub type Lm = RigidBody<Gravity<(Dps, Rcs)>>`.
