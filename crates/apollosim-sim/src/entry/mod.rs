//! The command module's entry (APS-105): its trim aerodynamics and its Earth landing system.
//! The atmosphere is in [`crate::atmosphere`], the vehicle in [`crate::csm`], the flight in
//! [`crate::cruise`].

pub mod aero;
pub mod els;
