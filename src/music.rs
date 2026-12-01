//! The soundtrack: "Drift", an ambient loop synthesized by
//! `tools/soundtrack` (see `just soundtrack`). It plays from the menu on,
//! ducks under the spoken letters during a game, and M mutes it.

use std::time::Duration;

use bevy::prelude::*;
use bevy_kira_audio::prelude::*;

use crate::{asset::AudioAssets, state::AppState};

/// Music level behind the menu.
const MENU_DB: f32 = -8.0;
/// Music level during a game, low enough to keep the letters clear.
const GAME_DB: f32 = -20.0;
/// Effectively silent.
const MUTED_DB: f32 = -60.0;
const MUTE_KEY: KeyCode = KeyCode::KeyM;

pub struct MusicPlugin;

impl Plugin for MusicPlugin {
    fn build(&self, app: &mut App) {
        app.add_audio_channel::<Music>()
            .init_resource::<Muted>()
            .add_systems(OnExit(AppState::AssetLoading), start)
            .add_systems(OnEnter(AppState::Menu), fade)
            .add_systems(OnEnter(AppState::Game), fade)
            .add_systems(
                Update,
                toggle_mute.run_if(not(in_state(AppState::AssetLoading))),
            );
    }
}

/// The audio channel the soundtrack plays on.
#[derive(Resource)]
struct Music;

#[derive(Resource, Default)]
struct Muted(bool);

fn level(state: AppState, muted: bool) -> f32 {
    match (muted, state) {
        (true, _) => MUTED_DB,
        (false, AppState::Game) => GAME_DB,
        (false, _) => MENU_DB,
    }
}

fn start(music: Res<AudioChannel<Music>>, sounds: Res<AudioAssets>) {
    music
        .play(sounds.soundtrack())
        .looped()
        .with_volume(Decibels(MUTED_DB))
        .linear_fade_in(Duration::from_secs(3));
}

/// Eases the music to the level of the screen just entered.
fn fade(music: Res<AudioChannel<Music>>, state: Res<State<AppState>>, muted: Res<Muted>) {
    music
        .set_volume(Decibels(level(*state.get(), muted.0)))
        .linear_fade_in(Duration::from_secs(2));
}

fn toggle_mute(
    keyboard: Res<ButtonInput<KeyCode>>,
    mut muted: ResMut<Muted>,
    music: Res<AudioChannel<Music>>,
    state: Res<State<AppState>>,
) {
    if keyboard.just_pressed(MUTE_KEY) {
        muted.0 = !muted.0;
        music
            .set_volume(Decibels(level(*state.get(), muted.0)))
            .linear_fade_in(Duration::from_millis(400));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn music_ducks_in_game_and_mutes() {
        assert!(level(AppState::Game, false) < level(AppState::Menu, false));
        assert_eq!(level(AppState::Menu, true), MUTED_DB);
        assert_eq!(level(AppState::Game, true), MUTED_DB);
    }
}
