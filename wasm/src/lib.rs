//! WebAssembly module for the talk.
//!
//! * [`lox`]: Lox bindings vendored from the `he/kerolox` branch, which power
//!   the live slides (time scales, orbital period, Keplerian 3D view).
//! * [`sim`]: a NeXosim spacecraft bench whose models are backed by Lox.

mod lox;
pub use lox::*;
pub mod sim;
pub use sim::{Bench, sun_direction};
