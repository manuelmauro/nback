use bevy::prelude::*;

use crate::nback::{self, ChannelSet, MATCH_PROBABILITY, SessionConfig};

/// Player-chosen game settings, persisted between runs.
#[derive(Clone, Debug, PartialEq, Resource)]
pub struct GameSettings {
    /// The n-back level, always within `nback::progression::MIN_N..=MAX_N`.
    pub n: usize,
    /// Seconds each cue is shown.
    pub round_time: f32,
    /// Enabled stimulus channels; never empty.
    pub channels: ChannelSet,
    /// Whether the player has opened "How to play". Until then, and while no
    /// game is recorded, PLAY shows it before the first game.
    pub seen_tutorial: bool,
    /// Whether the player turned the music off.
    pub muted: bool,
}

impl Default for GameSettings {
    fn default() -> Self {
        Self {
            n: 2,
            round_time: 3.0,
            channels: ChannelSet::ALL,
            seen_tutorial: false,
            muted: false,
        }
    }
}

impl GameSettings {
    /// Number of rounds in a game at the current level.
    pub fn rounds(&self) -> usize {
        nback::rounds_for(self.n)
    }

    /// Whether PLAY should show "How to play" first: the player has never
    /// opened it and has no game recorded (players from before the flag
    /// existed have games, and go straight to their game).
    pub fn tutorial_before_play(&self, has_history: bool) -> bool {
        !self.seen_tutorial && !has_history
    }

    pub fn set_n(&mut self, n: usize) {
        self.n = nback::clamp_n(n);
    }

    pub fn session_config(&self) -> SessionConfig {
        SessionConfig {
            n: self.n,
            rounds: self.rounds(),
            channels: self.channels,
            match_probability: MATCH_PROBABILITY,
        }
    }

    /// Repairs values that may come from an old or hand-edited save.
    pub fn sanitized(mut self) -> Self {
        let defaults = Self::default();
        self.n = nback::clamp_n(self.n);
        if self.channels.is_empty() {
            self.channels = defaults.channels;
        }
        if !(self.round_time.is_finite() && self.round_time > 0.0) {
            self.round_time = defaults.round_time;
        }
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::nback::progression::{MAX_N, MIN_N};

    #[test]
    fn default_game_has_24_rounds() {
        assert_eq!(GameSettings::default().rounds(), 24);
    }

    #[test]
    fn set_n_is_clamped() {
        let mut settings = GameSettings::default();
        settings.set_n(0);
        assert_eq!(settings.n, MIN_N);
        settings.set_n(100);
        assert_eq!(settings.n, MAX_N);
    }

    #[test]
    fn tutorial_comes_before_the_first_game_only() {
        let mut settings = GameSettings::default();
        assert!(settings.tutorial_before_play(false));
        assert!(!settings.tutorial_before_play(true));
        settings.seen_tutorial = true;
        assert!(!settings.tutorial_before_play(false));
    }

    #[test]
    fn sanitized_repairs_invalid_values() {
        let settings = GameSettings {
            n: 0,
            round_time: f32::NAN,
            channels: ChannelSet::EMPTY,
            seen_tutorial: false,
            muted: false,
        }
        .sanitized();
        assert_eq!(settings.n, MIN_N);
        assert_eq!(settings.round_time, 3.0);
        assert_eq!(settings.channels, ChannelSet::ALL);
    }
}
