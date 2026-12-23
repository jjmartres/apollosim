//! The cruise's world (APS-104): the spacecraft in the Earth-centred inertial frame under the
//! Earth, the Moon and the Sun, its IMU on a stable member turned by the REFSMMAT, and the coasts
//! the ground and the jumps propagate without the computer.

use std::time::Duration;

use apollosim_agc::{
    Agc,
    io::{Commands, Crew, ModeControl, OpticsMode, Sensors},
};

use crate::{
    atmosphere,
    csm::{self, Csm, Stage},
    dynamics::{Derivative, Model, rk4},
    earth::{self, NM},
    entry::els::{self, Chutes},
    ephemeris::{self, MOON_RADIUS, MU_MOON, MU_SUN},
    imu::Imu,
    math::{Quat, Vec3},
    optics::{self, Optics},
    saturn::Saturn,
    state::State,
    time::{STEP, SimClock},
};

use super::{
    launch::{self, Venting},
    reentry::{self, Reentry},
};

/// The phase's start, 2:34:00 GET, ten minutes before the S-IVB's second ignition.
pub const START: Duration = Duration::from_secs(2 * 3600 + 34 * 60);
/// The S-IVB's second ignition, 2:44:16.2 GET [SRC-08 table 7-II].
pub const TLI_IGNITION: Duration = Duration::from_millis((2 * 3600 + 44 * 60 + 16) * 1000 + 200);
/// The cutoff the Instrument Unit aims at, ft/s: fitted so that the coast reaches table 7-III's
/// pericynthion of 896.3 n.mi. (research R3). Table 7-II's cutoff is 35,567 ft/s and the PAD's
/// VI 35,575 [SRC-08, SRC-41].
pub const TLI_CUTOFF_SPEED: f64 = 35_570.64;
/// The cutoff time on Apollo 11, 2:50:03.2 GET [SRC-08 table 7-II].
pub const TLI_CUTOFF: Duration = Duration::from_millis((2 * 3600 + 50 * 60 + 3) * 1000 + 200);
/// The end of the phase: lunar orbit insertion's ignition, 75:49:50.4 GET [SRC-08 table 7-II].
pub const END: Duration = Duration::from_millis((75 * 3600 + 49 * 60 + 50) * 1000 + 400);

const FT: f64 = 0.3048;

/// When Apollo 11's crew read out the torquing angles of the P52 on Vega and Nunki, 24:16:22
/// GET [SRC-41].
pub const N93_READOUT: Duration = Duration::from_secs(24 * 3600 + 16 * 60 + 22);
/// Those torquing angles, X, Y and Z, degrees [SRC-41 GET 024:16:22].
pub const APOLLO_11_N93: [f64; 3] = [-0.493, -0.191, -0.024];

/// The stable member's drift, rad/s about its X, Y and Z axes: constant from the start, so that
/// by [`N93_READOUT`] the platform has turned by minus [`APOLLO_11_N93`] (a placeholder fitted to
/// the crew's torquing angles, research R4).
pub fn drift() -> Vec3 {
    let span = (N93_READOUT - START).as_secs_f64();
    let k = -std::f64::consts::PI / 180.0 / span;
    Vec3::new(
        APOLLO_11_N93[0] * k,
        APOLLO_11_N93[1] * k,
        APOLLO_11_N93[2] * k,
    )
}

/// The gravitational acceleration at `position` at `get` seconds: the Earth's, and the Moon's
/// and the Sun's as third bodies (their pull on the spacecraft less their pull on the Earth).
pub fn gravity(get: f64, position: Vec3) -> Vec3 {
    let third = |body: Vec3, mu: f64| {
        let d = body - position;
        let dn = d.norm();
        let bn = body.norm();
        d * (mu / (dn * dn * dn)) - body * (mu / (bn * bn * bn))
    };
    earth::gravity(position)
        + third(ephemeris::moon(get), MU_MOON)
        + third(ephemeris::sun(get), MU_SUN)
}

/// The spacecraft's forces and the bodies' gravity.
#[derive(Clone, Debug, PartialEq)]
pub struct Cruising {
    /// The spacecraft.
    pub csm: Csm,
    /// In the launch phase's parking orbit (APS-121): J2 and the S-IVB's venting.
    pub parking: Option<Venting>,
}

impl Cruising {
    /// The spacecraft under the bodies' gravity, outside the launch phase.
    pub fn new(csm: Csm) -> Self {
        Cruising { csm, parking: None }
    }
}

impl Model for Cruising {
    fn derivative(&self, met: Duration, state: &State) -> Derivative {
        let d = self.csm.derivative(met, state);
        let get = met.as_secs_f64();
        let venting = self.parking.map_or(Vec3::ZERO, |v| v.at(get));
        Derivative {
            acceleration: d.acceleration
                + gravity(get, state.position)
                + self.flattening(state.position)
                + venting,
            ..d
        }
    }

    fn advance(&mut self, dt: Duration, state: &State, commands: &Commands) {
        self.csm.advance(dt, state, commands);
    }
}

impl Cruising {
    /// J2 for the CSM alone and the CM (the entry, APS-105) and in the launch phase (APS-121);
    /// none in between, as the translunar cruise was built on a point-mass Earth.
    fn flattening(&self, position: Vec3) -> Vec3 {
        if matches!(self.csm.stage, Stage::Csm | Stage::Cm { .. }) || self.parking.is_some() {
            earth::j2(position)
        } else {
            Vec3::ZERO
        }
    }
}

/// Gravity alone, for coasts; with J2 for the entry's; with J2 and the venting in the launch
/// phase's parking orbit.
struct Coasting {
    j2: bool,
    venting: Option<Venting>,
}

impl Model for Coasting {
    fn derivative(&self, met: Duration, state: &State) -> Derivative {
        let flattening = if self.j2 {
            earth::j2(state.position)
        } else {
            Vec3::ZERO
        };
        let get = met.as_secs_f64();
        let venting = self.venting.map_or(Vec3::ZERO, |v| v.at(get));
        Derivative {
            acceleration: gravity(get, state.position) + flattening + venting,
            ..Derivative::default()
        }
    }
}

/// The S-IVB's ignition state from table 7-II [SRC-08]: 5.03°S 172.55°E, 105.8 n.mi.,
/// 25,562 ft/s space-fixed, a flight path of 0.02° and a heading of 57.78°.
pub fn ignition_state() -> (Vec3, Vec3) {
    earth::from_flight(
        -5.03,
        172.55,
        105.8 * NM,
        25_562.0 * FT,
        0.02,
        57.78,
        TLI_IGNITION.as_secs_f64(),
    )
}

/// The state at [`START`]: the ignition state coasted back on the Earth alone (the third
/// bodies change it by less than a metre in ten minutes), the S-IVB stack heads down along its
/// velocity.
pub fn start_state() -> State {
    let (r, v) = ignition_state();
    let span = (TLI_IGNITION - START).as_secs_f64();
    let n = 1000;
    let h = span / f64::from(n);
    // Backward in time: the velocity reversed, coasted forward, reversed again.
    let (mut r, mut v) = (r, -v);
    for _ in 0..n {
        (r, v) = kepler_rk4(r, v, h);
    }
    let v = -v;
    State {
        position: r,
        velocity: v,
        attitude: csm::pointing(v, -r),
        rates: Vec3::ZERO,
        masses: csm::sivb_masses(),
    }
}

/// One RK4 step of `h` seconds on the Earth alone.
fn kepler_rk4(r: Vec3, v: Vec3, h: f64) -> (Vec3, Vec3) {
    let a = earth::gravity;
    let (k1r, k1v) = (v, a(r));
    let (k2r, k2v) = (v + k1v * (h / 2.0), a(r + k1r * (h / 2.0)));
    let (k3r, k3v) = (v + k2v * (h / 2.0), a(r + k2r * (h / 2.0)));
    let (k4r, k4v) = (v + k3v * h, a(r + k3r * h));
    (
        r + (k1r + k2r * 2.0 + k3r * 2.0 + k4r) * (h / 6.0),
        v + (k1v + k2v * 2.0 + k3v * 2.0 + k4v) * (h / 6.0),
    )
}

/// The coasting step near the bodies: 1 s within 30,000 km of the Moon or 20,000 km of the
/// Earth's centre, 10 s within 100,000 km of the Moon, 60 s elsewhere.
fn coast_step(get: f64, position: Vec3) -> f64 {
    let moon = (ephemeris::moon(get) - position).norm();
    let earth = position.norm();
    if moon < 30_000e3 || earth < 20_000e3 {
        1.0
    } else if moon < 100_000e3 || earth < 60_000e3 {
        10.0
    } else {
        60.0
    }
}

/// `state` coasted from `from` to `to` (GET) under gravity alone, its attitude held.
pub fn coast(state: &State, from: Duration, to: Duration) -> State {
    coast_with(state, from, to, false, None)
}

/// `state` coasted in the launch phase's parking orbit (APS-121): with J2 and `venting`.
pub fn parking_coast(state: &State, from: Duration, to: Duration, venting: Venting) -> State {
    coast_with(state, from, to, true, Some(venting))
}

/// `state` coasted from `from` to `to`, with J2 if `j2` (the entry's coasts) and the venting.
fn coast_with(
    state: &State,
    from: Duration,
    to: Duration,
    j2: bool,
    venting: Option<Venting>,
) -> State {
    let mut s = *state;
    let mut t = from;
    while t < to {
        let h = Duration::from_secs_f64(coast_step(t.as_secs_f64(), s.position)).min(to - t);
        s = rk4(&Coasting { j2, venting }, t, &s, h);
        t += h;
    }
    State {
        attitude: state.attitude,
        rates: state.rates,
        ..s
    }
}

/// The closest approach to the Moon of a coast from `state` at `from`, looked for until `until`
/// (or the impact): its altitude above the Moon's mean radius (m) and its time.
pub fn pericynthion(state: &State, from: Duration, until: Duration) -> (f64, Duration) {
    let mut s = *state;
    let mut t = from;
    let distance = |s: &State, t: Duration| (ephemeris::moon(t.as_secs_f64()) - s.position).norm();
    let mut best = (distance(&s, t), t);
    while t < until {
        let h = Duration::from_secs_f64(coast_step(t.as_secs_f64(), s.position)).min(until - t);
        s = rk4(
            &Coasting {
                j2: false,
                venting: None,
            },
            t,
            &s,
            h,
        );
        t += h;
        let d = distance(&s, t);
        if d < best.0 {
            best = (d, t);
        } else if d > best.0 && best.0 < 100_000e3 && h.as_secs_f64() <= 1.0 {
            // Past the minimum, close in: it was within the last second.
            break;
        }
        if d < MOON_RADIUS || s.position.norm() < earth::RADIUS {
            break;
        }
    }
    (best.0 - MOON_RADIUS, best.1)
}

/// The world of the cruise.
#[derive(Clone, Debug)]
pub struct World {
    /// The clock, reading the ground elapsed time.
    pub met: SimClock,
    /// The spacecraft's state, Earth-centred inertial.
    pub state: State,
    /// The spacecraft's forces and the bodies' gravity.
    pub model: Cruising,
    /// The IMU's stable member in the inertial frame, as it is (drifted and torqued).
    pub platform: Quat,
    /// The stable member the computer believes in: the REFSMMAT's turn (APS-112).
    pub refsmmat: Quat,
    /// The stable member's drift, rad/s about its own axes (APS-112).
    pub drift: Vec3,
    /// The optics (APS-112).
    pub optics: Optics,
    /// MARK and MARK REJECT pressed, sent with the next step.
    buttons: (bool, bool),
    imu: Imu,
    /// What the computer reads.
    pub sensors: Sensors,
    /// What the computer last commanded.
    pub commands: Commands,
    /// The crew's controls.
    pub crew: Crew,
    /// The entry, in phase 09 (APS-105).
    pub reentry: Reentry,
    /// The Saturn V, in phase 01 (APS-121).
    pub saturn: Option<Box<Saturn>>,
}

impl World {
    /// The world at [`START`] in the parking orbit, the S-IVB stack ready, the stable member
    /// on `platform`.
    pub fn new(platform: Quat) -> Self {
        World {
            met: SimClock::at(START),
            state: start_state(),
            model: Cruising::new(Csm::sivb(TLI_IGNITION)),
            platform,
            refsmmat: platform,
            drift: Vec3::ZERO,
            optics: Optics {
                mode: OpticsMode::Cmc,
                ..Optics::default()
            },
            buttons: (false, false),
            imu: Imu::cm(),
            sensors: Sensors::default(),
            commands: Commands::default(),
            // SC CONT at CMC, CMC MODE at AUTO: the computer flies the attitude.
            crew: Crew {
                mode_control: ModeControl::Auto,
                ..Crew::default()
            },
            reentry: Reentry::default(),
            saturn: None,
        }
    }

    /// The world at the entry phase's start (APS-105): Columbia alone at 194:40:00 coasting to
    /// table 7-VII's entry interface, the stable member on `platform`, the optics stowed.
    pub fn entry(platform: Quat) -> Self {
        World {
            met: SimClock::at(reentry::START),
            state: reentry::start_state(),
            model: Cruising::new(Csm::alone()),
            optics: Optics::default(),
            ..Self::new(platform)
        }
    }

    /// The world at the start of lunar orbit insertion (APS-122): Columbia and Eagle docked at
    /// 075:35:00 on the approach to the Moon, the stable member on the LOI REFSMMAT, no drift.
    pub fn lunar_orbit() -> Self {
        let platform = super::lunar::platform();
        World {
            met: SimClock::at(super::lunar::START),
            state: super::lunar::start_state(),
            model: Cruising::new(Csm::docked()),
            ..Self::new(platform)
        }
    }

    /// The world at the launch (APS-121): the Saturn V on pad 39A at GET 0, the stable member
    /// on P11's launch orientation (`platform`, the REFSMMAT without the misalignment
    /// `misalignment`, rad about the stable member's axes), the lift-off discrete absent until
    /// 0.6 s, the parking orbit's J2 (the venting solved at the cutoff).
    pub fn launch(misalignment: Vec3) -> Self {
        let saturn = launch::saturn();
        let refsmmat = saturn.frame.platform();
        let mut world = World {
            met: SimClock::at(launch::START),
            state: saturn.pad_state(),
            model: Cruising {
                csm: Csm::sivb(TLI_IGNITION),
                parking: Some(Venting::default()),
            },
            saturn: Some(Box::new(saturn)),
            drift: drift(),
            ..Self::new(refsmmat)
        };
        world.refsmmat = refsmmat;
        world.turn_platform(misalignment);
        world.sensors.crew.on_pad = true;
        world
    }

    /// Whether the Saturn V is on the pad or boosting (APS-121).
    pub fn boosting(&self) -> bool {
        self.saturn.as_ref().is_some_and(|s| s.cutoff.is_none())
    }

    /// CM/SM separation: the service module goes, the command module flies alone.
    pub fn separate(&mut self) {
        if self.model.csm.stage != Stage::Csm {
            return;
        }
        self.model.csm = Csm {
            stage: Stage::Cm {
                chutes: Chutes::Stowed,
            },
            ..Csm::alone()
        };
        self.state.masses = csm::cm_masses();
        self.reentry.separated = Some(self.met.elapsed());
    }

    /// Whether the command module flies alone.
    pub fn separated(&self) -> bool {
        matches!(self.model.csm.stage, Stage::Cm { .. })
    }

    /// The parachutes, the CM's mass at the report's events, the sensed load, the entry
    /// record (APS-105), after a step ending at `now`.
    fn entry_step(&mut self, now: Duration) {
        let dt = STEP.as_secs_f64();
        if let Stage::Cm { chutes } = self.model.csm.stage {
            let t = now.as_secs_f64();
            let altitude = earth::altitude(self.state.position);
            let next = chutes.step(t, atmosphere::at(altitude).pressure);
            match (chutes, next) {
                (Chutes::Stowed, Chutes::Drogues { .. }) => {
                    self.reentry.drogues = Some(now + Duration::from_secs_f64(els::DROGUE_DELAY));
                    self.state.masses.dry = csm::CM_MASSES[1];
                }
                (Chutes::Drogues { .. }, Chutes::Mains { .. }) => {
                    self.reentry.mains = Some(now);
                    self.state.masses.dry = csm::CM_MASSES[2];
                }
                _ => {}
            }
            if let Chutes::Mains { deployed } = next
                && t - deployed >= els::MAIN_DISREEF[1]
            {
                self.state.masses.dry = csm::CM_MASSES[3];
            }
            if self.reentry.interface.is_none() && altitude < reentry::INTERFACE_ALTITUDE {
                self.state.masses.dry = csm::CM_MASSES[0];
            }
            self.model.csm.stage = Stage::Cm { chutes: next };
        }
        let sensed = self
            .model
            .csm
            .derivative(now, &self.state)
            .acceleration
            .norm();
        self.reentry.update(now, &self.state, sensed, dt);
    }

    /// Whether the command module is on the water.
    pub fn splashed(&self) -> bool {
        self.reentry.splash.is_some()
    }

    /// The ground elapsed time, s.
    pub fn get(&self) -> f64 {
        self.met.elapsed().as_secs_f64()
    }

    /// MARK (or MARK REJECT, `reject`), sent to the computer with the next step.
    pub fn press_mark(&mut self, reject: bool) {
        if reject {
            self.buttons.1 = true;
        } else {
            self.buttons.0 = true;
        }
    }

    /// The stable member turned by `angles` (rad, about its own axes).
    pub fn turn_platform(&mut self, angles: Vec3) {
        self.platform = (self.platform * optics::turn(angles)).normalized();
    }

    /// The stable member's misalignment from the REFSMMAT: the turn (rad, about its axes) that
    /// takes the REFSMMAT's stable member to the platform's.
    pub fn misalignment(&self) -> Vec3 {
        let q = self.refsmmat.conjugate() * self.platform;
        let q = if q.w < 0.0 {
            Quat::new(-q.w, -q.x, -q.y, -q.z)
        } else {
            q
        };
        let s = (q.x * q.x + q.y * q.y + q.z * q.z).sqrt();
        if s < 1e-15 {
            return Vec3::new(q.x, q.y, q.z) * 2.0;
        }
        let angle = 2.0 * apollosim_agc::trig::atan2(s, q.w);
        Vec3::new(q.x, q.y, q.z) * (angle / s)
    }

    /// `state` turned into the stable member's axes (position, velocity and attitude).
    pub fn on_platform(&self, state: &State) -> State {
        let inverse = self.platform.conjugate();
        State {
            position: inverse.rotate(state.position),
            velocity: inverse.rotate(state.velocity),
            attitude: inverse * state.attitude,
            ..*state
        }
    }

    /// J2 at `position` when the world flies the CSM alone or the CM, else nothing.
    fn flattening(&self, position: Vec3) -> Vec3 {
        self.model.flattening(position)
    }

    /// The computer's commands as the crew lets them through: in the CM at ATT HOLD the crew's
    /// RHC fires the roll jets instead of the computer (APS-105, research R9).
    fn crew_commands(&self) -> Commands {
        let mut commands = self.commands;
        if !self.separated() || self.crew.mode_control != ModeControl::AttitudeHold {
            return commands;
        }
        let mut jets = apollosim_agc::io::Jets::NONE;
        for n in 1..=16u8 {
            let on = commands.jets.0 & (1 << (n - 1)) != 0;
            if on && csm::cm_jet(n).is_some_and(|(axis, _)| axis != 0) {
                jets = jets.with(n);
            }
        }
        let roll = self.crew.rhc.roll.signum();
        let pair: [u8; 2] = if roll > 0 { [3, 11] } else { [4, 12] };
        if roll != 0 {
            jets = jets.with(pair[0]).with(pair[1]);
        }
        commands.jets = jets;
        commands
    }

    /// Advances one [`STEP`]: the S-IVB's ignition and cutoff, the spacecraft integrated, then
    /// the IMU read and the computer stepped.
    pub fn step<A: Agc + ?Sized>(&mut self, agc: &mut A) {
        let commands = self.crew_commands();
        self.model.advance(STEP, &self.state, &commands);
        let now = self.met.elapsed();
        if let Stage::Sivb { ignition, lit } = &mut self.model.csm.stage
            && !*lit
            && now >= *ignition
        {
            *lit = true;
        }
        let before = self.state;
        if self.boosting() {
            let saturn = self.saturn.as_mut().expect("boosting");
            let get = now.as_secs_f64();
            if saturn.step(&mut self.state, get, STEP.as_secs_f64(), &launch::gravity) {
                // The S-IVB cut off: the stack phase 02 starts with, venting so as to reach
                // phase 02's start.
                self.state.masses = csm::sivb_masses();
                self.model.parking = Some(launch::venting(&self.state, now + STEP));
            }
        } else if self.splashed() {
            // On the water: carried round by the Earth.
            let turn = optics::turn(Vec3::new(0.0, 0.0, earth::ROTATION * STEP.as_secs_f64()));
            self.state.position = turn.rotate(self.state.position);
            self.state.velocity = Vec3::new(0.0, 0.0, earth::ROTATION).cross(self.state.position);
            self.state.rates = Vec3::ZERO;
        } else {
            self.state = rk4(&self.model, now, &before, STEP);
        }
        if let Stage::Sivb {
            ignition,
            lit: true,
        } = self.model.csm.stage
        {
            self.guide(now, &before, ignition);
        }
        self.met.step();
        if matches!(self.model.csm.stage, Stage::Csm | Stage::Cm { .. }) && !self.splashed() {
            self.entry_step(self.met.elapsed());
        }
        let dt = STEP.as_secs_f64();
        let gyro = self.commands.gyro;
        self.turn_platform(self.drift * dt + Vec3::new(gyro[0], gyro[1], gyro[2]));
        self.optics.step(dt, self.commands.optics);
        let (mark, reject) = std::mem::take(&mut self.buttons);
        self.sensors.optics = self.optics.reading(mark, reject);
        self.sensors.crew = self.crew;
        // The lift-off discrete (APS-121): the umbilical still in until 0.6 s.
        self.sensors.crew.on_pad = self
            .saturn
            .as_ref()
            .is_some_and(|_| self.get() < crate::saturn::LIFTOFF - 1e-9);
        let g = (
            gravity(now.as_secs_f64(), before.position) + self.flattening(before.position),
            gravity(self.get(), self.state.position) + self.flattening(self.state.position),
        );
        let inverse = self.platform.conjugate();
        let reading = self.imu.measure(
            &self.on_platform(&before),
            &self.on_platform(&self.state),
            (inverse.rotate(g.0), inverse.rotate(g.1)),
            STEP,
        );
        self.sensors.imu = reading;
        self.commands = agc.step(STEP, &self.sensors);
    }

    /// The Instrument Unit over the step from `now`: cuts off within the step at its speed (the
    /// thrust for the part of the step before, a coast after), and holds the stack on the
    /// thrust line.
    fn guide(&mut self, now: Duration, before: &State, ignition: Duration) {
        let target = TLI_CUTOFF_SPEED * FT;
        let (v0, v1) = (before.velocity.norm(), self.state.velocity.norm());
        if v1 >= target || self.state.masses.descent <= 0.0 {
            let fraction = if v1 > v0 {
                ((target - v0) / (v1 - v0)).clamp(0.0, 1.0)
            } else {
                1.0
            };
            let burnt = STEP.mul_f64(fraction);
            let mut s = rk4(&self.model, now, before, burnt);
            self.cutoff_state(&mut s);
            self.state = rk4(
                &Coasting {
                    j2: false,
                    venting: None,
                },
                now + burnt,
                &s,
                STEP - burnt,
            );
            return;
        }
        let t = (now + STEP).saturating_sub(ignition).as_secs_f64();
        self.state.attitude =
            csm::pointing(csm::sivb_direction(&self.state, t), -self.state.position);
    }

    /// The S-IVB's cutoff: the stack becomes Columbia and Eagle docked (transposition, docking
    /// and extraction are not flown), its attitude held.
    fn cutoff_state(&mut self, state: &mut State) {
        self.model.csm = Csm::docked();
        state.masses = csm::docked_masses();
        state.rates = Vec3::ZERO;
    }

    /// Whether the S-IVB has cut off.
    pub fn docked(&self) -> bool {
        self.model.csm.stage == Stage::Docked
    }

    /// Whether an engine burns: the J-2 or the SPS.
    pub fn burning(&self) -> bool {
        if let Some(saturn) = &self.saturn
            && saturn.cutoff.is_none()
        {
            return saturn.burning(self.get());
        }
        match self.model.csm.stage {
            Stage::Sivb { lit, .. } => lit,
            Stage::Docked | Stage::Csm => self.model.csm.sps,
            Stage::Cm { .. } => false,
        }
    }

    /// The coast to `to` without the computer (a jump): the state propagated, the clock set.
    pub fn jump_to(&mut self, to: Duration) {
        let from = self.met.elapsed();
        if to <= from {
            return;
        }
        let j2 = self.flattening(self.state.position) != Vec3::ZERO;
        self.state = coast_with(&self.state, from, to, j2, self.model.parking);
        self.turn_platform(self.drift * (to - from).as_secs_f64());
        self.met = SimClock::at(to);
    }

    /// The distance from the Earth's centre and from the Moon's surface, m.
    pub fn distances(&self) -> (f64, f64) {
        let moon = ephemeris::moon(self.get());
        (
            self.state.position.norm(),
            (moon - self.state.position).norm() - MOON_RADIUS,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_start_state_coasts_to_table_7_ii_s_ignition_state() {
        let s = start_state();
        let (mut r, mut v) = (s.position, s.velocity);
        let span = (TLI_IGNITION - START).as_secs_f64();
        for _ in 0..1000 {
            (r, v) = kepler_rk4(r, v, span / 1000.0);
        }
        let (r0, v0) = ignition_state();
        assert!((r - r0).norm() < 1e-3, "{}", (r - r0).norm());
        assert!((v - v0).norm() < 1e-6);
        let (h, _, _) = earth::flight(s.position, s.velocity);
        assert!((h / NM - 105.8).abs() < 3.0, "{}", h / NM);
    }

    #[test]
    fn gravity_near_the_earth_is_the_earth_s() {
        let r = Vec3::new(7.0e6, 0.0, 0.0);
        let g = gravity(10_000.0, r);
        let e = earth::gravity(r);
        assert!((g - e).norm() < 1e-5 * e.norm(), "{}", (g - e).norm());
    }

    #[test]
    fn a_coast_matches_the_world_s_own_steps() {
        let mut state = start_state();
        state.position = state.position * 1.0;
        let from = START;
        let to = START + Duration::from_secs(60);
        let jumped = coast(&state, from, to);
        let mut stepped = state;
        let mut t = from;
        while t < to {
            stepped = rk4(
                &Coasting {
                    j2: false,
                    venting: None,
                },
                t,
                &stepped,
                STEP,
            );
            t += STEP;
        }
        assert!((jumped.position - stepped.position).norm() < 1e-3);
    }

    #[test]
    fn the_instrument_unit_cuts_off_where_table_7_ii_has_it() {
        let mut world = World::new(Quat::IDENTITY);
        let mut agc = apollosim_agc::mock::MockAgc::default();
        world.jump_to(TLI_IGNITION - Duration::from_secs(1));
        while !world.docked() {
            world.step(&mut agc);
        }
        // Table 7-II: 2:50:03.2, 9.52°N 165.61°W, 173.3 n.mi., 35,567 ft/s, 6.91°.
        let (h, gamma, v) = earth::flight(world.state.position, world.state.velocity);
        let (lat, lon) = earth::geographic(world.state.position, world.get());
        let t = world.get() - TLI_CUTOFF.as_secs_f64();
        assert!(t.abs() < 3.0, "{t}");
        assert!((h / NM - 173.3).abs() < 1.0, "{}", h / NM);
        assert!(
            (gamma.to_degrees() - 6.91).abs() < 0.5,
            "{}",
            gamma.to_degrees()
        );
        assert!((v / FT - 35_567.0).abs() < 30.0, "{}", v / FT);
        assert!(
            (lat - 9.52).abs() < 0.2 && (lon + 165.61).abs() < 0.2,
            "{lat} {lon}"
        );
        assert!((world.state.masses.total() - csm::DOCKED_MASS).abs() < 1e-6);
        assert!(!world.burning());
    }

    #[test]
    fn the_drift_turns_the_platform_by_apollo_11_s_torquing_angles_by_24_16_22() {
        let mut world = World::new(Quat::IDENTITY);
        world.drift = drift();
        world.jump_to(N93_READOUT);
        let m = world.misalignment();
        for (k, a) in [m.x, m.y, m.z].into_iter().enumerate() {
            assert!((a.to_degrees() + APOLLO_11_N93[k]).abs() < 1e-6, "{k} {a}");
        }
        // Torquing by the angles aligns it again.
        let n93 = APOLLO_11_N93.map(f64::to_radians);
        world.turn_platform(Vec3::new(n93[0], n93[1], n93[2]));
        assert!(world.misalignment().norm() < 1e-6);
    }

    #[test]
    fn the_gyro_command_and_the_drift_turn_the_platform_each_step() {
        let mut world = World::new(Quat::IDENTITY);
        let mut agc = apollosim_agc::mock::MockAgc::default();
        world.drift = Vec3::new(0.0, 0.0, 1e-3);
        world.commands.gyro = [1e-4, 0.0, 0.0];
        world.step(&mut agc);
        let m = world.misalignment();
        assert!(
            (m.x - 1e-4).abs() < 1e-12 && (m.z - 2e-5).abs() < 1e-12,
            "{m:?}"
        );
    }

    #[test]
    fn the_optics_follow_the_computer_and_send_the_marks() {
        let mut world = World::new(Quat::IDENTITY);
        let mut agc = apollosim_agc::mock::MockAgc::default();
        world.commands.optics = [0.001, 0.002];
        world.press_mark(false);
        world.press_mark(true);
        world.step(&mut agc);
        assert_eq!((world.optics.shaft, world.optics.trunnion), (0.001, 0.002));
        let o = world.sensors.optics;
        assert!(o.mark && o.reject && o.shaft == 0.001);
        world.step(&mut agc);
        assert!(!world.sensors.optics.mark && !world.sensors.optics.reject);
    }

    #[test]
    fn the_world_steps_and_jumps() {
        let mut world = World::new(Quat::IDENTITY);
        let mut agc = apollosim_agc::mock::MockAgc::default();
        world.step(&mut agc);
        assert_eq!(world.met.elapsed(), START + STEP);
        assert!(!world.burning() && !world.docked());
        world.jump_to(TLI_IGNITION - Duration::from_secs(1));
        assert_eq!(world.met.elapsed(), TLI_IGNITION - Duration::from_secs(1));
        for _ in 0..100 {
            world.step(&mut agc);
        }
        assert!(world.burning());
        let (earth, moon) = world.distances();
        assert!(earth < 7.0e6 && moon > 3.0e8);
    }
    /// An entry flown without a computer, the lift held at `bank` (degrees) from the
    /// interface: (peak g, splash time and place, drogues, mains).
    fn open_loop(bank: f64) -> Reentry {
        let mut world = World::entry(Quat::IDENTITY);
        let mut agc = apollosim_agc::mock::MockAgc::default();
        world.step(&mut agc);
        world.separate();
        world.jump_to(reentry::ENTRY_INTERFACE - Duration::from_secs(60));
        let wind = csm::relative_wind(&world.state);
        let u = wind * (1.0 / wind.norm());
        let up = csm::lift_up(world.state.position, u);
        let b = bank.to_radians();
        let lift = up * apollosim_agc::trig::cos(b) + u.cross(up) * apollosim_agc::trig::sin(b);
        world.state.attitude = csm::trimmed(u, lift, crate::entry::aero::TRIM_ALPHA);
        while !world.splashed() && world.met.elapsed() < reentry::END {
            // Hold the bank as a perfect roll autopilot would.
            if world.reentry.interface.is_some()
                && world.model.csm.stage
                    == (Stage::Cm {
                        chutes: Chutes::Stowed,
                    })
            {
                let wind = csm::relative_wind(&world.state);
                let u = wind * (1.0 / wind.norm());
                let up = csm::lift_up(world.state.position, u);
                let lift =
                    up * apollosim_agc::trig::cos(b) + u.cross(up) * apollosim_agc::trig::sin(b);
                let x = world.state.attitude.rotate(Vec3::new(1.0, 0.0, 0.0));
                let alpha = 180.0 - (-x).dot(u).clamp(-1.0, 1.0).acos().to_degrees();
                world.state.attitude = csm::trimmed(u, lift, alpha);
            }
            world.step(&mut agc);
            if world.reentry.interface.is_some()
                && earth::altitude(world.state.position) > reentry::INTERFACE_ALTITUDE
            {
                break; // skipped out
            }
        }
        world.reentry
    }

    #[test]
    fn an_entry_without_a_computer_comes_down_on_its_parachutes() {
        // Lift held level: no lift up or down, a steep entry still caught by the air.
        {
            let e = open_loop(90.0);
            let splash = e.splash.expect("splashdown");
            let drogues = e.drogues.expect("drogues");
            let mains = e.mains.expect("mains");
            // Table 7-VII's entry interface to the tenth of a second; 0.05 g 28 s later as
            // the Entry PAD has it (EI to 0.05 g 00:28) [SRC-43], the blackout from 17 s.
            assert_eq!(e.interface, Some(reentry::ENTRY_INTERFACE));
            let ei = reentry::ENTRY_INTERFACE.as_secs_f64();
            let ems = e.ems.started.expect("ems").as_secs_f64() - ei;
            assert!((ems - 28.0).abs() < 2.0, "{ems}");
            let black = e.blackout_span.0.expect("blackout").as_secs_f64() - ei;
            assert!((black - 17.0).abs() < 3.0, "{black}");
            assert!(drogues < mains && mains < splash.at);
            // Under the mains from 11,000 ft at 32 to 37 ft/s: five to seven minutes (Apollo 11: 5:13 to 5:39).
            let under = (splash.at - mains).as_secs_f64();
            assert!((280.0..420.0).contains(&under), "{under}");
            assert!(e.peak_g > 3.0 && e.peak_g < 20.0, "{}", e.peak_g);
        }
        // Lift up all the way: the first pulse at Apollo 11's (6.5 g, then 6.0 g), then the CM
        // skips out, as the guidance must keep it from doing.
        let e = open_loop(0.0);
        assert!(e.splash.is_none());
        assert!((e.peak_g - 6.5).abs() < 0.6, "{}", e.peak_g);
    }
}
