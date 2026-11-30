//! `localStorage` backend for the browser build.

use std::sync::Mutex;

use bevy::prelude::*;

use super::{
    MAX_SCORES, Storage, StorageError,
    json::{
        scores_from_json, scores_to_json, settings_from_json, settings_to_json, timestamp_from_iso,
    },
};
use crate::{history::ScoreRecord, settings::GameSettings};

const SETTINGS_KEY: &str = "nback.settings";
const SCORES_KEY: &str = "nback.scores";

/// Keeps a copy of the saved data in memory and mirrors every change to
/// `localStorage` when the browser allows it (it may not, e.g. in some
/// private modes), so the game works either way.
pub struct BrowserStorage {
    scores: Mutex<Vec<ScoreRecord>>,
}

fn local_storage() -> Option<web_sys::Storage> {
    web_sys::window()?.local_storage().ok().flatten()
}

fn read(key: &str) -> Option<String> {
    local_storage()?.get_item(key).ok().flatten()
}

fn write(key: &str, value: &str) -> Result<(), StorageError> {
    let storage =
        local_storage().ok_or_else(|| StorageError("localStorage is unavailable".into()))?;
    storage
        .set_item(key, value)
        .map_err(|error| StorageError(format!("localStorage refused {key}: {error:?}")))
}

impl BrowserStorage {
    pub fn open() -> Self {
        if local_storage().is_none() {
            warn!("localStorage is unavailable, progress won't be saved");
        }
        let scores = match read(SCORES_KEY).map(|json| scores_from_json(&json)) {
            Some(Ok(scores)) => scores,
            Some(Err(error)) => {
                error!("ignoring unreadable score history: {error}");
                Vec::new()
            }
            None => Vec::new(),
        };
        BrowserStorage {
            scores: Mutex::new(scores),
        }
    }

    fn scores(&self) -> std::sync::MutexGuard<'_, Vec<ScoreRecord>> {
        self.scores
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }
}

impl Storage for BrowserStorage {
    fn load_settings(&self) -> Result<Option<GameSettings>, StorageError> {
        read(SETTINGS_KEY)
            .map(|json| settings_from_json(&json).map_err(StorageError::from))
            .transpose()
    }

    fn save_settings(&self, settings: &GameSettings) -> Result<(), StorageError> {
        write(SETTINGS_KEY, &settings_to_json(settings)?)
    }

    fn load_scores(&self) -> Result<Vec<ScoreRecord>, StorageError> {
        Ok(self.scores().clone())
    }

    fn insert_score(&self, record: &ScoreRecord) -> Result<(), StorageError> {
        let mut scores = self.scores();
        let played_at = timestamp_from_iso(&String::from(js_sys::Date::new_0().to_iso_string()));
        scores.insert(
            0,
            ScoreRecord {
                played_at,
                ..record.clone()
            },
        );
        scores.truncate(MAX_SCORES);
        write(SCORES_KEY, &scores_to_json(&scores)?)
    }
}
