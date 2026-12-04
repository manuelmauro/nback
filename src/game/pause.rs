use bevy::{
    input_focus::{AutoFocus, tab_navigation::TabGroup},
    prelude::*,
    ui_widgets::Activate,
    window::AppLifecycle,
};

use crate::{
    music::{Muted, music_toggle},
    state::AppState,
    theme,
};

use super::phase::GamePhase;

const PAUSE_KEY: KeyCode = KeyCode::Escape;

pub struct PausePlugin;

impl Plugin for PausePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (toggle_pause, pause_in_background).run_if(in_state(AppState::Game)),
        )
        .add_systems(OnEnter(GamePhase::Paused), spawn_pause_overlay);
    }
}

/// Toggles between playing and paused.
fn toggle_pause(
    input: Res<ButtonInput<KeyCode>>,
    current: Res<State<GamePhase>>,
    mut next: ResMut<NextState<GamePhase>>,
) {
    if input.just_pressed(PAUSE_KEY) {
        next.set(match current.get() {
            GamePhase::Playing => GamePhase::Paused,
            GamePhase::Paused => GamePhase::Playing,
        });
    }
}

/// Pauses the game when the app goes to the background (on Android, the
/// home or recents gesture), so the player comes back to the pause card
/// instead of a game that ran on without them.
fn pause_in_background(
    mut lifecycle: MessageReader<AppLifecycle>,
    mut next: ResMut<NextState<GamePhase>>,
) {
    if lifecycle
        .read()
        .any(|event| matches!(event, AppLifecycle::WillSuspend | AppLifecycle::Suspended))
    {
        next.set(GamePhase::Paused);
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
        let skin = if props.primary {
            theme::ROW_ACCENT
        } else {
            theme::ROW
        };
        let text = skin.idle.text;
        let label = props.label;
        bsn! {
            @theme::button(skin)
            on(on_pause_button)
            Node {
                width: percent(100),
                height: px(56),
                border: UiRect::new(px(3), px(1), px(1), px(1)),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
            }
            Children [ @theme::display(label, theme::FONT_MD, text) ]
        }
    }
}

fn spawn_pause_overlay(mut commands: Commands, muted: Res<Muted>) {
    commands.spawn_scene(bsn! {
        DespawnOnExit::<GamePhase>(GamePhase::Paused)
        Node {
            width: percent(100),
            height: percent(100),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            position_type: PositionType::Absolute,
        }
        BackgroundColor(theme::BACKDROP)
        GlobalZIndex(10)
        Children [
            // Panel; keyboard focus stays inside it while paused.
            @theme::panel()
            TabGroup { modal: true }
            Node { width: px(380) }
            Children [
                @theme::caption("SESSION ON HOLD")
                --
                @theme::display("PAUSED", theme::FONT_3XL, theme::VIOLET)
                --
                @theme::rule()
                --
                @PauseButton {
                    @label: "RESUME",
                    @primary: true,
                    action: PauseAction::Resume,
                }
                AutoFocus
                --
                @music_toggle(muted.0, 56.)
                --
                @PauseButton {
                    @label: "QUIT TO MENU",
                    action: PauseAction::Quit,
                }
            ]
        ]
    });
}

fn on_pause_button(
    activate: On<Activate>,
    buttons: Query<&PauseButton>,
    mut next_phase: ResMut<NextState<GamePhase>>,
    mut next_app: ResMut<NextState<AppState>>,
) {
    let Ok(button) = buttons.get(activate.entity) else {
        return;
    };
    match button.action {
        PauseAction::Resume => next_phase.set(GamePhase::Playing),
        PauseAction::Quit => next_app.set(AppState::Menu),
    }
}
