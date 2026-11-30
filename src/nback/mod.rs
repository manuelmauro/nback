//! Bevy-free n-back rules: stimulus channels, cue generation, match
//! detection, scoring and level progression.
//!
//! Everything here is plain data driven by an injected RNG, so the game
//! logic can be unit-tested deterministically; the ECS layer in
//! [`crate::game`] only ticks a timer and presents what this module decides.

pub mod channel;
pub mod progression;
pub mod score;
pub mod session;
pub mod stimulus;

pub use channel::{Channel, ChannelSet};
pub use progression::{clamp_n, next_n, rounds_for};
pub use score::{Confusion, Score};
pub use session::{MATCH_PROBABILITY, NBackSession, SessionConfig, Step, Summary};
pub use stimulus::{Cue, Letter, Position, Shape, Stimulus};
