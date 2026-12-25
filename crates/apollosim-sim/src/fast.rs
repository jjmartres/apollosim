//! The fast-forward to the next step (APS-125): what a step is, when a fast-forward is refused,
//! and what makes it stop before its step.
//!
//! A flight lists its steps, the moments of the phase the player acts on or watches (research
//! R2); the fast-forward goes to two minutes ([`LEAD`]) before the first step more than two
//! minutes ahead. It runs the flight itself, so it stops earlier when anything needs the player:
//! the flight's [`Attention`] compared with the one it started from (research R4).

use std::time::Duration;

/// How long before its step a fast-forward stops.
pub const LEAD: Duration = Duration::from_secs(120);

/// A moment of the phase the player acts on or watches.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Step {
    /// Its ground elapsed time.
    pub at: Duration,
    /// Its short name for the header, e.g. "TIG MCC-2", "PDI".
    pub name: String,
}

impl Step {
    /// A step named `name` at `at`.
    pub fn new(at: Duration, name: impl Into<String>) -> Self {
        Self {
            at,
            name: name.into(),
        }
    }

    /// Where a fast-forward to it stops: [`LEAD`] before it.
    pub fn stop(&self) -> Duration {
        self.at.saturating_sub(LEAD)
    }
}

/// Why a fast-forward is refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// An engine burns.
    Burning,
    /// The Saturn V's boost.
    Boost,
    /// A platform alignment (P52, P57) is under way.
    Alignment,
    /// The flight is over.
    Over,
    /// No step more than [`LEAD`] ahead.
    NoStep,
}

impl Refusal {
    /// The notice's reason, after "no fast-forward now: ".
    pub fn text(self) -> &'static str {
        match self {
            Refusal::Burning => "burning",
            Refusal::Boost => "during the boost",
            Refusal::Alignment => "during the alignment",
            Refusal::Over => "flight over",
            Refusal::NoStep => "no step ahead",
        }
    }
}

/// The first of `steps` (in time) more than [`LEAD`] after `now`.
pub fn next_of(steps: impl IntoIterator<Item = Step>, now: Duration) -> Result<Step, Refusal> {
    steps
        .into_iter()
        .filter(|s| s.at > now + LEAD)
        .min_by_key(|s| s.at)
        .ok_or(Refusal::NoStep)
}

/// What needs the player, as a flight shows it now.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Attention {
    /// A display flashes, asking for a response.
    pub flashing: bool,
    /// The PROG light is on.
    pub prog: bool,
    /// Program alarms raised so far.
    pub alarms: usize,
    /// An engine burns.
    pub engine: bool,
    /// PADs read up so far.
    pub pads: usize,
    /// The flight is over.
    pub over: bool,
}

/// Why a fast-forward stopped before its step.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Interrupt {
    /// A display started flashing.
    Display,
    /// A program alarm.
    Alarm,
    /// An engine lit.
    Engine,
    /// A PAD was read up.
    Pad,
    /// The flight ended.
    Over,
}

impl Interrupt {
    /// The notice's reason, after "fast-forward stopped: ".
    pub fn text(self) -> &'static str {
        match self {
            Interrupt::Display => "the computer asks for a response",
            Interrupt::Alarm => "program alarm",
            Interrupt::Engine => "engine on",
            Interrupt::Pad => "PAD read up",
            Interrupt::Over => "flight over",
        }
    }
}

impl Attention {
    /// What, between `self` (when the fast-forward started) and `now`, needs the player: a
    /// rising edge or a growth, never what was already there.
    pub fn needs_player(&self, now: &Attention) -> Option<Interrupt> {
        if now.over && !self.over {
            Some(Interrupt::Over)
        } else if (now.prog && !self.prog) || now.alarms > self.alarms {
            Some(Interrupt::Alarm)
        } else if now.engine && !self.engine {
            Some(Interrupt::Engine)
        } else if now.pads > self.pads {
            Some(Interrupt::Pad)
        } else if now.flashing && !self.flashing {
            Some(Interrupt::Display)
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const fn min(m: u64) -> Duration {
        Duration::from_secs(m * 60)
    }

    #[test]
    fn the_next_step_is_the_first_more_than_two_minutes_ahead() {
        let steps = || [Step::new(min(30), "B"), Step::new(min(10), "A")];
        assert_eq!(next_of(steps(), min(0)).unwrap().name, "A");
        // Two minutes or less ahead: the next one.
        assert_eq!(next_of(steps(), min(8)).unwrap().name, "B");
        assert_eq!(next_of(steps(), min(7)).unwrap().name, "A");
        assert_eq!(next_of(steps(), min(29)), Err(Refusal::NoStep));
        assert_eq!(Step::new(min(10), "A").stop(), min(8));
        assert_eq!(
            Step::new(Duration::from_secs(60), "early").stop(),
            Duration::ZERO
        );
    }

    #[test]
    fn only_what_comes_up_needs_the_player() {
        let calm = Attention::default();
        assert_eq!(calm.needs_player(&calm), None);
        let flashing = Attention {
            flashing: true,
            ..calm
        };
        assert_eq!(calm.needs_player(&flashing), Some(Interrupt::Display));
        // Already flashing when it started: not again.
        assert_eq!(flashing.needs_player(&flashing), None);
        let pad = Attention { pads: 1, ..calm };
        assert_eq!(calm.needs_player(&pad), Some(Interrupt::Pad));
        let alarm = Attention { alarms: 1, ..calm };
        assert_eq!(calm.needs_player(&alarm), Some(Interrupt::Alarm));
        let prog = Attention { prog: true, ..calm };
        assert_eq!(calm.needs_player(&prog), Some(Interrupt::Alarm));
        let engine = Attention {
            engine: true,
            ..calm
        };
        assert_eq!(calm.needs_player(&engine), Some(Interrupt::Engine));
        let over = Attention {
            over: true,
            flashing: true,
            ..calm
        };
        assert_eq!(calm.needs_player(&over), Some(Interrupt::Over));
        // The engine going off is not a reason.
        assert_eq!(engine.needs_player(&calm), None);
    }

    #[test]
    fn reasons_read_in_the_notice() {
        assert_eq!(Refusal::Burning.text(), "burning");
        assert_eq!(Refusal::NoStep.text(), "no step ahead");
        assert_eq!(Refusal::Boost.text(), "during the boost");
        assert_eq!(Refusal::Alignment.text(), "during the alignment");
        assert_eq!(Refusal::Over.text(), "flight over");
        assert_eq!(Interrupt::Pad.text(), "PAD read up");
        assert_eq!(
            Interrupt::Display.text(),
            "the computer asks for a response"
        );
        assert_eq!(Interrupt::Alarm.text(), "program alarm");
        assert_eq!(Interrupt::Engine.text(), "engine on");
        assert_eq!(Interrupt::Over.text(), "flight over");
    }
}
