use bevy::prelude::*;

use crate::{
    history::{GameFinished, ScoreRecord},
    nback::{Channel, ChannelSet, Cue, NBackSession, Step, next_n},
    settings::GameSettings,
    space::Tile,
    state::AppState,
};

use super::GameSystems;

/// The running game: the n-back core plus the timer that ends each round.
#[derive(Component)]
pub struct Session {
    pub game: NBackSession,
    pub timer: Timer,
}

impl Session {
    pub fn new(settings: &GameSettings, rng: &mut impl rand::Rng) -> Self {
        Session {
            game: NBackSession::new(settings.session_config(), rng),
            timer: Timer::from_seconds(settings.round_time, TimerMode::Repeating),
        }
    }
}

/// A new cue is on screen. Targets the tile that shows it.
#[derive(EntityEvent, Clone, Copy, Debug)]
pub struct CueShown {
    pub entity: Entity,
    pub cue: Cue,
    /// Channels to present; the others keep a neutral look.
    pub channels: ChannelSet,
}

pub struct SessionPlugin;

impl Plugin for SessionPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (
                tick_timer.in_set(GameSystems::Tick),
                resolve_round.in_set(GameSystems::Resolve),
            ),
        );
    }
}

fn tick_timer(time: Res<Time>, mut session: Single<&mut Session>) {
    session.timer.tick(time.delta());
}

/// When the round timer fires, lets the core score the round and either
/// shows the next cue or finishes the game.
fn resolve_round(
    mut commands: Commands,
    mut session: Single<&mut Session>,
    tile: Single<Entity, With<Tile>>,
    mut settings: ResMut<GameSettings>,
    mut next_state: ResMut<NextState<AppState>>,
) {
    if !session.timer.just_finished() {
        return;
    }
    let game = &session.game;
    let round = game.round();
    debug!(
        "round {}/{}: {:?}, answered {:?}, matches {:?}",
        round + 1,
        game.total_rounds(),
        game.current_cue(),
        labels(game.answers()),
        labels(
            game.channels()
                .iter()
                .filter(|&channel| game.is_match(round, channel))
                .collect()
        ),
    );
    match session.game.advance(&mut rand::rng()) {
        Step::Next(cue) => {
            commands.trigger(CueShown {
                entity: *tile,
                cue,
                channels: session.game.channels(),
            });
        }
        Step::Finished(summary) => {
            let record = ScoreRecord::new(&summary, session.timer.duration().as_secs_f32());
            settings.set_n(next_n(summary.n, record.f1_score_percent));
            info!(
                "game finished: n={}, f1={}%, correct={}, wrong={}, next n={}",
                record.n, record.f1_score_percent, record.correct, record.wrong, settings.n
            );
            commands.trigger(GameFinished { record });
            next_state.set(AppState::Menu);
        }
    }
}

/// Channel names, for logs.
pub fn labels(channels: ChannelSet) -> Vec<&'static str> {
    channels.iter().map(Channel::label).collect()
}
