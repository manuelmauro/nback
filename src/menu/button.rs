use bevy::{picking::hover::Hovered, prelude::*, ui::Pressed, ui_widgets::Button};

use crate::{game::settings::GameSettings, state::AppState, theme};

#[derive(Component, Clone, Default)]
pub enum MenuButtonAction {
    #[default]
    Play,
    Quit,
    IncreaseN,
    DecreaseN,
}

/// Stores the button's resting background color so it can be restored
/// after hover/press.
#[derive(Component, Clone, Default, Deref)]
pub struct RestingColor(pub Color);

pub fn menu_button_system(
    mut app_state: ResMut<NextState<AppState>>,
    mut exit: MessageWriter<AppExit>,
    mut settings: ResMut<GameSettings>,
    query: Query<&MenuButtonAction, Added<Pressed>>,
) {
    for action in &query {
        match action {
            MenuButtonAction::Play => {
                app_state.set(AppState::Game);
            }
            MenuButtonAction::Quit => {
                exit.write(AppExit::Success);
            }
            MenuButtonAction::IncreaseN => {
                settings.n += 1;
                settings.set_rounds_from_n();
            }
            MenuButtonAction::DecreaseN => {
                settings.n = settings.n.saturating_sub(1).max(1);
                settings.set_rounds_from_n();
            }
        }
    }
}

type MenuButtonColorQuery<'w> = (
    Has<Pressed>,
    &'w Hovered,
    &'w RestingColor,
    &'w mut BackgroundColor,
);

/// Tints menu buttons on hover/press and restores their resting color.
pub fn menu_button_color_system(
    mut query: Query<MenuButtonColorQuery, (With<Button>, With<MenuButtonAction>)>,
) {
    for (pressed, hovered, resting, mut color) in &mut query {
        let fill = match theme::ButtonState::new(pressed, *hovered) {
            theme::ButtonState::Pressed => theme::ACCENT_PRESS,
            theme::ButtonState::Hovered => theme::ACCENT_HOVER,
            theme::ButtonState::Idle => **resting,
        };
        color.set_if_neq(BackgroundColor(fill));
    }
}
