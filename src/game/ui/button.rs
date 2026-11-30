use bevy::{prelude::*, ui::Pressed, ui_widgets::Button};

use crate::{
    game::{
        phase::GamePhase,
        session::{Session, answer::Answer},
    },
    theme,
};

#[derive(Component)]
pub struct Shortcut(pub KeyCode);

#[derive(Component)]
pub enum ButtonAction {
    SamePosition,
    SameColor,
    SameShape,
    SameSound,
}

/// Returns the answer button bundle used in the in-game action row.
pub fn game_button(
    label: &str,
    font: Handle<Font>,
    shortcut: KeyCode,
    action: ButtonAction,
) -> impl Bundle + use<'_> {
    (
        theme::button(),
        Node {
            flex_grow: 1.0,
            height: px(56),
            border: UiRect::all(theme::STROKE_SM),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            border_radius: BorderRadius::all(theme::RADIUS_MD),
            ..default()
        },
        BackgroundColor(theme::BUTTON_GAME.idle_bg),
        BorderColor::all(theme::BUTTON_GAME.idle_border),
        theme::BUTTON_GAME,
        Shortcut(shortcut),
        action,
        children![(
            Text::new(label),
            TextFont {
                font: font.into(),
                font_size: FontSize::Px(18.0),
                ..default()
            },
            TextColor(theme::TEXT),
        )],
    )
}

pub struct GameButtonPlugin;

impl Plugin for GameButtonPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (button_shortcut_system, button_system)
                .chain()
                .run_if(in_state(GamePhase::Playing)),
        );
    }
}

fn button_system(
    mut answer: Single<&mut Answer, With<Session>>,
    query: Query<&ButtonAction, Added<Pressed>>,
) {
    for action in &query {
        match action {
            ButtonAction::SamePosition => answer.position = true,
            ButtonAction::SameColor => answer.color = true,
            ButtonAction::SameShape => answer.shape = true,
            ButtonAction::SameSound => answer.sound = true,
        }
    }
}

/// Mirrors keyboard shortcuts onto the button's [`Pressed`] state so that
/// shortcut and pointer presses share the same answer and palette logic.
fn button_shortcut_system(
    keyboard_input: Res<ButtonInput<KeyCode>>,
    mut commands: Commands,
    query: Query<(Entity, &Shortcut), With<Button>>,
) {
    for (entity, shortcut) in &query {
        if keyboard_input.just_pressed(shortcut.0) {
            commands.entity(entity).insert(Pressed);
        }
        if keyboard_input.just_released(shortcut.0) {
            commands.entity(entity).remove::<Pressed>();
        }
    }
}
