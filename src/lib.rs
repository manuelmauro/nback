//! Dual-N-Back: the game as a library, so the desktop and web binary
//! (`main.rs`) and the Android app (a `cdylib`) share one entry point.

use bevy::{
    app::PluginGroupBuilder,
    prelude::*,
    ui::UiScale,
    window::{PrimaryWindow, WindowResolution},
};
use bevy_asset_loader::loading_state::{
    LoadingState, LoadingStateAppExt, config::ConfigureLoadingState,
};
use bevy_embedded_assets::EmbeddedAssetPlugin;

mod asset;
mod config;
#[cfg(feature = "debug")]
mod debug;
mod game;
mod history;
mod menu;
mod music;
mod nback;
mod persistence;
mod progress;
mod safe_area;
mod settings;
mod space;
mod state;
mod theme;
mod tutorial;

use crate::{
    asset::{AudioAssets, UiAssets},
    game::GamePlugin,
    menu::MenuPlugin,
    music::MusicPlugin,
    persistence::PersistencePlugin,
    progress::ProgressPlugin,
    safe_area::SafeAreaPlugin,
    space::SpacePlugin,
    state::AppState,
    tutorial::TutorialPlugin,
};

/// Builds and runs the game. On Android, `bevy_main` turns this into the
/// `android_main` entry point that the activity calls.
#[bevy_main]
pub fn main() {
    let mut app = App::new();

    app.add_plugins(EmbeddedAssetPlugin::default())
        .add_plugins(default_plugins())
        .init_state::<AppState>()
        .add_loading_state(
            LoadingState::new(AppState::AssetLoading)
                .continue_to_state(AppState::Menu)
                .load_collection::<AudioAssets>()
                .load_collection::<UiAssets>(),
        )
        .add_plugins((
            PersistencePlugin,
            SafeAreaPlugin,
            SpacePlugin,
            MenuPlugin,
            MusicPlugin,
            GamePlugin,
            theme::ThemePlugin,
            TutorialPlugin,
            ProgressPlugin,
        ));

    #[cfg(feature = "debug")]
    app.add_plugins(debug::DebugPlugin);

    app.add_systems(Update, (fit_ui_scale, log_transitions))
        .run();

    // Android keeps the process alive after the activity finishes and calls
    // `android_main` again when the app is reopened, but winit can only
    // create one event loop per process ("RecreationAttempt"). End the
    // process with the game so that a reopen starts a fresh one.
    #[cfg(target_os = "android")]
    std::process::exit(0);
}

/// Bevy's default plugins with the window set up for desktop, browser and
/// phone.
fn default_plugins() -> PluginGroupBuilder {
    let plugins = DefaultPlugins.set(WindowPlugin {
        primary_window: Some(Window {
            resolution: WindowResolution::new(config::REF_WIDTH as u32, config::REF_HEIGHT as u32),
            title: "Dual-N-Back".to_string(),
            // In the browser: draw into the page's canvas, fill it, and
            // keep Space and arrow keys from scrolling the page.
            canvas: Some("#bevy".into()),
            fit_canvas_to_parent: true,
            prevent_default_event_handling: true,
            ..default()
        }),
        ..default()
    });
    // gilrs has no Android backend; its plugin would only log an error.
    #[cfg(target_os = "android")]
    return plugins.disable::<bevy::gilrs::GilrsPlugin>();
    #[cfg(not(target_os = "android"))]
    plugins
}

/// Keeps the UI scale in sync with the window size so that all `Val::Px` values
/// (authored for the reference resolution) scale uniformly.
fn fit_ui_scale(
    mut ui_scale: ResMut<UiScale>,
    window: Single<&Window, (With<PrimaryWindow>, Changed<Window>)>,
) {
    let scale = (window.width() / config::REF_WIDTH).min(window.height() / config::REF_HEIGHT);
    if ui_scale.0 != scale {
        ui_scale.0 = scale;
    }
}

fn log_transitions(mut transitions: MessageReader<StateTransitionEvent<AppState>>) {
    for transition in transitions.read() {
        info!(
            "transition: {:?} => {:?}",
            transition.exited, transition.entered
        );
    }
}
