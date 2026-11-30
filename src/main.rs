use bevy::{
    camera::ScalingMode,
    prelude::*,
    ui::UiScale,
    window::{PrimaryWindow, WindowResolution},
    winit::WinitSettings,
};
use bevy_asset_loader::loading_state::{
    LoadingState, LoadingStateAppExt, config::ConfigureLoadingState,
};
use bevy_embedded_assets::EmbeddedAssetPlugin;
use bevy_kira_audio::AudioPlugin;

mod asset;
mod config;
#[cfg(feature = "debug")]
mod debug;
mod game;
mod history;
mod menu;
mod nback;
mod persistence;
mod settings;
mod splash;
mod state;
mod theme;

use crate::{
    asset::{AudioAssets, UiAssets},
    game::GamePlugin,
    menu::MenuPlugin,
    persistence::PersistencePlugin,
    splash::SplashPlugin,
    state::AppState,
};

fn main() {
    let mut app = App::new();

    app.add_plugins(EmbeddedAssetPlugin::default())
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                resolution: WindowResolution::new(
                    config::REF_WIDTH as u32,
                    config::REF_HEIGHT as u32,
                ),
                title: "Dual-N-Back".to_string(),
                // In the browser: draw into the page's canvas, fill it, and
                // keep Space and arrow keys from scrolling the page.
                canvas: Some("#bevy".into()),
                fit_canvas_to_parent: true,
                prevent_default_event_handling: true,
                ..default()
            }),
            ..default()
        }))
        .insert_resource(ClearColor(theme::BG))
        .init_state::<AppState>()
        .add_loading_state(
            LoadingState::new(AppState::AssetLoading)
                .continue_to_state(AppState::Menu)
                .load_collection::<AudioAssets>()
                .load_collection::<UiAssets>(),
        )
        .add_plugins((
            AudioPlugin,
            PersistencePlugin,
            SplashPlugin,
            MenuPlugin,
            GamePlugin,
            theme::ThemePlugin,
        ));

    #[cfg(feature = "debug")]
    app.add_plugins(debug::DebugPlugin);

    app.add_systems(Startup, setup)
        // The menu only changes on input, so it doesn't need to redraw
        // continuously; the splash screen and the game do.
        .add_systems(OnEnter(AppState::Menu), |mut commands: Commands| {
            commands.insert_resource(WinitSettings::desktop_app())
        })
        .add_systems(OnExit(AppState::Menu), |mut commands: Commands| {
            commands.insert_resource(WinitSettings::game())
        })
        .add_systems(Update, (fit_ui_scale, log_transitions))
        .run();
}

fn setup(mut commands: Commands) {
    let projection = Projection::Orthographic(OrthographicProjection {
        scaling_mode: ScalingMode::AutoMin {
            min_width: config::WORLD_SIZE,
            min_height: config::WORLD_SIZE,
        },
        ..OrthographicProjection::default_2d()
    });

    commands.spawn_scene(bsn! {
        Camera2d
        projection
    });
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
