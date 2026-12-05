//! JSON form of the saved data, used by the browser backend.

use serde::{Deserialize, Serialize};

use crate::{
    history::ScoreRecord,
    nback::{Channel, ChannelSet},
    settings::GameSettings,
};

/// Settings as saved; mirrors the SQLite columns.
#[derive(Serialize, Deserialize)]
struct StoredSettings {
    n: usize,
    round_time: f32,
    position: bool,
    color: bool,
    shape: bool,
    sound: bool,
    /// Missing from saves made before it existed.
    #[serde(default)]
    seen_tutorial: bool,
    #[serde(default)]
    muted: bool,
}

#[derive(Serialize, Deserialize)]
struct StoredScore {
    n: usize,
    total_rounds: usize,
    round_duration: f32,
    correct: usize,
    wrong: usize,
    f1_score_percent: usize,
    played_at: String,
    /// `ChannelSet::bits`; missing from saves made before it existed.
    #[serde(default)]
    channels: Option<u8>,
    #[serde(default)]
    channel_f1: [Option<usize>; 4],
}

pub fn settings_to_json(s: &GameSettings) -> serde_json::Result<String> {
    let enabled = |channel| s.channels.contains(channel);
    serde_json::to_string(&StoredSettings {
        n: s.n,
        round_time: s.round_time,
        position: enabled(Channel::Position),
        color: enabled(Channel::Color),
        shape: enabled(Channel::Shape),
        sound: enabled(Channel::Sound),
        seen_tutorial: s.seen_tutorial,
        muted: s.muted,
    })
}

pub fn settings_from_json(json: &str) -> serde_json::Result<GameSettings> {
    let s: StoredSettings = serde_json::from_str(json)?;
    let mut settings = GameSettings {
        n: s.n,
        round_time: s.round_time,
        seen_tutorial: s.seen_tutorial,
        muted: s.muted,
        ..Default::default()
    };
    for (channel, enabled) in Channel::ALL
        .into_iter()
        .zip([s.position, s.color, s.shape, s.sound])
    {
        settings.channels.set(channel, enabled);
    }
    Ok(settings)
}

pub fn scores_to_json(scores: &[ScoreRecord]) -> serde_json::Result<String> {
    let stored: Vec<StoredScore> = scores
        .iter()
        .map(|r| StoredScore {
            n: r.n,
            total_rounds: r.total_rounds,
            round_duration: r.round_duration,
            correct: r.correct,
            wrong: r.wrong,
            f1_score_percent: r.f1_score_percent,
            played_at: r.played_at.clone(),
            channels: r.channels.map(ChannelSet::bits),
            channel_f1: r.channel_f1,
        })
        .collect();
    serde_json::to_string(&stored)
}

pub fn scores_from_json(json: &str) -> serde_json::Result<Vec<ScoreRecord>> {
    let stored: Vec<StoredScore> = serde_json::from_str(json)?;
    Ok(stored
        .into_iter()
        .map(|s| ScoreRecord {
            n: s.n,
            total_rounds: s.total_rounds,
            round_duration: s.round_duration,
            correct: s.correct,
            wrong: s.wrong,
            f1_score_percent: s.f1_score_percent,
            played_at: s.played_at,
            channels: s.channels.map(ChannelSet::from_bits),
            channel_f1: s.channel_f1,
        })
        .collect())
}

/// `2026-12-01T10:20:30.123Z` (JavaScript's `toISOString`) →
/// `2026-12-01 10:20:30`, the format SQLite's `datetime('now')` uses.
pub fn timestamp_from_iso(iso: &str) -> String {
    iso.get(..19).unwrap_or(iso).replacen('T', " ", 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_round_trip() {
        let settings = GameSettings {
            n: 3,
            round_time: 2.0,
            channels: [Channel::Position, Channel::Shape].into_iter().collect(),
            seen_tutorial: true,
            muted: true,
        };
        let json = settings_to_json(&settings).unwrap();
        assert_eq!(settings_from_json(&json).unwrap(), settings);
    }

    #[test]
    fn scores_round_trip() {
        let scores = vec![ScoreRecord {
            n: 2,
            total_rounds: 24,
            round_duration: 3.0,
            correct: 70,
            wrong: 18,
            f1_score_percent: 64,
            played_at: "2026-12-01 10:20:30".into(),
            channels: Some(ChannelSet::ALL),
            channel_f1: [Some(70), Some(60), Some(55), Some(72)],
        }];
        let json = scores_to_json(&scores).unwrap();
        assert_eq!(scores_from_json(&json).unwrap(), scores);
    }

    #[test]
    fn saves_from_before_the_tutorial_flag_load() {
        let json =
            r#"{"n":4,"round_time":3.0,"position":true,"color":true,"shape":false,"sound":true}"#;
        let settings = settings_from_json(json).unwrap();
        assert_eq!(settings.n, 4);
        assert!(!settings.seen_tutorial);
        assert!(!settings.muted);
    }

    #[test]
    fn scores_from_before_the_cues_were_recorded_load() {
        let json = r#"[{"n":2,"total_rounds":24,"round_duration":3.0,"correct":70,"wrong":18,"f1_score_percent":64,"played_at":"2026-12-01 10:20:30"}]"#;
        let scores = scores_from_json(json).unwrap();
        assert_eq!(scores[0].channels, None);
        assert_eq!(scores[0].channel_f1, [None; 4]);
    }

    #[test]
    fn malformed_json_is_an_error() {
        assert!(settings_from_json("{\"n\": 2").is_err());
        assert!(scores_from_json("[{}]").is_err());
    }

    #[test]
    fn iso_timestamps_match_sqlite_format() {
        assert_eq!(
            timestamp_from_iso("2026-12-01T10:20:30.123Z"),
            "2026-12-01 10:20:30"
        );
        assert_eq!(timestamp_from_iso("short"), "short");
    }
}
