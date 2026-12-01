//! The playing screen: a thin ECS layer around [`crate::nback`].
//!
//! Each frame runs the [`GameSystems`] in order: player input is recorded on
//! the session, the cue timer ticks, a finished round is resolved by the
//! core (which yields the next cue or the game result), and the result is
//! presented. Presentation is event driven: [`session::CueShown`] updates
//! the tile and HUD, [`crate::history::GameFinished`] is persisted.

use bevy::prelude::*;

use crate::{config, settings::GameSettings, state::AppState, theme};

mod answer;
mod hud;
mod pause;
pub mod phase;
pub mod session;
mod tile;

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
                tile::TilePlugin,
                hud::HudPlugin,
                answer::AnswerPlugin,
                pause::PausePlugin,
            ))
            .add_systems(OnEnter(AppState::Game), setup_game);
    }
}

/// Spawns the arena, the tile and the session, and shows the first cue.
fn setup_game(
    mut commands: Commands,
    settings: Res<GameSettings>,
    material: Res<tile::TileMaterial>,
) {
    commands.spawn_scene_list(arena());
    let tile = commands.spawn_scene(tile::tile(&material)).id();
    let session = session::Session::new(&settings, &mut rand::rng());
    let first_cue = CueShown {
        entity: tile,
        cue: session.game.current_cue(),
        channels: session.game.channels(),
    };
    commands.spawn((session, DespawnOnExit(AppState::Game)));
    commands.trigger(first_cue);
}

/// The four walls framing the grid.
fn arena() -> impl SceneList {
    let half = config::ARENA_SIZE / 2.0;
    let length = config::ARENA_SIZE + config::WALL_THICKNESS;
    let vertical = Vec2::new(config::WALL_THICKNESS, length);
    let horizontal = Vec2::new(length, config::WALL_THICKNESS);
    [
        (Vec2::new(-half, 0.0), vertical),
        (Vec2::new(half, 0.0), vertical),
        (Vec2::new(0.0, -half), horizontal),
        (Vec2::new(0.0, half), horizontal),
    ]
    .map(|(center, size)| wall(center, size))
    .into_iter()
    .collect::<Vec<_>>()
}

fn wall(center: Vec2, size: Vec2) -> impl Scene {
    bsn! {
        Sprite {
            color: theme::WALL,
            custom_size: { Some(size) },
        }
        Transform::from_translation({ center.extend(0.0) })
        DespawnOnExit::<AppState>(AppState::Game)
    }
}
