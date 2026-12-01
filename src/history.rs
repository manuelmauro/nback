use bevy::prelude::*;

use crate::nback::Summary;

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
        }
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
