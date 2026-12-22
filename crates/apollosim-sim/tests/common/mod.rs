//! Shared by the flight tests: the next-action hints (APS-115) checked where the crew acts.
//!
//! The crews fly every phase to its nominal end; at each decision point the hint the player
//! would read must name what the crew does next (SC-001).

#![allow(dead_code)]

use apollosim_sim::hints::{Guide, Kind, Situation};

/// The hints of one flight, as the cockpit would show them.
#[derive(Default)]
pub struct Hints {
    guide: Guide,
    /// The decision points checked.
    pub checked: usize,
}

impl Hints {
    /// Follows the flight: every step, so that the guide keeps its memory.
    pub fn see(&mut self, s: &Situation) {
        self.guide.update(s);
    }

    /// The crew is about to do `what` (a key, a load): the hint must say it. A recovery hint
    /// (an alarm the crew flies through) takes precedence and is accepted.
    pub fn expect(&mut self, s: &Situation, what: &str) {
        let hint = self.guide.update(s);
        assert!(
            hint.kind == Kind::Fix || hint.text.contains(what),
            "at {:?} P{:02} V{}N{} {}: the hint {:?} does not say {what:?}",
            s.get,
            s.program,
            s.display.verb.text(),
            s.display.noun.text(),
            if s.display.flashing {
                "flashing"
            } else {
                "steady"
            },
            hint.text,
        );
        self.checked += 1;
    }

    /// The current hint is never empty.
    pub fn nonempty(&self) {
        assert!(!self.guide.hint().text.is_empty());
    }
}
