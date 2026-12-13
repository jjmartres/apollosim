//! The executive and the waitlist, with their alarms and the software restart: a simplified
//! model of Luminary099 `EXECUTIVE.agc`, `WAITLIST.agc`, `ALARM_AND_ABORT.agc` and
//! `FRESH_START_AND_RESTART.agc` (SRC-01).
//!
//! Jobs wait in at most [`CORE_SETS`] core sets; a job that needs a VAC area also takes one of
//! [`VAC_AREAS`]. Timed tasks wait in a list of at most [`WAITLIST`]. When there is no room, the
//! computer raises 1201 (no VAC area, checked first, as FINDVAC does), 1202 (no core set) or 1203
//! (waitlist full) through BAILOUT: the code is recorded as FAILREG records it, PROG lights on the
//! first alarm, and the computer restarts in software.
//!
//! Simplification: instead of instructions, each job has a cost in computer time. Each step gives
//! the jobs the step's duration, minus the share counter interrupts steal, and they use it highest
//! priority first. The costs of the descent workload are tuned, not measured (see the APS-32
//! research notes).

use std::time::Duration;

use super::Lgc;

/// Core sets: "SEVEN SETS OF ELEVEN REGISTERS EACH" (`NO.CORES`).
pub const CORE_SETS: usize = 7;

/// VAC areas: VAC1USE to VAC5USE.
pub const VAC_AREAS: usize = 5;

/// Waitlist length: "9 TASKS MAXIMUM".
pub const WAITLIST: usize = 9;

/// The descent cycle period: SERVICER runs every 2 seconds.
const CYCLE: Duration = Duration::from_secs(2);

/// "NO VAC AREAS."
const NO_VAC_AREAS: u16 = 0o1201;
/// "NO CORE SETS AVAILABLE."
const NO_CORE_SETS: u16 = 0o1202;
/// "WAITLIST OVERFLOW -- TOO MANY TASKS."
const WAITLIST_OVERFLOW: u16 = 0o1203;

/// FAILREG+2 already holds an alarm: MULTFAIL adds BIT15.
const MULTIPLE: u16 = 0o40000;
/// POSMAX: the alarm code without BIT15.
const POSMAX: u16 = 0o37777;

/// The recurring work the computer carries.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Workload {
    /// No recurring work: P00.
    #[default]
    Idle,
    /// The powered-descent job mix (P63 to P66), every 2 seconds.
    Descent,
}

/// Computer time stolen from the jobs by counter interrupts.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CycleSteal {
    /// Nothing stolen.
    #[default]
    None,
    /// The rendezvous radar CDUs, left powered on Apollo 11, steal 15% of the computer's time.
    RendezvousRadar,
}

impl CycleSteal {
    /// The share of the computer's time stolen, in percent.
    pub fn percent(self) -> u32 {
        match self {
            Self::None => 0,
            Self::RendezvousRadar => 15,
        }
    }
}

/// A job: work with a priority and a cost in computer time.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Job {
    pub(crate) name: &'static str,
    /// A higher priority runs first.
    pub(crate) priority: u8,
    /// Whether it needs a VAC area (FINDVAC) or not (NOVAC).
    pub(crate) vac: bool,
    /// The computer time it takes.
    pub(crate) cost: Duration,
}

/// The descent guidance and navigation job: PRIO20, FINDVAC (`SERVICER.agc`).
const SERVICER: Job = Job {
    name: "SERVICER",
    priority: 20,
    vac: true,
    cost: Duration::from_millis(1560),
};

/// The landing radar read: PRIO32, NOVAC (`SERVICER.agc`).
const LR_READ: Job = Job {
    name: "LR READ",
    priority: 32,
    vac: false,
    cost: Duration::from_millis(20),
};

/// The descent display update (priority tuned).
const DESCENT_DISPLAY: Job = Job {
    name: "DESCENT DISPLAY",
    priority: 10,
    vac: false,
    cost: Duration::from_millis(80),
};

/// One refresh of the crew's monitor verb (MONDO; priority tuned).
pub(crate) const MONITOR: Job = Job {
    name: "MONITOR",
    priority: 10,
    vac: false,
    cost: Duration::from_millis(50),
};

/// What a task does when due.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum TaskKind {
    /// Starts a descent cycle: SERVICER, the radar read and the display, then the next cycle.
    DescentCycle,
}

/// A timed task in the waitlist.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Task {
    pub(crate) due: Duration,
    pub(crate) kind: TaskKind,
}

/// A job holding a core set.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Waiting {
    job: Job,
    left: Duration,
    /// Scheduling order, for equal priorities.
    seq: u64,
}

/// The executive, the waitlist and the restart state.
#[derive(Clone, Debug, Default)]
pub struct Executive {
    jobs: Vec<Waiting>,
    waitlist: Vec<Task>,
    workload: Workload,
    steal: CycleSteal,
    restarts: u32,
    /// When the next descent cycle is due: the restart-protected phase.
    cycle: Option<Duration>,
    seq: u64,
}

impl Executive {
    /// Core sets holding a job.
    pub fn core_sets_used(&self) -> usize {
        self.jobs.len()
    }

    /// VAC areas in use.
    pub fn vac_areas_used(&self) -> usize {
        self.jobs.iter().filter(|w| w.job.vac).count()
    }

    /// Tasks waiting in the waitlist.
    pub fn tasks(&self) -> usize {
        self.waitlist.len()
    }

    /// Software restarts since the last fresh start.
    pub fn restarts(&self) -> u32 {
        self.restarts
    }

    /// The recurring work.
    pub fn workload(&self) -> Workload {
        self.workload
    }

    /// The time stolen by counter interrupts.
    pub fn cycle_steal(&self) -> CycleSteal {
        self.steal
    }

    /// The names of the waiting jobs, in scheduling order.
    pub fn jobs(&self) -> impl Iterator<Item = &'static str> + '_ {
        self.jobs.iter().map(|w| w.job.name)
    }

    /// Takes a core set (and a VAC area if needed) for `job`, or returns the alarm code.
    fn schedule(&mut self, job: Job) -> Result<(), u16> {
        if job.vac && self.vac_areas_used() >= VAC_AREAS {
            return Err(NO_VAC_AREAS);
        }
        if self.jobs.len() >= CORE_SETS {
            return Err(NO_CORE_SETS);
        }
        self.seq += 1;
        self.jobs.push(Waiting {
            job,
            left: job.cost,
            seq: self.seq,
        });
        Ok(())
    }

    /// Adds a task to the waitlist, or returns the alarm code.
    fn add_task(&mut self, task: Task) -> Result<(), u16> {
        if self.waitlist.len() >= WAITLIST {
            return Err(WAITLIST_OVERFLOW);
        }
        self.waitlist.push(task);
        Ok(())
    }

    /// Removes and returns the earliest task due by `now`.
    fn due(&mut self, now: Duration) -> Option<Task> {
        let (i, _) = self
            .waitlist
            .iter()
            .enumerate()
            .filter(|(_, t)| t.due <= now)
            .min_by_key(|(_, t)| t.due)?;
        Some(self.waitlist.remove(i))
    }

    /// Spends `budget` of computer time on the jobs, highest priority first, then in scheduling
    /// order; a job that has used its cost ends and frees its core set and VAC area.
    fn run(&mut self, mut budget: Duration) {
        while !budget.is_zero() {
            let Some(i) = (0..self.jobs.len()).max_by_key(|&i| {
                let w = &self.jobs[i];
                (w.job.priority, std::cmp::Reverse(w.seq))
            }) else {
                break;
            };
            let w = &mut self.jobs[i];
            let used = w.left.min(budget);
            w.left -= used;
            budget -= used;
            if w.left.is_zero() {
                self.jobs.remove(i);
            }
        }
    }

    /// The software restart: jobs, VAC areas and tasks cleared, the protected descent cycle
    /// re-established at its cadence.
    fn restart(&mut self) {
        self.jobs.clear();
        self.waitlist.clear();
        self.restarts += 1;
        if let Some(due) = self.cycle {
            self.waitlist.push(Task {
                due,
                kind: TaskKind::DescentCycle,
            });
        }
    }
}

impl Lgc {
    /// Apollo 11's alarms: the descent workload, with the rendezvous radar stealing 15% of the
    /// computer's time. Key a monitor verb (V16 N68) to overload it.
    pub fn apollo11_alarms() -> Lgc {
        let mut lgc = Lgc::new();
        lgc.set_cycle_steal(CycleSteal::RendezvousRadar);
        lgc.set_workload(Workload::Descent);
        lgc
    }

    /// The executive, read-only.
    pub fn executive(&self) -> &Executive {
        &self.executive
    }

    /// Sets the recurring work. The descent cycle starts at the next step.
    pub fn set_workload(&mut self, workload: Workload) {
        if workload == self.executive.workload {
            return;
        }
        self.executive.workload = workload;
        self.executive
            .waitlist
            .retain(|t| t.kind != TaskKind::DescentCycle);
        self.executive.cycle = None;
        if workload == Workload::Descent {
            self.executive.cycle = Some(self.clock);
            self.add_task(Task {
                due: self.clock,
                kind: TaskKind::DescentCycle,
            });
        }
    }

    /// Sets the time stolen by counter interrupts.
    pub fn set_cycle_steal(&mut self, steal: CycleSteal) {
        self.executive.steal = steal;
    }

    /// Schedules `job` (NOVAC or FINDVAC); on overflow, BAILOUT. Returns whether it was scheduled.
    pub(crate) fn schedule(&mut self, job: Job) -> bool {
        match self.executive.schedule(job) {
            Ok(()) => true,
            Err(code) => {
                self.bailout(code);
                false
            }
        }
    }

    /// Adds a waitlist task; on overflow, BAILOUT. Returns whether it was added.
    pub(crate) fn add_task(&mut self, task: Task) -> bool {
        match self.executive.add_task(task) {
            Ok(()) => true,
            Err(code) => {
                self.bailout(code);
                false
            }
        }
    }

    /// BAILOUT: records the alarm, then restarts in software. RESTART stays dark: only a hardware
    /// restart (GOJAM) lights it.
    pub(crate) fn bailout(&mut self, code: u16) {
        self.record_alarm(code);
        self.executive.restart();
        // The crew's monitor (MONDO) is not restart-protected.
        self.stop_monitor();
    }

    /// CHKFAIL1: the first alarm in FAILREG (and PROG lights), the second in FAILREG+1, later ones
    /// in FAILREG+2, with BIT15 added when it already held one (MULTFAIL).
    fn record_alarm(&mut self, code: u16) {
        if self.alarms[0] == 0 {
            self.alarms[0] = code;
            self.display.set_light(crate::dsky::Light::Prog, true);
        } else if self.alarms[1] == 0 {
            self.alarms[1] = code;
        } else if self.alarms[2] & POSMAX != 0 {
            self.alarms[2] = code | MULTIPLE;
        } else {
            self.alarms[2] = code;
        }
    }

    /// Runs the executive for a step of `dt` that ended at the current clock: the due tasks, then
    /// the jobs. COMP ACTY shows whether jobs are waiting (the light test drives it while it runs).
    pub(crate) fn run_executive(&mut self, dt: Duration) {
        while let Some(task) = self.executive.due(self.clock) {
            match task.kind {
                TaskKind::DescentCycle => self.descent_cycle(task.due),
            }
        }
        let budget = dt * (100 - self.executive.steal.percent()) / 100;
        self.executive.run(budget);
        if !self.light_test_running() {
            self.display.comp_acty = !self.executive.jobs.is_empty();
        }
    }

    /// One descent cycle, due at `due`: the next cycle, then the three jobs. An overflow stops the
    /// cycle there; the restart re-establishes the next one.
    fn descent_cycle(&mut self, due: Duration) {
        let next = due + CYCLE;
        self.executive.cycle = Some(next);
        let _ = self.add_task(Task {
            due: next,
            kind: TaskKind::DescentCycle,
        }) && self.schedule(LR_READ)
            && self.schedule(SERVICER)
            && self.schedule(DESCENT_DISPLAY);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Agc;
    use crate::dsky::{Key, Light};
    use crate::io::Sensors;

    const STEP: Duration = Duration::from_millis(20);

    fn job(name: &'static str, priority: u8, vac: bool, ms: u64) -> Job {
        Job {
            name,
            priority,
            vac,
            cost: Duration::from_millis(ms),
        }
    }

    fn task(s: u64) -> Task {
        Task {
            due: Duration::from_secs(s),
            kind: TaskKind::DescentCycle,
        }
    }

    /// Keys a sequence: `V` VERB, `N` NOUN, `E` ENTR, `R` RSET and digits.
    fn keys(lgc: &mut Lgc, sequence: &str) {
        for c in sequence.chars() {
            let key = match c {
                'V' => Key::Verb,
                'N' => Key::Noun,
                'E' => Key::Entr,
                'R' => Key::Rset,
                d => Key::Digit(d.to_digit(10).unwrap() as u8),
            };
            lgc.key(key.input());
        }
    }

    /// Steps until the first alarm or `seconds` elapse; returns the seconds it took, if any.
    fn until_alarm(lgc: &mut Lgc, seconds: u32) -> Option<f64> {
        let start = lgc.executive().restarts();
        for i in 1..=seconds * 50 {
            lgc.step(STEP, &Sensors::default());
            if lgc.executive().restarts() > start {
                return Some(f64::from(i) / 50.0);
            }
        }
        None
    }

    // User story 2: the limits.

    #[test]
    fn the_eighth_job_finds_no_core_set() {
        let mut e = Executive::default();
        for _ in 0..CORE_SETS {
            assert_eq!(e.schedule(job("J", 10, false, 100)), Ok(()));
        }
        assert_eq!(e.schedule(job("J", 10, false, 100)), Err(0o1202));
        assert_eq!(e.core_sets_used(), 7);
    }

    #[test]
    fn the_sixth_vac_job_finds_no_vac_area_even_with_core_sets_free() {
        let mut e = Executive::default();
        for _ in 0..VAC_AREAS {
            assert_eq!(e.schedule(job("V", 10, true, 100)), Ok(()));
        }
        assert_eq!(e.vac_areas_used(), 5);
        assert_eq!(e.schedule(job("V", 10, true, 100)), Err(0o1201));
        // A NOVAC job still fits; with every core set taken, VAC is still checked first.
        assert_eq!(e.schedule(job("N", 10, false, 100)), Ok(()));
        assert_eq!(e.schedule(job("N", 10, false, 100)), Ok(()));
        assert_eq!(e.schedule(job("V", 10, true, 100)), Err(0o1201));
        assert_eq!(e.schedule(job("N", 10, false, 100)), Err(0o1202));
    }

    #[test]
    fn the_tenth_task_overflows_the_waitlist() {
        let mut e = Executive::default();
        for s in 0..9 {
            assert_eq!(e.add_task(task(s)), Ok(()));
        }
        assert_eq!(e.tasks(), 9);
        assert_eq!(e.add_task(task(9)), Err(0o1203));
    }

    #[test]
    fn higher_priority_runs_first_then_first_come() {
        let mut e = Executive::default();
        e.schedule(job("LOW", 20, false, 100)).unwrap();
        e.schedule(job("HIGH", 32, false, 100)).unwrap();
        e.schedule(job("LOW2", 20, false, 100)).unwrap();
        e.run(Duration::from_millis(100));
        assert_eq!(e.jobs().collect::<Vec<_>>(), ["LOW", "LOW2"]);
        e.run(Duration::from_millis(150));
        assert_eq!(e.jobs().collect::<Vec<_>>(), ["LOW2"]);
        e.run(Duration::from_secs(1));
        assert_eq!(e.core_sets_used(), 0);
    }

    #[test]
    fn stolen_time_is_taken_from_the_jobs() {
        assert_eq!(CycleSteal::None.percent(), 0);
        let mut lgc = Lgc::new();
        lgc.set_cycle_steal(CycleSteal::RendezvousRadar);
        assert_eq!(lgc.executive().cycle_steal(), CycleSteal::RendezvousRadar);
        // 100 ms of work, 20 ms steps at 85%: 17 ms a step, so 6 steps leave 2 ms.
        assert!(lgc.schedule(job("J", 10, false, 100)));
        for _ in 0..5 {
            lgc.step(STEP, &Sensors::default());
        }
        assert_eq!(lgc.executive().core_sets_used(), 1);
        assert!(lgc.display().comp_acty);
        lgc.step(STEP, &Sensors::default());
        assert_eq!(lgc.executive().core_sets_used(), 0);
        assert!(!lgc.display().comp_acty);
    }

    #[test]
    fn an_idle_computer_holds_no_job_and_comp_acty_is_dark() {
        let mut lgc = Lgc::new();
        for _ in 0..500 {
            lgc.step(STEP, &Sensors::default());
        }
        let e = lgc.executive();
        assert_eq!((e.core_sets_used(), e.tasks(), e.restarts()), (0, 0, 0));
        assert_eq!(e.workload(), Workload::Idle);
        assert!(!lgc.display().comp_acty);
    }

    #[test]
    fn the_light_test_keeps_comp_acty_while_it_runs() {
        let mut lgc = Lgc::new();
        lgc.display.comp_acty = true;
        keys(&mut lgc, "V35E");
        lgc.step(STEP, &Sensors::default());
        assert!(lgc.display().comp_acty);
    }

    // User story 3: alarms and restarts.

    #[test]
    fn alarms_are_recorded_as_failreg_records_them() {
        let mut lgc = Lgc::new();
        lgc.bailout(0o1202);
        assert_eq!(lgc.alarms, [0o1202, 0, 0]);
        assert!(lgc.display().light(Light::Prog));
        assert!(!lgc.display().light(Light::Restart));
        lgc.display.set_light(Light::Prog, false);
        lgc.bailout(0o1201);
        assert_eq!(lgc.alarms, [0o1202, 0o1201, 0]);
        // Only the first alarm lights PROG.
        assert!(!lgc.display().light(Light::Prog));
        lgc.bailout(0o1202);
        assert_eq!(lgc.alarms[2], 0o1202);
        lgc.bailout(0o1203);
        assert_eq!(lgc.alarms[2], 0o41203);
        assert_eq!(lgc.executive().restarts(), 4);
        keys(&mut lgc, "V05N09E");
        let r: Vec<String> = lgc.display().r.iter().map(|r| r.text()).collect();
        assert_eq!(r, [" 01202", " 01201", " 41203"]);
    }

    #[test]
    fn a_restart_keeps_guidance_and_clears_the_executive() {
        let mut lgc = Lgc::apollo11_alarms();
        lgc.guidance.altitude = 1234.0;
        lgc.program = 63;
        for _ in 0..60 {
            lgc.step(STEP, &Sensors::default());
        }
        let clock = lgc.clock;
        assert!(lgc.executive().core_sets_used() > 0);
        keys(&mut lgc, "V16N68E");
        lgc.bailout(0o1202);
        let e = lgc.executive();
        assert_eq!((e.core_sets_used(), e.restarts()), (0, 1));
        // Only the protected descent cycle is back, at its cadence.
        assert_eq!(e.tasks(), 1);
        assert_eq!(e.cycle, Some(Duration::from_secs(2)));
        assert_eq!(lgc.guidance.altitude, 1234.0);
        assert_eq!((lgc.program, lgc.clock), (63, clock));
        // The monitor stopped: the registers no longer refresh.
        let before = lgc.display().r;
        lgc.guidance.time_to_go = 99.0;
        for _ in 0..100 {
            lgc.step(STEP, &Sensors::default());
        }
        assert_eq!(lgc.display().r, before);
    }

    #[test]
    fn a_failed_job_stops_the_descent_cycle_until_the_next_one() {
        let mut lgc = Lgc::new();
        for _ in 0..VAC_AREAS {
            assert!(lgc.schedule(job("V", 1, true, 60_000)));
        }
        lgc.set_workload(Workload::Descent);
        lgc.step(STEP, &Sensors::default());
        // SERVICER found no VAC area.
        assert_eq!(lgc.alarms[0], 0o1201);
        assert_eq!(lgc.executive().tasks(), 1);
        assert_eq!(lgc.executive().core_sets_used(), 0);
        lgc.set_workload(Workload::Descent);
        lgc.set_workload(Workload::Idle);
        assert_eq!(lgc.executive().tasks(), 0);
    }

    #[test]
    fn a_full_waitlist_raises_1203() {
        let mut lgc = Lgc::new();
        for s in 1..=9 {
            assert!(lgc.add_task(task(s * 100)));
        }
        assert!(!lgc.add_task(task(1000)));
        assert_eq!(lgc.alarms[0], 0o1203);
        assert_eq!(lgc.executive().tasks(), 0);
    }

    #[test]
    fn v36_fresh_start_resets_the_executive_but_keeps_the_radar() {
        let mut lgc = Lgc::apollo11_alarms();
        lgc.bailout(0o1202);
        keys(&mut lgc, "V36E");
        let e = lgc.executive();
        assert_eq!(
            (e.restarts(), e.tasks(), e.workload()),
            (0, 0, Workload::Idle)
        );
        assert_eq!(e.cycle_steal(), CycleSteal::RendezvousRadar);
    }

    // User story 1: Apollo 11.

    #[test]
    fn apollo11_load_fits_without_a_monitor() {
        let mut lgc = Lgc::apollo11_alarms();
        assert_eq!(lgc.executive().workload(), Workload::Descent);
        assert_eq!(until_alarm(&mut lgc, 600), None);
        assert_eq!(lgc.alarms, [0; 3]);
    }

    #[test]
    fn a_monitor_overloads_it_into_a_1202_then_it_fits_again() {
        let mut lgc = Lgc::apollo11_alarms();
        until_alarm(&mut lgc, 30);
        keys(&mut lgc, "V16N68E");
        let t = until_alarm(&mut lgc, 30).expect("a 1202 within 30 s");
        assert!(t > 2.0, "{t}");
        assert_eq!(lgc.alarms, [0o1202, 0, 0]);
        assert!(lgc.display().light(Light::Prog));
        assert!(!lgc.display().light(Light::Restart));
        // The monitor stopped with the restart: the load fits again.
        assert_eq!(until_alarm(&mut lgc, 600), None);
        // The crew keys it again: a second 1202.
        keys(&mut lgc, "V16N68E");
        assert!(until_alarm(&mut lgc, 30).is_some());
        assert_eq!(lgc.alarms, [0o1202, 0o1202, 0]);
        keys(&mut lgc, "V05N09E");
        assert_eq!(lgc.display().r[0].text(), " 01202");
    }

    #[test]
    fn a_monitor_fits_without_the_radar() {
        let mut lgc = Lgc::apollo11_alarms();
        lgc.set_cycle_steal(CycleSteal::None);
        keys(&mut lgc, "V16N68E");
        assert_eq!(until_alarm(&mut lgc, 600), None);
    }

    #[test]
    fn rset_clears_the_alarms() {
        let mut lgc = Lgc::new();
        lgc.bailout(0o1202);
        lgc.bailout(0o1201);
        keys(&mut lgc, "R");
        assert_eq!(lgc.alarms, [0; 3]);
        assert!(!lgc.display().light(Light::Prog));
    }
}
