use self::{
    session::{
        Session, SessionPlugin, answer::Answer, cue::CueTimer, engine::CueEngine, round::Round,
        score::Score,
    },
    settings::GameSettings,
    tile::{Tile, TileMeshes, TilePlugin},
    ui::{UiPlugin, button::GameButtonPlugin},
};
use crate::{config, state::AppState, theme};
use bevy::{
    input_focus::{AutoFocus, tab_navigation::TabGroup},
    prelude::*,
    ui_widgets::Activate,
};
pub mod phase;
pub mod score;
pub mod session;
pub mod settings;
pub mod tile;
pub mod ui;
pub struct GamePlugin;
impl Plugin for GamePlugin {
    fn build(&self, app: &mut App) {
        app.add_sub_state::<phase::GamePhase>()
            .add_plugins((SessionPlugin, TilePlugin, UiPlugin, GameButtonPlugin))
            .add_systems(OnEnter(AppState::Game), setup_game)
            .add_systems(Update, toggle_pause.run_if(in_state(AppState::Game)))
            .add_systems(OnEnter(phase::GamePhase::Paused), spawn_pause_overlay);
    }
}
/// Spawn the arena, the tile with its first cue, and the session entity.
fn setup_game(
    mut commands: Commands,
    settings: Res<GameSettings>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    let edge = (config::TILE_SIZE * 3.0) + (config::TILE_SPACING * 4.0);
    let bounds = Vec2::new(edge, edge);
    // Walls: left, right, bottom, top
    let walls: Vec<_> = [
        (
            -bounds.x / 2.0,
            0.0,
            config::WALL_THICKNESS,
            bounds.y + config::WALL_THICKNESS,
        ),
        (
            bounds.x / 2.0,
            0.0,
            config::WALL_THICKNESS,
            bounds.y + config::WALL_THICKNESS,
        ),
        (
            0.0,
            -bounds.y / 2.0,
            bounds.x + config::WALL_THICKNESS,
            config::WALL_THICKNESS,
        ),
        (
            0.0,
            bounds.y / 2.0,
            bounds.x + config::WALL_THICKNESS,
            config::WALL_THICKNESS,
        ),
    ]
    .into_iter()
    .map(|(x, y, w, h)| wall(x, y, w, h))
    .collect();

    // Pre-build mesh handles for every shape variant.
    let tile_meshes = TileMeshes::new(&mut meshes);
    // Create engine and generate the first cue up-front so the player
    // sees a real cue from the start (no phantom round).
    let mut engine = CueEngine::new(
        settings.n,
        settings.position,
        settings.color,
        settings.shape,
        settings.sound,
    );
    let first = engine.new_cue();
    let tile_pos = first.position.unwrap_or_default();
    let tile_color = first.color.unwrap_or_default();
    let tile_shape = first.shape.unwrap_or_default();
    let tile_sound = first.sound.unwrap_or_default();
    let mesh_handle = tile_meshes.get(&tile_shape);
    let mat_handle = materials.add(ColorMaterial::from_color(Color::from(&tile_color)));
    commands.insert_resource(tile_meshes);

    let tile_transform = Transform::from_translation((&tile_pos).into());
    let cue_timer = CueTimer::with_duration(settings.round_time);
    let round = Round {
        current: 1,
        total: settings.rounds,
    };

    commands.spawn_scene_list(bsn_list! {
        {walls}
        --
        // Tile with the first cue already applied (mesh-based rendering).
        // Change-detection will fire on the first frame, playing the sound
        // and triggering the pop animation.
        #tile
        Tile
        Mesh2d(mesh_handle)
        MeshMaterial2d::<ColorMaterial>(mat_handle)
        tile_transform
        tile_pos
        tile_color
        tile_shape
        tile_sound
        DespawnOnExit::<AppState>(AppState::Game)
        --
        // Session. The engine already consumed the first cue, and current
        // starts at 1 (round 0 is the cue we just displayed). The timer
        // starts fresh — the player gets the full duration.
        #session
        Session
        engine
        cue_timer
        round
        Score
        Answer
        DespawnOnExit::<AppState>(AppState::Game)
    });
}

fn wall(x: f32, y: f32, width: f32, height: f32) -> impl Scene {
    bsn! {
        Sprite {
            color: config::WALL_COLOR,
            custom_size: { Some(Vec2::new(width, height)) },
        }
        Transform::from_xyz(x, y, 0.)
        DespawnOnExit::<AppState>(AppState::Game)
    }
}

/// Toggle between Playing and Paused on Escape.
fn toggle_pause(
    input: Res<ButtonInput<KeyCode>>,
    current: Res<State<phase::GamePhase>>,
    mut next: ResMut<NextState<phase::GamePhase>>,
) {
    if input.just_pressed(KeyCode::Escape) {
        next.set(match current.get() {
            phase::GamePhase::Playing => phase::GamePhase::Paused,
            phase::GamePhase::Paused => phase::GamePhase::Playing,
        });
    }
}
#[derive(Clone, Default)]
enum PauseAction {
    #[default]
    Resume,
    Quit,
}

/// Button on the pause card.
#[derive(SceneComponent, Clone, Default)]
#[scene(PauseButtonProps)]
struct PauseButton {
    action: PauseAction,
}

#[derive(Default)]
struct PauseButtonProps {
    label: String,
    primary: bool,
}

impl PauseButton {
    fn scene(props: PauseButtonProps) -> impl Scene {
        let (palette, text) = if props.primary {
            (theme::BUTTON_PRIMARY, theme::TEXT_ON_ACCENT)
        } else {
            (theme::BUTTON_SECONDARY, theme::TEXT)
        };
        let label = props.label;
        bsn! {
            @theme::button()
            on(on_pause_button)
            Node {
                width: percent(100),
                height: px(52),
                border: UiRect::all(theme::STROKE_SM),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                border_radius: BorderRadius::all(theme::RADIUS_MD),
            }
            BackgroundColor({ palette.idle_bg })
            BorderColor::all({ palette.idle_border })
            palette
            Children [ @theme::text(label, 26., text) ]
        }
    }
}

fn spawn_pause_overlay(mut commands: Commands) {
    commands.spawn_scene(bsn! {
        DespawnOnExit::<phase::GamePhase>(phase::GamePhase::Paused)
        Node {
            width: percent(100),
            height: percent(100),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            position_type: PositionType::Absolute,
        }
        BackgroundColor(Color::srgba(0., 0., 0., 0.6))
        GlobalZIndex(10)
        Children [
            // Card; keyboard focus stays inside it while paused.
            TabGroup { modal: true }
            Node {
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                padding: UiRect::axes(theme::SP_XL, theme::SP_LG),
                row_gap: theme::SP_LG,
                min_width: px(300),
                border: UiRect::all(theme::STROKE_MD),
                border_radius: BorderRadius::all(theme::RADIUS_LG),
            }
            BackgroundColor(theme::SURFACE)
            BorderColor::all(theme::BORDER)
            Children [
                @theme::text("PAUSED", 64., theme::TEXT_ACCENT)
                --
                @PauseButton {
                    @label: "Resume",
                    @primary: true,
                    action: PauseAction::Resume,
                }
                AutoFocus
                --
                @PauseButton {
                    @label: "Quit to Menu",
                    action: PauseAction::Quit,
                }
            ]
        ]
    });
}

fn on_pause_button(
    activate: On<Activate>,
    buttons: Query<&PauseButton>,
    mut next_phase: ResMut<NextState<phase::GamePhase>>,
    mut next_app: ResMut<NextState<AppState>>,
) {
    let Ok(button) = buttons.get(activate.entity) else {
        return;
    };
    match button.action {
        PauseAction::Resume => next_phase.set(phase::GamePhase::Playing),
        PauseAction::Quit => next_app.set(AppState::Menu),
    }
}
