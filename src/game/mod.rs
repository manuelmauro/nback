//! The playing screen: a thin ECS layer around [`crate::nback`].
//!
//! Each frame runs the [`GameSystems`] in order: player input is recorded on
//! the session, the cue timer ticks, a finished round is resolved by the
//! core (which yields the next cue or the game result), and the result is
//! presented. Presentation is event driven: [`session::CueShown`] updates
//! the tile (see [`crate::space`]), the HUD and plays the letter;
//! [`crate::history::GameFinished`] is persisted.

use bevy::prelude::*;
use bevy_seedling::prelude::SamplePlayer;

use crate::{
    asset::AudioAssets, nback::Channel, settings::GameSettings, space::Tile, state::AppState,
};

mod answer;
mod hud;
mod pause;
pub mod phase;
pub mod session;

use self::{phase::GamePhase, session::CueShown};

/// Ordered stages of a game frame; they only run while [`GamePhase::Playing`].
#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum GameSystems {
    /// Record answers from keyboard shortcuts.
    Input,
    /// Advance the cue timer.
    Tick,
    /// Score a finished round and start the next one (or end the game).
    Resolve,
    /// Animate what is on screen.
    Present,
}

pub struct GamePlugin;

impl Plugin for GamePlugin {
    fn build(&self, app: &mut App) {
        app.add_sub_state::<GamePhase>()
            .configure_sets(
                Update,
                (
                    GameSystems::Input,
                    GameSystems::Tick,
                    GameSystems::Resolve,
                    GameSystems::Present,
                )
                    .chain()
                    .run_if(in_state(GamePhase::Playing)),
            )
            .add_plugins((
                session::SessionPlugin,
                hud::HudPlugin,
                answer::AnswerPlugin,
                pause::PausePlugin,
            ))
            .add_systems(OnEnter(AppState::Game), setup_game)
            .add_observer(play_letter);
    }
}

/// Spawns the session and shows its first cue on the tile.
fn setup_game(
    mut commands: Commands,
    settings: Res<GameSettings>,
    tile: Single<Entity, With<Tile>>,
) {
    let session = session::Session::new(&settings, &mut rand::rng());
    debug!(
        "game started: n={}, rounds={}, round time={}s, channels {:?}",
        session.game.n(),
        session.game.total_rounds(),
        settings.round_time,
        session::labels(session.game.channels())
    );
    let first_cue = CueShown {
        entity: *tile,
        cue: session.game.current_cue(),
        channels: session.game.channels(),
    };
    commands.spawn((session, DespawnOnExit(AppState::Game)));
    commands.trigger(first_cue);
}

/// Speaks the cue's letter when the sound channel is on.
fn play_letter(cue_shown: On<CueShown>, sounds: Res<AudioAssets>, mut commands: Commands) {
    if cue_shown.channels.contains(Channel::Sound) {
        // The default pool, routed to the sound effects bus; the player
        // despawns when the clip ends.
        commands.spawn(SamplePlayer::new(sounds.letter(cue_shown.cue.letter)));
    }
}
