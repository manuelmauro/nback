use bevy::{
    input_focus::{AutoFocus, tab_navigation::TabGroup},
    prelude::*,
    ui_widgets::Activate,
};

use crate::{state::AppState, theme};

use super::phase::GamePhase;

const PAUSE_KEY: KeyCode = KeyCode::Escape;

pub struct PausePlugin;

impl Plugin for PausePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, toggle_pause.run_if(in_state(AppState::Game)))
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
            @theme::styled_button(palette)
            on(on_pause_button)
            Node {
                width: percent(100),
                height: px(52),
                border: UiRect::all(theme::STROKE_SM),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
            }
            Children [ @theme::text(label, theme::FONT_MD, text) ]
        }
    }
}

fn spawn_pause_overlay(mut commands: Commands) {
    commands.spawn_scene(bsn! {
        DespawnOnExit::<GamePhase>(GamePhase::Paused)
        Node {
            width: percent(100),
            height: percent(100),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            position_type: PositionType::Absolute,
        }
        BackgroundColor(theme::OVERLAY)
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
            }
            BackgroundColor(theme::SURFACE)
            BorderColor::all(theme::BORDER)
            Children [
                @theme::text("PAUSED", theme::FONT_4XL, theme::TEXT_ACCENT)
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
