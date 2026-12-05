use bevy::prelude::*;

use crate::nback::{Channel, ChannelSet, Summary, progression};

/// A snapshot of one completed game for the history table.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ScoreRecord {
    pub n: usize,
    pub total_rounds: usize,
    pub round_duration: f32,
    pub correct: usize,
    pub wrong: usize,
    pub f1_score_percent: usize,
    /// `YYYY-MM-DD HH:MM:SS` (UTC), filled in by the storage backend.
    pub played_at: String,
    /// The cues trained; `None` for games saved before this was recorded.
    pub channels: Option<ChannelSet>,
    /// F1 score (percent) of each cue, in `Channel::ALL` order; `None` for
    /// a cue that was off, and for games saved before this was recorded.
    pub channel_f1: [Option<usize>; 4],
}

impl ScoreRecord {
    pub fn new(summary: &Summary, round_duration: f32) -> Self {
        let total = summary.total();
        ScoreRecord {
            n: summary.n,
            total_rounds: summary.rounds,
            round_duration,
            correct: total.correct(),
            wrong: total.wrong(),
            f1_score_percent: total.f1_percent(),
            played_at: String::new(),
            channels: Some(summary.channels),
            channel_f1: Channel::ALL.map(|channel| {
                summary
                    .channels
                    .contains(channel)
                    .then(|| summary.score.channel(channel).f1_percent())
            }),
        }
    }

    /// How the level changed after this game: +1, 0 or -1.
    pub fn level_change(&self) -> i32 {
        progression::next_n(self.n, self.f1_score_percent) as i32 - self.n as i32
    }

    /// The F1 score of `channel`, if it was trained and recorded.
    pub fn channel_score(&self, channel: Channel) -> Option<usize> {
        self.channel_f1[channel.index()]
    }
}

/// Past games, newest first.
#[derive(Clone, Debug, Default, Resource)]
pub struct ScoreHistory(pub Vec<ScoreRecord>);

/// Triggered once when a game ends with its result.
#[derive(Event, Clone, Debug)]
pub struct GameFinished {
    pub record: ScoreRecord,
}
