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

#[derive(Component, Clone)]
pub struct Shortcut(pub KeyCode);

#[derive(Component, Clone, Default)]
pub enum ButtonAction {
    #[default]
    SamePosition,
    SameColor,
    SameShape,
    SameSound,
}

/// Answer button used in the in-game action row.
pub fn game_button(label: &str, shortcut: KeyCode, action: ButtonAction) -> impl Scene {
    let label = label.to_string();
    let shortcut = Shortcut(shortcut);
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
        shortcut
        action
        on(on_answer_button)
        Children [ @theme::text(label, 18., theme::TEXT) ]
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
    actions: Query<&ButtonAction>,
    mut answer: Single<&mut Answer, With<Session>>,
) {
    if *phase.get() != GamePhase::Playing {
        return;
    }
    let Ok(action) = actions.get(activate.entity) else {
        return;
    };
    match action {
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
    query: Query<(Entity, &Shortcut), With<Button>>,
) {
    for (entity, shortcut) in &query {
        if keyboard_input.just_pressed(shortcut.0) {
            commands.entity(entity).insert(Pressed);
            commands.trigger(Activate { entity });
        }
        if keyboard_input.just_released(shortcut.0) {
            commands.entity(entity).remove::<Pressed>();
        }
    }
}
