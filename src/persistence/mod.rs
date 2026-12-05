//! Saves settings and finished games.
//!
//! Native builds use SQLite in the platform data directory; the browser
//! build uses `localStorage`. Storage problems are logged and never stop the
//! game: if nothing can be opened, data is kept in memory for the session.

use std::fmt;

use bevy::prelude::*;

use crate::{
    history::{GameFinished, ScoreHistory, ScoreRecord},
    settings::GameSettings,
};

#[cfg(target_arch = "wasm32")]
mod browser;
#[cfg(any(target_arch = "wasm32", test))]
mod json;
#[cfg(not(target_arch = "wasm32"))]
mod sqlite;

/// How many past games are loaded and shown.
pub const MAX_SCORES: usize = 50;

/// A storage backend.
pub trait Storage: Send + Sync + 'static {
    /// The saved settings, or `None` if nothing was saved yet.
    fn load_settings(&self) -> Result<Option<GameSettings>, StorageError>;
    fn save_settings(&self, settings: &GameSettings) -> Result<(), StorageError>;
    /// Up to [`MAX_SCORES`] past games, newest first.
    fn load_scores(&self) -> Result<Vec<ScoreRecord>, StorageError>;
    /// Saves a game; the backend fills in `played_at`.
    fn insert_score(&self, record: &ScoreRecord) -> Result<(), StorageError>;
}

#[derive(Debug)]
pub struct StorageError(String);

impl fmt::Display for StorageError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for StorageError {}

#[cfg(not(target_arch = "wasm32"))]
impl From<rusqlite::Error> for StorageError {
    fn from(error: rusqlite::Error) -> Self {
        StorageError(error.to_string())
    }
}

#[cfg(any(target_arch = "wasm32", test))]
impl From<serde_json::Error> for StorageError {
    fn from(error: serde_json::Error) -> Self {
        StorageError(error.to_string())
    }
}

/// The storage backend in use.
#[derive(Resource)]
pub struct Store(Box<dyn Storage>);

fn open_store() -> Box<dyn Storage> {
    #[cfg(not(target_arch = "wasm32"))]
    return Box::new(sqlite::SqliteStorage::open_default());
    #[cfg(target_arch = "wasm32")]
    return Box::new(browser::BrowserStorage::open());
}

pub struct PersistencePlugin;

impl Plugin for PersistencePlugin {
    fn build(&self, app: &mut App) {
        let store = open_store();
        let settings = store
            .load_settings()
            .unwrap_or_else(|error| {
                error!("could not load settings, using defaults: {error}");
                None
            })
            .unwrap_or_default()
            .sanitized();
        debug!("loaded settings: {settings:?}");
        let scores = store.load_scores().unwrap_or_else(|error| {
            error!("could not load the score history: {error}");
            Vec::new()
        });
        debug!("loaded {} past games", scores.len());

        app.insert_resource(settings)
            .insert_resource(ScoreHistory(scores))
            .insert_resource(Store(store))
            .add_observer(record_game)
            .add_systems(
                PostUpdate,
                save_settings
                    .run_if(resource_changed::<GameSettings>)
                    // Not when it was just loaded.
                    .run_if(not(resource_added::<GameSettings>)),
            );
    }
}

fn save_settings(store: Res<Store>, settings: Res<GameSettings>) {
    match store.0.save_settings(&settings) {
        Ok(()) => debug!("saved settings: {:?}", *settings),
        Err(error) => error!("could not save settings: {error}"),
    }
}

/// Stores a finished game and refreshes the history shown in the menu.
fn record_game(finished: On<GameFinished>, store: Res<Store>, mut history: ResMut<ScoreHistory>) {
    let saved = store
        .0
        .insert_score(&finished.record)
        .and_then(|()| store.0.load_scores());
    match saved {
        Ok(scores) => {
            debug!("saved the game");
            history.0 = scores;
        }
        Err(error) => {
            error!("could not save the game: {error}");
            history.0.insert(0, finished.record.clone());
            history.0.truncate(MAX_SCORES);
        }
    }
}
