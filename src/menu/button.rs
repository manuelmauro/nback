use bevy::{prelude::*, ui_widgets::Activate};

use crate::{game::settings::GameSettings, state::AppState};

#[derive(Component, Clone, Default)]
pub enum MenuButtonAction {
    #[default]
    Play,
    Quit,
    IncreaseN,
    DecreaseN,
}

/// Runs the action of an activated menu button.
pub fn on_menu_button(
    activate: On<Activate>,
    actions: Query<&MenuButtonAction>,
    mut app_state: ResMut<NextState<AppState>>,
    mut exit: MessageWriter<AppExit>,
    mut settings: ResMut<GameSettings>,
) {
    let Ok(action) = actions.get(activate.entity) else {
        return;
    };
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
