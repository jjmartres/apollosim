//! The application loop: advances simulated time at a fixed step, redraws the screen about 60
//! times per second and handles input without blocking.
//!
//! The loop is generic over the ratatui backend, the clock and the event source, so that tests
//! drive it with a `TestBackend`, a fake clock and scripted events, without sleeping. Only `main`
//! touches the real terminal and the real clock.

use std::{cell::RefCell, io, path::PathBuf, time::Duration};

use apollosim_agc::{
    Agc,
    dsky::{Display, Input, Key},
    emulator::{Location, debug::SourceMap},
    io::{Clicks, ModeControl},
    reference::Reference,
};
use apollosim_sim::{
    cruise::Cruise,
    debrief::{Debrief, fuel_profile_of},
    dps::RATED_THRUST,
    fast,
    hints::{Guide, Situation},
    math::Vec3,
    mission::{
        ASCENT, ENTRY, FIRST, LAUNCH, LUNAR_ORBIT, RENDEZVOUS, SURFACE, TRANSLUNAR, UNDOCKING,
    },
    moon::sun,
    rcs,
    scenario::{AotAct, Flight, FlightPhase, Options, Recording},
    simulation::Simulation,
    sky::{sky, stars},
    time::TimeControl,
};
use apollosim_tui::{
    color::{ColorDepth, reduce},
    layout::{self, Cockpit, Mode, TooSmall, View},
    theme::{DEFAULT_CELL_RATIO, Flavor, Theme},
    widgets::{
        AotScene, AotView, ArtCache, BoostPanel, BoostReading, CommanderWindow, CrossPointer,
        CrossPointerReading, CruiseDebriefView, CruiseMap, CruisePanel, CruiseReading, CruiseScene,
        DebriefView, DebuggerPanel, Dsky, Entry, EntryMap, EntryPanel, EntryReading, EntryScene,
        Fdai, FdaiReading, HelpOverlay, Hint, KeyHints, LunarMap, LunarScene, MissionSelect,
        ModeSelect, NextLine, OpticsScene, OpticsView, Panel, Pill, Pixels, PointerScale,
        PropulsionPanel, PropulsionReading, QuantityMonitor, RateScale, ReferencePanel, TapeMeter,
        TapeReading, Timeline, ascent_log_lines, blink_on, cruise_log_lines, key_at, log_lines,
    },
};

use crate::caps;
use crate::keys::{self, Action, Control, OpticsKey};
use crate::settings::{self, Screen, Setting};
use color_eyre::Result;
use crossterm::event::{Event, KeyCode, KeyEventKind, MouseButton, MouseEvent, MouseEventKind};
use ratatui::{
    Frame, Terminal,
    backend::Backend,
    buffer::Buffer,
    layout::{Constraint, Layout, Rect},
    style::{Color, Style, Stylize},
    text::{Line, Span},
    widgets::{Paragraph, Widget},
};

/// Time between two frames: 60 frames per second.
pub const FRAME: Duration = Duration::from_micros(16_667);

/// The real time a frame gives a fast-forward's steps (APS-125, research R1): the rest of a
/// 30 FPS frame draws the screen.
pub const FAST_BUDGET: Duration = Duration::from_millis(24);

/// How many steps a fast-forward takes between looks at the clock.
const FAST_CHECK: u64 = 64;

/// A fast-forward under way (APS-125): where it goes, and what needed the player when it
/// started.
#[derive(Clone, Debug)]
struct FastForward {
    step: fast::Step,
    start: fast::Attention,
}

/// How the screen is drawn: theme flavor, glyph set and colour depth.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Look {
    /// The Catppuccin flavor; `t` changes it.
    pub flavor: Flavor,
    /// Whether the font has the Nerd Font glyphs.
    pub nerd_font: bool,
    /// The terminal's colour depth.
    pub depth: ColorDepth,
    /// Whether the NEXT hints show; `h` toggles them (APS-115).
    pub hints: bool,
    /// Whether the terminal's cell ratio is measured, at start and on each resize (APS-116); off
    /// in tests, whose backend reports no real pixels, so that they draw at the default ratio.
    pub measure_cells: bool,
}

/// Where a run starts: the screen, and the alarms option's first setting.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Start {
    /// The mission select screen, the cockpit or the DSKY sandbox.
    pub screen: Screen,
    /// The Apollo 11 alarms option's first setting on the mission select screen.
    pub alarms: bool,
    /// Where the flight is saved (APS-74); `None` without a configuration folder.
    pub flight_file: Option<PathBuf>,
}

/// What a run did, for tests and diagnostics.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Stats {
    /// Frames drawn.
    pub frames: u64,
    /// Simulation steps taken.
    pub steps: u64,
}

/// Runs the simulator until a quit key (`q` or `Esc`) or an error.
///
/// - `look` is how to draw; `t` switches to the next flavor and `h` turns the hints on or off,
///   each handing the new setting to `save`.
/// - `start` is the screen (the mission select screen, the cockpit or the DSKY sandbox, where the
///   DSKY always has the focus) and the Apollo 11 alarms option's first setting.
/// - `agc` is the computer: DSKY keys go to it, each simulation step steps it (with neutral
///   sensor data until the flight dynamics exist, APS-40), and the DSKY panel shows its display.
/// - `now` gives monotonic real time since an arbitrary origin.
/// - `next_event` waits at most the given time for an input event and returns `None` if none came.
///
/// Each frame advances simulated time by the real time elapsed (in whole steps, see
/// [`TimeControl::advance`]), draws, then waits for input until the next frame is due. Pending
/// events are handled together and the screen is redrawn at once, so a key shows on the next
/// frame.
pub fn run<B, S, C, E>(
    terminal: &mut Terminal<B>,
    look: Look,
    start: Start,
    mut save: S,
    agc: &mut dyn Agc,
    mut now: C,
    mut next_event: E,
) -> Result<Stats>
where
    B: Backend,
    B::Error: Send + Sync + 'static,
    S: FnMut(Setting),
    C: FnMut() -> Duration,
    E: FnMut(Duration) -> io::Result<Option<Event>>,
{
    let Start {
        screen,
        alarms,
        flight_file,
    } = start;
    let saved = flight_file
        .as_deref()
        .map(settings::read_flight)
        .and_then(Result::transpose);
    let mut app = App {
        look,
        screen,
        view: match screen {
            Screen::Missions | Screen::Cockpit => View::default(),
            Screen::Dsky => View::Dsky,
        },
        chosen: FIRST,
        options: Options {
            alarms,
            ..Options::default()
        },
        flight_file,
        saved,
        ..App::default()
    };
    if app.look.measure_cells {
        app.cell_ratio = Some(caps::probe());
    }
    let mut frames = 0;
    let mut last = now();
    let mut deadline = last;
    loop {
        let t = now();
        let due = if app.fast.is_some() {
            let end = t + FAST_BUDGET;
            app.run_fast(|| now() < end);
            0
        } else {
            app.time.advance(t.saturating_sub(last))
        };
        for _ in 0..due {
            // A flight steps its world and its own computer; the cockpit opened directly and the
            // sandbox step `agc`. Nothing flies on the mission select screen.
            // The debrief holds the flight still.
            match (&mut app.flight, &mut app.cruise, app.screen) {
                (_, _, Screen::Missions) => continue,
                (Some(_), _, _) | (_, Some(_), _) if app.debrief => continue,
                (Some(flight), _, _) => flight.step(),
                (None, Some(cruise), _) => cruise.step(),
                (None, None, _) => app.sim.step(agc),
            }
            app.steps += 1;
        }
        app.watch();
        last = t;
        app.elapsed = t;
        match (&app.flight, &app.cruise) {
            (Some(flight), _) => {
                app.dsky = *flight.display();
                app.tables = flight.agc().reference();
            }
            (None, Some(cruise)) => {
                app.dsky = *cruise.display();
                app.tables = cruise.agc().reference();
            }
            (None, None) => {
                app.dsky = *agc.display();
                app.tables = agc.reference();
            }
        }
        app.advise();
        let completed = terminal.draw(|frame| draw(frame, &app))?;
        app.area = completed.area;
        frames += 1;
        if deadline <= t {
            // This frame was due: aim at the next one, or restart the cadence if far behind.
            deadline += FRAME;
            if deadline <= t {
                deadline = t + FRAME;
            }
        }
        let mut wait = deadline.saturating_sub(now());
        while let Some(event) = next_event(wait)? {
            if matches!(event, Event::Resize(..)) && app.look.measure_cells {
                app.cell_ratio = Some(caps::probe());
            }
            match app.handle(&event) {
                Flow::Quit => {
                    return Ok(Stats {
                        frames,
                        steps: app.steps,
                    });
                }
                Flow::Save(setting) => save(setting),
                Flow::Keypad(input) => match (&mut app.flight, &mut app.cruise) {
                    (Some(flight), _) => flight.key(input),
                    (None, Some(cruise)) => cruise.key(input),
                    (None, None) => agc.key(input),
                },
                Flow::Continue => {}
            }
            // Take whatever else is pending, then redraw.
            wait = Duration::ZERO;
        }
    }
}

/// Whether the loop goes on after an event.
#[derive(Debug, PartialEq, Eq)]
enum Flow {
    Continue,
    /// A setting changed and is to be saved.
    Save(Setting),
    /// A DSKY key was pressed: this goes to the computer.
    Keypad(Input),
    Quit,
}

/// State shown on screen and changed by the keys.
#[derive(Debug, Default)]
struct App {
    /// The simulated world; its mission elapsed time is the only clock of the run.
    sim: Simulation,
    time: TimeControl,
    look: Look,
    /// The terminal's cell ratio when measured (APS-116); `None` draws at the default ratio.
    cell_ratio: Option<f64>,
    /// The mission select screen, the cockpit or the DSKY sandbox.
    screen: Screen,
    /// The phase chosen on the mission select screen, an index in the mission's phases.
    chosen: usize,
    /// The difficulty options chosen on the mission select screen.
    options: Options,
    /// The flight launched from the mission select screen, if any (APS-72).
    flight: Option<Box<Flight>>,
    /// The translunar cruise launched from the mission select screen, if any (APS-104): a
    /// flight of its own kind, the command module's.
    cruise: Option<Box<Cruise>>,
    /// The instrument switches.
    switches: Switches,
    /// Simulation steps taken.
    steps: u64,
    /// Whether the debrief of the flight is open (APS-73).
    debrief: bool,
    /// Whether the debrief has opened by itself for this flight.
    debriefed: bool,
    /// Where the flight is saved (APS-74).
    flight_file: Option<PathBuf>,
    /// The saved flight, or why it cannot be read.
    saved: Option<Result<Recording, String>>,
    /// One line for the player (a save, a resume, an error), until the next key.
    notice: Option<String>,
    /// The fast-forward under way, if any (APS-125).
    fast: Option<FastForward>,
    /// The pixels of the half-block instruments, reused from frame to frame.
    pixels: RefCell<Pixels>,
    /// The mission select art as last painted: it costs more than a frame.
    art: RefCell<ArtCache>,
    /// The main view: shown in compact mode, focused in full mode; always the DSKY in the sandbox.
    view: View,
    /// Whether the help overlay is open.
    help: bool,
    /// The verb/noun reference, while open.
    search: Option<Search>,
    /// The AGC debugger, while open (APS-88).
    debug: Option<Debugger>,
    /// The computer's tables, copied each frame, for the reference.
    tables: Reference,
    /// What the DSKY shows: the computer's display, copied each frame.
    dsky: Display,
    /// Real time since an arbitrary origin, for the DSKY's flashing and pressed keys.
    elapsed: Duration,
    /// The last DSKY key pressed, and when.
    pressed: Option<(Key, Duration)>,
    /// The area of the last frame, to find what a click hits.
    area: Rect,
    /// What the cruise's window shows (APS-112).
    window: CruiseWindow,
    /// On the lunar surface, the commander's window shows the AOT (APS-124).
    aot_view: bool,
    /// The NEXT hints of the flight flown, or of the DSKY (APS-115).
    guide: Guide,
}

/// What the translunar cruise's window shows (APS-112).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum CruiseWindow {
    /// The map of the trajectory.
    #[default]
    Map,
    /// The scanning telescope's wide field.
    Telescope,
    /// The sextant's narrow field.
    Sextant,
}

impl CruiseWindow {
    /// The next view, round the three.
    fn next(self) -> Self {
        match self {
            Self::Map => Self::Telescope,
            Self::Telescope => Self::Sextant,
            Self::Sextant => Self::Map,
        }
    }
}

/// The instrument switches the crew sets: the sources and scales of what the instruments show.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Switches {
    /// MODE SEL: the tapes' and the cross-pointer's source.
    mode: ModeSelect,
    /// X-POINTER SCALE.
    pointer: PointerScale,
    /// PRPLNT QTY MON.
    monitor: QuantityMonitor,
}

/// The open reference panel: what is typed, and how far it is scrolled.
#[derive(Debug, Default)]
struct Search {
    query: String,
    offset: usize,
}

/// The open debugger: the address or label being typed, and its last word to the player.
#[derive(Debug, Default)]
struct Debugger {
    input: Option<String>,
    notice: Option<String>,
}

/// How long the LM rests on the surface before the debrief opens by itself.
const DEBRIEF_AFTER: Duration = Duration::from_secs(10);

/// How long a DSKY key shows pressed.
const PRESSED: Duration = Duration::from_millis(150);

impl App {
    /// Applies a key press (or repeat) or a left click; releases and other events are ignored.
    fn handle(&mut self, event: &Event) -> Flow {
        match event {
            Event::Key(key) if key.kind != KeyEventKind::Release => self.key(key.code),
            Event::Mouse(MouseEvent {
                kind: MouseEventKind::Down(MouseButton::Left),
                column,
                row,
                ..
            }) => match self.key_under(*column, *row) {
                Some(key) => self.press(key),
                None => Flow::Continue,
            },
            _ => Flow::Continue,
        }
    }

    fn key(&mut self, code: KeyCode) -> Flow {
        self.notice = None;
        if self.screen == Screen::Missions {
            return self.select_key(code);
        }
        if self.debrief && self.in_flight() {
            return self.debrief_key(code);
        }
        if !self.help && self.search.is_some() {
            self.search_key(code);
            return Flow::Continue;
        }
        if !self.help && self.debug.is_some() {
            self.debug_key(code);
            return Flow::Continue;
        }
        let action = keys::action(code, self.view);
        // A time key, a jump or leaving stops a fast-forward first (APS-125).
        if self.fast.is_some()
            && matches!(
                action,
                Some(
                    Action::Pause
                        | Action::Faster
                        | Action::Slower
                        | Action::Jump
                        | Action::Quit
                        | Action::FastForward
                )
            )
        {
            self.end_fast();
            if action == Some(Action::FastForward) {
                self.notice = Some("fast-forward stopped".into());
                return Flow::Continue;
            }
        }
        match action {
            // Esc closes the help first, then leaves a flight; q always quits.
            Some(Action::Quit) if self.help && code == KeyCode::Esc => self.help = false,
            Some(Action::Quit) if self.in_flight() && code == KeyCode::Esc => {
                self.flight = None;
                self.cruise = None;
                self.screen = Screen::Missions;
            }
            Some(Action::Quit) => return Flow::Quit,
            Some(Action::Help) => self.help = !self.help,
            Some(Action::Reference) if !self.help => self.search = Some(Search::default()),
            Some(Action::Reference) => {}
            Some(Action::Debug) if !self.help => self.debug = Some(Debugger::default()),
            Some(Action::Debug) => {}
            Some(Action::Pause) => self.time.toggle_pause(),
            Some(Action::Faster) => self.time.faster(),
            Some(Action::Slower) => self.time.slower(),
            Some(Action::Theme) => {
                self.look.flavor = self.look.flavor.next();
                return Flow::Save(Setting::Theme(self.look.flavor));
            }
            Some(Action::Hints) => {
                self.look.hints = !self.look.hints;
                return Flow::Save(Setting::Hints(self.look.hints));
            }
            Some(Action::View) if self.screen == Screen::Cockpit => self.view = self.view.toggle(),
            Some(Action::View) => {}
            Some(Action::Dsky(key)) => return self.press(key),
            Some(Action::Crew(control)) => self.control(control),
            Some(Action::Debrief) if self.in_flight() => self.debrief = true,
            Some(Action::Debrief) => {}
            Some(Action::Save) => self.save_flight(),
            Some(Action::Jump) => self.jump(),
            Some(Action::FastForward) => self.fast_forward(),
            Some(Action::Optics(key)) => self.optics(key),
            Some(Action::DskyDigit) | None => {}
        }
        Flow::Continue
    }

    /// Works a crew control. The instrument switches turn without a flight too; the others act
    /// on the flight only.
    fn control(&mut self, control: Control) {
        let s = &mut self.switches;
        match control {
            Control::ModeSelect => {
                s.mode = match s.mode {
                    ModeSelect::LandingRadar => ModeSelect::Pgncs,
                    ModeSelect::Pgncs => ModeSelect::Ags,
                    ModeSelect::Ags => ModeSelect::LandingRadar,
                };
            }
            Control::PointerScale => {
                s.pointer = match s.pointer {
                    PointerScale::Hi => PointerScale::Lo,
                    PointerScale::Lo => PointerScale::Hi,
                };
            }
            Control::Monitor => {
                s.monitor = match s.monitor {
                    QuantityMonitor::Des1 => QuantityMonitor::Des2,
                    QuantityMonitor::Des2 => QuantityMonitor::Off,
                    QuantityMonitor::Off => QuantityMonitor::Des1,
                };
            }
            _ => {}
        }
        if let Some(cruise) = &mut self.cruise
            && cruise.is_entry()
            && !cruise.is_replay()
        {
            // The entry (APS-105): AUTO or ATT HOLD, and the RHC's roll at ATT HOLD.
            match control {
                Control::Mode => {
                    let crew = cruise.crew_mut();
                    crew.mode_control = match crew.mode_control {
                        ModeControl::Auto => ModeControl::AttitudeHold,
                        _ => ModeControl::Auto,
                    };
                }
                Control::Rhc(roll, _, _) if roll != 0 => cruise.roll(roll),
                _ => {}
            }
            return;
        }
        let pgncs = self.switches.mode == ModeSelect::Pgncs;
        let Some(flight) = &mut self.flight else {
            return;
        };
        flight.crew_mut().mode_select_pgncs = pgncs;
        match control {
            Control::Mode => {
                let crew = flight.crew_mut();
                crew.mode_control = match crew.mode_control {
                    ModeControl::Auto => ModeControl::AttitudeHold,
                    _ => ModeControl::Auto,
                };
            }
            // In DOI the same keys move the throttle by 10% (APS-123).
            Control::Rod(clicks) if flight.undocking().is_some() => {
                let crew = flight.crew_mut();
                crew.throttle = (crew.throttle + 0.1 * f64::from(clicks)).clamp(0.0, 1.0);
                crew.throttle = (crew.throttle * 10.0).round() / 10.0;
            }
            Control::Rod(clicks) => flight.rod(i32::from(clicks)),
            Control::Rhc(roll, pitch, yaw) => flight.rhc(Clicks {
                roll: i32::from(roll),
                pitch: i32::from(pitch),
                yaw: i32::from(yaw),
            }),
            Control::Thc(axis, direction) => flight.thc(usize::from(axis), direction),
            Control::Abort => flight.crew_mut().abort = true,
            Control::AbortStage => flight.crew_mut().abort_stage = true,
            Control::ModeSelect | Control::PointerScale | Control::Monitor => {}
        }
    }

    /// Works the command module's optics (APS-112): the cruise only.
    fn optics(&mut self, key: OpticsKey) {
        // On the lunar surface the same keys work the LM's AOT (APS-124).
        if let Some(flight) = self.flight.as_mut().filter(|f| f.stay().is_some()) {
            let act = match key {
                OpticsKey::View => {
                    self.aot_view = !self.aot_view;
                    return;
                }
                OpticsKey::Mode => AotAct::Detent,
                OpticsKey::Rate => AotAct::Step,
                OpticsKey::Hand(0, d) => AotAct::Cursor(d),
                OpticsKey::Hand(_, d) => AotAct::Spiral(d),
                OpticsKey::Mark => AotAct::MarkX,
                OpticsKey::MarkY => AotAct::MarkY,
                OpticsKey::Reject => AotAct::Reject,
            };
            flight.aot_act(act);
            return;
        }
        let Some(cruise) = &mut self.cruise else {
            return;
        };
        let mut c = cruise.optics_controls();
        match key {
            OpticsKey::View => self.window = self.window.next(),
            OpticsKey::Mode => {
                c.mode = c.mode.next();
                cruise.set_optics(c);
            }
            OpticsKey::Rate => {
                c.fast = !c.fast;
                cruise.set_optics(c);
            }
            OpticsKey::Hand(axis, direction) => cruise.press_hand(usize::from(axis), direction),
            OpticsKey::Mark | OpticsKey::MarkY => cruise.mark(false),
            OpticsKey::Reject => cruise.mark(true),
        }
    }

    /// Whether a flight or a cruise is open.
    fn in_flight(&self) -> bool {
        self.flight.is_some() || self.cruise.is_some()
    }

    /// Whether the NEXT line is drawn: hints on, in the cockpit or the sandbox, debrief closed.
    fn hints_shown(&self) -> bool {
        self.look.hints && self.screen != Screen::Missions && !self.debrief
    }

    /// Brings the NEXT hint up to date with what the player sees (APS-115). Hints only read the
    /// flight: they never change it.
    fn advise(&mut self) {
        if !self.hints_shown() {
            return;
        }
        let situation = match (&self.flight, &self.cruise) {
            (Some(flight), _) => flight.situation(),
            (None, Some(cruise)) => cruise.situation(),
            (None, None) => Situation::sandbox(self.dsky),
        };
        self.guide.update(&situation);
    }

    /// Jumps the cruise (APS-104) or the undocking (APS-123) to its next event, or says why it
    /// cannot.
    fn jump(&mut self) {
        if let Some(flight) = &mut self.flight
            && flight.stay().is_some()
        {
            self.notice = Some(if flight.is_replay() {
                "a replay cannot jump".into()
            } else if flight.jump() {
                format!("jumped to GET {}", flight.get())
            } else {
                "no jump now: during a P57, or an alignment is still to fly".into()
            });
            return;
        }
        if let Some(flight) = &mut self.flight
            && flight.undocking().is_some()
        {
            self.notice = Some(if flight.is_replay() {
                "a replay cannot jump".into()
            } else if flight.jump() {
                format!(
                    "jumped to GET {}; Houston uplinked the state vectors",
                    flight.get()
                )
            } else {
                "no jump now: during a burn or its countdown, past an unflown DOI or after the end"
                    .into()
            });
            return;
        }
        let Some(cruise) = &mut self.cruise else {
            return;
        };
        if cruise.is_replay() {
            self.notice = Some("a replay cannot jump".into());
            return;
        }
        self.notice = Some(if cruise.jump() {
            format!(
                "jumped to GET {}; Houston uplinked the state vector",
                cruise.get()
            )
        } else if cruise.is_lunar() {
            "no jump now: before LOI-1, during a burn or within 15 min of an event".into()
        } else {
            "no jump now: during a burn, before the S-IVB's cutoff or within 15 min of an \
             event"
                .into()
        });
    }

    /// The flight's ground elapsed time, if a flight is open.
    fn flight_get(&self) -> Option<Duration> {
        match (&self.flight, &self.cruise) {
            (Some(flight), _) => Some(flight.get().elapsed()),
            (None, Some(cruise)) => Some(cruise.get().elapsed()),
            (None, None) => None,
        }
    }

    /// What needs the player in the flight now (APS-125).
    fn attention(&self) -> Option<fast::Attention> {
        match (&self.flight, &self.cruise) {
            (Some(flight), _) => Some(flight.attention()),
            (None, Some(cruise)) => Some(cruise.attention()),
            (None, None) => None,
        }
    }

    /// Starts a fast-forward to two minutes before the flight's next step (APS-125), at ×1 when
    /// it ends, or says why there is none.
    fn fast_forward(&mut self) {
        let next = match (&self.flight, &self.cruise) {
            (Some(flight), _) => flight.next_step(),
            (None, Some(cruise)) => cruise.next_step(),
            (None, None) => return,
        };
        match next {
            Ok(step) => {
                self.time.reset();
                self.fast = Some(FastForward {
                    step,
                    start: self.attention().unwrap_or_default(),
                });
            }
            Err(why) => self.notice = Some(format!("no fast-forward now: {}", why.text())),
        }
    }

    /// Ends a fast-forward: real time, running.
    fn end_fast(&mut self) {
        self.fast = None;
        self.time.reset();
    }

    /// Runs a fast-forward's steps while `more` says there is real time left (asked every
    /// [`FAST_CHECK`] steps): stops at its stop time with a notice naming the step, or sooner when
    /// something needs the player, the debrief opens or the flight is left. The steps taken.
    fn run_fast(&mut self, mut more: impl FnMut() -> bool) -> u64 {
        let mut taken = 0;
        while let Some((stop, start)) = self.fast.as_ref().map(|f| (f.step.stop(), f.start)) {
            let now = match self.flight_get() {
                Some(now) if !self.debrief && self.screen != Screen::Missions => now,
                _ => {
                    self.fast = None;
                    break;
                }
            };
            if now >= stop {
                let name = self.fast.take().map(|f| f.step.name).unwrap_or_default();
                self.notice = Some(format!("{name} in 2:00"));
                self.end_fast();
                break;
            }
            match (&mut self.flight, &mut self.cruise) {
                (Some(flight), _) => flight.step(),
                (None, Some(cruise)) => cruise.step(),
                (None, None) => {}
            }
            taken += 1;
            self.steps += 1;
            if let Some(why) = self.attention().and_then(|a| start.needs_player(&a)) {
                self.notice = Some(format!("fast-forward stopped: {}", why.text()));
                self.end_fast();
                break;
            }
            if taken % FAST_CHECK == 0 && !more() {
                break;
            }
        }
        taken
    }

    /// Saves the flight in its one slot (APS-74), saying so in the header.
    fn save_flight(&mut self) {
        let recording = match (&self.flight, &self.cruise) {
            (Some(flight), _) => flight.recording(),
            (None, Some(cruise)) => cruise.recording(),
            (None, None) => return,
        };
        let Some(path) = &self.flight_file else {
            self.notice = Some(
                "could not save the flight: no configuration folder (HOME or APPDATA is not set)"
                    .into(),
            );
            return;
        };
        self.notice = Some(match settings::write_flight(path, recording) {
            Ok(()) => {
                self.saved = Some(Ok(recording.clone()));
                format!("flight saved at GET {}; l resumes it", recording.get())
            }
            Err(e) => e,
        });
    }

    /// Resumes the saved flight in the cockpit, the player at the controls (APS-74).
    fn resume_flight(&mut self) {
        let recording = match &self.saved {
            None => {
                self.notice = Some("no saved flight: w saves one in flight".into());
                return;
            }
            Some(Err(e)) => {
                self.notice = Some(e.clone());
                return;
            }
            Some(Ok(recording)) => recording,
        };
        if recording.options.phase.command_module() {
            let cruise = Cruise::resume(recording);
            self.options = cruise.options();
            self.debrief = false;
            self.debriefed = cruise.outcome().is_some();
            self.notice = Some(format!("flight resumed at GET {}", cruise.get()));
            self.guide = Guide::default();
            self.cruise = Some(Box::new(cruise));
            self.flight = None;
            self.screen = Screen::Cockpit;
            self.view = View::default();
            return;
        }
        let flight = Flight::resume(recording);
        self.switches = Switches {
            mode: if flight.sim.crew().mode_select_pgncs {
                ModeSelect::Pgncs
            } else {
                ModeSelect::LandingRadar
            },
            ..Switches::default()
        };
        self.options = flight.options();
        self.debrief = false;
        self.debriefed = flight.at_rest().is_some_and(|rest| rest >= DEBRIEF_AFTER);
        self.notice = Some(format!("flight resumed at GET {}", flight.get()));
        self.guide = Guide::default();
        self.flight = Some(Box::new(flight));
        self.cruise = None;
        self.screen = Screen::Cockpit;
        self.view = View::default();
    }

    /// Opens the debugger when the computer halts at a breakpoint (APS-88), and the debrief by
    /// itself once the LM has rested 10 s on the surface, once a flight.
    fn watch(&mut self) {
        if self.debug.is_none()
            && let Some(flight) = &self.flight
            && flight.halted()
        {
            let at = flight
                .luminary()
                .and_then(|l| l.computer().location())
                .map_or_else(String::new, |at| format!(" at {at}"));
            self.debug = Some(Debugger {
                input: None,
                notice: Some(format!("halted{at}: the flight holds still")),
            });
        }
        if let Some(flight) = &self.flight
            && !self.debriefed
            && flight.at_rest().is_some_and(|rest| rest >= DEBRIEF_AFTER)
        {
            self.debrief = true;
            self.debriefed = true;
        }
        if let Some(cruise) = &self.cruise
            && !self.debriefed
            && cruise.outcome().is_some()
        {
            self.debrief = true;
            self.debriefed = true;
        }
    }

    /// A key on the debrief: `r` replays the flight, Esc goes back to it; theme, help and quit
    /// work besides.
    fn debrief_key(&mut self, code: KeyCode) -> Flow {
        match code {
            KeyCode::Char('r') if !self.help => {
                if let Some(flight) = &self.flight {
                    self.guide = Guide::default();
                    self.flight = Some(Box::new(Flight::replaying(flight.recording())));
                    self.debrief = false;
                    self.debriefed = false;
                }
                if let Some(cruise) = &self.cruise {
                    self.guide = Guide::default();
                    self.cruise = Some(Box::new(Cruise::replaying(cruise.recording())));
                    self.debrief = false;
                    self.debriefed = false;
                }
            }
            KeyCode::Esc if !self.help => self.debrief = false,
            _ => match keys::action(code, self.view) {
                Some(Action::Quit) if self.help && code == KeyCode::Esc => self.help = false,
                Some(Action::Quit) => return Flow::Quit,
                Some(Action::Help) => self.help = !self.help,
                Some(Action::Theme) => {
                    self.look.flavor = self.look.flavor.next();
                    return Flow::Save(Setting::Theme(self.look.flavor));
                }
                Some(Action::Hints) => {
                    self.look.hints = !self.look.hints;
                    return Flow::Save(Setting::Hints(self.look.hints));
                }
                _ => {}
            },
        }
        Flow::Continue
    }

    /// A key on the mission select screen: arrows choose, Enter launches a phase that can be
    /// flown; only theme, help and quit work besides, so that no key reaches the computer.
    fn select_key(&mut self, code: KeyCode) -> Flow {
        let phases = self.options.mission.phases();
        let last = phases.len() - 1;
        match code {
            KeyCode::Up | KeyCode::Char('k') if !self.help => {
                self.chosen = self.chosen.saturating_sub(1);
            }
            KeyCode::Down | KeyCode::Char('j') if !self.help => {
                self.chosen = (self.chosen + 1).min(last);
            }
            KeyCode::Enter if !self.help => {
                let cruise = match self.chosen {
                    LAUNCH => Some(FlightPhase::Launch),
                    TRANSLUNAR => Some(FlightPhase::Translunar),
                    LUNAR_ORBIT => Some(FlightPhase::LunarOrbit),
                    ENTRY => Some(FlightPhase::Entry),
                    _ => None,
                };
                if let (true, Some(phase)) = (phases[self.chosen].flyable(), cruise) {
                    self.guide = Guide::default();
                    self.cruise = Some(Box::new(Cruise::new(Options {
                        phase,
                        ..self.options
                    })));
                    self.flight = None;
                    self.debrief = false;
                    self.debriefed = false;
                    self.screen = Screen::Cockpit;
                    self.view = View::default();
                } else if phases[self.chosen].flyable() {
                    let phase = match self.chosen {
                        ASCENT => FlightPhase::Ascent,
                        RENDEZVOUS => FlightPhase::Rendezvous,
                        UNDOCKING => FlightPhase::Undocking,
                        SURFACE => FlightPhase::Surface,
                        _ => FlightPhase::Descent,
                    };
                    let mut flight = Flight::new(Options {
                        phase,
                        ..self.options
                    });
                    flight.crew_mut().mode_select_pgncs = self.switches.mode == ModeSelect::Pgncs;
                    self.guide = Guide::default();
                    self.flight = Some(Box::new(flight));
                    self.cruise = None;
                    self.debrief = false;
                    self.debriefed = false;
                    self.screen = Screen::Cockpit;
                    self.view = View::default();
                }
            }
            KeyCode::Char('a') if !self.help => self.options.alarms = !self.options.alarms,
            KeyCode::Char('b') if !self.help => self.options.boulders = !self.options.boulders,
            KeyCode::Char('f') if !self.help => self.options.fuel = self.options.fuel.next(),
            KeyCode::Char('c') if !self.help => {
                self.options.computer = self.options.computer.next()
            }
            KeyCode::Char('m') if !self.help => self.options.mission = self.options.mission.next(),
            KeyCode::Char('u') if !self.help && self.options.mission.descent().update.is_some() => {
                self.options.site_update = !self.options.site_update;
            }
            KeyCode::Char('l') if !self.help => self.resume_flight(),
            _ => match keys::action(code, self.view) {
                Some(Action::Quit) if self.help && code == KeyCode::Esc => self.help = false,
                Some(Action::Quit) => return Flow::Quit,
                Some(Action::Help) => self.help = !self.help,
                Some(Action::Theme) => {
                    self.look.flavor = self.look.flavor.next();
                    return Flow::Save(Setting::Theme(self.look.flavor));
                }
                Some(Action::Hints) => {
                    self.look.hints = !self.look.hints;
                    return Flow::Save(Setting::Hints(self.look.hints));
                }
                _ => {}
            },
        }
        Flow::Continue
    }

    /// A key while the reference is open: it edits the filter, scrolls, or closes.
    fn search_key(&mut self, code: KeyCode) {
        let side = layout::side(self.area);
        let page = usize::from(side.height.saturating_sub(4)).max(1);
        let Some(search) = &mut self.search else {
            return;
        };
        match code {
            KeyCode::Esc => self.search = None,
            KeyCode::Char(c) => {
                search.query.push(c);
                search.offset = 0;
            }
            KeyCode::Backspace => {
                search.query.pop();
                search.offset = 0;
            }
            KeyCode::Up => search.offset = search.offset.saturating_sub(1),
            KeyCode::PageUp => search.offset = search.offset.saturating_sub(page),
            KeyCode::Down | KeyCode::PageDown => {
                let step = if code == KeyCode::Down { 1 } else { page };
                let theme = Theme::default();
                let max = ReferencePanel::new(&theme, &self.tables)
                    .query(&search.query)
                    .max_offset(side);
                search.offset = (search.offset + step).min(max);
            }
            _ => {}
        }
    }

    /// A key while the debugger is open (APS-88): it steps, halts or runs the computer, sets
    /// breakpoints, or closes the debugger, letting the computer run.
    fn debug_key(&mut self, code: KeyCode) {
        let Some(debug) = &mut self.debug else {
            return;
        };
        let computer = self
            .flight
            .as_mut()
            .and_then(|f| f.luminary_mut())
            .map(|l| l.computer_mut());
        if let Some(input) = &mut debug.input {
            match code {
                KeyCode::Esc => debug.input = None,
                KeyCode::Char(c) => input.push(c),
                KeyCode::Backspace => {
                    input.pop();
                }
                KeyCode::Enter => {
                    let text = debug.input.take().unwrap_or_default();
                    let text = text.trim();
                    let source = SourceMap::luminary099();
                    let at = text.parse::<Location>().ok().or_else(|| {
                        source.label(text).map(|l| Location {
                            bank: l.bank,
                            offset: l.offset,
                        })
                    });
                    debug.notice = Some(match (at, computer) {
                        (Some(at), Some(computer)) => {
                            let name = source
                                .line(at.bank, at.offset)
                                .and_then(|l| l.label())
                                .map_or_else(String::new, |label| format!(" ({label})"));
                            if computer.toggle_breakpoint(at) {
                                format!("breakpoint at {at}{name}")
                            } else {
                                format!("breakpoint at {at}{name} removed")
                            }
                        }
                        (None, _) => format!("no such address or label: {text}"),
                        (Some(_), None) => "no emulated computer".into(),
                    });
                }
                _ => {}
            }
            return;
        }
        debug.notice = None;
        match code {
            KeyCode::Esc | KeyCode::Char('g') => {
                if let Some(computer) = computer
                    && computer.halted()
                {
                    computer.resume();
                }
                self.debug = None;
            }
            KeyCode::Char(':') => debug.input = Some(String::new()),
            KeyCode::Char(c) => {
                let Some(computer) = computer else {
                    return;
                };
                match c {
                    's' => computer.single_step(),
                    ' ' if computer.halted() => computer.resume(),
                    ' ' => computer.halt(),
                    'b' => {
                        debug.notice = Some(match computer.location() {
                            Some(at) if computer.toggle_breakpoint(at) => {
                                format!("breakpoint at {at}")
                            }
                            Some(at) => format!("breakpoint at {at} removed"),
                            None => "no breakpoint in erasable memory".into(),
                        });
                    }
                    'x' => computer.clear_breakpoints(),
                    _ => {}
                }
            }
            _ => {}
        }
    }

    /// Presses a DSKY key: shown pressed, and sent to the computer.
    fn press(&mut self, key: Key) -> Flow {
        self.pressed = Some((key, self.elapsed));
        Flow::Keypad(key.input())
    }

    /// The DSKY key drawn under a click, if the keypad is on screen and not under the help.
    fn key_under(&self, column: u16, row: u16) -> Option<Key> {
        if self.help {
            return None;
        }
        if (self.search.is_some() || self.debug.is_some())
            && layout::side(self.area).contains((column, row).into())
        {
            return None;
        }
        let dsky = match self.screen {
            Screen::Cockpit => layout::cockpit(self.area, self.view, self.hints_shown())?.dsky?,
            Screen::Dsky => layout::sandbox(self.area, self.hints_shown())?.dsky,
            Screen::Missions => return None,
        };
        let inner = Panel::new(&Theme::default(), "").block().inner(dsky);
        key_at(inner, column, row)
    }

    /// The key to draw pressed now.
    fn pressed_now(&self) -> Option<Key> {
        self.pressed
            .filter(|&(_, at)| self.elapsed.saturating_sub(at) < PRESSED)
            .map(|(key, _)| key)
    }
}

/// Renders the screen (the cockpit or the DSKY sandbox) for the terminal size, then the help if
/// open, then maps the colours to the terminal's depth.
fn draw(frame: &mut Frame, app: &App) {
    let look = app.look;
    let t = Theme::new(look.flavor)
        .with_nerd_font(look.nerd_font)
        .with_cell_ratio(app.cell_ratio.unwrap_or(DEFAULT_CELL_RATIO));
    let area = frame.area();
    let buf = frame.buffer_mut();
    buf.set_style(area, Style::new().bg(t.crust).fg(t.text));
    match app.screen {
        Screen::Missions => missions(buf, &t, area, app),
        Screen::Dsky => sandbox(buf, &t, area, app),
        Screen::Cockpit => match (&app.flight, &app.cruise) {
            (Some(flight), _) if app.debrief => debrief(buf, &t, area, app, flight),
            (None, Some(cruise)) if app.debrief => cruise_debrief(buf, &t, area, app, cruise),
            _ => cockpit(buf, &t, area, app),
        },
    }
    if let Some(search) = &app.search {
        ReferencePanel::new(&t, &app.tables)
            .query(&search.query)
            .offset(search.offset)
            .render(layout::side(area), buf);
    }
    if let Some(debug) = &app.debug {
        let computer = app
            .flight
            .as_ref()
            .and_then(|f| f.luminary())
            .map(|l| l.computer());
        DebuggerPanel::new(&t, computer, SourceMap::luminary099())
            .input(debug.input.as_deref())
            .notice(debug.notice.as_deref())
            .render(layout::side(area), buf);
    }
    if app.help {
        // The optics keys in the cruise, the crew's elsewhere (the LM's, or the CM's roll in
        // the entry).
        let hidden = match &app.cruise {
            Some(c) if !c.is_entry() => "Crew",
            _ => "Optics",
        };
        let sections: Vec<_> = keys::sections()
            .into_iter()
            .filter(|s| s.heading != hidden)
            .collect();
        HelpOverlay::new(&t, "Help", &sections).render(area, buf);
    }
    reduce(buf, look.depth);
}

/// The footer entries: the reference's keys while it is open, else those of the focus.
fn footer(app: &App) -> Vec<Hint<'static>> {
    if app.search.is_some() && !app.help {
        keys::REFERENCE_FOOTER.to_vec()
    } else if app.debug.is_some() && !app.help {
        keys::DEBUG_FOOTER.to_vec()
    } else {
        keys::footer(app.help, app.view)
    }
}

/// The mission select screen: header, the phases and briefing, and its keys; the too-small
/// message below the cockpit's minimum.
fn missions(buf: &mut Buffer, t: &Theme, area: Rect, app: &App) {
    if Mode::of(area.as_size()) == Mode::TooSmall {
        TooSmall::new(t).render(area, buf);
        return;
    }
    let [header, main, footer] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Min(0),
        Constraint::Length(1),
    ])
    .areas(area);
    let name = Pill::new(t, "APOLLOSIM")
        .fg(t.crust)
        .bg(t.mauve)
        .outside(t.crust);
    let x = header.x + 1;
    let width = name.width();
    name.render(Rect { x, ..header }.intersection(header), buf);
    let stage = format!("mission select · v{}", env!("CARGO_PKG_VERSION"));
    put(
        buf,
        header,
        x + width + 1,
        &stage,
        Style::new().fg(t.subtext1),
    );
    let flavor = app.look.flavor.name();
    let flavor_width = u16::try_from(flavor.chars().count()).unwrap_or(0);
    let fx = header.right().saturating_sub(flavor_width + 1);
    put(buf, header, fx, flavor, Style::new().fg(t.lavender));
    if let Some(notice) = &app.notice {
        let x = x + width + 1 + u16::try_from(stage.chars().count()).unwrap_or(0);
        put(
            buf,
            header,
            x,
            &format!(" · {notice}"),
            Style::new().fg(t.peach),
        );
    }
    let o = app.options;
    let saved = match &app.saved {
        Some(Ok(recording)) => format!("GET {}", recording.get()),
        Some(Err(_)) => "unreadable".into(),
        None => String::new(),
    };
    let mut options = vec![
        ("a", "alarms", if o.alarms { "on" } else { "off" }),
        ("b", "boulders", if o.boulders { "on" } else { "off" }),
        ("f", "fuel margin", o.fuel.name()),
        ("c", "computer", o.computer.name()),
        ("m", "mission", o.mission.name()),
    ];
    if o.mission.descent().update.is_some() {
        options.push(("u", "site update", if o.site_update { "on" } else { "off" }));
    }
    if app.saved.is_some() {
        options.push(("l", "saved flight", &saved));
    }
    MissionSelect::new(t, o.mission.phases(), app.chosen)
        .mission(o.mission)
        .options(&options)
        .render_cached(main, buf, &mut app.art.borrow_mut());
    let hints = if app.help {
        keys::footer(true, app.view)
    } else {
        keys::SELECT_FOOTER.to_vec()
    };
    KeyHints::new(t, &hints).render(footer, buf);
}

/// The debrief of `flight`: header, charts and summary, and its keys; the too-small message
/// below the cockpit's minimum.
fn debrief(buf: &mut Buffer, t: &Theme, area: Rect, app: &App, flight: &Flight) {
    if Mode::of(area.as_size()) == Mode::TooSmall {
        TooSmall::new(t).render(area, buf);
        return;
    }
    let [header, main, footer] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Min(0),
        Constraint::Length(1),
    ])
    .areas(area);
    let name = Pill::new(t, "APOLLOSIM")
        .fg(t.crust)
        .bg(t.mauve)
        .outside(t.crust);
    let x = header.x + 1;
    let width = name.width();
    name.render(Rect { x, ..header }.intersection(header), buf);
    let mission = flight.options().mission;
    let stage = format!(
        "{} · {} · debrief · GET {}",
        mission.name(),
        phase_name(flight),
        flight.get()
    );
    put(
        buf,
        header,
        x + width + 1,
        &stage,
        Style::new().fg(t.subtext1),
    );
    let ascent = flight.options().ascent().is_some();
    let rendezvous = flight.options().rendezvous().is_some();
    // No RCS reading was called in Apollo 11's rendezvous.
    let fuel = if rendezvous || flight.undocking().is_some() || flight.stay().is_some() {
        vec![]
    } else {
        fuel_profile_of(mission, ascent)
    };
    let mut view = DebriefView::new(t, flight.trace(), Debrief::of(flight), &fuel)
        .mission(mission)
        .ascent(ascent)
        .replay(flight.is_replay());
    if rendezvous {
        view = view.rendezvous(flight.burns());
    }
    if let Some(ground) = flight.undocking() {
        view = view.undocking(ground.burn, ground.end_miss);
    }
    if let Some(stay) = flight.stay() {
        view = view.surface(&stay.alignments, stay.final_misalignment);
    }
    view.render(main, buf);
    let hints = if app.help {
        keys::footer(true, app.view)
    } else {
        keys::DEBRIEF_FOOTER.to_vec()
    };
    KeyHints::new(t, &hints).render(footer, buf);
}

/// The DSKY sandbox: one DSKY panel, centred, and the key hints (without the view switch, which
/// does nothing here).
fn sandbox(buf: &mut Buffer, t: &Theme, area: Rect, app: &App) {
    let Some(s) = layout::sandbox(area, app.hints_shown()) else {
        TooSmall::sandbox(t).render(area, buf);
        return;
    };
    let hints: Vec<_> = footer(app).into_iter().filter(|h| h.key != "tab").collect();
    KeyHints::new(t, &hints).render(s.footer, buf);
    if let Some(next) = s.next {
        NextLine::new(t, app.guide.hint()).render(next, buf);
    }
    // No header here: the pause shows in the title, in words.
    let title = if app.time.is_paused() {
        "DSKY SANDBOX · LGC · PAUSED"
    } else {
        "DSKY SANDBOX · LGC"
    };
    dsky_panel(buf, t, s.dsky, title, true, app);
}

/// The DSKY in a panel titled `title`.
fn dsky_panel(buf: &mut Buffer, t: &Theme, area: Rect, title: &str, focused: bool, app: &App) {
    let panel = Panel::new(t, title).accent(t.green).focused(focused);
    let inner = panel.block().inner(area);
    panel.render(area, buf);
    Dsky::new(t, &app.dsky)
        .blink_on(blink_on(app.elapsed))
        .pressed(app.pressed_now())
        .render(inner, buf);
}

/// In phase 04 (APS-123), Columbia's range and the manual throttle, for the header.
fn undocking_status(flight: &Flight) -> String {
    if flight.undocking().is_none() {
        return String::new();
    }
    let range = flight.relative().map_or(0.0, |r| r.range) / 0.3048;
    let throttle = flight.sim.crew().throttle * 100.0;
    format!(" · Columbia {range:.0} ft · throttle {throttle:.0}%")
}

/// The phase flown, for the header.
fn phase_name(flight: &Flight) -> &'static str {
    match flight.options().phase {
        FlightPhase::Ascent => "ascent to orbit",
        FlightPhase::Rendezvous => "rendezvous",
        FlightPhase::Descent => "powered descent",
        FlightPhase::Translunar => "translunar injection",
        FlightPhase::Entry => "entry",
        FlightPhase::LunarOrbit => "lunar orbit insertion",
        FlightPhase::Undocking => "undocking and DOI",
        FlightPhase::Surface => "lunar surface",
        FlightPhase::Launch => "launch and Earth orbit",
    }
}

/// The cockpit for the terminal size, or the too-small message.
fn cockpit(buf: &mut Buffer, t: &Theme, area: Rect, app: &App) {
    match layout::cockpit(area, app.view, app.hints_shown()) {
        None => TooSmall::new(t).render(area, buf),
        Some(c) => {
            header(buf, t, &c, app);
            let hints = footer(app);
            KeyHints::new(t, &hints).render(c.footer, buf);
            if let Some(next) = c.next {
                NextLine::new(t, app.guide.hint()).render(next, buf);
            }
            if let Some(flight) = &app.flight {
                instruments(buf, t, &c, app, flight);
                return;
            }
            if let Some(cruise) = &app.cruise {
                cruise_instruments(buf, t, &c, app, cruise);
                return;
            }
            if let Some(window) = c.window {
                let panel = Panel::new(t, "CDR window · pre-flight")
                    .accent(t.blue)
                    .focused(app.view == View::Window);
                let inner = panel.block().inner(window);
                panel.render(window, buf);
                preflight(buf, t, inner, app);
            }
            if let Some(dsky) = c.dsky {
                dsky_panel(buf, t, dsky, "DSKY · LGC", app.view == View::Dsky, app);
            }
            placeholder(buf, t, c.fdai, "FDAI", t.lavender, "APS-60", false);
            placeholder(
                buf,
                t,
                c.tapes,
                "ALT · ALT RATE",
                t.sapphire,
                "APS-60",
                false,
            );
            placeholder(buf, t, c.propulsion, "PROPULSION", t.peach, "APS-40", false);
            placeholder(buf, t, c.log, "MISSION LOG", t.mauve, "APS-70", false);
        }
    }
}

/// The cockpit in flight: the commander's window, the DSKY, the FDAI, the tapes and the
/// cross-pointer, the propulsion panel and the mission log, all read from `flight`.
fn instruments(buf: &mut Buffer, t: &Theme, c: &Cockpit, app: &App, flight: &Flight) {
    let sim = &flight.sim;
    let state = sim.state();
    let commands = sim.commands();
    let sensors = sim.sensors();
    let dps = &sim.model().inner().inner().0;
    let aps = &sim.model().inner().inner().1.0;
    let ascent = flight.options().ascent();
    let rendezvous = flight.options().rendezvous().is_some();
    // The ascent stage flies the ascent and the rendezvous.
    let ascent_stage = ascent.is_some() || rendezvous;
    let get = flight.get().elapsed().as_secs_f64();
    // The dust the engine raises: the descent engine's; the ascent engine's only at lift-off.
    let actual = match ascent_stage {
        true if aps.is_on() && sim.on_surface() => 1.0,
        true => 0.0,
        false => dps.thrust() / RATED_THRUST,
    };
    let mut pixels = app.pixels.borrow_mut();
    if let (Some(window), Some(aot)) = (c.window, flight.aot().filter(|_| app.aot_view)) {
        let panel = Panel::new(t, "AOT · 60° · LMP's telescope")
            .accent(t.green)
            .focused(app.view == View::Window);
        let inner = panel.block().inner(window);
        panel.render(window, buf);
        let field = flight.aot_field();
        let nearest = field
            .iter()
            .filter(|s| s.number.is_some())
            .min_by(|a, b| a.separation.total_cmp(&b.separation))
            .and_then(|s| s.number)
            .map(|n| {
                let name = apollosim_sim::surface::NAMES[usize::from(n) - 1];
                format!("{name} ({n})")
            });
        let scene = AotScene {
            detent: (aot.detent, aot.detent_name()),
            azimuth: aot.axis().0.to_degrees(),
            cursor: aot.cursor,
            spiral: aot.spiral,
            coarse: aot.coarse,
            stars: &field,
            nearest: nearest.as_deref(),
        };
        AotView::new(t, scene).render(inner, buf, &mut pixels);
    } else if let Some(window) = c.window {
        let panel = Panel::new(t, "CDR window")
            .accent(t.blue)
            .focused(app.view == View::Window);
        let inner = panel.block().inner(window);
        panel.render(window, buf);
        let catalogue = stars(get);
        let mut view =
            CommanderWindow::new(t, sim.terrain(), state.position, state.attitude, sun())
                .sky(sky(get), &catalogue)
                .shadow()
                .dust(actual, get);
        if let Some(burn) = flight.simplified().and_then(|lgc| lgc.burn.as_ref()) {
            let [x, y, z] = burn.landing.site;
            view = view.site(Vec3::new(x, y, z));
        }
        if let Some(csm) = sim.target() {
            view = view.target(csm.position);
        }
        view.render(inner, buf, &mut pixels);
    }
    if let Some(dsky) = c.dsky {
        dsky_panel(buf, t, dsky, "DSKY · LGC", app.view == View::Dsky, app);
    }
    let fdai = instrument(buf, t, c.fdai, "FDAI", t.lavender);
    let r = state.rates;
    Fdai::new(
        t,
        FdaiReading {
            cdu: sensors.imu.cdu,
            rates: [r.x, r.y, r.z],
            needles: commands.needles,
            scale: RateScale::Fine,
        },
    )
    .render(fdai, buf, &mut pixels);
    let title = if rendezvous {
        "RNG · RNG RT · X-POINTER"
    } else {
        "ALT · ALT RATE · X-POINTER"
    };
    let tapes = instrument(buf, t, c.tapes, title, t.sapphire);
    let [meter, pointer] = Layout::horizontal([Constraint::Length(19), Constraint::Fill(1)])
        .spacing(1)
        .areas(tapes);
    let s = app.switches;
    // In the rendezvous, the rendezvous radar's range and range rate (APS-103).
    let reading = if rendezvous {
        TapeReading::rendezvous(&sensors.rendezvous_radar)
    } else {
        TapeReading::select(s.mode, &sensors.radar, commands.altitude_meter)
    };
    TapeMeter::new(t, reading).render(meter, buf, &mut pixels);
    CrossPointer::new(
        t,
        CrossPointerReading::select(s.mode, s.pointer, &sensors.radar, commands.cross_pointer),
    )
    .render(pointer, buf, &mut pixels);
    let propulsion = instrument(buf, t, c.propulsion, "PROPULSION", t.peach);
    let reading = match ascent_stage {
        true => PropulsionReading::ascent(
            state.masses.ascent / apollosim_sim::aps::LOADED * 100.0,
            aps.is_on(),
            rcs::quantity(state.masses.rcs),
        ),
        false => PropulsionReading::new(
            &dps.propellant(state),
            s.monitor,
            // The manual throttle sums with the computer's command (APS-123).
            commands.thrust.max(sim.crew().throttle),
            actual,
            rcs::quantity(state.masses.rcs),
            dps.low_level(),
        ),
    };
    PropulsionPanel::new(t, reading).render(propulsion, buf);
    let log = instrument(buf, t, c.log, "MISSION LOG", t.mauve);
    let lines = if ascent_stage {
        ascent_log_lines(flight.events.events())
    } else {
        log_lines(flight.events.events())
    };
    let entries: Vec<Entry> = lines.iter().map(|l| l.entry()).collect();
    Timeline::new(t, &entries).render(log, buf);
}

/// The cockpit in the translunar cruise (APS-104): the map of the trajectory in the window, the
/// command module's DSKY, the FDAI, the PAD, the SPS and EMS panel and the mission log.
fn cruise_instruments(buf: &mut Buffer, t: &Theme, c: &Cockpit, app: &App, cruise: &Cruise) {
    use apollosim_sim::{csm, earth::NM, ephemeris};
    let world = &cruise.world;
    let get = world.get();
    let mut pixels = app.pixels.borrow_mut();
    if let Some(window) = c.window
        && app.window != CruiseWindow::Map
    {
        use apollosim_sim::optics::{self, SEXTANT_FIELD, TELESCOPE_FIELD};
        let (title, field) = match app.window {
            CruiseWindow::Sextant => ("SEXTANT · 1.8° · 28×", SEXTANT_FIELD),
            _ => ("TELESCOPE · 60° · 1×", TELESCOPE_FIELD),
        };
        let panel = Panel::new(t, title)
            .accent(t.green)
            .focused(app.view == View::Window);
        let inner = panel.block().inner(window);
        panel.render(window, buf);
        let o = world.optics;
        let seen = optics::view(&o, world.state.attitude, world.state.position, get, field);
        let scene = OpticsScene {
            field,
            seen: &seen,
            shaft: o.shaft,
            trunnion: o.trunnion,
            mode: o.mode,
        };
        OpticsView::new(t, scene).render(inner, buf, &mut pixels);
    } else if let (Some(window), true) = (c.window, cruise.is_entry()) {
        use apollosim_sim::cruise::reentry;
        let panel = Panel::new(t, "GROUND TRACK · to the splash target")
            .accent(t.blue)
            .focused(app.view == View::Window);
        let inner = panel.block().inner(window);
        panel.render(window, buf);
        let track: Vec<(f64, f64)> = cruise
            .trace()
            .iter()
            .map(|s| reentry::ground(s.position, s.get))
            .collect();
        let scene = EntryScene {
            track: &track,
            craft: reentry::ground(world.state.position, get),
            target: reentry::TARGET,
            apollo: reentry::APOLLO_11_LANDING,
        };
        EntryMap::new(t, scene).render(inner, buf, &mut pixels);
    } else if let (Some(window), true) = (c.window, cruise.is_launch()) {
        let panel = Panel::new(t, "SATURN V · boost and orbit")
            .accent(t.peach)
            .focused(app.view == View::Window);
        let inner = panel.block().inner(window);
        panel.render(window, buf);
        if let Some(r) = apollosim_sim::cruise::launch::reading(world) {
            let orbit = world.saturn.as_ref().and_then(|s| s.cutoff).map(|_| {
                let s = &world.state;
                let (ha, hp) = apollosim_sim::cruise::launch::apsides(s.position, s.velocity);
                (ha / NM, hp / NM)
            });
            let reading = BoostReading {
                stage: r.stage.name(),
                engines: r.engines,
                altitude: r.altitude / NM,
                velocity: r.velocity / 0.3048,
                altitude_rate: r.altitude_rate / 0.3048,
                acceleration: r.acceleration,
                abort_mode: r.abort_mode,
                next: r.next.map(|(event, at)| (event.name(), at - get)),
                orbit,
            };
            BoostPanel::new(t, reading).render(inner, buf);
        }
    } else if let (Some(window), true) = (c.window, cruise.is_lunar()) {
        use apollosim_sim::cruise::lunar;
        let panel = Panel::new(t, "LUNAR ORBIT · from the orbit's pole")
            .accent(t.blue)
            .focused(app.view == View::Window);
        let inner = panel.block().inner(window);
        panel.render(window, buf);
        // The plane of the orbit now, seen from its pole: x towards the Earth's side.
        let (r, v) = lunar::relative(world.state.position, world.state.velocity, get);
        let pole = r.cross(v);
        let n = pole * (1.0 / pole.norm().max(1.0));
        let earth = ephemeris::moon(get) * -1.0;
        let earth_in = earth - n * earth.dot(n);
        let x = if earth_in.norm() > 1.0 {
            earth_in * (1.0 / earth_in.norm())
        } else {
            r * (1.0 / r.norm())
        };
        let y = n.cross(x);
        let flat = |p: Vec3| [p.dot(x), p.dot(y)];
        let trail: Vec<[f64; 2]> = cruise
            .trace()
            .iter()
            .map(|s| flat(lunar::relative(s.position, Vec3::default(), s.get).0))
            .collect();
        let scene = LunarScene {
            trail: &trail,
            craft: flat(r),
            radius: apollosim_agc::simplified::cmc::MOON_RADIUS,
            earth: [1.0, 0.0],
        };
        LunarMap::new(t, scene).render(inner, buf, &mut pixels);
    } else if let Some(window) = c.window {
        let panel = Panel::new(t, "TRAJECTORY · Earth–Moon plane")
            .accent(t.blue)
            .focused(app.view == View::Window);
        let inner = panel.block().inner(window);
        panel.render(window, buf);
        // The plane of the Moon's orbit at the end, seen from its north: x towards the Moon.
        let end = apollosim_sim::cruise::world::END.as_secs_f64();
        let aim = ephemeris::moon(end);
        let normal = aim.cross(ephemeris::moon_velocity(end));
        let x = aim * (1.0 / aim.norm());
        let n = normal * (1.0 / normal.norm());
        let y = n.cross(x);
        let flat = |p: Vec3| [p.dot(x), p.dot(y)];
        let trail: Vec<[f64; 2]> = cruise.trace().iter().map(|s| flat(s.position)).collect();
        let scene = CruiseScene {
            trail: &trail,
            craft: flat(world.state.position),
            moon: flat(ephemeris::moon(get)),
            moon_at_end: flat(aim),
        };
        CruiseMap::new(t, scene).render(inner, buf, &mut pixels);
    }
    if let Some(dsky) = c.dsky {
        dsky_panel(buf, t, dsky, "DSKY · CMC", app.view == View::Dsky, app);
    }
    let fdai = instrument(buf, t, c.fdai, "FDAI", t.lavender);
    let r = world.state.rates;
    Fdai::new(
        t,
        FdaiReading {
            cdu: world.sensors.imu.cdu,
            rates: [r.x, r.y, r.z],
            needles: world.commands.needles,
            scale: RateScale::Fine,
        },
    )
    .render(fdai, buf, &mut pixels);
    if cruise.is_entry() {
        entry_instruments(buf, t, c, cruise);
        return;
    }
    let pad = instrument(buf, t, c.tapes, "MANEUVER PAD", t.sapphire);
    let lines: Vec<Line> = match cruise.current_pad() {
        Some(p) => {
            let tig = apollosim_sim::time::SimClock::at(p.plan.tig);
            let dv = p.dv_ft();
            vec![
                Line::from(format!("{} · SPS/G&N", p.plan.name)).fg(t.sapphire),
                Line::from(format!("GETI {tig}")),
                Line::from(format!(
                    "N81 {:+07.1} {:+07.1} {:+07.1}",
                    dv[0], dv[1], dv[2]
                )),
                Line::from(format!("ΔVT {:.1} ft/s · {:.1} s", p.dvt(), p.burn_time)),
                match p.orbit {
                    Some((ha, hp)) => {
                        Line::from(format!("HA {:.1} · HP {:.1} n.mi.", ha / NM, hp / NM))
                    }
                    None => Line::from(format!("HP {:.1} n.mi.", p.pericynthion.0 / NM)),
                }
                .fg(t.subtext0),
            ]
        }
        None => vec![
            Line::from("No PAD").fg(t.subtext0),
            Line::from(match cruise.jump_target() {
                Some(_) => "j jumps to the next event",
                None => "no jump now",
            })
            .fg(t.subtext0),
        ],
    };
    Paragraph::new(lines).render(pad, buf);
    let propulsion = instrument(buf, t, c.propulsion, "SPS · EMS", t.peach);
    let (earth, moon) = world.distances();
    let docked = world.docked();
    let reading = CruiseReading {
        sps: if docked {
            world.state.masses.descent / csm::SPS_LOADED * 100.0
        } else {
            100.0
        },
        rcs: if docked {
            (world.state.masses.rcs[0] + world.state.masses.rcs[1]) / csm::RCS_LOADED * 100.0
        } else {
            100.0
        },
        // In the launch the S-IVB burns only after the S-II's cutoff, and the EMS waits for TLI.
        engine: world.burning()
            && !(cruise.is_launch()
                && cruise.get().elapsed().as_secs_f64() < apollosim_sim::saturn::S2_CUTOFF),
        sivb: !docked,
        ems: if cruise.is_launch() {
            0.0
        } else {
            cruise.ems()
        },
        earth: earth / NM,
        moon: moon / NM,
        speed: world.state.velocity.norm() / 0.3048,
    };
    CruisePanel::new(t, reading).render(propulsion, buf);
    let log = instrument(buf, t, c.log, "MISSION LOG", t.mauve);
    let lines = cruise_log_lines(cruise.events.events());
    let entries: Vec<Entry> = lines.iter().map(|l| l.entry()).collect();
    Timeline::new(t, &entries).render(log, buf);
}

/// The entry's instruments (APS-105): the Entry PAD, the entry panel and the mission log.
fn entry_instruments(buf: &mut Buffer, t: &Theme, c: &Cockpit, cruise: &Cruise) {
    use apollosim_sim::{csm, earth};
    let world = &cruise.world;
    let e = world.reentry;
    let pad = instrument(buf, t, c.tapes, "ENTRY PAD", t.sapphire);
    let lines = vec![
        Line::from("P61 · lift vector up").fg(t.sapphire),
        Line::from("0.05 G  R 000 P 152 Y 001"),
        Line::from("SPL 13.32 -169.15 · MAX G 06.3"),
        Line::from("RTGO 1403.3 · VIO 36275"),
        Line::from("EI 195:03:06 · DRG EI+09:02").fg(t.subtext0),
        Line::from(if cruise.separation_requested() {
            "PRO to separate the SM"
        } else {
            match cruise.jump_target() {
                Some(_) => "j jumps to the next event",
                None => "no jump now",
            }
        })
        .fg(t.subtext0),
    ];
    Paragraph::new(lines).render(pad, buf);
    let panel = instrument(buf, t, c.propulsion, "ENTRY · EMS", t.peach);
    let s = &world.state;
    let wind = csm::relative_wind(s);
    let speed = wind.norm();
    let (_, gamma, _) = earth::flight(s.position, wind);
    let bank = if speed > 0.0 {
        csm::bank(s.attitude, s.position, wind * (1.0 / speed))
    } else {
        0.0
    };
    let running = e.ems.started.is_some();
    let reading = EntryReading {
        g: e.g,
        peak_g: e.peak_g,
        range: running.then_some(e.ems.range),
        ems_speed: running.then_some(e.ems.speed / 0.3048),
        altitude: earth::altitude(s.position) / 0.3048,
        speed: speed / 0.3048,
        gamma: gamma.to_degrees(),
        bank: bank.to_degrees(),
        blackout: e.blackout,
        separated: world.separated(),
        drogues: e.drogues.is_some(),
        mains: e.mains.is_some(),
        splashed: e.splash.is_some(),
    };
    EntryPanel::new(t, reading).render(panel, buf);
    let log = instrument(buf, t, c.log, "MISSION LOG", t.mauve);
    let lines = cruise_log_lines(cruise.events.events());
    let entries: Vec<Entry> = lines.iter().map(|l| l.entry()).collect();
    Timeline::new(t, &entries).render(log, buf);
}

/// The debrief of the translunar cruise: header, the distances, the burns, the pericynthion.
fn cruise_debrief(buf: &mut Buffer, t: &Theme, area: Rect, app: &App, cruise: &Cruise) {
    if Mode::of(area.as_size()) == Mode::TooSmall {
        TooSmall::new(t).render(area, buf);
        return;
    }
    let [header, main, footer] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Min(0),
        Constraint::Length(1),
    ])
    .areas(area);
    let name = Pill::new(t, "APOLLOSIM")
        .fg(t.crust)
        .bg(t.mauve)
        .outside(t.crust);
    let x = header.x + 1;
    let width = name.width();
    name.render(Rect { x, ..header }.intersection(header), buf);
    let stage = format!(
        "{} · {} · debrief · GET {}",
        cruise.options().mission.name(),
        cruise_phase_name(cruise),
        cruise.get()
    );
    put(
        buf,
        header,
        x + width + 1,
        &stage,
        Style::new().fg(t.subtext1),
    );
    let view = CruiseDebriefView::new(
        t,
        cruise.trace(),
        cruise.burns(),
        cruise.pads(),
        cruise.outcome(),
        cruise.score(),
    )
    .replay(cruise.is_replay())
    .alignment(cruise.alignment());
    let view = if cruise.is_entry() {
        view.entry(cruise.world.reentry)
    } else if cruise.is_launch() {
        view.launch(cruise.insertion())
    } else if cruise.is_lunar() {
        view.lunar(cruise.orbits())
    } else {
        view
    };
    view.render(main, buf);
    let hints = if app.help {
        keys::footer(true, app.view)
    } else {
        keys::DEBRIEF_FOOTER.to_vec()
    };
    KeyHints::new(t, &hints).render(footer, buf);
}

/// The cruise phase's name in the header.
fn cruise_phase_name(cruise: &Cruise) -> &'static str {
    if cruise.is_entry() {
        "entry"
    } else if cruise.is_launch() {
        "launch and Earth orbit"
    } else if cruise.is_lunar() {
        "lunar orbit insertion"
    } else {
        "translunar injection"
    }
}

/// An instrument's panel; returns its inside.
fn instrument(buf: &mut Buffer, t: &Theme, area: Rect, title: &str, accent: Color) -> Rect {
    let panel = Panel::new(t, title).accent(accent);
    let inner = panel.block().inner(area);
    panel.render(area, buf);
    inner
}

/// The run state as a pill: the word, not only the colour.
fn state_pill<'a>(t: &Theme, app: &App) -> Pill<'a> {
    let (state, colour) = if app.time.is_paused() {
        ("PAUSED", t.peach)
    } else {
        ("RUNNING", t.green)
    };
    Pill::new(t, state).fg(t.crust).bg(colour)
}

/// Header: name and stage on the left (and the view in compact mode); state, warp, flavor and MET
/// on the right.
fn header(buf: &mut Buffer, t: &Theme, c: &Cockpit, app: &App) {
    let area = c.header;
    let name = Pill::new(t, "APOLLOSIM")
        .fg(t.crust)
        .bg(t.mauve)
        .outside(t.crust);
    let mut x = area.x + 1;
    let width = name.width();
    name.render(Rect { x, ..area }.intersection(area), buf);
    x += width + 1;
    let mut stage = match &app.flight {
        Some(flight) => format!(
            "{} · {} · P{:02}{}{}{}",
            flight.options().mission.name(),
            phase_name(flight),
            flight.program(),
            if flight.luminary().is_some() {
                " · Luminary099"
            } else {
                ""
            },
            undocking_status(flight),
            if flight.is_replay() { " · REPLAY" } else { "" }
        ),
        None => match &app.cruise {
            Some(cruise) => format!(
                "{} · {} · P{:02}{}{}",
                cruise.options().mission.name(),
                cruise_phase_name(cruise),
                cruise.program(),
                if cruise.comanche().is_some() {
                    " · Comanche055"
                } else {
                    ""
                },
                if cruise.is_replay() { " · REPLAY" } else { "" }
            ),
            None => format!("pre-flight · v{}", env!("CARGO_PKG_VERSION")),
        },
    };
    if c.mode == Mode::Compact {
        stage = format!("{stage} › {}", app.view.name());
    }
    let x = put(buf, area, x, &stage, Style::new().fg(t.subtext1));

    // Right side, from right to left.
    let clock = match (&app.flight, &app.cruise) {
        (Some(flight), _) => format!("GET {}", flight.get()),
        (None, Some(cruise)) => format!("GET {}", cruise.get()),
        (None, None) => format!("MET {}", app.sim.met()),
    };
    let met = Pill::new(t, clock).fg(t.crust).bg(t.green).outside(t.crust);
    let warp = Pill::new(t, rate(app)).outside(t.crust);
    let flavor = app.look.flavor.name();
    let state = state_pill(t, app).outside(t.crust);
    let flavor_width = u16::try_from(flavor.chars().count()).unwrap_or(0);
    let total = state.width() + 1 + warp.width() + 1 + flavor_width + 1 + met.width();
    let right = area.right().saturating_sub(total + 1).max(x);
    // The notice is clipped short of the right side, never drawn under it.
    if let Some(notice) = &app.notice {
        let room = Rect {
            width: right.saturating_sub(1).saturating_sub(area.x),
            ..area
        };
        put(
            buf,
            room,
            x,
            &format!(" · {notice}"),
            Style::new().fg(t.peach),
        );
    }
    let mut x = right;
    for (width, pill) in [(state.width(), state), (warp.width(), warp)] {
        pill.render(Rect { x, ..area }.intersection(area), buf);
        x += width + 1;
    }
    put(buf, area, x, flavor, Style::new().fg(t.lavender));
    x += flavor_width + 1;
    met.render(Rect { x, ..area }.intersection(area), buf);
}

/// The header's rate: the warp, or during a fast-forward its step and the time left to its stop
/// (APS-125).
fn rate(app: &App) -> String {
    match (&app.fast, app.flight_get()) {
        (Some(f), Some(now)) => {
            let s = f.step.stop().saturating_sub(now).as_secs();
            format!(
                "▶▶ {} −2:00 · {:03}:{:02}:{:02}",
                f.step.name,
                s / 3600,
                s / 60 % 60,
                s % 60
            )
        }
        _ => app.time.warp().to_string(),
    }
}

/// Writes `text` at column `x` of the one-row `area`, clipped; returns the column after it.
fn put(buf: &mut Buffer, area: Rect, x: u16, text: &str, style: Style) -> u16 {
    if x >= area.right() || area.height == 0 {
        return x;
    }
    buf.set_stringn(x, area.y, text, usize::from(area.right() - x), style)
        .0
}

/// The pre-flight information, centred in the window panel: title, version, mission clock, run
/// state and warp, theme and display mode.
fn preflight(buf: &mut Buffer, t: &Theme, inner: Rect, app: &App) {
    let look = app.look;
    let display = format!(
        "{} · {}",
        match look.depth {
            ColorDepth::TrueColor => "24-bit colour",
            ColorDepth::Palette256 => "256 colours",
        },
        if look.nerd_font {
            "Nerd Font"
        } else {
            "plain glyphs"
        }
    );
    // Line 4 is left empty: the run state pill is drawn over it below.
    let text = vec![
        Line::from("APOLLOSIM").bold().fg(t.mauve),
        Line::from(format!("v{} — pre-flight", env!("CARGO_PKG_VERSION"))),
        Line::from(""),
        Line::from(vec![
            Span::from("MISSION CLOCK ").fg(t.subtext0),
            Span::from(app.sim.met().to_string()).bold(),
        ]),
        Line::from(""),
        Line::from(vec![
            Span::from("THEME ").fg(t.subtext0),
            Span::from(look.flavor.name()).fg(t.lavender),
        ]),
        Line::from(vec![
            Span::from("DISPLAY ").fg(t.subtext0),
            Span::from(display).fg(t.lavender),
        ]),
    ];
    let height = u16::try_from(text.len()).unwrap_or(0);
    let [_, middle, _] = Layout::vertical([
        Constraint::Fill(1),
        Constraint::Length(height),
        Constraint::Fill(1),
    ])
    .areas(inner);
    Paragraph::new(text).centered().render(middle, buf);

    let pill = state_pill(t, app).outside(t.base);
    let warp = format!(" {}", app.time.warp());
    let width = pill.width() + u16::try_from(warp.chars().count()).unwrap_or(0);
    let row = Rect::new(
        middle.x + middle.width.saturating_sub(width) / 2,
        middle.y + 4,
        width,
        1,
    )
    .intersection(middle);
    let pill_width = pill.width();
    pill.render(row, buf);
    put(buf, row, row.x + pill_width, &warp, Style::new().fg(t.sky));
}

/// A panel that a later epic fills: its title and, centred, which story brings it.
fn placeholder(
    buf: &mut Buffer,
    t: &Theme,
    area: Rect,
    title: &str,
    accent: Color,
    epic: &str,
    focused: bool,
) {
    let panel = Panel::new(t, title).accent(accent).focused(focused);
    let inner = panel.block().inner(area);
    panel.render(area, buf);
    let [_, middle, _] = Layout::vertical([
        Constraint::Fill(1),
        Constraint::Length(1),
        Constraint::Fill(1),
    ])
    .areas(inner);
    Paragraph::new(Line::from(format!("coming with {epic}")).fg(t.overlay0))
        .centered()
        .render(middle, buf);
}

#[cfg(test)]
mod tests {
    use super::*;
    use apollosim_agc::dsky::Light;
    use apollosim_agc::dsky::Pair;
    use apollosim_agc::io::Sensors;
    use apollosim_agc::mock::{MockAgc, Step};
    use apollosim_agc::simplified::Lgc;
    use apollosim_sim::scenario::{Act, ComputerChoice, FuelMargin};
    use apollosim_sim::time::{MAX_CATCH_UP, STEP};
    use apollosim_tui::theme::Flavor;
    use crossterm::event::{KeyEvent, KeyModifiers};
    use ratatui::backend::TestBackend;
    use std::{cell::Cell, collections::VecDeque};

    impl App {
        /// The state the cockpit tests start from: the cockpit, not the mission select.
        fn cockpit() -> App {
            App {
                screen: Screen::Cockpit,
                ..App::default()
            }
        }
    }

    /// One entry of a scripted session, at a given real time.
    enum Item {
        /// An input event arrives.
        Input(Event),
        /// The process is frozen for this long (stalled terminal, suspended laptop).
        Stall(Duration),
    }

    fn secs(s: f64) -> Duration {
        Duration::from_secs_f64(s)
    }

    fn key(code: KeyCode, kind: KeyEventKind) -> Item {
        Item::Input(Event::Key(KeyEvent::new_with_kind(
            code,
            KeyModifiers::NONE,
            kind,
        )))
    }

    fn press(code: KeyCode) -> Item {
        key(code, KeyEventKind::Press)
    }

    fn screen(terminal: &Terminal<TestBackend>) -> String {
        terminal
            .backend()
            .buffer()
            .content()
            .iter()
            .map(|c| c.symbol())
            .collect()
    }

    /// Runs the loop on a fake clock that only moves when the loop waits for input, and on a
    /// timed script; drawing takes no time. Starts in Mocha.
    fn run_script(script: Vec<(Duration, Item)>) -> (Terminal<TestBackend>, Result<Stats>) {
        let (terminal, result, _) = run_themed(Flavor::Mocha, script);
        (terminal, result)
    }

    /// Like [`run_script`], from `flavor`; also returns every flavor handed to the save callback.
    fn run_themed(
        flavor: Flavor,
        script: Vec<(Duration, Item)>,
    ) -> (Terminal<TestBackend>, Result<Stats>, Vec<Flavor>) {
        let look = Look {
            flavor,
            nerd_font: true,
            depth: ColorDepth::TrueColor,
            hints: false,
            measure_cells: false,
        };
        run_look(look, script)
    }

    /// Like [`run_themed`], with a whole look, on the full 160×48 cockpit.
    fn run_look(
        look: Look,
        script: Vec<(Duration, Item)>,
    ) -> (Terminal<TestBackend>, Result<Stats>, Vec<Flavor>) {
        run_sized(look, (160, 48), script)
    }

    /// Like [`run_look`], on a terminal of `size`.
    fn run_sized(
        look: Look,
        size: (u16, u16),
        script: Vec<(Duration, Item)>,
    ) -> (Terminal<TestBackend>, Result<Stats>, Vec<Flavor>) {
        let (terminal, result, saved, _) = run_full(look, size, script, fitted());
        (terminal, result, saved)
    }

    /// Like [`run_sized`] with the default look; also returns what the keypad sent.
    fn run_keyed(
        size: (u16, u16),
        script: Vec<(Duration, Item)>,
    ) -> (
        Terminal<TestBackend>,
        Result<Stats>,
        Vec<Flavor>,
        Vec<Input>,
    ) {
        let (terminal, result, saved, agc) = run_full(Look::default(), size, script, fitted());
        (terminal, result, saved, agc.keys)
    }

    /// The computer the application fits (P00), recording.
    fn fitted() -> MockAgc {
        MockAgc {
            log: true,
            ..MockAgc::p00()
        }
    }

    /// Runs `script` with `look` on a `size` terminal with `agc` fitted: screen, result, saved
    /// flavors and the computer afterwards.
    fn run_full(
        look: Look,
        (width, height): (u16, u16),
        script: Vec<(Duration, Item)>,
        mut agc: MockAgc,
    ) -> (Terminal<TestBackend>, Result<Stats>, Vec<Flavor>, MockAgc) {
        let (terminal, result, saved) =
            drive(Screen::Cockpit, look, (width, height), script, &mut agc);
        (terminal, result, saved, agc)
    }

    /// Runs `script` on `screen` with `look` on a `size` terminal, with `agc` fitted.
    fn drive(
        screen: Screen,
        look: Look,
        size: (u16, u16),
        script: Vec<(Duration, Item)>,
        agc: &mut dyn Agc,
    ) -> (Terminal<TestBackend>, Result<Stats>, Vec<Flavor>) {
        let start = Start {
            screen,
            ..Start::default()
        };
        drive_from(start, look, size, script, agc)
    }

    /// Like [`drive`], from `start`.
    fn drive_from(
        start: Start,
        look: Look,
        (width, height): (u16, u16),
        script: Vec<(Duration, Item)>,
        agc: &mut dyn Agc,
    ) -> (Terminal<TestBackend>, Result<Stats>, Vec<Flavor>) {
        let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
        let now = Cell::new(Duration::ZERO);
        let mut script: VecDeque<_> = script.into();
        let mut saved = Vec::new();
        let result = run(
            &mut terminal,
            look,
            start,
            |setting| {
                if let Setting::Theme(f) = setting {
                    saved.push(f);
                }
            },
            agc,
            || now.get(),
            |wait| match script.front() {
                Some((at, _)) if *at <= now.get() + wait => {
                    let (at, item) = script.pop_front().unwrap();
                    now.set(now.get().max(at));
                    match item {
                        Item::Input(event) => Ok(Some(event)),
                        Item::Stall(d) => {
                            now.set(now.get() + d);
                            Ok(None)
                        }
                    }
                }
                Some(_) => {
                    now.set(now.get() + wait);
                    Ok(None)
                }
                None => Err(io::Error::other("script exhausted")),
            },
        );
        (terminal, result, saved)
    }

    #[test]
    fn time_flows_without_input_and_frames_keep_coming() {
        let (terminal, stats) = run_script(vec![(secs(10.1), press(KeyCode::Char('q')))]);
        let stats = stats.unwrap();
        // 10.1 s of real time at ×1: 505 steps of 20 ms, to within the last frame.
        assert!((503..=505).contains(&stats.steps), "{stats:?}");
        // At least 30 frames per second; about 60 expected, never more than 61.
        assert!(stats.frames >= 303, "{stats:?}");
        assert!(stats.frames <= 11 * 61, "{stats:?}");
        let content = screen(&terminal);
        assert!(content.contains("MISSION CLOCK 000:00:10"), "{content}");
        assert!(content.contains("RUNNING"));
        assert!(content.contains("×1"));
    }

    #[test]
    fn the_title_and_version_are_shown() {
        let (terminal, _) = run_script(vec![(secs(0.1), press(KeyCode::Char('q')))]);
        let content = screen(&terminal);
        assert!(content.contains("APOLLOSIM"));
        assert!(content.contains(env!("CARGO_PKG_VERSION")));
    }

    #[test]
    fn a_stall_catches_up_a_bounded_amount() {
        let (_, stats) = run_script(vec![
            (secs(1.0), Item::Stall(secs(5.0))),
            (secs(7.0), press(KeyCode::Char('q'))),
        ]);
        let stats = stats.unwrap();
        // 2 s of normal running plus at most MAX_CATCH_UP for the 5 s stall.
        let bound = (2 * 50) + (MAX_CATCH_UP.as_micros() / STEP.as_micros()) as u64 + 1;
        assert!(stats.steps <= bound, "{stats:?}");
        assert!(stats.steps >= 2 * 50 - 2, "{stats:?}");
    }

    #[test]
    fn q_and_esc_presses_quit() {
        for code in [KeyCode::Char('q'), KeyCode::Esc] {
            let (_, stats) = run_script(vec![(secs(0.5), press(code))]);
            assert!(stats.is_ok());
        }
    }

    #[test]
    fn releases_and_other_events_are_ignored() {
        let (_, stats) = run_script(vec![
            (secs(0.1), press(KeyCode::Char('x'))),
            (secs(0.2), key(KeyCode::Char('q'), KeyEventKind::Release)),
            (secs(0.3), Item::Input(Event::FocusGained)),
            (secs(1.0), press(KeyCode::Esc)),
        ]);
        // Still running at 1 s: none of the earlier events quit.
        assert!(stats.unwrap().steps >= 48);
    }

    #[test]
    fn space_pauses_and_resumes_without_a_jump() {
        let (terminal, stats) = run_script(vec![
            (secs(1.0), press(KeyCode::Char(' '))),
            (secs(6.0), press(KeyCode::Char(' '))),
            (secs(7.0), press(KeyCode::Char('q'))),
        ]);
        let stats = stats.unwrap();
        // 1 s before the pause and 1 s after: the 5 s in pause do not count.
        assert!((98..=100).contains(&stats.steps), "{stats:?}");
        // Frames keep coming while paused.
        assert!(stats.frames >= 7 * 30, "{stats:?}");
        assert!(screen(&terminal).contains("RUNNING"));
    }

    #[test]
    fn a_key_is_shown_on_the_next_frame() {
        // The quit comes 1 ms after the pause, well before the next frame deadline: the frame
        // drawn in between already says PAUSED.
        let (terminal, _) = run_script(vec![
            (secs(1.0), press(KeyCode::Char(' '))),
            (secs(1.001), press(KeyCode::Char('q'))),
        ]);
        let content = screen(&terminal);
        assert!(content.contains("PAUSED"), "{content}");
        assert!(!content.contains("RUNNING"));
    }

    #[test]
    fn plus_and_minus_step_the_warp_and_saturate() {
        let warp_after = |keys: &[KeyCode]| {
            let mut script: Vec<_> = keys
                .iter()
                .enumerate()
                .map(|(i, k)| (secs(0.1 * (i + 1) as f64), press(*k)))
                .collect();
            script.push((secs(2.0), press(KeyCode::Char('q'))));
            let (terminal, _) = run_script(script);
            let content = screen(&terminal);
            ["×100", "×50", "×10", "×5", "×2", "×1"]
                .into_iter()
                .find(|w| content.contains(w))
                .unwrap()
        };
        let plus = KeyCode::Char('+');
        let minus = KeyCode::Char('-');
        assert_eq!(warp_after(&[plus]), "×2");
        assert_eq!(warp_after(&[plus, plus]), "×5");
        assert_eq!(warp_after(&[plus, plus, plus]), "×10");
        assert_eq!(warp_after(&[plus, plus, plus, plus]), "×50");
        assert_eq!(warp_after(&[plus, plus, plus, plus, plus]), "×100");
        assert_eq!(warp_after(&[plus, plus, plus, plus, plus, plus]), "×100");
        assert_eq!(warp_after(&[plus, plus, plus, plus, plus, minus]), "×50");
        assert_eq!(warp_after(&[KeyCode::Char('='), KeyCode::Char('=')]), "×5");
        assert_eq!(warp_after(&[plus, plus, minus]), "×2");
        assert_eq!(warp_after(&[plus, minus, minus]), "×1");
    }

    #[test]
    fn ten_times_warp_runs_ten_times_faster() {
        let plus = || press(KeyCode::Char('+'));
        let (terminal, stats) = run_script(vec![
            (Duration::ZERO, plus()),
            (Duration::ZERO, plus()),
            (Duration::ZERO, plus()),
            (secs(1.0), press(KeyCode::Char('q'))),
        ]);
        // 1 s at ×10: 10 simulated seconds, 500 steps, less the last frame (≤ 1/60 s real,
        // so ≤ 9 steps at ×10) drawn before the quit.
        let steps = stats.unwrap().steps;
        assert!((491..=500).contains(&steps), "{steps}");
        assert!(screen(&terminal).contains("MISSION CLOCK 000:00:09"));
    }

    #[test]
    fn repeats_count_and_releases_do_not() {
        let (terminal, _) = run_script(vec![
            (secs(0.1), press(KeyCode::Char('+'))),
            (secs(0.2), key(KeyCode::Char('+'), KeyEventKind::Repeat)),
            (secs(0.3), key(KeyCode::Char('+'), KeyEventKind::Release)),
            (secs(0.4), key(KeyCode::Char(' '), KeyEventKind::Release)),
            (secs(1.0), press(KeyCode::Char('q'))),
        ]);
        let content = screen(&terminal);
        assert!(content.contains("×5"), "{content}");
        assert!(content.contains("RUNNING"));
    }

    /// The background colour of the top-left cell.
    fn background(terminal: &Terminal<TestBackend>) -> ratatui::style::Color {
        terminal.backend().buffer()[(0, 0)].bg
    }

    #[test]
    fn the_start_flavor_is_used_and_named() {
        for flavor in Flavor::ALL {
            let (terminal, _, saved) =
                run_themed(flavor, vec![(secs(0.1), press(KeyCode::Char('q')))]);
            assert_eq!(background(&terminal), Theme::new(flavor).crust);
            let content = screen(&terminal);
            assert!(
                content.contains(&format!("THEME {}", flavor.name())),
                "{content}"
            );
            assert!(saved.is_empty(), "nothing is saved without a key");
        }
    }

    #[test]
    fn t_cycles_the_flavors_wraps_and_saves_each_choice() {
        let t = || press(KeyCode::Char('t'));
        let (terminal, _, saved) = run_themed(
            Flavor::Mocha,
            vec![(secs(0.1), t()), (secs(0.2), press(KeyCode::Char('q')))],
        );
        assert!(screen(&terminal).contains("THEME Latte"));
        assert_eq!(background(&terminal), Theme::new(Flavor::Latte).crust);
        assert_eq!(saved, [Flavor::Latte]);

        let (terminal, _, saved) = run_themed(
            Flavor::Mocha,
            vec![
                (secs(0.1), t()),
                (secs(0.2), key(KeyCode::Char('t'), KeyEventKind::Repeat)),
                (secs(0.3), key(KeyCode::Char('t'), KeyEventKind::Release)),
                (secs(0.4), t()),
                (secs(0.5), t()),
                (secs(0.6), press(KeyCode::Char('q'))),
            ],
        );
        assert_eq!(
            saved,
            [
                Flavor::Latte,
                Flavor::Frappe,
                Flavor::Macchiato,
                Flavor::Mocha
            ]
        );
        assert!(screen(&terminal).contains("THEME Mocha"));
    }

    #[test]
    fn switching_flavor_leaves_time_alone() {
        let (terminal, stats, _) = run_themed(
            Flavor::Mocha,
            vec![
                (secs(0.1), press(KeyCode::Char('+'))),
                (secs(0.2), press(KeyCode::Char(' '))),
                (secs(0.3), press(KeyCode::Char('t'))),
                (secs(0.4), press(KeyCode::Char('t'))),
                (secs(0.5), press(KeyCode::Char('q'))),
            ],
        );
        // 0.1 s at ×1 then 0.1 s at ×2 before the pause: 15 steps, give or take a frame.
        let steps = stats.unwrap().steps;
        assert!((13..=15).contains(&steps), "{steps}");
        let content = screen(&terminal);
        assert!(
            content.contains("PAUSED") && content.contains("×2"),
            "{content}"
        );
    }

    #[test]
    fn the_key_line_lists_t() {
        let (terminal, _) = run_script(vec![(secs(0.1), press(KeyCode::Char('q')))]);
        assert!(screen(&terminal).contains("t theme"));
    }

    #[test]
    fn the_run_state_is_a_pill_with_the_chosen_caps() {
        use apollosim_tui::widgets::{CAP_L, CAP_R, PLAIN_CAP_L, PLAIN_CAP_R};
        for (nerd_font, (l, r)) in [(true, (CAP_L, CAP_R)), (false, (PLAIN_CAP_L, PLAIN_CAP_R))] {
            let look = Look {
                nerd_font,
                ..Look::default()
            };
            let (terminal, _, _) = run_look(
                look,
                vec![
                    (secs(0.1), press(KeyCode::Char(' '))),
                    (secs(0.2), press(KeyCode::Char('q'))),
                ],
            );
            let content = screen(&terminal);
            assert!(content.contains(&format!("{l} PAUSED {r}")), "{content}");
            let private = content
                .chars()
                .filter(|c| ('\u{e000}'..='\u{f8ff}').contains(c));
            assert_eq!(private.count() > 0, nerd_font, "{content}");
        }
    }

    #[test]
    fn the_display_mode_is_named() {
        for (nerd_font, depth, line) in [
            (
                true,
                ColorDepth::TrueColor,
                "DISPLAY 24-bit colour · Nerd Font",
            ),
            (
                false,
                ColorDepth::Palette256,
                "DISPLAY 256 colours · plain glyphs",
            ),
        ] {
            let look = Look {
                flavor: Flavor::Latte,
                nerd_font,
                depth,
                hints: false,
                measure_cells: false,
            };
            let (terminal, _, _) = run_look(look, vec![(secs(0.1), press(KeyCode::Char('q')))]);
            assert!(screen(&terminal).contains(line), "{}", screen(&terminal));
        }
    }

    #[test]
    fn a_256_colour_frame_has_no_rgb_colour() {
        let colours = |depth| {
            let look = Look {
                depth,
                ..Look::default()
            };
            let (terminal, _, _) = run_look(look, vec![(secs(0.1), press(KeyCode::Char('q')))]);
            terminal
                .backend()
                .buffer()
                .content()
                .iter()
                .flat_map(|c| [c.fg, c.bg])
                .filter(|c| matches!(c, ratatui::style::Color::Rgb(..)))
                .count()
        };
        assert!(colours(ColorDepth::TrueColor) > 0);
        assert_eq!(colours(ColorDepth::Palette256), 0);
    }

    /// The rows of the screen, as text.
    fn rows(terminal: &Terminal<TestBackend>) -> Vec<String> {
        let buf = terminal.backend().buffer();
        (0..buf.area.height)
            .map(|y| (0..buf.area.width).map(|x| buf[(x, y)].symbol()).collect())
            .collect()
    }

    /// Position (column in characters, row) of the first occurrence of `text` on screen.
    fn find(terminal: &Terminal<TestBackend>, text: &str) -> Option<(usize, usize)> {
        rows(terminal)
            .iter()
            .enumerate()
            .find_map(|(y, row)| row.find(text).map(|byte| (row[..byte].chars().count(), y)))
    }

    fn quit_at(s: f64) -> Vec<(Duration, Item)> {
        vec![(secs(s), press(KeyCode::Char('q')))]
    }

    #[test]
    fn the_full_cockpit_shows_every_panel() {
        let (terminal, _, _) = run_look(Look::default(), quit_at(0.1));
        let content = screen(&terminal);
        for part in [
            "APOLLOSIM",
            "CDR window · pre-flight",
            "DSKY · LGC",
            "FDAI",
            "ALT · ALT RATE",
            "PROPULSION",
            "MISSION LOG",
            "APS-60",
            "APS-40",
            "APS-70",
            "MET 000:00:00",
            "tab view",
        ] {
            assert!(content.contains(part), "{part}");
        }
        // The pre-flight information is inside the window, left of the DSKY (column 99).
        let (x, y) = find(&terminal, "MISSION CLOCK").unwrap();
        assert!(x < 99 && (1..36).contains(&y), "({x}, {y})");
        let (x, _) = find(&terminal, "DSKY · LGC").unwrap();
        assert!(x > 99, "{x}");
    }

    #[test]
    fn tab_moves_the_focus_in_the_full_cockpit() {
        let (terminal, _, _) = run_look(Look::default(), quit_at(0.1));
        assert!(find(&terminal, "◆ CDR window").is_some());
        assert!(find(&terminal, "● DSKY · LGC").is_some());
        let (terminal, _, _) = run_look(
            Look::default(),
            vec![
                (secs(0.1), press(KeyCode::Tab)),
                (secs(0.2), press(KeyCode::Char('q'))),
            ],
        );
        assert!(find(&terminal, "● CDR window").is_some());
        assert!(
            find(&terminal, "◆ DSKY · LGC").is_some(),
            "{}",
            screen(&terminal)
        );
    }

    #[test]
    fn the_compact_cockpit_shows_one_view_and_tab_swaps_it() {
        let (terminal, _, _) = run_sized(Look::default(), (120, 36), quit_at(0.1));
        let content = screen(&terminal);
        assert!(content.contains("MISSION CLOCK") && !content.contains("DSKY · LGC"));
        assert!(content.contains("WINDOW"));
        assert!(content.contains("PROPULSION") && content.contains("tab view"));
        let (terminal, _, _) = run_sized(
            Look::default(),
            (120, 36),
            vec![
                (secs(0.1), press(KeyCode::Tab)),
                (secs(0.2), press(KeyCode::Char('q'))),
            ],
        );
        let content = screen(&terminal);
        assert!(content.contains("DSKY · LGC") && !content.contains("MISSION CLOCK"));
        assert!(
            find(&terminal, "◆ DSKY · LGC").is_some(),
            "{}",
            screen(&terminal)
        );
    }

    #[test]
    fn a_small_terminal_gets_the_message_and_keys_still_work() {
        let (terminal, stats, _) = run_sized(
            Look::default(),
            (100, 30),
            vec![
                (secs(0.1), press(KeyCode::Char(' '))),
                (secs(1.0), press(KeyCode::Char('q'))),
            ],
        );
        let content = screen(&terminal);
        for part in ["Terminal too small", "100×30", "120×36", "160×48"] {
            assert!(content.contains(part), "{part}");
        }
        // Paused at 0.1 s: about 5 steps, not 50.
        assert!(stats.unwrap().steps <= 6);
    }

    #[test]
    fn a_resize_changes_the_layout_on_the_next_frame() {
        let app = App {
            view: View::Dsky,
            ..App::cockpit()
        };
        let draw_at = |w, h| {
            let mut terminal = Terminal::new(TestBackend::new(w, h)).unwrap();
            terminal.draw(|frame| draw(frame, &app)).unwrap();
            terminal
        };
        let small = draw_at(100, 30);
        assert!(screen(&small).contains("Terminal too small"));
        let compact = draw_at(120, 36);
        assert!(
            screen(&compact).contains("DSKY · LGC") && !screen(&compact).contains("MISSION CLOCK")
        );
        let full = draw_at(160, 48);
        assert!(find(&full, "◆ DSKY · LGC").is_some());
        assert!(find(&full, "● CDR window").is_some());
        // Tiny terminals do not panic.
        for (w, h) in [(0, 0), (1, 1), (5, 0), (0, 5)] {
            draw_at(w, h);
        }
    }

    fn help_at(times: &[f64]) -> Vec<(Duration, Item)> {
        times
            .iter()
            .map(|&t| (secs(t), press(KeyCode::Char('?'))))
            .collect()
    }

    #[test]
    fn question_mark_opens_and_closes_the_help() {
        let mut script = help_at(&[0.1]);
        script.push((secs(0.2), press(KeyCode::Char('q'))));
        let (terminal, _, _) = run_look(Look::default(), script);
        let content = screen(&terminal);
        for part in [
            "◆ Help",
            "Mission",
            "View",
            "General",
            "Show or hide this help",
        ] {
            assert!(content.contains(part), "{part}");
        }
        // The cockpit is still drawn around it, and the footer says how to close it.
        assert!(content.contains("APOLLOSIM") && content.contains("?/esc close"));
        assert!(!content.contains("? help"));

        let mut script = help_at(&[0.1, 0.2]);
        script.push((secs(0.3), press(KeyCode::Char('q'))));
        let (terminal, _, _) = run_look(Look::default(), script);
        let content = screen(&terminal);
        assert!(!content.contains("◆ Help") && content.contains("? help"));
    }

    #[test]
    fn shifted_question_mark_counts() {
        let shifted = Item::Input(Event::Key(KeyEvent::new(
            KeyCode::Char('?'),
            KeyModifiers::SHIFT,
        )));
        let (terminal, _, _) = run_look(
            Look::default(),
            vec![(secs(0.1), shifted), (secs(0.2), press(KeyCode::Char('q')))],
        );
        assert!(screen(&terminal).contains("◆ Help"));
    }

    #[test]
    fn esc_closes_the_help_before_quitting() {
        let mut script = help_at(&[0.1]);
        script.push((secs(0.5), press(KeyCode::Esc)));
        script.push((secs(1.0), press(KeyCode::Esc)));
        let (terminal, stats, _) = run_look(Look::default(), script);
        // The second Esc quit, at 1 s (about 50 steps), not the first at 0.5 s (about 25).
        assert!((48..=51).contains(&stats.unwrap().steps));
        assert!(!screen(&terminal).contains("◆ Help"));
    }

    #[test]
    fn other_keys_work_under_the_help_and_q_quits() {
        let mut script = help_at(&[0.1]);
        for (t, code) in [
            (0.2, KeyCode::Char(' ')),
            (0.3, KeyCode::Tab),
            (0.4, KeyCode::Char('t')),
            (0.5, KeyCode::Char('q')),
        ] {
            script.push((secs(t), press(code)));
        }
        // Tall enough for the DSKY's title to show above the help.
        let (terminal, stats, saved) = run_sized(Look::default(), (160, 60), script);
        let content = screen(&terminal);
        assert!(content.contains("◆ Help") && content.contains("PAUSED"));
        assert!(find(&terminal, "◆ DSKY · LGC").is_some(), "{content}");
        assert_eq!(saved, [Flavor::Mocha.next()]);
        assert!(stats.unwrap().steps <= 11);
    }

    #[test]
    fn the_help_opens_on_a_small_terminal() {
        for size in [(100, 30), (40, 10), (1, 1)] {
            let mut script = help_at(&[0.1]);
            script.push((secs(0.2), press(KeyCode::Char('q'))));
            let (terminal, stats, _) = run_sized(Look::default(), size, script);
            assert!(stats.is_ok());
            if size.0 >= 100 {
                assert!(screen(&terminal).contains("◆ Help"));
            }
        }
    }

    #[test]
    fn the_footer_lists_the_cockpit_keys() {
        let (terminal, _, _) = run_look(Look::default(), quit_at(0.1));
        let footer = rows(&terminal).pop().unwrap();
        assert_eq!(
            footer.trim_end(),
            " space pause   +/- warp   tab view   t theme   / ref   ? help   q quit"
        );
    }

    #[test]
    fn the_cruise_window_turns_to_the_telescope_and_the_sextant() {
        let mut app = App {
            cruise: Some(Box::new(Cruise::new(Options {
                phase: FlightPhase::Translunar,
                ..Options::default()
            }))),
            ..App::cockpit()
        };
        let key = |app: &mut App, c: char| {
            app.handle(&Event::Key(KeyEvent::new(
                KeyCode::Char(c),
                KeyModifiers::NONE,
            )));
        };
        assert!(screen(&drawn(&app, (160, 48))).contains("TRAJECTORY"));
        key(&mut app, 'e');
        let content = screen(&drawn(&app, (160, 48)));
        assert!(
            content.contains("TELESCOPE") && content.contains("SFT"),
            "{content}"
        );
        assert!(content.contains("CMC"));
        key(&mut app, 'y');
        key(&mut app, 'e');
        let content = screen(&drawn(&app, (160, 48)));
        assert!(
            content.contains("SEXTANT") && content.contains("MANUAL"),
            "{content}"
        );
        key(&mut app, 'e');
        assert!(screen(&drawn(&app, (160, 48))).contains("TRAJECTORY"));
        // The help lists the optics keys in the cruise, not the LM crew's.
        key(&mut app, '?');
        let content = screen(&drawn(&app, (160, 48)));
        assert!(content.contains("MARK REJECT") && !content.contains("ABORT STAGE"));
    }

    #[test]
    fn every_binding_does_something() {
        for binding in keys::BINDINGS {
            for &code in binding.codes {
                let mut app = if matches!(binding.action, Action::Jump | Action::FastForward)
                    || binding.context == "Optics"
                {
                    // The jump, the fast-forward and the optics act on the cruise: the jump
                    // refused at its start says why, the fast-forward starts.
                    App {
                        cruise: Some(Box::new(Cruise::new(Options {
                            phase: FlightPhase::Translunar,
                            ..Options::default()
                        }))),
                        ..App::cockpit()
                    }
                } else if binding.context == "Crew"
                    || matches!(binding.action, Action::Debrief | Action::Save)
                {
                    App::flying(Options::default())
                } else {
                    App::cockpit()
                };
                if binding.focus == keys::Focus::Dsky {
                    app.view = View::Dsky;
                }
                // From ×2, so that both warp keys change something.
                app.time.faster();
                let before = format!("{app:?}");
                let flow = app.handle(&Event::Key(KeyEvent::new(code, KeyModifiers::NONE)));
                assert!(
                    flow != Flow::Continue || format!("{app:?}") != before,
                    "{code:?} does nothing"
                );
            }
        }
    }

    /// The screen of `app` drawn at `size`.
    fn drawn(app: &App, (w, h): (u16, u16)) -> Terminal<TestBackend> {
        let mut terminal = Terminal::new(TestBackend::new(w, h)).unwrap();
        terminal.draw(|frame| draw(frame, app)).unwrap();
        terminal
    }

    #[test]
    fn the_dsky_panel_shows_the_idle_computer() {
        let (terminal, _, _) = run_look(Look::default(), quit_at(0.1));
        let content = screen(&terminal);
        for part in [
            "DSKY · LGC",
            "UPLINK ACTY",
            "GIMBAL LOCK",
            "COMP ACTY",
            "KEY REL",
            "ENTR",
        ] {
            assert!(content.contains(part), "{part}");
        }
        assert!(!content.contains("APS-20"));
        // PROG 00: the run shows lit digits that a blank display does not.
        let blank = drawn(&App::cockpit(), (160, 48));
        assert_ne!(
            terminal.backend().buffer(),
            blank.backend().buffer(),
            "PROG 00 is lit"
        );
        let idle = App {
            dsky: MockAgc::p00().display,
            ..App::cockpit()
        };
        let idle = drawn(&idle, (160, 48));
        // Inside the DSKY panel, the run is exactly an idle display.
        let dsky = Rect::new(99, 1, 61, 35);
        for y in dsky.top()..dsky.bottom() {
            for x in dsky.left()..dsky.right() {
                assert_eq!(
                    terminal.backend().buffer()[(x, y)],
                    idle.backend().buffer()[(x, y)],
                    "({x}, {y})"
                );
            }
        }
    }

    #[test]
    fn flashing_verb_and_noun_blink_with_real_time() {
        let mut app = App {
            dsky: MockAgc::p00().display,
            ..App::cockpit()
        };
        app.dsky.verb = Pair::number(37).unwrap();
        app.dsky.noun = Pair::number(0).unwrap();
        app.dsky.flashing = true;
        let at = |app: &mut App, ms| {
            app.elapsed = Duration::from_millis(ms);
            drawn(app, (160, 48)).backend().buffer().clone()
        };
        assert_ne!(at(&mut app, 100), at(&mut app, 500));
        assert_eq!(at(&mut app, 100), at(&mut app, 800));
        app.dsky.flashing = false;
        assert_eq!(at(&mut app, 100), at(&mut app, 500));
    }

    #[test]
    fn the_compact_dsky_view_shows_the_whole_dsky() {
        let (terminal, _, _) = run_sized(
            Look::default(),
            (120, 36),
            vec![
                (secs(0.1), press(KeyCode::Tab)),
                (secs(0.2), press(KeyCode::Char('q'))),
            ],
        );
        let content = screen(&terminal);
        for part in [
            "UPLINK ACTY",
            "VEL",
            "COMP ACTY",
            "PROG",
            "VERB",
            "NOUN",
            "KEY REL",
            "RSET",
        ] {
            assert!(content.contains(part), "{part}");
        }
    }

    fn keys_at(times_and_codes: &[(f64, KeyCode)], quit: f64) -> Vec<(Duration, Item)> {
        let mut script: Vec<_> = times_and_codes
            .iter()
            .map(|&(t, code)| (secs(t), press(code)))
            .collect();
        script.push((secs(quit), press(KeyCode::Char('q'))));
        script
    }

    fn click(column: u16, row: u16) -> Item {
        Item::Input(Event::Mouse(MouseEvent {
            kind: MouseEventKind::Down(MouseButton::Left),
            column,
            row,
            modifiers: KeyModifiers::NONE,
        }))
    }

    /// The DSKY panel's inner area at 160×48 and in the compact DSKY view at 120×36.
    const FULL_DSKY: Rect = Rect::new(100, 2, 59, 33);
    const COMPACT_DSKY: Rect = Rect::new(1, 2, 118, 23);

    /// A cell of `key`'s pill in the DSKY drawn in `area`.
    fn cell_of(area: Rect, key: Key) -> (u16, u16) {
        (area.top()..area.bottom())
            .flat_map(|y| (area.left()..area.right()).map(move |x| (x, y)))
            .find(|&(x, y)| key_at(area, x, y) == Some(key))
            .unwrap()
    }

    #[test]
    fn keying_v16n36_sends_the_channel_15_keycodes() {
        use KeyCode::{Char, Enter};
        let script = keys_at(
            &[
                (0.1, Char('v')),
                (0.2, Char('1')),
                (0.3, Char('6')),
                (0.4, Char('n')),
                (0.5, Char('3')),
                (0.6, Char('6')),
                (0.7, Enter),
                (0.8, Char('p')),
                (0.9, Char('c')),
                (1.0, Char('k')),
                (1.1, Char('r')),
                (1.2, Char('0')),
            ],
            1.5,
        );
        let (_, _, _, sent) = run_keyed((160, 48), script);
        let codes = [0o21, 0o01, 0o06, 0o37, 0o03, 0o06, 0o34];
        let mut expected: Vec<Input> = codes.into_iter().map(Input::Keycode).collect();
        expected.push(Input::Pro);
        expected.extend([0o36, 0o31, 0o22, 0o20].map(Input::Keycode));
        assert_eq!(sent, expected);
    }

    #[test]
    fn plus_and_minus_follow_the_focus() {
        use KeyCode::{Char, Tab};
        let (terminal, _, _, sent) = run_keyed((160, 48), keys_at(&[(0.1, Char('+'))], 0.2));
        assert!(sent.is_empty() && screen(&terminal).contains("×2"));
        let (terminal, _, _, sent) = run_keyed(
            (160, 48),
            keys_at(&[(0.1, Tab), (0.2, Char('+')), (0.3, Char('-'))], 0.4),
        );
        assert_eq!(sent, [Input::Keycode(0o32), Input::Keycode(0o33)]);
        assert!(screen(&terminal).contains("×1"));
    }

    #[test]
    fn a_pressed_key_shows_for_150_ms() {
        let pressed_bg = Theme::default().text;
        let bg = |terminal: &Terminal<TestBackend>| {
            let (x, y) = cell_of(FULL_DSKY, Key::Verb);
            terminal.backend().buffer()[(x + 3, y)].bg
        };
        // Last frame about 100 ms after the press: pressed.
        let (terminal, ..) = run_keyed((160, 48), keys_at(&[(0.1, KeyCode::Char('v'))], 0.2));
        assert_eq!(bg(&terminal), pressed_bg);
        // Last frame about 180 ms after: at rest.
        let (terminal, ..) = run_keyed((160, 48), keys_at(&[(0.1, KeyCode::Char('v'))], 0.3));
        assert_ne!(bg(&terminal), pressed_bg);
    }

    #[test]
    fn clicking_a_key_presses_it() {
        let (x, y) = cell_of(FULL_DSKY, Key::Entr);
        let (_, _, _, sent) = run_keyed(
            (160, 48),
            vec![
                (secs(0.1), click(x, y)),
                (secs(0.2), press(KeyCode::Char('q'))),
            ],
        );
        assert_eq!(sent, [Input::Keycode(0o34)]);
        // Every key, in the compact DSKY view.
        let mut script = vec![(secs(0.05), press(KeyCode::Tab))];
        for (i, key) in (1u32..).zip(Key::ALL) {
            let (x, y) = cell_of(COMPACT_DSKY, key);
            script.push((secs(0.1 * f64::from(i)), click(x, y)));
        }
        script.push((secs(2.5), press(KeyCode::Char('q'))));
        let (_, _, _, sent) = run_keyed((120, 36), script);
        let expected: Vec<Input> = Key::ALL.iter().map(|k| k.input()).collect();
        assert_eq!(sent, expected);
    }

    #[test]
    fn clicks_elsewhere_press_nothing() {
        let (x, y) = cell_of(FULL_DSKY, Key::Entr);
        let lamp = (FULL_DSKY.x + 5, FULL_DSKY.y + 2);
        let gap = (x, y - 1);
        let right_click = Item::Input(Event::Mouse(MouseEvent {
            kind: MouseEventKind::Down(MouseButton::Right),
            column: x,
            row: y,
            modifiers: KeyModifiers::NONE,
        }));
        let script = vec![
            (secs(0.1), click(lamp.0, lamp.1)),
            (secs(0.2), click(gap.0, gap.1)),
            (secs(0.3), right_click),
            (secs(0.4), click(0, 0)),
            // With the help open, the keypad underneath cannot be clicked.
            (secs(0.5), press(KeyCode::Char('?'))),
            (secs(0.6), click(x, y)),
            (secs(0.7), press(KeyCode::Char('q'))),
        ];
        let (_, _, _, sent) = run_keyed((160, 48), script);
        assert!(sent.is_empty(), "{sent:?}");
        // Too small: no keypad at all.
        let (_, _, _, sent) = run_keyed(
            (100, 30),
            vec![
                (secs(0.1), click(50, 20)),
                (secs(0.2), press(KeyCode::Char('q'))),
            ],
        );
        assert!(sent.is_empty());
    }

    #[test]
    fn the_dsky_footer_and_help() {
        let (terminal, _, _, _) = run_keyed((160, 48), keys_at(&[(0.1, KeyCode::Tab)], 0.2));
        let footer = rows(&terminal).pop().unwrap();
        assert_eq!(
            footer.trim_end(),
            " v verb   n noun   0-9 ± keys   ⏎ entr   p pro   r rset   tab view   / ref   ? help   q quit"
        );
        let (terminal, _, _, _) = run_keyed((160, 48), keys_at(&[(0.1, KeyCode::Char('?'))], 0.2));
        let content = screen(&terminal);
        assert!(content.contains("DSKY") && content.contains("KEY REL"));
        assert!(content.contains("when the DSKY has the focus"));
    }

    #[test]
    fn every_simulation_step_steps_the_computer() {
        let (_, stats, _, agc) = run_full(
            Look::default(),
            (160, 48),
            quit_at(1.01),
            MockAgc::default(),
        );
        let stats = stats.unwrap();
        assert_eq!(agc.steps.len() as u64, stats.steps);
        assert!((49..=51).contains(&agc.steps.len()), "{}", agc.steps.len());
        // At the origin the radar sees nothing: only its antenna position is reported.
        let mut sensors = Sensors::default();
        sensors.radar.position = apollosim_agc::io::RadarPosition::One;
        let neutral = Step { dt: STEP, sensors };
        assert!(agc.steps.iter().all(|s| *s == neutral));
    }

    #[test]
    fn a_paused_clock_does_not_step_the_computer() {
        let script = vec![
            (secs(0.0), press(KeyCode::Char(' '))),
            (secs(2.0), press(KeyCode::Char('q'))),
        ];
        let (_, _, _, agc) = run_full(Look::default(), (160, 48), script, MockAgc::default());
        assert!(agc.steps.is_empty(), "{}", agc.steps.len());
    }

    #[test]
    fn the_dsky_panel_shows_the_computer_display() {
        let mut agc = MockAgc::default();
        agc.display.verb = Pair::number(16).unwrap();
        agc.display.noun = Pair::number(36).unwrap();
        let (terminal, ..) = run_full(Look::default(), (160, 48), quit_at(0.1), agc.clone());
        let expected = drawn(
            &App {
                dsky: agc.display,
                ..App::cockpit()
            },
            (160, 48),
        );
        let dsky = Rect::new(99, 1, 61, 35);
        for y in dsky.top()..dsky.bottom() {
            for x in dsky.left()..dsky.right() {
                assert_eq!(
                    terminal.backend().buffer()[(x, y)].symbol(),
                    expected.backend().buffer()[(x, y)].symbol(),
                    "({x}, {y})"
                );
            }
        }
        assert_ne!(agc.display, MockAgc::p00().display);
    }

    /// Runs the sandbox with the stand-in.
    fn sandbox(
        size: (u16, u16),
        script: Vec<(Duration, Item)>,
    ) -> (Terminal<TestBackend>, MockAgc) {
        let mut agc = fitted();
        let (terminal, ..) = drive(Screen::Dsky, Look::default(), size, script, &mut agc);
        (terminal, agc)
    }

    /// The DSKY's area inside the sandbox panel for a terminal of `size`.
    fn sandbox_dsky((w, h): (u16, u16)) -> Rect {
        let panel = layout::sandbox(Rect::new(0, 0, w, h), false).unwrap().dsky;
        Panel::new(&Theme::default(), "").block().inner(panel)
    }

    /// Keys `text` from 0.1 s, one key every 0.1 s, then quits at `quit`: `⏎` Enter, `⎋` Esc,
    /// `⌫` Backspace, `↑` `↓` arrows, `⇞` `⇟` page keys.
    fn typed(text: &str, quit: f64) -> Vec<(Duration, Item)> {
        let codes: Vec<_> = text
            .chars()
            .map(|c| match c {
                '⏎' => KeyCode::Enter,
                '⎋' => KeyCode::Esc,
                '⌫' => KeyCode::Backspace,
                '↑' => KeyCode::Up,
                '↓' => KeyCode::Down,
                '⇞' => KeyCode::PageUp,
                '⇟' => KeyCode::PageDown,
                c => KeyCode::Char(c),
            })
            .collect();
        let at: Vec<_> = (1u32..)
            .zip(codes)
            .map(|(i, code)| (0.1 * f64::from(i), code))
            .collect();
        keys_at(&at, quit)
    }

    #[test]
    fn the_sandbox_shows_only_the_dsky() {
        for size in [(120, 36), (160, 48), (61, 36)] {
            let (terminal, _) = sandbox(size, quit_at(0.1));
            let content = screen(&terminal);
            for part in [
                "DSKY SANDBOX · LGC",
                "UPLINK ACTY",
                "KEY REL",
                "ENTR",
                "COMP ACTY",
            ] {
                assert!(content.contains(part), "{size:?} {part}");
            }
            for part in ["APOLLOSIM", "MISSION LOG", "CDR window", "PROPULSION"] {
                assert!(!content.contains(part), "{size:?} {part}");
            }
        }
        // Compact: the side-by-side DSKY.
        let (terminal, _) = sandbox((120, 30), quit_at(0.1));
        let content = screen(&terminal);
        assert!(content.contains("DSKY SANDBOX · LGC") && content.contains("KEY REL"));
        // Too small: both sizes are named.
        let (terminal, _) = sandbox((100, 30), quit_at(0.1));
        let content = screen(&terminal);
        assert!(content.contains("Terminal too small"), "{content}");
        assert!(content.contains("needs 61×36 or 120×26"), "{content}");
    }

    /// The simplified computer after keying `text` in the sandbox (see [`typed`]).
    fn lgc_after(text: &str, quit: f64) -> Lgc {
        let mut lgc = Lgc::new();
        let (_, result, _) = drive(
            Screen::Dsky,
            Look::default(),
            (120, 36),
            typed(text, quit),
            &mut lgc,
        );
        result.unwrap();
        lgc
    }

    #[test]
    fn the_sandbox_runs_the_simplified_computer() {
        // V16 N36: the clock, refreshed each second.
        let r = lgc_after("v16n36⏎", 3.8).display().r.map(|r| r.text());
        assert_eq!([r[0].as_str(), r[1].as_str()], ["+00000", "+00000"]);
        assert!(r[2].starts_with("+003"), "{r:?}");
        // V35: the lamp test.
        let lgc = lgc_after("v35⏎", 1.0);
        assert!(lgc.display().light(Light::Temp) && lgc.display().light(Light::Restart));
        // V77: OPR ERR, and RSET clears it.
        assert!(lgc_after("v77⏎", 1.0).display().light(Light::OprErr));
        assert!(!lgc_after("v77⏎r", 1.0).display().light(Light::OprErr));
    }

    #[test]
    fn space_pauses_the_sandbox_and_says_so() {
        // Paused at 0.8 s: R3 (centiseconds) stays under one second, 3 s later.
        let r = lgc_after("v16n36⏎ ", 3.8).display().r.map(|r| r.text());
        assert!(r[2].starts_with("+000"), "{r:?}");
        let (terminal, _) = sandbox((120, 36), typed(" ", 0.5));
        assert!(screen(&terminal).contains("DSKY SANDBOX · LGC · PAUSED"));
        let (terminal, _) = sandbox((120, 36), typed("  ", 0.5));
        assert!(!screen(&terminal).contains("PAUSED"));
    }

    #[test]
    fn in_the_sandbox_every_key_goes_to_the_dsky() {
        let (terminal, agc) = sandbox((120, 36), typed("+\t-", 0.5));
        // `+` and `-` are the sign keys; tab does nothing.
        assert_eq!(agc.keys, [Input::Keycode(0o32), Input::Keycode(0o33)]);
        let footer = rows(&terminal).pop().unwrap();
        assert_eq!(
            footer.trim_end(),
            " v verb   n noun   0-9 ± keys   ⏎ entr   p pro   r rset   / ref   ? help   q quit"
        );
        assert!(screen(&terminal).contains("DSKY SANDBOX · LGC"));
        // Tab really did nothing: the same screen as without it.
        let (without, _) = sandbox((120, 36), typed("+-", 0.5));
        assert_eq!(terminal.backend().buffer(), without.backend().buffer());
    }

    #[test]
    fn clicks_press_sandbox_keys_in_both_layouts() {
        let (x, y) = cell_of(sandbox_dsky((120, 36)), Key::Entr);
        let (_, agc) = sandbox(
            (120, 36),
            vec![
                (secs(0.1), click(x, y)),
                (secs(0.2), press(KeyCode::Char('q'))),
            ],
        );
        assert_eq!(agc.keys, [Input::Keycode(0o34)]);
        let area = sandbox_dsky((120, 30));
        let mut script = vec![];
        for (i, key) in (1u32..).zip(Key::ALL) {
            let (x, y) = cell_of(area, key);
            script.push((secs(0.1 * f64::from(i)), click(x, y)));
        }
        script.push((secs(2.5), press(KeyCode::Char('q'))));
        let (_, agc) = sandbox((120, 30), script);
        let expected: Vec<Input> = Key::ALL.iter().map(|k| k.input()).collect();
        assert_eq!(agc.keys, expected);
        // Under the help, nothing; too small, nothing.
        let (_, agc) = sandbox(
            (120, 36),
            vec![
                (secs(0.1), press(KeyCode::Char('?'))),
                (secs(0.2), click(x, y)),
                (secs(0.3), press(KeyCode::Char('q'))),
            ],
        );
        assert!(agc.keys.is_empty());
        let (_, agc) = sandbox(
            (100, 30),
            vec![
                (secs(0.1), click(50, 15)),
                (secs(0.2), press(KeyCode::Char('q'))),
            ],
        );
        assert!(agc.keys.is_empty());
    }

    // -----------------------------------------------------------------------------------------
    // Mission select (APS-71)
    // -----------------------------------------------------------------------------------------

    /// Runs `script` from the mission select screen at `size`: screen, stats, saved flavors and
    /// the computer.
    fn on_missions(
        size: (u16, u16),
        script: Vec<(Duration, Item)>,
    ) -> (Terminal<TestBackend>, Result<Stats>, Vec<Flavor>, MockAgc) {
        let mut agc = fitted();
        let (terminal, result, saved) =
            drive(Screen::Missions, Look::default(), size, script, &mut agc);
        (terminal, result, saved, agc)
    }

    /// The screen after keying `text` on the mission select screen at 160×48, without quitting.
    fn missions_after(text: &str) -> Terminal<TestBackend> {
        let mut script = typed(text, 0.0);
        let (end, _) = script.pop().unwrap();
        let last = script.last().map_or(end, |(at, _)| *at);
        script.push((last + secs(0.1), Item::Stall(Duration::ZERO)));
        on_missions((160, 48), script).0
    }

    /// The row of the phase list drawn highlighted: the one with the `▌` marker.
    fn chosen_row(terminal: &Terminal<TestBackend>) -> String {
        rows(terminal)
            .into_iter()
            .find(|r| r.contains("│ ▌ "))
            .expect("a chosen phase")
    }

    #[test]
    fn the_simulator_starts_on_the_mission_select_screen() {
        let (terminal, stats, ..) = on_missions((160, 48), quit_at(0.5));
        let content = screen(&terminal);
        for part in [
            "mission select · v",
            "Earthrise",
            "Mission phases",
            "Powered descent — Sea of Tranquility",
            "alarms 1201 · 1202",
        ] {
            assert!(content.contains(part), "{part}");
        }
        assert!(chosen_row(&terminal).contains("05  Powered descent"));
        let footer = rows(&terminal).pop().unwrap();
        assert_eq!(
            footer.trim_end(),
            " ↑↓ select   ⏎ launch   t theme   h hints   ? help   q quit"
        );
        // Nothing flies here.
        assert_eq!(stats.unwrap().steps, 0);
    }

    #[test]
    fn arrows_and_k_j_choose_without_wrapping() {
        assert!(chosen_row(&missions_after("↓")).contains("06  Lunar surface"));
        assert!(chosen_row(&missions_after("↓↑")).contains("05  Powered descent"));
        assert!(chosen_row(&missions_after("jjk")).contains("06  Lunar surface"));
        assert!(chosen_row(&missions_after("↑↑↑↑↑↑")).contains("01  Launch"));
        assert!(chosen_row(&missions_after("jjjjjjjj")).contains("09  Transearth"));
        let briefing = screen(&missions_after("↓"));
        assert!(briefing.contains("Lunar surface — Tranquility Base"));
        assert!(!briefing.contains("alarms 1201"));
    }

    #[test]
    fn enter_launches_the_descent_into_the_cockpit_ten_minutes_before_pdi() {
        // Ten seconds on the screen, then Enter, then quit on the next frame.
        let (terminal, stats, ..) = on_missions(
            (160, 48),
            vec![
                (secs(10.0), press(KeyCode::Enter)),
                (secs(10.01), press(KeyCode::Char('q'))),
            ],
        );
        assert!(stats.unwrap().steps <= 1, "the clock starts at launch");
        let content = screen(&terminal);
        for part in [
            "Apollo 11 · powered descent · P63",
            "GET 102:23:05",
            "CDR window",
            "FDAI",
            "ALT · ALT RATE · X-POINTER",
            "PROPULSION",
            "MISSION LOG",
            "102:23:05  P63",
        ] {
            assert!(content.contains(part), "{part}");
        }
        assert!(!content.contains("Mission phases"));
        assert!(!content.contains("coming with"), "no placeholder left");
        // Then the clock runs.
        let (_, stats, ..) = on_missions(
            (160, 48),
            vec![
                (secs(10.0), press(KeyCode::Enter)),
                (secs(11.0), press(KeyCode::Char('q'))),
            ],
        );
        assert!(stats.unwrap().steps >= 49);
    }

    impl App {
        /// The Apollo 11 descent just launched with `options`.
        fn flying(options: Options) -> App {
            let mut app = App {
                options,
                chosen: FIRST,
                ..App::default()
            };
            assert_eq!(app.select_key(KeyCode::Enter), Flow::Continue);
            assert!(app.flight.is_some());
            app
        }

        fn flight(&self) -> &Flight {
            self.flight.as_ref().expect("a flight")
        }

        fn type_key(&mut self, code: KeyCode) -> Flow {
            self.handle(&Event::Key(KeyEvent::new(code, KeyModifiers::NONE)))
        }
    }

    #[test]
    fn m_chooses_apollo_12_and_u_its_site_update() {
        let content = screen(&missions_after("m"));
        for part in [
            "Apollo 12 · November 1969",
            "m mission Apollo 12",
            "u site update on",
            "Powered descent — Ocean of Storms",
        ] {
            assert!(content.contains(part), "{part}\n{content}");
        }
        assert!(screen(&missions_after("mu")).contains("u site update off"));
        let apollo14 = screen(&missions_after("mm"));
        for part in [
            "Apollo 14 · February 1971",
            "Powered descent — Fra Mauro",
            "u site update on",
        ] {
            assert!(apollo14.contains(part), "{part}\n{apollo14}");
        }
        assert!(screen(&missions_after("mmm")).contains("Apollo 11 · July 1969"));
        let mut app = App {
            chosen: FIRST,
            ..App::default()
        };
        // u does nothing for Apollo 11.
        app.select_key(KeyCode::Char('u'));
        assert!(app.options.site_update);
        for c in ['m', 'u'] {
            app.select_key(KeyCode::Char(c));
        }
        app.select_key(KeyCode::Enter);
        let options = app.flight().options();
        assert_eq!(
            (options.mission, options.site_update),
            (apollosim_sim::mission::Mission::Apollo12, false)
        );
        assert_eq!(app.flight().get().to_string(), "110:10:38");
        let mut terminal = Terminal::new(TestBackend::new(160, 48)).unwrap();
        terminal.draw(|f| draw(f, &app)).unwrap();
        assert!(screen(&terminal).contains("Apollo 12 · powered descent · P63"));
    }

    #[test]
    fn apollo_11_s_undocking_is_launched_from_phase_04_jumps_and_throttles() {
        let mut app = App {
            chosen: UNDOCKING,
            ..App::default()
        };
        app.select_key(KeyCode::Enter);
        assert_eq!(app.flight().options().phase, FlightPhase::Undocking);
        assert_eq!(app.flight().get().to_string(), "100:12:00");
        let mut terminal = Terminal::new(TestBackend::new(160, 48)).unwrap();
        terminal.draw(|f| draw(f, &app)).unwrap();
        let content = screen(&terminal);
        assert!(
            content.contains("Apollo 11 · undocking and DOI · P00"),
            "{content}"
        );
        assert!(content.contains("Columbia 40 ft"), "{content}");
        // j jumps to the DOI PAD.
        app.key(KeyCode::Char('j'));
        assert_eq!(app.flight().get().to_string(), "100:20:32");
        // ] and [ move the throttle by 10%, from 0 to 100%.
        for code in [KeyCode::Char(']'), KeyCode::Char(']'), KeyCode::Char('[')] {
            app.key(code);
        }
        assert!((app.flight().sim.crew().throttle - 0.1).abs() < 1e-9);
        // Apollo 12 does not fly it: Enter on its phase 04 launches nothing.
        let mut app = App {
            chosen: UNDOCKING,
            ..App::default()
        };
        app.options.mission = apollosim_sim::mission::Mission::Apollo12;
        app.select_key(KeyCode::Enter);
        assert!(app.flight.is_none());
    }

    #[test]
    fn apollo_11_s_surface_is_launched_from_phase_06_with_the_aot() {
        let mut app = App {
            chosen: SURFACE,
            ..App::default()
        };
        app.select_key(KeyCode::Enter);
        assert_eq!(app.flight().options().phase, FlightPhase::Surface);
        assert_eq!(app.flight().get().to_string(), "102:46:00");
        let mut terminal = Terminal::new(TestBackend::new(160, 48)).unwrap();
        terminal.draw(|f| draw(f, &app)).unwrap();
        let content = screen(&terminal);
        assert!(
            content.contains("Apollo 11 · lunar surface · P00"),
            "{content}"
        );
        assert!(content.contains("CDR window"), "{content}");
        // e shows the AOT; y turns it to the next detent, N the cursor by a coarse step, F
        // makes the steps fine and T turns the spiral.
        for code in ['e', 'y', 'N', 'F', 'T'] {
            app.key(KeyCode::Char(code));
        }
        let aot = *app.flight().aot().unwrap();
        assert_eq!((aot.detent, aot.cursor, aot.spiral), (3, 1.0, 0.01));
        terminal.draw(|f| draw(f, &app)).unwrap();
        let content = screen(&terminal);
        assert!(content.contains("DETENT 3 right front"), "{content}");
        assert!(
            content.contains("CURSOR   1.00° SPIRAL   0.01° FINE"),
            "{content}"
        );
        // j jumps to just before Stay for T2, then no further before the first alignment.
        app.key(KeyCode::Char('j'));
        assert_eq!(app.flight().get().to_string(), "102:51:40");
        app.key(KeyCode::Char('j'));
        assert!(
            app.notice
                .as_deref()
                .is_some_and(|n| n.starts_with("no jump"))
        );
        // Apollo 12 does not fly it.
        let mut app = App {
            chosen: SURFACE,
            ..App::default()
        };
        app.options.mission = apollosim_sim::mission::Mission::Apollo12;
        app.select_key(KeyCode::Enter);
        assert!(app.flight.is_none());
    }

    #[test]
    fn apollo_11_s_ascent_is_launched_from_phase_07() {
        let mut app = App {
            chosen: FIRST,
            ..App::default()
        };
        app.select_key(KeyCode::Down);
        app.select_key(KeyCode::Down);
        app.select_key(KeyCode::Enter);
        assert_eq!(app.flight().options().phase, FlightPhase::Ascent);
        assert_eq!(app.flight().program(), 12);
        assert!(app.flight().sim.on_surface());
        assert_eq!(app.flight().get().to_string(), "124:18:00");
        let mut terminal = Terminal::new(TestBackend::new(160, 48)).unwrap();
        terminal.draw(|f| draw(f, &app)).unwrap();
        let content = screen(&terminal);
        assert!(
            content.contains("Apollo 11 · ascent to orbit · P12"),
            "{content}"
        );
        assert!(content.contains("APS QTY"), "{content}");
        // Apollo 12 does not fly it yet: Enter on its phase 07 launches nothing.
        let mut app = App {
            chosen: ASCENT,
            ..App::default()
        };
        app.select_key(KeyCode::Char('m'));
        app.select_key(KeyCode::Enter);
        assert!(app.flight.is_none());
    }

    #[test]
    fn apollo_11_s_rendezvous_is_launched_from_phase_08() {
        let mut app = App {
            chosen: ASCENT,
            ..App::default()
        };
        app.select_key(KeyCode::Down);
        app.select_key(KeyCode::Enter);
        assert_eq!(app.flight().options().phase, FlightPhase::Rendezvous);
        assert_eq!(app.flight().get().to_string(), "124:51:00");
        assert!(app.flight().sim.target().is_some());
        let mut terminal = Terminal::new(TestBackend::new(160, 48)).unwrap();
        terminal.draw(|f| draw(f, &app)).unwrap();
        let content = screen(&terminal);
        for part in [
            "Apollo 11 · rendezvous · P00",
            "RNG · RNG RT",
            "RNDZ RADAR",
            "APS QTY",
        ] {
            assert!(content.contains(part), "{part}\n{content}");
        }
        // Its debrief: the range against Apollo 11's call-outs, the burns table.
        app.debrief = true;
        let mut terminal = Terminal::new(TestBackend::new(160, 48)).unwrap();
        terminal.draw(|f| draw(f, &app)).unwrap();
        app.debrief = false;
        let content = screen(&terminal);
        for part in [
            "rendezvous · debrief",
            "RANGE · ft",
            "BURN GET",
            "SRC-08, SRC-39",
        ] {
            assert!(content.contains(part), "{part}\n{content}");
        }
        // A THC key translates the LM.
        app.key(KeyCode::Char('I'));
        assert_eq!(app.flight().sim.crew().thc.z, 1);
        // Apollo 12 does not fly it: Enter on its phase 08 launches nothing.
        let mut app = App {
            chosen: RENDEZVOUS,
            ..App::default()
        };
        app.select_key(KeyCode::Char('m'));
        app.select_key(KeyCode::Enter);
        assert!(app.flight.is_none());
    }

    #[test]
    fn apollo_11_s_entry_is_launched_from_phase_09() {
        use apollosim_sim::cruise::reentry;
        let mut app = App {
            chosen: ENTRY,
            ..App::default()
        };
        app.select_key(KeyCode::Enter);
        assert!(app.flight.is_none());
        let cruise = app.cruise.as_ref().unwrap();
        assert!(cruise.is_entry());
        assert_eq!(cruise.get().to_string(), "194:40:00");
        let mut terminal = Terminal::new(TestBackend::new(160, 48)).unwrap();
        terminal.draw(|f| draw(f, &app)).unwrap();
        let content = screen(&terminal);
        for part in [
            "Apollo 11 · entry · P00",
            "GROUND TRACK",
            "ENTRY PAD",
            "ENTRY · EMS",
            "EMS STBY",
            "BLACKOUT",
            "j jumps to the next event",
        ] {
            assert!(content.contains(part), "{part}\n{content}");
        }
        // The jump to two minutes before separation.
        app.key(KeyCode::Char('j'));
        assert_eq!(
            app.cruise.as_ref().unwrap().get().elapsed(),
            reentry::SEPARATION - std::time::Duration::from_secs(120)
        );
        // The help shows the crew's keys, not the optics'.
        app.key(KeyCode::Char('?'));
        assert!(app.help);
        let mut terminal = Terminal::new(TestBackend::new(160, 48)).unwrap();
        terminal.draw(|f| draw(f, &app)).unwrap();
        let content = screen(&terminal);
        assert!(
            content.contains("Crew") && !content.contains("Optics"),
            "{content}"
        );
        app.key(KeyCode::Char('?'));
        // ATT HOLD and a roll: the crew's control reaches the CM.
        app.control(Control::Mode);
        app.control(Control::Rhc(1, 0, 0));
        let cruise = app.cruise.as_mut().unwrap();
        assert_eq!(
            cruise.crew_mut().mode_control,
            apollosim_agc::io::ModeControl::AttitudeHold
        );
        assert!(cruise.crew_mut().rhc.roll > 0);
        // Lost when not separated: its debrief.
        cruise.world.jump_to(reentry::ENTRY_INTERFACE);
        while cruise.outcome().is_none() {
            cruise.step();
        }
        app.key(KeyCode::Char('d'));
        assert!(app.debrief);
        let mut terminal = Terminal::new(TestBackend::new(160, 48)).unwrap();
        terminal.draw(|f| draw(f, &app)).unwrap();
        let content = screen(&terminal);
        for part in ["entry · debrief", "ALTITUDE", "PEAK LOAD", "Lost"] {
            assert!(content.contains(part), "{part}\n{content}");
        }
    }

    #[test]
    fn apollo_11_s_translunar_cruise_is_launched_from_phase_02() {
        let mut app = App {
            chosen: TRANSLUNAR,
            ..App::default()
        };
        app.select_key(KeyCode::Enter);
        assert!(app.flight.is_none());
        let cruise = app.cruise.as_ref().unwrap();
        assert_eq!(cruise.get().to_string(), "002:34:00");
        let mut terminal = Terminal::new(TestBackend::new(160, 48)).unwrap();
        terminal.draw(|f| draw(f, &app)).unwrap();
        let content = screen(&terminal);
        for part in [
            "Apollo 11 · translunar injection · P00",
            "TRAJECTORY",
            "DSKY · CMC",
            "SPS · EMS",
            "S-IVB  ARMED",
            "MANEUVER PAD",
            "GET 002:34:00",
        ] {
            assert!(content.contains(part), "{part}\n{content}");
        }
        // No jump before the S-IVB's cutoff: the header says why.
        app.key(KeyCode::Char('j'));
        assert!(app.notice.as_deref().unwrap().starts_with("no jump now"));
        // Through TLI, then a jump to the evasive burn.
        let cruise = app.cruise.as_mut().unwrap();
        while !cruise.world.docked() {
            cruise.step();
        }
        app.key(KeyCode::Char('j'));
        assert!(
            app.notice
                .as_deref()
                .unwrap()
                .starts_with("jumped to GET 004:25:01")
        );
        // Saved and resumed: the jump is in the recording.
        let recording = app.cruise.as_ref().unwrap().recording().clone();
        assert!(recording.acts.iter().any(|(_, a)| *a == Act::Jump));
        let mut app = App {
            saved: Some(Ok(recording)),
            ..App::default()
        };
        app.select_key(KeyCode::Char('l'));
        assert_eq!(app.cruise.as_ref().unwrap().get().to_string(), "004:25:01");
        // Its debrief, and a replay from it.
        app.key(KeyCode::Char('d'));
        assert!(app.debrief);
        let mut terminal = Terminal::new(TestBackend::new(160, 48)).unwrap();
        terminal.draw(|f| draw(f, &app)).unwrap();
        let content = screen(&terminal);
        for part in [
            "translunar injection · debrief",
            "ABOVE THE MOON",
            "SRC-41",
            "TLI",
        ] {
            assert!(content.contains(part), "{part}\n{content}");
        }
        app.key(KeyCode::Char('r'));
        assert!(!app.debrief && app.cruise.as_ref().unwrap().is_replay());
        // Esc leaves it.
        app.key(KeyCode::Esc);
        assert!(app.cruise.is_none() && app.screen == Screen::Missions);
        // Apollo 12 does not fly it.
        let mut app = App {
            chosen: TRANSLUNAR,
            ..App::default()
        };
        app.select_key(KeyCode::Char('m'));
        app.select_key(KeyCode::Enter);
        assert!(app.cruise.is_none());
    }

    #[test]
    fn the_translunar_log_shows_capcom_whole_and_names_the_s_ivb() {
        let mut app = App {
            chosen: TRANSLUNAR,
            ..App::default()
        };
        app.select_key(KeyCode::Enter);
        let cruise = app.cruise.as_mut().unwrap();
        while cruise.get().to_string().as_str() < "002:46:30" {
            cruise.step();
        }
        let lines = cruise_log_lines(cruise.events.events());
        let newest = lines.last().unwrap().text.clone();
        assert!(
            newest.starts_with("CAPCOM:") && newest.len() > 60,
            "{newest}"
        );
        let mut terminal = Terminal::new(TestBackend::new(160, 48)).unwrap();
        terminal.draw(|f| draw(f, &app)).unwrap();
        let content = screen(&terminal);
        assert!(lines.iter().any(|l| l.text == "S-IVB engine on"));
        assert!(!lines.iter().any(|l| l.text.starts_with("Descent")));
        // Every word of the newest call-out is on screen, its last one included.
        let last = newest.split(' ').next_back().unwrap();
        assert!(content.contains(last), "{last}\n{content}");
    }

    #[test]
    fn the_measured_cell_ratio_reaches_the_art() {
        let drawn = |cell_ratio: Option<f64>| {
            let app = App {
                cell_ratio,
                ..App::default()
            };
            let mut terminal = Terminal::new(TestBackend::new(160, 48)).unwrap();
            terminal.draw(|f| draw(f, &app)).unwrap();
            terminal.backend().buffer().clone()
        };
        // Not measured (the tests' look): the default ratio, as before.
        assert!(!Look::default().measure_cells);
        assert_eq!(drawn(None), drawn(Some(DEFAULT_CELL_RATIO)));
        // Measured tall cells: the Earthrise art is painted for them.
        assert_ne!(drawn(None), drawn(Some(2.57)));
    }

    #[test]
    fn the_options_are_chosen_on_the_select_screen_and_flown() {
        let content = screen(&missions_after(""));
        for part in [
            "a alarms off",
            "b boulders on",
            "f fuel margin as flown",
            "c computer simplified",
            "m mission Apollo 11",
        ] {
            assert!(content.contains(part), "{part}");
        }
        assert!(!content.contains("site update"), "Apollo 11 has none");
        let content = screen(&missions_after("abffc"));
        for part in [
            "a alarms on",
            "b boulders off",
            "f fuel margin very tight",
            "c computer Luminary099",
        ] {
            assert!(content.contains(part), "{part}");
        }
        let mut app = App {
            chosen: FIRST,
            ..App::default()
        };
        for c in ['a', 'b', 'f', 'f', 'f', 'c', 'c', 'c'] {
            app.select_key(KeyCode::Char(c));
        }
        app.select_key(KeyCode::Enter);
        let options = Options {
            alarms: true,
            boulders: false,
            computer: ComputerChoice::Luminary099,
            ..Options::default()
        };
        assert_eq!(app.flight().options(), options);
        assert!(!app.flight().sim.terrain().has_boulders());
        // Luminary099 flies it: the status line says so, the computer is up and idle in P63.
        assert!(app.flight().luminary().is_some());
    }

    #[test]
    fn the_alarms_flag_sets_the_first_choice() {
        let mut terminal = Terminal::new(TestBackend::new(160, 48)).unwrap();
        let mut script = VecDeque::from([Some(Event::Key(KeyEvent::new(
            KeyCode::Char('q'),
            KeyModifiers::NONE,
        )))]);
        run(
            &mut terminal,
            Look::default(),
            Start {
                screen: Screen::Missions,
                alarms: true,
                flight_file: None,
            },
            |_| {},
            &mut MockAgc::p00(),
            || Duration::ZERO,
            |_| Ok(script.pop_front().flatten()),
        )
        .unwrap();
        assert!(screen(&terminal).contains("a alarms on"));
    }

    #[test]
    fn esc_leaves_the_flight_for_the_select_screen_and_q_quits() {
        let mut app = App::flying(Options::default());
        app.help = true;
        assert_eq!(app.type_key(KeyCode::Esc), Flow::Continue);
        assert!(!app.help && app.flight.is_some(), "the help closes first");
        assert_eq!(app.type_key(KeyCode::Esc), Flow::Continue);
        assert_eq!(app.screen, Screen::Missions);
        assert!(app.flight.is_none());
        // A new launch starts afresh.
        app.select_key(KeyCode::Enter);
        assert_eq!(app.flight().get().to_string(), "102:23:05");
        assert_eq!(app.type_key(KeyCode::Char('q')), Flow::Quit);
        let (_, stats, ..) = on_missions(
            (160, 48),
            vec![
                (secs(1.0), press(KeyCode::Enter)),
                (secs(2.0), press(KeyCode::Esc)),
                (secs(3.0), press(KeyCode::Esc)),
            ],
        );
        assert!(stats.is_ok(), "Esc on the select screen quits");
    }

    #[test]
    fn dsky_keys_go_to_the_flight_s_computer() {
        let (terminal, _, _, agc) = on_missions(
            (160, 48),
            vec![
                (secs(1.0), press(KeyCode::Enter)),
                (secs(1.1), press(KeyCode::Char('v'))),
                (secs(1.2), press(KeyCode::Char('1'))),
                (secs(1.3), press(KeyCode::Char('6'))),
                (secs(2.0), press(KeyCode::Char('q'))),
            ],
        );
        assert!(agc.keys.is_empty(), "nothing to the sandbox computer");
        let verb = find(&terminal, "VERB").is_some();
        assert!(verb);
        let mut app = App::flying(Options::default());
        for c in ['v', '1', '6'] {
            if let Flow::Keypad(input) = app.type_key(KeyCode::Char(c)) {
                app.flight.as_mut().unwrap().key(input);
            }
        }
        assert_eq!(app.flight().display().verb.text(), "16");
    }

    #[test]
    fn the_crew_keys_work_the_controls() {
        use apollosim_agc::io::ModeControl;
        let mut app = App::flying(Options::default());
        let crew = |app: &App| *app.flight().sim.crew();
        assert_eq!(crew(&app).mode_control, ModeControl::Auto);
        assert!(crew(&app).mode_select_pgncs);
        app.type_key(KeyCode::Char('a'));
        assert_eq!(crew(&app).mode_control, ModeControl::AttitudeHold);
        app.type_key(KeyCode::Char('a'));
        assert_eq!(crew(&app).mode_control, ModeControl::Auto);
        for code in [KeyCode::Char(']'), KeyCode::Char(']'), KeyCode::Char('[')] {
            app.type_key(code);
        }
        assert_eq!(crew(&app).rod_clicks, 1);
        for code in [
            KeyCode::Right,
            KeyCode::Right,
            KeyCode::Up,
            KeyCode::Char('.'),
            KeyCode::Char(','),
            KeyCode::Char(','),
        ] {
            app.type_key(code);
        }
        let clicks = crew(&app).rhc_clicks;
        assert_eq!((clicks.roll, clicks.pitch, clicks.yaw), (2, -1, -1));
        app.type_key(KeyCode::Char('m'));
        assert_eq!(app.switches.mode, ModeSelect::Ags);
        assert!(!crew(&app).mode_select_pgncs);
        app.type_key(KeyCode::Char('m'));
        app.type_key(KeyCode::Char('m'));
        assert!(crew(&app).mode_select_pgncs);
        app.type_key(KeyCode::Char('x'));
        assert_eq!(app.switches.pointer, PointerScale::Hi);
        app.type_key(KeyCode::Char('o'));
        assert_eq!(app.switches.monitor, QuantityMonitor::Des2);
        app.type_key(KeyCode::Char('A'));
        app.type_key(KeyCode::Char('S'));
        assert!(crew(&app).abort && crew(&app).abort_stage);
        // Without a flight, only the instrument switches turn.
        let mut app = App::cockpit();
        app.type_key(KeyCode::Char('a'));
        app.type_key(KeyCode::Char('o'));
        assert_eq!(app.switches.monitor, QuantityMonitor::Des2);
    }

    /// Steps the flight of `app` answering PRO until `done`.
    fn fly_until(app: &mut App, done: impl Fn(&Flight) -> bool) {
        let flight = app.flight.as_mut().unwrap();
        while !done(flight) {
            flight.step();
            let d = *flight.display();
            if d.flashing && (d.verb.text() == "99" || d.noun.text() == "64") {
                flight.key(Key::Pro.input());
            }
        }
    }

    #[test]
    fn d_opens_the_debrief_which_holds_the_flight_and_esc_returns() {
        let (terminal, stats, ..) = on_missions(
            (160, 48),
            vec![
                (secs(1.0), press(KeyCode::Enter)),
                (secs(2.0), press(KeyCode::Char('d'))),
                (secs(12.0), press(KeyCode::Char('q'))),
            ],
        );
        let content = screen(&terminal);
        for part in [
            "DEBRIEF",
            "ALTITUDE · ft",
            "In flight",
            "r replay",
            "esc flight",
        ] {
            assert!(content.contains(part), "{part}");
        }
        assert!(stats.unwrap().steps <= 51, "held while the debrief is open");
        let mut app = App::flying(Options::default());
        app.type_key(KeyCode::Char('d'));
        assert!(app.debrief);
        app.type_key(KeyCode::Char('?'));
        app.type_key(KeyCode::Esc);
        assert!(app.debrief && !app.help, "Esc closes the help first");
        app.type_key(KeyCode::Char('x'));
        assert_eq!(
            app.switches.pointer,
            PointerScale::default(),
            "no crew key here"
        );
        assert_eq!(
            app.type_key(KeyCode::Char('t')),
            Flow::Save(Setting::Theme(app.look.flavor))
        );
        app.type_key(KeyCode::Esc);
        assert!(!app.debrief && app.flight.is_some());
        assert_eq!(app.type_key(KeyCode::Char('d')), Flow::Continue);
        assert_eq!(app.type_key(KeyCode::Char('q')), Flow::Quit);
        // Without a flight, d does nothing.
        let mut app = App::cockpit();
        app.type_key(KeyCode::Char('d'));
        assert!(!app.debrief);
    }

    #[test]
    fn the_debrief_opens_after_landing_and_r_replays() {
        let mut app = App::flying(Options::default());
        fly_until(&mut app, |f| f.at_rest().is_some());
        app.watch();
        assert!(!app.debrief, "not before 10 s at rest");
        fly_until(&mut app, |f| f.at_rest().unwrap() >= DEBRIEF_AFTER);
        app.watch();
        assert!(app.debrief);
        let terminal = drawn(&app, (160, 48));
        let content = screen(&terminal);
        assert!(content.contains("Nominal landing"), "{content}");
        assert!(content.contains("/ 100"));
        // Once: closed, it stays closed.
        app.type_key(KeyCode::Esc);
        app.watch();
        assert!(!app.debrief);
        app.type_key(KeyCode::Char('d'));
        let steps = app.flight().recording().steps;
        app.type_key(KeyCode::Char('r'));
        assert!(!app.debrief && app.flight().is_replay());
        assert_eq!(app.flight().get().to_string(), "102:23:05");
        let content = screen(&drawn(&app, (160, 48)));
        assert!(
            content.contains("powered descent · P63 · REPLAY"),
            "{content}"
        );
        // The replay flies the same flight.
        let flight = app.flight.as_mut().unwrap();
        for _ in 0..steps {
            flight.step();
        }
        assert!(flight.at_rest().is_some());
        let content = screen(&drawn(
            &App {
                debrief: true,
                ..app
            },
            (160, 48),
        ));
        assert!(content.contains("DEBRIEF · REPLAY"));
        // Too small.
        let mut app = App::flying(Options::default());
        app.debrief = true;
        assert!(screen(&drawn(&app, (80, 20))).contains("Terminal too small"));
    }

    /// A fresh, empty folder for one test.
    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("apollosim-app-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn w_saves_the_flight_and_l_resumes_it_exactly() {
        let dir = scratch("save");
        let path = dir.join(settings::FLIGHT_FILE);
        let mut app = App::flying(Options {
            fuel: FuelMargin::Tight,
            ..Options::default()
        });
        app.flight_file = Some(path.clone());
        app.type_key(KeyCode::Char('m'));
        fly_until(&mut app, |f| f.program() == 64);
        app.type_key(KeyCode::Char('w'));
        let get = app.flight().get();
        let notice = app.notice.clone().unwrap();
        assert_eq!(notice, format!("flight saved at GET {get}; l resumes it"));
        let content = screen(&drawn(&app, (160, 48)));
        assert!(content.contains(&format!("P64 · {notice}")), "{content}");
        app.type_key(KeyCode::Char('x'));
        assert_eq!(app.notice, None, "until the next key");
        assert!(matches!(&app.saved, Some(Ok(r)) if r == app.flight().recording()));
        let state = *app.flight().sim.state();
        // Back on the select screen, the saved flight is listed; then resumed.
        app.type_key(KeyCode::Esc);
        app.options = Options::default();
        app.switches = Switches::default();
        let content = screen(&drawn(&app, (160, 48)));
        assert!(content.contains("saved flight") && content.contains(&format!("GET {get}")));
        app.type_key(KeyCode::Char('l'));
        assert_eq!(app.screen, Screen::Cockpit);
        assert_eq!(app.flight().get(), get);
        assert_eq!(*app.flight().sim.state(), state);
        assert!(!app.flight().is_replay());
        assert_eq!(app.options.fuel, FuelMargin::Tight, "its options");
        assert_eq!(
            app.switches.mode,
            ModeSelect::LandingRadar,
            "as saved: m turned it"
        );
        assert_eq!(app.notice, Some(format!("flight resumed at GET {get}")));
        // A new start reads the file.
        let (terminal, ..) = drive_from(
            Start {
                screen: Screen::Missions,
                flight_file: Some(path.clone()),
                ..Start::default()
            },
            Look::default(),
            (160, 48),
            vec![(secs(0.1), Item::Stall(Duration::ZERO))],
            &mut fitted(),
        );
        assert!(screen(&terminal).contains(&format!("GET {get}")));
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn lunar_orbit_insertion_draws_the_moon_map_and_resumes_as_a_cruise() {
        let dir = scratch("loi");
        let path = dir.join(settings::FLIGHT_FILE);
        let mut app = App {
            cruise: Some(Box::new(Cruise::new(Options {
                phase: FlightPhase::LunarOrbit,
                ..Options::default()
            }))),
            ..App::cockpit()
        };
        app.flight_file = Some(path);
        app.cruise.as_mut().unwrap().step();
        let content = screen(&drawn(&app, (160, 48)));
        for needle in [
            "lunar orbit insertion",
            "LUNAR ORBIT",
            "MOON",
            "LOI-1",
            "HA ",
        ] {
            assert!(content.contains(needle), "{needle} in {content}");
        }
        app.type_key(KeyCode::Char('w'));
        let get = app.cruise.as_ref().unwrap().get();
        app.type_key(KeyCode::Esc);
        app.cruise = None;
        app.type_key(KeyCode::Char('l'));
        let cruise = app.cruise.as_ref().expect("resumed as a cruise");
        assert!(cruise.is_lunar());
        assert_eq!(cruise.get(), get);
        app.type_key(KeyCode::Char('j'));
        assert_eq!(
            app.notice.as_deref(),
            Some("no jump now: before LOI-1, during a burn or within 15 min of an event")
        );
        assert!(app.flight.is_none());
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn saving_or_resuming_says_why_it_cannot() {
        let mut app = App::flying(Options::default());
        app.type_key(KeyCode::Char('w'));
        assert!(
            app.notice
                .as_deref()
                .unwrap()
                .contains("no configuration folder")
        );
        // A folder where the file should be.
        let dir = scratch("cannot");
        app.flight_file = Some(dir.clone());
        app.type_key(KeyCode::Char('w'));
        assert!(
            app.notice
                .as_deref()
                .unwrap()
                .starts_with("could not save the flight")
        );
        assert!(app.saved.is_none());
        app.type_key(KeyCode::Esc);
        app.type_key(KeyCode::Char('l'));
        assert_eq!(
            app.notice.as_deref(),
            Some("no saved flight: w saves one in flight")
        );
        assert_eq!(app.screen, Screen::Missions);
        let content = screen(&drawn(&app, (160, 48)));
        assert!(content.contains("no saved flight"), "{content}");
        assert!(!content.contains("saved flight  "), "not listed");
        app.saved = Some(Err("ignored flight.txt: not a saved flight".into()));
        assert!(screen(&drawn(&app, (160, 48))).contains("unreadable"));
        app.type_key(KeyCode::Char('l'));
        assert_eq!(
            app.notice.as_deref(),
            Some("ignored flight.txt: not a saved flight")
        );
        assert_eq!(app.screen, Screen::Missions);
        // Under the help, l does nothing; w without a flight neither.
        app.type_key(KeyCode::Char('?'));
        app.type_key(KeyCode::Char('l'));
        assert_eq!(app.notice, None);
        let mut app = App::cockpit();
        app.type_key(KeyCode::Char('w'));
        assert_eq!(app.notice, None);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn a_flight_resumed_after_landing_does_not_reopen_the_debrief() {
        let mut app = App::flying(Options::default());
        fly_until(&mut app, |f| {
            f.at_rest().is_some_and(|rest| rest >= DEBRIEF_AFTER)
        });
        app.saved = Some(Ok(app.flight().recording().clone()));
        app.type_key(KeyCode::Esc);
        app.type_key(KeyCode::Char('l'));
        app.watch();
        assert!(app.debriefed && !app.debrief);
    }

    #[test]
    fn the_compact_cockpit_flies_too() {
        let (terminal, ..) = on_missions(
            (120, 36),
            vec![
                (secs(1.0), press(KeyCode::Enter)),
                (secs(1.5), press(KeyCode::Tab)),
                (secs(2.0), press(KeyCode::Char('q'))),
            ],
        );
        let content = screen(&terminal);
        assert!(content.contains("GET 102:23:0"), "{content}");
        assert!(content.contains("DSKY · LGC"));
    }

    #[test]
    fn enter_on_a_phase_coming_soon_does_nothing() {
        // Apollo 12 flies its descent only: its phase 01 is coming soon.
        let after = missions_after("m↑↑↑↑⏎");
        assert!(screen(&after).contains("Mission phases"));
        assert!(chosen_row(&after).contains("01  Launch & Earth orbit"));
        assert_eq!(
            after.backend().buffer(),
            missions_after("m↑↑↑↑").backend().buffer()
        );
    }

    #[test]
    fn apollo_11_s_launch_is_launched_from_phase_01() {
        let mut app = App {
            chosen: LAUNCH,
            ..App::default()
        };
        app.select_key(KeyCode::Enter);
        let cruise = app.cruise.as_ref().expect("the launch");
        assert_eq!(cruise.options().phase, FlightPhase::Launch);
        assert_eq!(cruise.get().to_string(), "000:00:00");
        let mut terminal = Terminal::new(TestBackend::new(160, 48)).unwrap();
        terminal.draw(|f| draw(f, &app)).unwrap();
        let content = screen(&terminal);
        for part in [
            "Apollo 11 · launch and Earth orbit · P02",
            "SATURN V",
            "ABORT MODE I-A",
            "NEXT LIFT-OFF",
            "DSKY · CMC",
        ] {
            assert!(content.contains(part), "{part}\n{content}");
        }
        // No jump during the boost.
        app.key(KeyCode::Char('j'));
        assert!(app.notice.as_deref().unwrap().starts_with("no jump now"));
        // Through the boost: P11, then in orbit, a jump to the ΔAZ call.
        let cruise = app.cruise.as_mut().unwrap();
        while cruise.insertion().is_none() {
            cruise.step();
        }
        assert_eq!(cruise.program(), 11);
        let mut terminal = Terminal::new(TestBackend::new(160, 48)).unwrap();
        terminal.draw(|f| draw(f, &app)).unwrap();
        let content = screen(&terminal);
        assert!(
            content.contains("ORBIT 10") && content.contains("Columbia: Shutdown."),
            "{content}"
        );
        app.key(KeyCode::Char('j'));
        assert!(
            app.notice
                .as_deref()
                .unwrap()
                .starts_with("jumped to GET 000:18:30")
        );
        // Its debrief: the insertion against Apollo 11's.
        app.key(KeyCode::Char('d'));
        let mut terminal = Terminal::new(TestBackend::new(160, 48)).unwrap();
        terminal.draw(|f| draw(f, &app)).unwrap();
        let content = screen(&terminal);
        for part in [
            "launch and Earth orbit · debrief",
            "ALTITUDE",
            "INSERTION",
            "103.2",
            "SRC-51",
        ] {
            assert!(content.contains(part), "{part}\n{content}");
        }
        // Apollo 12 does not fly it.
        let mut app = App {
            chosen: LAUNCH,
            ..App::default()
        };
        app.select_key(KeyCode::Char('m'));
        app.select_key(KeyCode::Enter);
        assert!(app.cruise.is_none());
    }

    #[test]
    fn on_the_select_screen_no_key_reaches_the_computer() {
        let (_, stats, _, agc) = on_missions((160, 48), typed("v3n +-p/r\t", 1.5));
        assert!(agc.keys.is_empty());
        assert_eq!(stats.unwrap().steps, 0, "space does not start the clock");
        // Clicks neither.
        let (_, _, _, agc) = on_missions(
            (160, 48),
            vec![
                (secs(0.1), click(120, 30)),
                (secs(0.2), press(KeyCode::Char('q'))),
            ],
        );
        assert!(agc.keys.is_empty());
        // The screen is the same as without those keys.
        assert_eq!(
            missions_after("v3n +-p/r\t").backend().buffer(),
            missions_after("").backend().buffer()
        );
    }

    #[test]
    fn theme_help_and_quit_work_on_the_select_screen() {
        let (_, _, saved, _) = on_missions((160, 48), typed("t", 0.5));
        assert_eq!(saved, [Flavor::Mocha.next()]);
        let help = missions_after("?");
        let content = screen(&help);
        assert!(content.contains("Mission select"));
        assert!(content.contains("Choose a mission phase"));
        // Under the help, the arrows and Enter do nothing.
        let under = missions_after("?↓⏎?");
        assert!(chosen_row(&under).contains("05  Powered descent"));
        assert!(screen(&under).contains("Mission phases"));
        // Esc closes the help first, then quits.
        let (_, result, ..) = on_missions((160, 48), typed("?⎋", 0.5));
        assert!(result.is_ok());
        let (_, result, ..) = on_missions((160, 48), vec![(secs(0.1), press(KeyCode::Esc))]);
        assert!(result.is_ok(), "Esc quits");
    }

    #[test]
    fn the_select_screen_adapts_to_the_terminal() {
        let (terminal, ..) = on_missions((120, 36), quit_at(0.2));
        let content = screen(&terminal);
        assert!(content.contains("Mission phases") && !content.contains("Earthrise"));
        let (terminal, ..) = on_missions((119, 36), quit_at(0.2));
        assert!(screen(&terminal).contains("Terminal too small"));
    }

    #[test]
    fn event_source_errors_propagate() {
        let mut terminal = Terminal::new(TestBackend::new(160, 48)).unwrap();
        let result = run(
            &mut terminal,
            Look::default(),
            Start {
                screen: Screen::Cockpit,
                alarms: false,
                flight_file: None,
            },
            |_| {},
            &mut MockAgc::p00(),
            || Duration::ZERO,
            |_| Err(io::Error::other("terminal gone")),
        );
        assert!(result.is_err());
    }

    /// The screen after keying `text` (see [`typed`]) at `size`, on `screen`, with the simplified
    /// computer; the script ends without quitting, so the panel can still be open.
    fn with_lgc(screen: Screen, size: (u16, u16), text: &str) -> Terminal<TestBackend> {
        let mut script = typed(text, 0.0);
        // Instead of quitting, let one more frame be drawn: the script then runs out.
        let (end, _) = script.pop().unwrap();
        let last = script.last().map_or(end, |(at, _)| *at);
        script.push((last + secs(0.1), Item::Stall(Duration::ZERO)));
        let (terminal, ..) = drive(screen, Look::default(), size, script, &mut Lgc::new());
        terminal
    }

    #[test]
    fn slash_opens_the_reference_in_both_screens() {
        for (screen, size) in [
            (Screen::Cockpit, (160, 48)),
            (Screen::Cockpit, (120, 36)),
            (Screen::Dsky, (120, 36)),
        ] {
            let content = rows(&with_lgc(screen, size, "/")).join("\n");
            for part in ["Verbs · nouns · programs", "V16  MONITOR DECIMAL", "/ ▏"] {
                assert!(
                    content.contains(part),
                    "{screen:?} {size:?} {part}\n{content}"
                );
            }
            // Docked right, between the header row and the footer row.
            let (x, y) = find(&with_lgc(screen, size, "/"), "╭ ◆ Verbs").unwrap();
            assert_eq!((x, y), (usize::from(size.0 - 50), 1), "{screen:?}");
        }
        // A computer without tables.
        let (terminal, _) = sandbox((120, 36), typed("/", 0.5));
        assert!(screen(&terminal).contains("No reference for this computer"));
    }

    #[test]
    fn typing_filters_and_reaches_neither_the_dsky_nor_the_mission_keys() {
        let content = screen(&with_lgc(Screen::Cockpit, (160, 48), "/clockx⌫"));
        assert!(content.contains("/ clock▏") && content.contains("N36  TIME OF AGC CLOCK"));
        assert!(!content.contains("V16  MONITOR"));
        // Keys typed into the filter, Esc to close, then q quits.
        let (terminal, agc) = sandbox((120, 36), typed("/v16 tq+?⎋", 1.5));
        assert!(agc.keys.is_empty(), "{:?}", agc.keys);
        let content = screen(&terminal);
        assert!(!content.contains("Verbs · nouns") && !content.contains("PAUSED"));
        // After closing, the DSKY gets the keys again.
        let (_, agc) = sandbox((120, 36), typed("/⎋v", 0.5));
        assert_eq!(agc.keys, [Key::Verb.input()]);
    }

    #[test]
    fn the_reference_scrolls_and_stops_at_the_end() {
        let top = rows(&with_lgc(Screen::Dsky, (120, 36), "/"));
        let down = rows(&with_lgc(Screen::Dsky, (120, 36), "/↓"));
        assert_ne!(top, down);
        assert_eq!(rows(&with_lgc(Screen::Dsky, (120, 36), "/↓↑")), top);
        let end = rows(&with_lgc(Screen::Dsky, (120, 36), "/⇟⇟⇟⇟⇟⇟"));
        assert_eq!(rows(&with_lgc(Screen::Dsky, (120, 36), "/⇟⇟⇟⇟⇟⇟⇟⇟↓")), end);
        assert!(end.join("\n").contains("P00  LGC IDLING"));
        assert_eq!(
            rows(&with_lgc(Screen::Dsky, (120, 36), "/⇟⇟⇟⇟⇟⇟⇞⇞⇞⇞⇞⇞")),
            top
        );
        // A new filter starts at the top.
        let filtered = rows(&with_lgc(Screen::Dsky, (120, 36), "/⇟⇟n3"));
        assert!(filtered.join("\n").contains("NOUNS"));
    }

    #[test]
    fn clicks_under_the_reference_press_nothing() {
        let side = layout::side(Rect::new(0, 0, 160, 48));
        let key = Key::ALL
            .into_iter()
            .find(|&k| side.contains(cell_of(FULL_DSKY, k).into()))
            .unwrap();
        let (x, y) = cell_of(FULL_DSKY, key);
        let script = |open: bool| {
            let mut s = vec![];
            if open {
                s.push((secs(0.1), press(KeyCode::Char('/'))));
            }
            s.push((secs(0.2), click(x, y)));
            s.push((secs(0.3), press(KeyCode::Esc)));
            s.push((secs(0.4), press(KeyCode::Esc)));
            s
        };
        let (.., agc) = run_full(Look::default(), (160, 48), script(true), fitted());
        assert!(agc.keys.is_empty());
        let (.., agc) = run_full(Look::default(), (160, 48), script(false), fitted());
        assert_eq!(agc.keys, [key.input()]);
    }

    #[test]
    fn the_footer_and_help_tell_the_reference_keys() {
        let footer = rows(&with_lgc(Screen::Dsky, (120, 36), "/")).pop().unwrap();
        assert_eq!(footer.trim_end(), " type filter   ↑↓ scroll   esc close");
        let footer = rows(&with_lgc(Screen::Dsky, (120, 36), "")).pop().unwrap();
        assert!(footer.contains("/ ref"), "{footer}");
        let footer = rows(&with_lgc(Screen::Cockpit, (160, 48), ""))
            .pop()
            .unwrap();
        assert!(footer.contains("/ ref"), "{footer}");
        // The help lists `/`; with the help open, `/` does not open the panel.
        let content = screen(&with_lgc(Screen::Dsky, (120, 36), "?"));
        assert!(
            content.contains("Verb, noun and program reference"),
            "{content}"
        );
        let content = screen(&with_lgc(Screen::Dsky, (120, 36), "?/"));
        assert!(!content.contains("Verbs · nouns"));
    }

    #[test]
    fn g_opens_the_debugger_which_needs_luminary099() {
        let mut app = App::flying(Options::default());
        app.type_key(KeyCode::Char('g'));
        assert!(app.debug.is_some());
        let mut terminal = Terminal::new(TestBackend::new(160, 48)).unwrap();
        terminal.draw(|frame| draw(frame, &app)).unwrap();
        let content = screen(&terminal);
        assert!(content.contains("AGC debugger") && content.contains("Choose Luminary099"));
        assert!(
            content.contains("s step") && content.contains("esc close"),
            "{content}"
        );
        // Without the emulator the keys do nothing; a click under it presses no DSKY key.
        for c in ['s', ' ', 'b', 'x', 'z'] {
            app.type_key(KeyCode::Char(c));
        }
        app.type_key(KeyCode::Char(':'));
        for c in "4020".chars() {
            app.type_key(KeyCode::Char(c));
        }
        app.type_key(KeyCode::Enter);
        assert_eq!(
            app.debug.as_ref().unwrap().notice.as_deref(),
            Some("no emulated computer")
        );
        app.type_key(KeyCode::Tab);
        app.area = Rect::new(0, 0, 160, 48);
        let side = layout::side(app.area);
        assert_eq!(app.key_under(side.x + 1, side.y + 1), None);
        app.type_key(KeyCode::Esc);
        assert!(app.debug.is_none() && app.flight.is_some());
        // Under the help, g does nothing.
        app.help = true;
        app.type_key(KeyCode::Char('g'));
        assert!(app.debug.is_none());
    }

    #[test]
    fn the_debugger_breaks_steps_and_runs_luminary099() {
        use apollosim_sim::scenario::ComputerChoice;
        let mut app = App::flying(Options {
            computer: ComputerChoice::Luminary099,
            ..Options::default()
        });
        let notice = |app: &App| app.debug.as_ref().and_then(|d| d.notice.clone());
        let computer = |app: &App| app.flight().luminary().unwrap().computer().clone();
        let typed = |app: &mut App, text: &str| {
            app.type_key(KeyCode::Char(':'));
            for c in text.chars() {
                app.type_key(KeyCode::Char(c));
            }
            app.type_key(KeyCode::Enter);
        };
        app.type_key(KeyCode::Char('g'));
        typed(&mut app, "P63LM");
        assert_eq!(
            notice(&app).as_deref(),
            Some("breakpoint at 32,2776 (P63LM)")
        );
        typed(&mut app, "p63lm");
        assert_eq!(
            notice(&app).as_deref(),
            Some("breakpoint at 32,2776 (P63LM) removed")
        );
        typed(&mut app, "NOWHERE");
        assert_eq!(
            notice(&app).as_deref(),
            Some("no such address or label: NOWHERE")
        );
        // Typing: backspace and Esc.
        app.type_key(KeyCode::Char(':'));
        app.type_key(KeyCode::Char('9'));
        app.type_key(KeyCode::Backspace);
        app.type_key(KeyCode::Up);
        assert_eq!(app.debug.as_ref().unwrap().input.as_deref(), Some(""));
        app.type_key(KeyCode::Esc);
        assert!(app.debug.as_ref().unwrap().input.is_none());
        typed(&mut app, "4020");
        assert_eq!(notice(&app).as_deref(), Some("breakpoint at 4020"));
        app.type_key(KeyCode::Esc);
        assert!(app.debug.is_none());
        // T4RUPT comes within a few steps: the flight holds and the debugger opens.
        for _ in 0..20 {
            app.flight.as_mut().unwrap().step();
        }
        assert!(app.flight().halted());
        app.watch();
        assert_eq!(
            notice(&app).as_deref(),
            Some("halted at 4020: the flight holds still")
        );
        let mut terminal = Terminal::new(TestBackend::new(160, 48)).unwrap();
        terminal.draw(|frame| draw(frame, &app)).unwrap();
        let content = screen(&terminal);
        assert!(
            content.contains("HALTED at 4020") && content.contains("INTERRUPT_LEAD_INS.agc"),
            "{content}"
        );
        let done = computer(&app).cpu().instructions();
        app.type_key(KeyCode::Char('s'));
        assert_eq!(computer(&app).cpu().instructions(), done + 1);
        app.type_key(KeyCode::Char('b'));
        assert_eq!(notice(&app).as_deref(), Some("breakpoint at 4021"));
        app.type_key(KeyCode::Char('b'));
        assert_eq!(notice(&app).as_deref(), Some("breakpoint at 4021 removed"));
        app.type_key(KeyCode::Char('x'));
        assert!(computer(&app).breakpoints().is_empty());
        app.type_key(KeyCode::Char(' '));
        assert!(!app.flight().halted());
        app.type_key(KeyCode::Char(' '));
        assert!(app.flight().halted());
        // Closing lets the computer run.
        app.type_key(KeyCode::Char('g'));
        assert!(app.debug.is_none() && !app.flight().halted());
        app.type_key(KeyCode::Char('g'));
        app.type_key(KeyCode::Char(' '));
        app.type_key(KeyCode::Esc);
        assert!(!app.flight().halted());
    }

    /// The app launched on `chosen` with hints on, drawn once on a `size` terminal.
    fn hinted(chosen: usize, size: (u16, u16)) -> (App, Terminal<TestBackend>) {
        let mut app = App {
            chosen,
            look: Look {
                hints: true,
                ..Look::default()
            },
            ..App::default()
        };
        app.select_key(KeyCode::Enter);
        app.dsky = *app
            .cruise
            .as_ref()
            .map_or_else(|| app.flight.as_ref().unwrap().display(), |c| c.display());
        app.advise();
        let mut terminal = Terminal::new(TestBackend::new(size.0, size.1)).unwrap();
        terminal.draw(|f| draw(f, &app)).unwrap();
        (app, terminal)
    }

    #[test]
    fn a_fresh_tli_says_to_watch_the_burn_on_v16n62() {
        // At the minimum height the hint shares the footer row.
        let (_, terminal) = hinted(TRANSLUNAR, (160, 48));
        let last = rows(&terminal).pop().unwrap();
        assert!(last.starts_with("  NEXT  "), "{last}");
        assert!(last.contains("V16N62E"), "{last}");
        // One row taller: a row of its own, the key bar below it untouched.
        let (_, terminal) = hinted(TRANSLUNAR, (160, 49));
        let mut rows = rows(&terminal);
        let footer = rows.pop().unwrap();
        let next = rows.pop().unwrap();
        assert!(
            next.starts_with("  NEXT  ") && next.contains("V16N62E"),
            "{next}"
        );
        assert!(!footer.contains("NEXT"), "{footer}");
    }

    #[test]
    fn h_turns_the_hints_off_and_on_and_saves_the_choice() {
        let (mut app, _) = hinted(TRANSLUNAR, (160, 49));
        assert_eq!(
            app.key(KeyCode::Char('h')),
            Flow::Save(Setting::Hints(false))
        );
        let mut terminal = Terminal::new(TestBackend::new(160, 49)).unwrap();
        terminal.draw(|f| draw(f, &app)).unwrap();
        assert!(!screen(&terminal).contains(" NEXT "));
        assert_eq!(
            app.key(KeyCode::Char('h')),
            Flow::Save(Setting::Hints(true))
        );
        // On the mission select screen too, and never a hint there.
        let mut app = App::default();
        assert_eq!(
            app.key(KeyCode::Char('h')),
            Flow::Save(Setting::Hints(true))
        );
        assert!(!app.hints_shown());
    }

    #[test]
    fn an_operator_error_is_explained() {
        let (mut app, _) = hinted(TRANSLUNAR, (160, 49));
        // V99E: no such verb.
        for code in [
            KeyCode::Char('v'),
            KeyCode::Char('9'),
            KeyCode::Char('9'),
            KeyCode::Enter,
        ] {
            if let Flow::Keypad(input) = app.key(code) {
                app.cruise.as_mut().unwrap().key(input);
            }
            for _ in 0..20 {
                app.cruise.as_mut().unwrap().step();
            }
        }
        app.dsky = *app.cruise.as_ref().unwrap().display();
        app.advise();
        let mut terminal = Terminal::new(TestBackend::new(160, 49)).unwrap();
        terminal.draw(|f| draw(f, &app)).unwrap();
        let next = rows(&terminal)[47].clone();
        assert!(
            next.starts_with("  FIX  ") && next.contains("r (RSET)"),
            "{next}"
        );
    }

    #[test]
    fn every_phase_shows_a_hint_at_launch() {
        for chosen in [FIRST, ASCENT, RENDEZVOUS, TRANSLUNAR, ENTRY] {
            let (app, terminal) = hinted(chosen, (120, 37));
            assert!(!app.guide.hint().text.is_empty(), "phase {chosen}");
            let next = rows(&terminal)[35].clone();
            assert!(next.starts_with("  NEXT  "), "phase {chosen}: {next}");
        }
    }

    fn translunar() -> App {
        let mut app = App {
            chosen: TRANSLUNAR,
            ..App::default()
        };
        app.select_key(KeyCode::Enter);
        app
    }

    fn header(app: &App) -> String {
        let mut terminal = Terminal::new(TestBackend::new(160, 48)).unwrap();
        terminal.draw(|f| draw(f, app)).unwrap();
        rows(&terminal)[0].clone()
    }

    #[test]
    fn fast_forward_stops_two_minutes_before_the_step_at_x1() {
        use apollosim_sim::cruise::world::TLI_IGNITION;
        let mut app = translunar();
        app.key(KeyCode::Char('+'));
        app.key(KeyCode::Char('>'));
        assert!(app.fast.is_some(), "{:?}", app.notice);
        assert_eq!(app.time.warp().to_string(), "×1");
        let shown = header(&app);
        assert!(shown.contains("▶▶ TLI −2:00 · 000:08:16"), "{shown}");
        assert!(!shown.contains("×1"), "{shown}");
        app.run_fast(|| true);
        assert!(app.fast.is_none());
        let get = app.cruise.as_ref().unwrap().get().elapsed();
        let stop = TLI_IGNITION - fast::LEAD;
        assert!(get >= stop && get < stop + STEP, "{get:?}");
        assert_eq!(app.notice.as_deref(), Some("TLI in 2:00"));
        assert_eq!(app.time.warp().to_string(), "×1");
        assert!(!app.time.is_paused());
    }

    #[test]
    fn the_engine_lighting_stops_a_fast_forward() {
        let mut app = translunar();
        let cruise = app.cruise.as_ref().unwrap();
        app.fast = Some(FastForward {
            step: fast::Step::new(Duration::from_secs(10 * 3600), "far"),
            start: cruise.attention(),
        });
        app.run_fast(|| true);
        assert!(app.fast.is_none());
        assert_eq!(
            app.notice.as_deref(),
            Some("fast-forward stopped: engine on")
        );
        assert!(app.cruise.as_ref().unwrap().world.burning());
    }

    #[test]
    fn a_fast_forward_runs_within_its_budget() {
        let mut app = translunar();
        app.key(KeyCode::Char('>'));
        let calls = Cell::new(0);
        let steps = app.run_fast(|| {
            calls.set(calls.get() + 1);
            calls.get() < 3
        });
        assert_eq!(steps, 3 * 64);
        assert!(app.fast.is_some(), "still under way");
    }

    #[test]
    fn time_keys_stop_a_fast_forward_before_their_own_action() {
        for (key, warp, paused) in [
            (KeyCode::Char('>'), "×1", false),
            (KeyCode::Char(' '), "×1", true),
            (KeyCode::Char('+'), "×2", false),
            (KeyCode::Char('-'), "×1", false),
        ] {
            let mut app = translunar();
            app.key(KeyCode::Char('>'));
            assert!(app.fast.is_some());
            app.key(key);
            assert!(app.fast.is_none(), "{key:?}");
            assert_eq!(app.time.warp().to_string(), warp, "{key:?}");
            assert_eq!(app.time.is_paused(), paused, "{key:?}");
        }
        // j stops it, then answers as a jump does.
        let mut app = translunar();
        app.key(KeyCode::Char('>'));
        app.key(KeyCode::Char('j'));
        assert!(app.fast.is_none());
        assert!(app.notice.as_deref().unwrap().starts_with("no jump now"));
        // Esc stops it and leaves the flight.
        let mut app = translunar();
        app.key(KeyCode::Char('>'));
        app.key(KeyCode::Esc);
        assert!(app.fast.is_none() && app.cruise.is_none());
        // The debrief stops it.
        let mut app = translunar();
        app.key(KeyCode::Char('>'));
        app.key(KeyCode::Char('d'));
        assert_eq!(app.run_fast(|| true), 0);
        assert!(app.fast.is_none());
    }

    #[test]
    fn a_refused_fast_forward_says_why() {
        let mut app = App {
            chosen: LAUNCH,
            ..App::default()
        };
        app.select_key(KeyCode::Enter);
        app.key(KeyCode::Char('>'));
        assert!(app.fast.is_none());
        assert_eq!(
            app.notice.as_deref(),
            Some("no fast-forward now: during the boost")
        );
        // During TLI's burn.
        let mut app = translunar();
        let cruise = app.cruise.as_mut().unwrap();
        while !cruise.world.burning() {
            cruise.step();
        }
        app.key(KeyCode::Char('>'));
        assert_eq!(app.notice.as_deref(), Some("no fast-forward now: burning"));
    }

    #[test]
    fn the_descent_fast_forwards_to_two_minutes_before_pdi() {
        let mut app = App {
            chosen: FIRST,
            ..App::default()
        };
        app.select_key(KeyCode::Enter);
        app.key(KeyCode::Char('>'));
        assert!(header(&app).contains("▶▶ PDI −2:00 · 000:08:00"));
        app.run_fast(|| true);
        let flight = app.flight.as_ref().unwrap();
        assert_eq!(flight.get().to_string(), "102:31:05");
        assert_eq!(app.notice.as_deref(), Some("PDI in 2:00"));
        // Two minutes before PDI there is no step ahead.
        app.key(KeyCode::Char('>'));
        assert_eq!(
            app.notice.as_deref(),
            Some("no fast-forward now: no step ahead")
        );
    }
}
