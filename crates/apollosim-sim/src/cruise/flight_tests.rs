use super::*;
use crate::scenario::FlightPhase;

fn options() -> Options {
    Options {
        phase: FlightPhase::Translunar,
        ..Options::default()
    }
}

#[test]
fn the_cruise_starts_in_the_parking_orbit_with_the_go_for_tli() {
    let mut cruise = Cruise::new(options());
    assert_eq!(cruise.get().elapsed(), START);
    cruise.step();
    assert!(
        cruise
            .events
            .events()
            .any(|e| e.kind == EventKind::Capcom(Callout::GoForTli))
    );
    assert_eq!(cruise.program(), 0);
    assert!(cruise.jump_target().is_none(), "no jump before TLI");
    assert!(!cruise.jump());
    assert!((cruise.ems() - 10_435.6).abs() < 1e-9);
    assert!(cruise.outcome().is_none());
}

#[test]
fn the_platform_keeps_the_orbit_plane_on_x_and_z() {
    let s = World::new(Quat::IDENTITY).state;
    let p = platform(&s);
    let h = s.position.cross(s.velocity);
    let y = p.rotate(Vec3::new(0.0, 1.0, 0.0));
    assert!((y + h * (1.0 / h.norm())).norm() < 1e-9);
}
