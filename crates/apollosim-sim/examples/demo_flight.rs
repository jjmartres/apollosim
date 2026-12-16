//! Prints the saved flight the demo recording resumes (APS-93): the Apollo 11 descent with PRO
//! answered at the flashing V99 and V06N64, saved 20 s into P64, so that the demo starts in the
//! approach phase.
//!
//! ```sh
//! cargo run --release -p apollosim-sim --example demo_flight > flight.txt
//! ```

use apollosim_agc::{Agc, dsky::Key};
use apollosim_sim::scenario::{Flight, Options};

/// Steps flown in P64 before saving: 20 s.
const IN_P64: u32 = 1_000;

fn main() {
    let mut flight = Flight::apollo11(Options::default());
    let mut in_p64 = 0;
    while in_p64 < IN_P64 {
        let display = *flight.lgc.display();
        if display.flashing && (display.verb.text() == "99" || display.noun.text() == "64") {
            flight.key(Key::Pro.input());
        }
        flight.step();
        if flight.lgc.program == 64 {
            in_p64 += 1;
        }
    }
    print!("{}", flight.recording().to_text());
}
