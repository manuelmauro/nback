use bevy::{
    prelude::*,
    ui::Pressed,
    ui_widgets::{Activate, Button},
};

use crate::{
    game::{
        phase::GamePhase,
        session::{Session, answer::Answer},
    },
    theme,
};

/// Which match an [`AnswerButton`] reports.
#[derive(Clone, Default)]
pub enum ButtonAction {
    #[default]
    SamePosition,
    SameColor,
    SameShape,
    SameSound,
}

/// Answer button used in the in-game action row.
#[derive(SceneComponent, Clone, Default)]
#[scene(AnswerButtonProps)]
pub struct AnswerButton {
    pub action: ButtonAction,
    /// Keyboard key that presses this button.
    pub shortcut: Option<KeyCode>,
}

#[derive(Default)]
pub struct AnswerButtonProps {
    pub label: String,
}

impl AnswerButton {
    fn scene(props: AnswerButtonProps) -> impl Scene {
        let label = props.label;
        bsn! {
            @theme::button()
            Node {
                flex_grow: 1.,
                height: px(56),
                border: UiRect::all(theme::STROKE_SM),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                border_radius: BorderRadius::all(theme::RADIUS_MD),
            }
            BackgroundColor({ theme::BUTTON_GAME.idle_bg })
            BorderColor::all({ theme::BUTTON_GAME.idle_border })
            theme::BUTTON_GAME
            on(on_answer_button)
            Children [ @theme::text(label, 18., theme::TEXT) ]
        }
    }
}

pub struct GameButtonPlugin;

impl Plugin for GameButtonPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            button_shortcut_system.run_if(in_state(GamePhase::Playing)),
        );
    }
}

/// Records the answer for an activated button while the game is running.
fn on_answer_button(
    activate: On<Activate>,
    phase: Res<State<GamePhase>>,
    buttons: Query<&AnswerButton>,
    mut answer: Single<&mut Answer, With<Session>>,
) {
    if *phase.get() != GamePhase::Playing {
        return;
    }
    let Ok(button) = buttons.get(activate.entity) else {
        return;
    };
    match button.action {
        ButtonAction::SamePosition => answer.position = true,
        ButtonAction::SameColor => answer.color = true,
        ButtonAction::SameShape => answer.shape = true,
        ButtonAction::SameSound => answer.sound = true,
    }
}

/// Keyboard shortcuts activate their button and mirror the key onto its
/// [`Pressed`] state so the button is styled as held down.
fn button_shortcut_system(
    keyboard_input: Res<ButtonInput<KeyCode>>,
    mut commands: Commands,
    query: Query<(Entity, &AnswerButton), With<Button>>,
) {
    for (entity, button) in &query {
        let Some(key) = button.shortcut else {
            continue;
        };
        if keyboard_input.just_pressed(key) {
            commands.entity(entity).insert(Pressed);
            commands.trigger(Activate { entity });
        }
        if keyboard_input.just_released(key) {
            commands.entity(entity).remove::<Pressed>();
        }
    }
}
