use bevy::{
    prelude::*,
    ui::Pressed,
    ui_widgets::{Activate, Button},
};

use crate::{nback::Channel, state::AppState, theme};

use super::{GameSystems, phase::GamePhase, session::Session};

/// Keyboard shortcut of each channel's answer button, and its key cap.
fn shortcut(channel: Channel) -> (KeyCode, &'static str) {
    match channel {
        Channel::Position => (KeyCode::KeyA, "A"),
        Channel::Color => (KeyCode::KeyS, "S"),
        Channel::Shape => (KeyCode::KeyD, "D"),
        Channel::Sound => (KeyCode::KeyF, "F"),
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
    pub key: String,
}

/// The answer button for `channel`.
pub fn answer_button(channel: Channel) -> impl Scene {
    let (_, key) = shortcut(channel);
    let label = channel.label().to_uppercase();
    bsn! {
        @AnswerButton {
            @label: label,
            @key: key,
            channel: { channel },
        }
    }
}

impl AnswerButton {
    /// The channel's name over its key cap (none on Android).
    fn scene(props: AnswerButtonProps) -> impl Scene {
        let label = props.label;
        let key = props.key;
        // Keyboard shortcuts mean nothing on a phone.
        let key_cap = (!cfg!(target_os = "android")).then(|| {
            bsn_list! {
                Node {
                    padding: UiRect::axes(px(8), px(1)),
                    border: UiRect::all(px(1)),
                }
                BorderColor::all(theme::EDGE)
                Children [ @theme::display(key, theme::FONT_XS, theme::TEXT_MUTED) ]
            }
        });
        bsn! {
            @theme::button(theme::ANSWER)
            Node {
                flex_grow: 1.,
                flex_basis: px(0),
                height: px(84),
                flex_direction: FlexDirection::Column,
                row_gap: px(6),
                border: UiRect::new(px(1), px(1), px(3), px(1)),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
            }
            on(on_answer_button)
            Children [
                @theme::display(label, theme::FONT_SM, theme::TEXT)
                --
                {key_cap}
            ]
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
