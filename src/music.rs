//! Audio output and the soundtrack.
//!
//! Sound plays through bevy_seedling (Firewheel on cpal). The soundtrack,
//! "Drift", an ambient loop synthesized by `tools/soundtrack` (see
//! `just soundtrack`), loops in seedling's music pool from the menu on. The
//! pool's volume node fades it down under the spoken letters during a game,
//! and M or a [`music_toggle`] button mutes it. The letters play in the default pool (see
//! `game::play_letter`).

use bevy::{
    ecs::error::{BevyError, ErrorContext, match_severity, warn as warn_error},
    prelude::*,
    window::AppLifecycle,
};
use bevy_seedling::{platform::cpal::StartStreamError, prelude::*};

use bevy::ui_widgets::Activate;

use crate::{asset::AudioAssets, settings::GameSettings, state::AppState, theme};

/// Music level behind the menu, in decibels.
const MENU_DB: f32 = -8.0;
/// Music level during a game, low enough to keep the letters clear.
const GAME_DB: f32 = -20.0;
/// Seconds a change of screen takes to fade the music.
const FADE_SECONDS: f64 = 2.0;
/// Seconds the soundtrack takes to fade in after loading.
const INTRO_SECONDS: f64 = 3.0;
const MUTE_KEY: KeyCode = KeyCode::KeyM;

pub struct MusicPlugin;

impl Plugin for MusicPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(SeedlingPlugins)
            .set_error_handler(no_stream_is_a_warning)
            .init_resource::<Muted>()
            .add_observer(on_toggle_music)
            .add_systems(Startup, restore_muted)
            .add_systems(OnExit(AppState::AssetLoading), start)
            .add_systems(OnEnter(AppState::Menu), fade_to_screen)
            .add_systems(OnEnter(AppState::Game), fade_to_screen)
            .add_systems(
                Update,
                (
                    mute_key.run_if(not(in_state(AppState::AssetLoading))),
                    update_toggle_labels.run_if(resource_changed::<Muted>),
                    silence_in_background,
                ),
            );
    }
}

/// Without an output device (or Web Audio) the game runs silent: seedling
/// reports a stream that won't start as a system error, which Bevy's
/// default handler would turn into a panic. Every other error keeps its
/// severity.
fn no_stream_is_a_warning(error: BevyError, context: ErrorContext) {
    if error.is::<StartStreamError>() {
        warn_error(error, context);
    } else {
        match_severity(error, context);
    }
}

/// Whether the player turned the music off.
#[derive(Resource, Default)]
pub struct Muted(pub bool);

/// Starts with the music as the player last left it.
fn restore_muted(settings: Res<GameSettings>, mut muted: ResMut<Muted>) {
    muted.0 = settings.muted;
}

/// Turns the music off, or back on.
#[derive(Event, Clone, Copy, Default)]
pub struct ToggleMusic;

fn level(state: AppState, muted: bool) -> Volume {
    match (muted, state) {
        (true, _) => Volume::SILENT,
        (false, AppState::Game) => Volume::Decibels(GAME_DB),
        (false, _) => Volume::Decibels(MENU_DB),
    }
}

/// The music pool's volume node, which every music sample plays through.
type MusicVolume<'w> = (&'w VolumeNode, &'w mut AudioEvents);

/// Starts the loop silent and fades it in.
fn start(
    mut commands: Commands,
    sounds: Res<AudioAssets>,
    state: Res<State<AppState>>,
    muted: Res<Muted>,
    pool: Single<(&mut VolumeNode, &mut AudioEvents), With<SamplerPool<MusicPool>>>,
) {
    let (mut volume, mut events) = pool.into_inner();
    volume.volume = Volume::SILENT;
    commands.spawn((MusicPool, SamplePlayer::new(sounds.soundtrack()).looping()));
    volume.fade_to(
        level(*state.get(), muted.0),
        DurationSeconds(INTRO_SECONDS),
        &mut events,
    );
}

/// Eases the music to the level of the screen just entered.
fn fade_to_screen(
    state: Res<State<AppState>>,
    muted: Res<Muted>,
    pool: Single<MusicVolume, With<SamplerPool<MusicPool>>>,
) {
    let (volume, mut events) = pool.into_inner();
    volume.fade_to(
        level(*state.get(), muted.0),
        DurationSeconds(FADE_SECONDS),
        &mut events,
    );
}

/// Silences all sound while the app is in the background. Firewheel's audio
/// thread keeps playing when Android suspends the app, so the main bus is
/// muted in the last update before suspension (which Bevy runs with
/// `Suspended`) and restored on the way back. The player's own mute is left
/// alone.
fn silence_in_background(
    mut lifecycle: MessageReader<AppLifecycle>,
    mut main_bus: Single<&mut VolumeNode, With<MainBus>>,
    mut saved: Local<Option<Volume>>,
) {
    for event in lifecycle.read() {
        match event {
            AppLifecycle::WillSuspend | AppLifecycle::Suspended => {
                if saved.is_none() {
                    debug!("sound off in the background");
                    *saved = Some(main_bus.volume);
                    main_bus.volume = Volume::SILENT;
                }
            }
            AppLifecycle::WillResume | AppLifecycle::Running => {
                if let Some(volume) = saved.take() {
                    debug!("sound back on in the foreground");
                    main_bus.volume = volume;
                }
            }
            AppLifecycle::Idle => {}
        }
    }
}

fn mute_key(keyboard: Res<ButtonInput<KeyCode>>, mut commands: Commands) {
    if keyboard.just_pressed(MUTE_KEY) {
        commands.trigger(ToggleMusic);
    }
}

fn on_toggle_music(
    _: On<ToggleMusic>,
    mut muted: ResMut<Muted>,
    mut settings: ResMut<GameSettings>,
    state: Res<State<AppState>>,
    pool: Single<MusicVolume, With<SamplerPool<MusicPool>>>,
) {
    muted.0 = !muted.0;
    debug!("music {}", if muted.0 { "muted" } else { "unmuted" });
    // Saved with the other settings.
    settings.muted = muted.0;
    let (volume, mut events) = pool.into_inner();
    volume.fade_to(
        level(*state.get(), muted.0),
        DurationSeconds(0.4),
        &mut events,
    );
}

/// The label of a [`music_toggle`].
#[derive(Component, Clone, Default)]
struct MusicToggleLabel;

fn toggle_label(muted: bool) -> &'static str {
    if muted { "MUSIC OFF" } else { "MUSIC ON" }
}

/// A row that turns the music on or off, for players without a keyboard.
pub fn music_toggle(muted: bool, height: f32) -> impl Scene {
    let label = toggle_label(muted);
    let text = theme::ROW.idle.text;
    // Full-height rows (the pause panel) match their neighbours' labels.
    let font_size = if height >= 56. {
        theme::FONT_MD
    } else {
        theme::FONT_SM
    };
    bsn! {
        @theme::button(theme::ROW)
        on(|_: On<Activate>, mut commands: Commands| commands.trigger(ToggleMusic))
        Node {
            height: px(height),
            padding: UiRect::horizontal(px(16)),
            border: UiRect::new(px(3), px(1), px(1), px(1)),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
        }
        Children [
            @theme::display(label, font_size, text)
            MusicToggleLabel
        ]
    }
}

fn update_toggle_labels(muted: Res<Muted>, mut labels: Query<&mut Text, With<MusicToggleLabel>>) {
    for mut text in &mut labels {
        text.0 = toggle_label(muted.0).to_string();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn music_ducks_in_game_and_mutes() {
        let db = |v: Volume| v.decibels();
        assert!(db(level(AppState::Game, false)) < db(level(AppState::Menu, false)));
        assert_eq!(level(AppState::Menu, true), Volume::SILENT);
        assert_eq!(level(AppState::Game, true), Volume::SILENT);
    }
}
