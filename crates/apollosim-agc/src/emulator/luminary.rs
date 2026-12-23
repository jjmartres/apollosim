//! Luminary099 set up for the Apollo 11 powered descent (APS-87): the computer as the crew and
//! the ground left it before powered descent.
//!
//! - **Start**: a cold start, RSET (its alarm 1107 is not part of the flight), then V48: the DAP
//!   data load, no CSM docked (R1 21112, N47 and N48 as loaded).
//! - **Pad loads**: every erasable constant of LM-5's prelaunch load [SRC-26 table
//!   LM5/4.5.1-1], except the IMU compensation (PIPA biases and scale factors, gyro drifts): the
//!   simulated IMU is perfect.
//! - **Uplinks**: the LM state vector (position at 2^27 m, velocity at 2^5 m/cs, epoch at 2^28 cs,
//!   in the "just rectified" form: conic = rectified, no deviation), the landing alignment
//!   REFSMMAT, the mass, the landing time TLAND and the clock (TIME2/TIME1 read the ground
//!   elapsed time); the CSM's, on a 60-nautical-mile circular orbit overhead in the LM's plane
//!   (P63 needs one, its integration fails without; its accuracy plays no part in the descent).
//! - **Frames**: the computer's reference frame is the simulation's, and so is the stable member
//!   (the REFSMMAT is the identity): the simulation frame has the landing site on +X and
//!   downrange on +Z, as the landing REFSMMAT does [SRC-01 `THE_LUNAR_LANDING.agc`].
//!   For the rendezvous the reference frame is turned a quarter about X (the orbit's normal on
//!   −Z), the stable member staying on the simulation frame: see `ORBIT_REFSMMAT`.
//!
//! The simulated Moon does not rotate (APS-41) while Luminary's does. When P63 has run GUIDINIT,
//! the landing site LAND is put back on +X at the radius the computer found (the site's own,
//! |RLS|), and the lunar rotation vector WM is zeroed, whenever it is set, while a landing program
//! runs. The guidance then flies to the simulation's site with the surface at rest, as the world
//! is.
//!
//! **Ascent** (APS-102): the same start, the LM at rest on the site, the CSM overhead, the
//! ascent stage alone for the DAP (APSFLAG, as the crew's V48 before lift-off), its mass, and the
//! time of ignition TIG loaded. The LM's state vector is uplinked at rest with its epoch 29.9 s
//! before TIG: the time to which P12's ignition sequence integrates it before SERVICER starts, so
//! that the integration (free fall, SURFFLAG clear) has nothing to do and average-G starts at
//! rest on the site. P12's earlier integration to TIG, for its first displays, falls 29.9 s. WM
//! is zeroed while P12 runs, as in the landing programs.
//!
//! Addresses come from Luminary099's `ERASABLE_ASSIGNMENTS.agc` [SRC-01], checked against the
//! pad load table's.

use std::time::Duration;

use super::computer::Computer;
use crate::Agc;
use crate::dsky::{Display, Input, Key};
use crate::io::{Commands, Sensors};
use crate::reference::Reference;

/// LM-5's prelaunch erasable load: name, address, words [SRC-26]. The launch REFSMMAT is left out
/// (replaced by the landing alignment), and so is the IMU compensation.
const PAD_LOAD: &[(&str, u16, &[u16])] = &[
    ("FLAGWRD3", 0o0077, &[0o02000]),
    ("FLAGWRD8", 0o0104, &[0o00000]),
    ("FLAGWRD10", 0o0106, &[0o00000]),
    ("DUMPCNT", 0o0333, &[0o10000]),
    ("E3J22R2M", 0o1352, &[0o12160]),
    ("E32C31RM", 0o1353, &[0o03363]),
    ("RADSCALE", 0o1354, &[0o00000, 0o00000]),
    ("SKALSKAL", 0o1356, &[0o00000]),
    ("GCOMPSW", 0o1477, &[0o00000]),
    ("TETCSM", 0o1570, &[0o37777]),
    ("TETLEM", 0o1642, &[0o37777]),
    (
        "X789",
        0o1700,
        &[0o00000, 0o00000, 0o00000, 0o00000, 0o00000, 0o00000],
    ),
    ("RANGEVAR", 0o1770, &[0o01351, 0o24734]),
    ("RATEVAR", 0o1772, &[0o02354, 0o04750]),
    ("RVARMIN", 0o1774, &[0o00410]),
    ("VVARMIN", 0o1775, &[0o00165]),
    ("WRENDPOS", 0o2000, &[0o05750]),
    ("WRENDVEL", 0o2001, &[0o00763]),
    ("WSHAFT", 0o2002, &[0o17270]),
    ("WTRUN", 0o2003, &[0o17270]),
    ("RMAX", 0o2004, &[0o00023]),
    ("VMAX", 0o2005, &[0o00001]),
    ("WSURFPOS", 0o2006, &[0o37200]),
    ("WSURFVEL", 0o2007, &[0o00754]),
    ("SHAFTVAR", 0o2010, &[0o00103]),
    ("TRUNVAR", 0o2011, &[0o00103]),
    ("AGSK", 0o2020, &[0o03671, 0o21200]),
    ("TLAND", 0o2400, &[0o04247, 0o34030]),
    (
        "RBRFG",
        0o2402,
        &[0o00000, 0o01506, 0o00000, 0o00000, 0o77774, 0o72222],
    ),
    (
        "VBRFG",
        0o2410,
        &[0o77772, 0o72612, 0o00000, 0o00000, 0o77777, 0o76300],
    ),
    ("ABRFG", 0o2416, &[0o00004, 0o37445, 0o00000, 0o00000]),
    ("ABRFG+4", 0o2422, &[0o77667, 0o50111]),
    ("VBRFG*", 0o2424, &[0o77777, 0o74261]),
    ("ABRFG*", 0o2426, &[0o77113, 0o60670]),
    ("JBRFG*", 0o2430, &[0o77472, 0o72437]),
    ("GAINBRAK", 0o2432, &[0o37777, 0o37777]),
    ("TCGFBRAK", 0o2434, &[0o00567]),
    ("TCGIBRAK", 0o2435, &[0o25762]),
    (
        "RAPFG",
        0o2436,
        &[0o00000, 0o01036, 0o00000, 0o00000, 0o77777, 0o77574],
    ),
    (
        "VAPFG",
        0o2444,
        &[0o77777, 0o70152, 0o00000, 0o00000, 0o00000, 0o00306],
    ),
    (
        "AAPFG",
        0o2452,
        &[0o77775, 0o74720, 0o00000, 0o00000, 0o77773, 0o75055],
    ),
    ("VAPFG*", 0o2460, &[0o00000, 0o00676]),
    ("AAPFG*", 0o2462, &[0o77747, 0o56422]),
    ("JAPFG*", 0o2464, &[0o00022, 0o35646]),
    ("GAINAPPR", 0o2466, &[0o00000, 0o00000]),
    ("TCGFAPPR", 0o2470, &[0o00567]),
    ("TCGIAPPR", 0o2471, &[0o04704]),
    ("VIGN", 0o2472, &[0o00416, 0o16071]),
    ("RIGNX", 0o2474, &[0o77731, 0o44630]),
    ("RIGNZ", 0o2476, &[0o77125, 0o62404]),
    ("KIGNX/B4", 0o2500, &[0o76607, 0o61356]),
    ("KIGNY/B8", 0o2502, &[0o72634, 0o51602]),
    ("KIGNV/B4", 0o2504, &[0o72775, 0o57777]),
    ("LOWCRIT", 0o2506, &[0o04114]),
    ("HIGHCRIT", 0o2507, &[0o04454]),
    (
        "V2FG",
        0o2510,
        &[0o77777, 0o73242, 0o00000, 0o00000, 0o00000, 0o00000],
    ),
    ("TAUVERT", 0o2516, &[0o01750]),
    ("DELQFIX", 0o2520, &[0o00000, 0o01717]),
    ("LRALPHA", 0o2522, &[0o01027]),
    ("LRBETA1", 0o2523, &[0o04204]),
    ("LRALPHA2", 0o2524, &[0o01022]),
    ("LRBETA2", 0o2525, &[0o00004]),
    ("LRVMAX", 0o2526, &[0o01414]),
    ("LRVF", 0o2527, &[0o00116]),
    ("LRWVZ", 0o2530, &[0o11463]),
    ("LRWVY", 0o2531, &[0o11463]),
    ("LRWVX", 0o2532, &[0o11463]),
    ("LRWVFZ", 0o2533, &[0o06315]),
    ("LRWVFY", 0o2534, &[0o06315]),
    ("LRWVFX", 0o2535, &[0o06315]),
    ("LRWVFF", 0o2536, &[0o03146]),
    ("RODSCALE", 0o2537, &[0o14370]),
    ("TAUROD", 0o2540, &[0o11300, 0o00000]),
    ("LAG/TAU", 0o2542, &[0o15164, 0o01420]),
    ("MINFORCE", 0o2544, &[0o00001, 0o27631]),
    ("MAXFORCE", 0o2546, &[0o00013, 0o06551]),
    (
        "ABTCOF",
        0o2550,
        &[
            0o01311, 0o21176, 0o76401, 0o47023, 0o00132, 0o26223, 0o04231, 0o05721, 0o01241,
            0o32430, 0o76470, 0o45634, 0o00106, 0o22276,
        ],
    ),
    ("ABTCOF+14", 0o2566, &[0o04232, 0o10573]),
    ("VMIN", 0o2570, &[0o04147, 0o24472]),
    ("YLIM", 0o2572, &[0o00016, 0o32446]),
    ("ABTRDOT", 0o2574, &[0o00007, 0o23346]),
    ("COSTHET1", 0o2576, &[0o00000, 0o00000]),
    ("COSTHET2", 0o2600, &[0o06733, 0o07535]),
    ("ROLLTIME", 0o3001, &[0o05556]),
    ("PITTIME", 0o3002, &[0o04431]),
    ("DKTRAP", 0o3003, &[0o77001]),
    ("DKOMEGAN", 0o3004, &[0o00012]),
    ("DKKAOSN", 0o3005, &[0o00074]),
    ("LMTRAP", 0o3006, &[0o77001]),
    ("LMOMEGAN", 0o3007, &[0o00000]),
    ("LMKAOSN", 0o3010, &[0o00074]),
    ("DKDB", 0o3011, &[0o00200]),
    ("IGNAOSQ", 0o3012, &[0o02614]),
    ("IGNAOSR", 0o3013, &[0o00062]),
    (
        "DOWNTORK",
        0o3113,
        &[0o00000, 0o00000, 0o00000, 0o00000, 0o00000, 0o00000],
    ),
    ("ATIGINC", 0o3400, &[0o00001, 0o03120]),
    ("PTIGINC", 0o3402, &[0o00001, 0o03120]),
    (
        "AOTAZ",
        0o3404,
        &[0o65244, 0o77762, 0o12476, 0o25247, 0o37771],
    ),
    ("AOTAZ+5", 0o3411, &[0o52510]),
    (
        "AOTEL",
        0o3412,
        &[0o07777, 0o10006, 0o10006, 0o10000, 0o07772, 0o07771],
    ),
    ("LRHMAX", 0o3420, &[0o35610]),
    ("LRWH", 0o3421, &[0o13146]),
    ("ZOOMTIME", 0o3422, &[0o05050]),
    ("TENDBRAK", 0o3423, &[0o01407]),
    ("TENDAPPR", 0o3424, &[0o00226]),
    ("DELTTFAP", 0o3425, &[0o75240]),
    ("LEADTIME", 0o3426, &[0o77743]),
    ("RPCRTIME", 0o3427, &[0o01407]),
    ("RPCRTQSW", 0o3430, &[0o57777]),
    ("TNEWA", 0o3431, &[0o20000, 0o00000]),
    ("MASS", 0o1244, &[0o07351, 0o15463]),
    ("LEMMASS", 0o1331, &[0o07351]),
    ("CSMMASS", 0o1332, &[0o10050]),
    ("TEPHEM", 0o1706, &[0o00000, 0o20017, 0o20500]),
    ("AZO", 0o1711, &[0o30624, 0o01636]),
    ("-AYO", 0o1713, &[0o77777, 0o53172]),
    ("AXO", 0o1715, &[0o00000, 0o26056]),
    (
        "504LM",
        0o2012,
        &[0o77775, 0o46355, 0o77766, 0o72372, 0o77777, 0o52552],
    ),
    (
        "RLS",
        0o2022,
        &[0o00301, 0o34760, 0o00125, 0o04627, 0o00002, 0o24342],
    ),
    ("HIASCENT", 0o3000, &[0o02350]),
];

/// MODREG: the major mode, the program number shown in PROG.
const MODREG: u16 = 0o1011;
/// FAILREG: the last three program alarm codes.
const FAILREG: u16 = 0o375;
/// FLAGWRD3, with REFSMFLG (bit 13): the REFSMMAT is good.
const FLAGWRD3: u16 = 0o77;
/// FLAGWRD8, with CMOONFLG (bit 12) and LMOONFLG (bit 11): both vehicles near the Moon.
const FLAGWRD8: u16 = 0o104;
/// The LM's permanent state: RRECTLEM, VRECTLEM, TETLEM, DELTALEM, NUVLEM, RCVLEM, VCVLEM, TCLEM,
/// XKEPLEM, 42 words.
const RRECTLEM: u16 = 0o1626;
/// The CSM's permanent state, laid out as the LM's.
const RRECTCSM: u16 = 0o1554;
/// The REFSMMAT, 18 words.
const REFSMMAT: u16 = 0o1733;
/// LEMMASS, kg at 2^16.
const LEMMASS: u16 = 0o1331;
/// MASS, double, kg at 2^16.
const MASS: u16 = 0o1244;
/// TLAND, double, cs at 2^28.
const TLAND: u16 = 0o2400;
/// The lunar rotation vector WM, 6 words, and the landing site radius /LAND/ after it.
const WM: u16 = 0o2324;
/// The landing site LAND, 6 words, in stable member axes.
const LAND: u16 = 0o3634;
/// TIME2 and TIME1, the computer clock.
const TIME2: u16 = 0o24;
/// FLGWRD10, with APSFLAG (bit 13): the ascent stage alone.
const FLGWRD10: u16 = 0o106;
/// APSFLAG's bit.
const APSFLAG: u16 = 0o10000;
/// TIG, double, cs at 2^28.
const TIG: u16 = 0o3441;
/// What TIG less 29.9 s is: when the ignition sequence starts average-G (D29.9SEC).
const SERVICER_LEAD: f64 = 29.9;

/// Where the LM stands before the ascent (APS-102), in the simulation frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Surface {
    /// Position, metres.
    pub position: [f64; 3],
    /// Ground elapsed time at the start, seconds.
    pub get: f64,
    /// Time of ignition, ground elapsed seconds.
    pub tig: f64,
    /// The ascent stage's mass, kg.
    pub mass: f64,
}

/// Eagle at rest at Tranquility Base (APS-124), in the basic reference system (Moon-centred,
/// Earth's mean equator and equinox): the frame the flight software's star catalogue, RLS and
/// lunar rotation use.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stay {
    /// Ground elapsed time of the states and of the start, seconds.
    pub get: f64,
    /// The REFSMMAT: rows, the stable member's axes in the basic reference system.
    pub refsmmat: [[f64; 3]; 3],
    /// The LM's position (m) and velocity (m/s), turning with the Moon.
    pub lm: Vectors,
    /// The command module's position (m) and velocity (m/s).
    pub csm: Vectors,
    /// The whole LM's mass, kg.
    pub mass: f64,
}

/// A position (m) and a velocity (m/s).
pub type Vectors = ([f64; 3], [f64; 3]);

/// SURFFLAG (flag 127, FLAGWRD8 bit 8): the LM on the lunar surface [SRC-01
/// `FLAGWORD_ASSIGNMENTS.agc`].
const SURFFLAG: u16 = 0o200;

/// Eagle and Columbia in lunar orbit before the rendezvous (APS-103), in the simulation frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Orbit {
    /// The LM's position, metres.
    pub position: [f64; 3],
    /// The LM's velocity, m/s.
    pub velocity: [f64; 3],
    /// The command module's position, metres.
    pub csm_position: [f64; 3],
    /// The command module's velocity, m/s.
    pub csm_velocity: [f64; 3],
    /// Ground elapsed time of both states and of the start, seconds.
    pub get: f64,
    /// The ascent stage's mass, kg.
    pub mass: f64,
}

/// The rendezvous REFSMMAT: the stable member stays on the simulation frame, while the basic
/// reference frame is turned a quarter about X so that the orbit's normal (the simulation's −Y)
/// is its −Z. Luminary's Lambert routine (INITVEL, P34 and P35) takes the direction of motion
/// from the frame: lunar orbits about −Z, as Apollo's retrograde equatorial ones were.
const ORBIT_REFSMMAT: [[f64; 3]; 3] = [[1.0, 0.0, 0.0], [0.0, 0.0, 1.0], [0.0, -1.0, 0.0]];

/// ATIGINC for the rendezvous: a midcourse correction 15 minutes after P35 starts, cs at 2^28.
const RENDEZVOUS_ATIGINC: [u16; 2] = [0o00005, 0o17620];
/// ATIGINC's address.
const ATIGINC: u16 = 0o3400;

/// Where the LM is and what it weighs, in the simulation frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Descent {
    /// Position, metres.
    pub position: [f64; 3],
    /// Velocity, m/s.
    pub velocity: [f64; 3],
    /// Ground elapsed time of the state, seconds.
    pub get: f64,
    /// Total mass, kg.
    pub mass: f64,
    /// The nominal landing time TLAND, ground elapsed seconds.
    pub landing: f64,
}

/// Luminary099 on the emulator, loaded for the descent.
#[derive(Debug, Clone)]
pub struct Luminary {
    computer: Computer,
    /// Whether LAND has been put on the simulation's site since P63 started.
    landing_set: bool,
    /// The ground's landing site updates so far, metres downrange (APS-106).
    site_shift: f64,
}

impl Luminary {
    /// Luminary099 started, its DAP data loaded, then the pad loads and the uplinks for
    /// `descent` written.
    #[must_use]
    pub fn apollo11(descent: &Descent) -> Self {
        let mut luminary = Self::started();
        luminary.load(descent);
        luminary
    }

    /// Luminary099 started and loaded for the ascent from `surface` (APS-102).
    #[must_use]
    pub fn apollo11_ascent(surface: &Surface) -> Self {
        let mut luminary = Self::started();
        luminary.load_ascent(surface);
        luminary
    }

    /// Luminary099 started and loaded for the stay on the surface (APS-124): the pad loads (RLS,
    /// the lunar rotation WM, the AOT's detents), the REFSMMAT of `stay` (the real turn from the
    /// basic reference system to the stable member), SURFFLAG set, the LM's and the CSM's state
    /// vectors in the basic reference system, the mass and the clock. Unlike the other phases the
    /// computer's frame is the flight software's own, so that its P57 finds the stars of its
    /// catalogue and the landing site of RLS where they are.
    #[must_use]
    pub fn apollo11_surface(stay: &Stay) -> Self {
        let mut luminary = Self::started();
        luminary.pad_load();
        luminary.write(FLAGWRD8, luminary.read(FLAGWRD8) | SURFFLAG);
        for (row, axis) in (0u16..).zip(stay.refsmmat) {
            for (column, value) in (0u16..).zip(axis) {
                luminary.write_dp(REFSMMAT + 6 * row + 2 * column, value / 2.0);
            }
        }
        luminary.write_state(RRECTLEM, stay.lm.0, stay.lm.1, stay.get);
        luminary.write_state(RRECTCSM, stay.csm.0, stay.csm.1, stay.get);
        luminary.write_mass(stay.mass);
        luminary.write_clock(stay.get);
        luminary
    }

    /// The REFSMMAT the computer holds: rows, the stable member's axes in its reference frame.
    pub fn refsmmat(&self) -> [[f64; 3]; 3] {
        let mut m = [[0.0; 3]; 3];
        for (row, axis) in (0u16..).zip(m.iter_mut()) {
            for (column, value) in (0u16..).zip(axis.iter_mut()) {
                *value = self.read_dp(REFSMMAT + 6 * row + 2 * column) * 2.0;
            }
        }
        m
    }

    /// Whether SURFFLAG is set: the computer knows the LM is on the surface.
    pub fn on_the_surface(&self) -> bool {
        self.read(FLAGWRD8) & SURFFLAG != 0
    }

    /// Luminary099 started and loaded for the rendezvous from `orbit` (APS-103): both state
    /// vectors uplinked, the ascent stage alone (APSFLAG), the LM off the surface (SURFFLAG
    /// clear), ATIGINC at 15 minutes.
    #[must_use]
    pub fn apollo11_rendezvous(orbit: &Orbit) -> Self {
        let mut luminary = Self::started();
        luminary.pad_load();
        luminary.write(FLGWRD10, luminary.read(FLGWRD10) | APSFLAG);
        // The orbital reference frame: the orbit's normal (the simulation's −Y) on −Z.
        let to_reference = |v: [f64; 3]| [v[0], -v[2], v[1]];
        for (row, axis) in (0u16..).zip(ORBIT_REFSMMAT) {
            for (column, value) in (0u16..).zip(axis) {
                luminary.write_dp(REFSMMAT + 6 * row + 2 * column, value / 2.0);
            }
        }
        luminary.write_state(
            RRECTLEM,
            to_reference(orbit.position),
            to_reference(orbit.velocity),
            orbit.get,
        );
        luminary.write_state(
            RRECTCSM,
            to_reference(orbit.csm_position),
            to_reference(orbit.csm_velocity),
            orbit.get,
        );
        luminary.write_mass(orbit.mass);
        for (i, word) in (0u16..).zip(RENDEZVOUS_ATIGINC) {
            luminary.write(ATIGINC + i, word);
        }
        luminary.write_clock(orbit.get);
        luminary
    }

    /// Luminary099 started and loaded for undocking and DOI from `orbit` (APS-123): both state
    /// vectors uplinked, the descent stage attached, the LM off the surface, the orbital
    /// REFSMMAT, the clock at GET; `orbit.mass` is the whole LM's.
    #[must_use]
    pub fn apollo11_doi(orbit: &Orbit) -> Self {
        let mut luminary = Self::started();
        luminary.pad_load();
        for (row, axis) in (0u16..).zip(ORBIT_REFSMMAT) {
            for (column, value) in (0u16..).zip(axis) {
                luminary.write_dp(REFSMMAT + 6 * row + 2 * column, value / 2.0);
            }
        }
        luminary.uplink_orbit(
            orbit.get,
            (orbit.position, orbit.velocity),
            (orbit.csm_position, orbit.csm_velocity),
        );
        luminary.write_mass(orbit.mass);
        luminary
    }

    /// The ground's uplink in lunar orbit (APS-123): the LM's and the CSM's state vectors
    /// (simulation frame: position m, velocity m/s), rectified at `get`, and the clock set to
    /// `get`. The orbital REFSMMAT's reference frame is assumed (see
    /// [`Luminary::apollo11_doi`]).
    pub fn uplink_orbit(
        &mut self,
        get: f64,
        (position, velocity): ([f64; 3], [f64; 3]),
        (csm_position, csm_velocity): ([f64; 3], [f64; 3]),
    ) {
        let to_reference = |v: [f64; 3]| [v[0], -v[2], v[1]];
        self.write_state(
            RRECTLEM,
            to_reference(position),
            to_reference(velocity),
            get,
        );
        self.write_state(
            RRECTCSM,
            to_reference(csm_position),
            to_reference(csm_velocity),
            get,
        );
        self.write_clock(get);
    }

    /// The ground's vectors on the surface (APS-124): the LM's and the CSM's states (basic
    /// reference frame, m and m/s) at `get`, the clock set to `get`. After a jump, so that P00
    /// has no hours of orbit to integrate before it takes the next program.
    pub fn uplink_surface(&mut self, get: f64, lm: Vectors, csm: Vectors) {
        self.write_state(RRECTLEM, lm.0, lm.1, get);
        self.write_state(RRECTCSM, csm.0, csm.1, get);
        self.write_clock(get);
    }

    /// The time of ignition TIG set to `get`, ground elapsed seconds (APS-124: P57's TALIGN
    /// for the landing site orientation shows it).
    pub fn set_tig(&mut self, get: f64) {
        self.write_dp(TIG, get * 100.0 / 268_435_456.0);
    }

    /// The clock set to `get`, ground elapsed seconds (a jump, APS-123).
    pub fn set_get(&mut self, get: f64) {
        self.write_clock(get);
    }

    /// Luminary099 started, its DAP data loaded.
    fn started() -> Self {
        let rope = apollosim_rope::Rope::luminary099();
        let mut luminary = Self {
            computer: Computer::new(Box::new(*rope.banks())),
            landing_set: false,
            site_shift: 0.0,
        };
        luminary.idle(3.0);
        let v48 = [
            Key::Rset,
            Key::Verb,
            Key::Digit(4),
            Key::Digit(8),
            Key::Entr,
        ];
        for key in v48.into_iter().chain([Key::Pro; 3]) {
            luminary.computer.key(key.input());
            luminary.idle(1.0);
        }
        luminary
    }

    /// Runs the computer `seconds` on the ground, nothing sensed.
    fn idle(&mut self, seconds: f64) {
        let steps = (seconds / 0.02).round() as u32;
        for _ in 0..steps {
            self.computer
                .step(Duration::from_millis(20), &Sensors::default());
        }
    }

    /// The last three program alarm codes, oldest first, as FAILREG keeps them.
    #[must_use]
    pub fn alarms(&self) -> [u16; 3] {
        [0, 1, 2].map(|i| self.read(FAILREG + i))
    }

    /// Whether the rendezvous radar CDUs steal the computer's time, as on Apollo 11 (APS-86).
    pub fn set_radar_cdu_jitter(&mut self, on: bool) {
        self.computer.set_radar_cdu_jitter(on);
    }

    /// The computer, to inspect or drive it.
    #[must_use]
    pub fn computer(&self) -> &Computer {
        &self.computer
    }

    /// The computer, to drive it.
    pub fn computer_mut(&mut self) -> &mut Computer {
        &mut self.computer
    }

    /// The program number in MODREG, if any.
    #[must_use]
    pub fn program(&self) -> Option<u16> {
        let word = self.read(MODREG);
        (word & 0o40000 == 0).then_some(word)
    }

    fn read(&self, address: u16) -> u16 {
        self.computer
            .cpu()
            .erasable(usize::from(address >> 8), usize::from(address & 0o377))
    }

    fn write(&mut self, address: u16, word: u16) {
        self.computer.cpu_mut().set_erasable(
            usize::from(address >> 8),
            usize::from(address & 0o377),
            word,
        );
    }

    fn write_dp(&mut self, address: u16, fraction: f64) {
        let [high, low] = dp(fraction);
        self.write(address, high);
        self.write(address + 1, low);
    }

    fn read_dp(&self, address: u16) -> f64 {
        let word = |w: u16| {
            if w & 0o40000 != 0 {
                -f64::from(!w & 0o37777)
            } else {
                f64::from(w)
            }
        };
        (word(self.read(address)) * 16384.0 + word(self.read(address + 1))) / 268_435_456.0
    }

    /// Writes the pad loads and the uplinks.
    fn load(&mut self, descent: &Descent) {
        self.pad_load();
        // The state vectors, just rectified: the LM's, and the CSM's on a circular orbit 60
        // nautical miles up, in the LM's plane, overhead.
        self.write_state(RRECTLEM, descent.position, descent.velocity, descent.get);
        let (position, velocity) = csm_overhead(descent.position, descent.velocity);
        self.write_state(RRECTCSM, position, velocity, descent.get);
        // Mass, landing time, clock.
        self.write_mass(descent.mass);
        self.write_dp(TLAND, descent.landing * 100.0 / 268_435_456.0);
        self.write_clock(descent.get);
    }

    /// Writes the pad loads and the uplinks for the ascent (APS-102).
    fn load_ascent(&mut self, surface: &Surface) {
        self.pad_load();
        self.write(FLGWRD10, self.read(FLGWRD10) | APSFLAG);
        self.write_state(
            RRECTLEM,
            surface.position,
            [0.0; 3],
            surface.tig - SERVICER_LEAD,
        );
        // The CSM overhead, flying downrange (+Z).
        let (position, velocity) = csm_overhead(surface.position, [0.0, 0.0, 1.0]);
        self.write_state(RRECTCSM, position, velocity, surface.get);
        self.write_mass(surface.mass);
        self.write_dp(TIG, surface.tig * 100.0 / 268_435_456.0);
        self.write_clock(surface.get);
    }

    fn write_mass(&mut self, mass: f64) {
        self.write(LEMMASS, dp(mass / 65536.0)[0]);
        self.write_dp(MASS, mass / 65536.0);
    }

    fn write_clock(&mut self, get: f64) {
        let centiseconds = (get * 100.0).round() as u32;
        self.write(TIME2, ((centiseconds >> 14) & 0o37777) as u16);
        self.write(TIME2 + 1, (centiseconds & 0o37777) as u16);
    }

    /// The pad loads, the flags and the landing alignment.
    fn pad_load(&mut self) {
        for &(_, address, words) in PAD_LOAD {
            for (i, &word) in words.iter().enumerate() {
                self.write(address + i as u16, word);
            }
        }
        self.write(FLAGWRD3, self.read(FLAGWRD3) | 0o10000);
        self.write(FLAGWRD8, (self.read(FLAGWRD8) & !0o200) | 0o6000);
        // The landing alignment: the stable member is the simulation frame.
        for row in 0..3u16 {
            for column in 0..3u16 {
                let one = if row == column { 0.5 } else { 0.0 };
                self.write_dp(REFSMMAT + 6 * row + 2 * column, one);
            }
        }
    }

    /// A permanent state vector (position m, velocity m/s, epoch s) at `base`, just rectified:
    /// position at 2^27 m, velocity at 2^5 m/cs (near the Moon), epoch at 2^28 cs.
    fn write_state(&mut self, base: u16, position: [f64; 3], velocity: [f64; 3], epoch: f64) {
        for i in 0..42 {
            self.write(base + i, 0);
        }
        for i in 0..3 {
            let (r, v) = (position[i] / 134_217_728.0, velocity[i] / 100.0 / 32.0);
            let i = 2 * i as u16;
            self.write_dp(base + i, r);
            self.write_dp(base + 6 + i, v);
            self.write_dp(base + 26 + i, r);
            self.write_dp(base + 32 + i, v);
        }
        self.write_dp(base + 12, epoch * 100.0 / 268_435_456.0);
    }

    /// The ground's landing site update (APS-106): moves LAND `downrange` metres downrange
    /// (towards +Z, the landing REFSMMAT's downrange axis), keeping its radius. Apollo 12's crew
    /// keyed this correction with Noun 69 in Luminary116; Luminary099's noun 69 is SPARE, so
    /// the ground writes LAND, an uplinked quantity, instead. The shift also holds when LAND is
    /// put back on the site after GUIDINIT. Returns whether a landing program took it at once.
    pub fn uplink_landing_site(&mut self, downrange: f64) -> bool {
        self.site_shift += downrange;
        if !self.landing_set {
            return false;
        }
        let land: Vec<f64> = (0..3).map(|i| self.read_dp(LAND + 2 * i)).collect();
        let radius = land.iter().map(|x| x * x).sum::<f64>().sqrt();
        let (s, c) = turn(downrange / (radius * LAND_SCALE));
        self.write_dp(LAND, land[0] * c - land[2] * s);
        self.write_dp(LAND + 4, land[0] * s + land[2] * c);
        true
    }

    /// The landing site LAND, stable member axes, metres.
    pub fn landing_site(&self) -> [f64; 3] {
        std::array::from_fn(|i| self.read_dp(LAND + 2 * i as u16) * LAND_SCALE)
    }

    /// After a step: puts LAND on the simulation's site once GUIDINIT has run, and keeps WM at
    /// zero, while a landing program runs.
    fn adapt_to_a_still_moon(&mut self) {
        if self.program() == Some(12) {
            for i in 0..6 {
                self.write(WM + i, 0);
            }
            return;
        }
        // P70 and P71 keep LAND: Apollo 14's workaround loads 71 into MODREG mid-descent (APS-113).
        let landing = matches!(self.program(), Some(63..=68 | 70 | 71));
        if !landing {
            self.landing_set = false;
            return;
        }
        let wm_set = (0..6).any(|i| self.read(WM + i) != 0);
        if wm_set && !self.landing_set {
            let land: Vec<f64> = (0..3).map(|i| self.read_dp(LAND + 2 * i)).collect();
            let radius = land.iter().map(|x| x * x).sum::<f64>().sqrt();
            let (s, c) = turn(self.site_shift / (radius * LAND_SCALE));
            self.write_dp(LAND, radius * c);
            self.write_dp(LAND + 2, 0.0);
            self.write_dp(LAND + 4, radius * s);
            self.landing_set = true;
        }
        if wm_set {
            for i in 0..6 {
                self.write(WM + i, 0);
            }
        }
    }
}

/// LAND's scale: metres at 2^24 [SRC-01 `ERASABLE_ASSIGNMENTS.agc`].
const LAND_SCALE: f64 = 16_777_216.0;

/// The sine and cosine of `angle`, rad, with the crate's platform-exact functions.
fn turn(angle: f64) -> (f64, f64) {
    (crate::trig::sin(angle), crate::trig::cos(angle))
}

/// The lunar gravitational parameter the flight software uses, m³/s² [SRC-01 MUM].
const MU_MOON: f64 = 4.902_778_0e12;
/// The Moon's mean radius, m.
const MOON_RADIUS: f64 = 1_737_400.0;
/// The CSM's altitude, 60 nautical miles, m.
const CSM_ALTITUDE: f64 = 60.0 * 1852.0;

/// A circular orbit at [`CSM_ALTITUDE`] in the plane of `position` and `velocity`, over
/// `position`.
fn csm_overhead(position: [f64; 3], velocity: [f64; 3]) -> ([f64; 3], [f64; 3]) {
    let norm = |a: [f64; 3]| (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt();
    let cross = |a: [f64; 3], b: [f64; 3]| {
        [
            a[1] * b[2] - a[2] * b[1],
            a[2] * b[0] - a[0] * b[2],
            a[0] * b[1] - a[1] * b[0],
        ]
    };
    let radius = MOON_RADIUS + CSM_ALTITUDE;
    let up = position.map(|x| x / norm(position));
    let normal = cross(position, velocity);
    let normal = normal.map(|x| x / norm(normal));
    let along = cross(normal, up);
    let speed = (MU_MOON / radius).sqrt();
    (up.map(|x| x * radius), along.map(|x| x * speed))
}

/// A fraction in (−1, 1) as a double-precision word pair, ones' complement.
fn dp(fraction: f64) -> [u16; 2] {
    let counts = (fraction * 268_435_456.0).round() as i64;
    let magnitude = counts.unsigned_abs().min((1 << 28) - 1);
    let (high, low) = ((magnitude >> 14) as u16, (magnitude & 0o37777) as u16);
    if counts < 0 {
        [!high & 0o77777, !low & 0o77777]
    } else {
        [high, low]
    }
}

impl Agc for Luminary {
    fn key(&mut self, input: Input) {
        self.computer.key(input);
    }

    fn display(&self) -> &Display {
        self.computer.display()
    }

    fn step(&mut self, dt: Duration, sensors: &Sensors) -> Commands {
        let commands = self.computer.step(dt, sensors);
        self.adapt_to_a_still_moon();
        commands
    }

    /// The simplified computer's tables: Luminary099's verbs, nouns and programs used in the
    /// descent, which the real one has too.
    fn reference(&self) -> Reference {
        crate::simplified::REFERENCE
    }
}

#[cfg(test)]
#[path = "luminary_tests.rs"]
mod tests;
