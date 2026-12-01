use bevy::{
    prelude::*,
    ui::Pressed,
    ui_widgets::{Activate, Button},
};

use crate::{nback::Channel, state::AppState, theme};

use super::{GameSystems, phase::GamePhase, session::Session};

/// Keyboard shortcut and short label of each channel's answer button.
fn shortcut(channel: Channel) -> (KeyCode, &'static str) {
    match channel {
        Channel::Position => (KeyCode::KeyA, "Pos (A)"),
        Channel::Color => (KeyCode::KeyS, "Col (S)"),
        Channel::Shape => (KeyCode::KeyD, "Shp (D)"),
        Channel::Sound => (KeyCode::KeyF, "Snd (F)"),
    }
}

/// Button reporting a match on one channel; pressed by click, Enter/Space
/// while focused, or its keyboard shortcut.
#[derive(SceneComponent, Clone, Default)]
#[scene(AnswerButtonProps)]
pub struct AnswerButton {
    pub channel: Channel,
}

#[derive(Default)]
pub struct AnswerButtonProps {
    pub label: String,
}

/// The answer button for `channel`.
pub fn answer_button(channel: Channel) -> impl Scene {
    let (_, label) = shortcut(channel);
    bsn! {
        @AnswerButton {
            @label: label,
            channel: { channel },
        }
    }
}

impl AnswerButton {
    fn scene(props: AnswerButtonProps) -> impl Scene {
        let label = props.label;
        bsn! {
            @theme::styled_button(theme::BUTTON_GAME)
            Node {
                flex_grow: 1.,
                height: px(56),
                border: UiRect::all(theme::STROKE_SM),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
            }
            on(on_answer_button)
            Children [ @theme::text(label, theme::FONT_XS, theme::TEXT) ]
        }
    }
}

pub struct AnswerPlugin;

impl Plugin for AnswerPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (
                press_shortcuts.in_set(GameSystems::Input),
                // Releases are handled in every phase so a key let go while
                // paused doesn't leave its button looking pressed.
                release_shortcuts.run_if(in_state(AppState::Game)),
            ),
        );
    }
}

/// Records the answer of an activated button while the game is running.
fn on_answer_button(
    activate: On<Activate>,
    phase: Option<Res<State<GamePhase>>>,
    buttons: Query<&AnswerButton>,
    mut session: Single<&mut Session>,
) {
    if phase.is_none_or(|phase| *phase.get() != GamePhase::Playing) {
        return;
    }
    if let Ok(button) = buttons.get(activate.entity) {
        session.game.answer(button.channel);
    }
}

/// Activates buttons whose shortcut was pressed and mirrors the key onto
/// their [`Pressed`] state. Runs before the round is resolved, so an answer
/// given in the frame the timer fires still counts for that round.
fn press_shortcuts(
    keyboard: Res<ButtonInput<KeyCode>>,
    mut commands: Commands,
    buttons: Query<(Entity, &AnswerButton), With<Button>>,
) {
    for (entity, button) in &buttons {
        if keyboard.just_pressed(shortcut(button.channel).0) {
            commands.entity(entity).insert(Pressed);
            commands.trigger(Activate { entity });
        }
    }
}

fn release_shortcuts(
    keyboard: Res<ButtonInput<KeyCode>>,
    mut commands: Commands,
    buttons: Query<(Entity, &AnswerButton), With<Pressed>>,
) {
    for (entity, button) in &buttons {
        if keyboard.just_released(shortcut(button.channel).0) {
            commands.entity(entity).remove::<Pressed>();
        }
    }
}
