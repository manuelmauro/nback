use bevy::{prelude::*, ui_widgets::Activate};

use crate::{history::ScoreHistory, settings::GameSettings, state::AppState, theme};

#[derive(Clone, Default)]
pub enum MenuButtonAction {
    #[default]
    Play,
    #[cfg_attr(target_arch = "wasm32", allow(dead_code))]
    Quit,
    IncreaseN,
    DecreaseN,
}

/// Visual style of a [`MenuButton`].
#[derive(Clone, Copy, Default)]
pub enum MenuButtonVariant {
    /// Square key (the N -/+ controls).
    #[default]
    Stepper,
    /// The magenta slab that starts a game.
    Primary,
    /// A plain row (Quit).
    Secondary,
}

/// Button on the main menu.
#[derive(SceneComponent, Clone, Default)]
#[scene(MenuButtonProps)]
pub struct MenuButton {
    pub action: MenuButtonAction,
}

#[derive(Default)]
pub struct MenuButtonProps {
    pub label: String,
    pub variant: MenuButtonVariant,
}

impl MenuButton {
    fn scene(props: MenuButtonProps) -> impl Scene {
        let label = props.label;
        // Rows share the width of their line in proportion to `grow`.
        let (skin, width, height, grow, font_size): (_, _, f32, f32, f32) = match props.variant {
            MenuButtonVariant::Stepper => (theme::KEY, px(48), 48., 0., theme::FONT_LG),
            MenuButtonVariant::Primary => (theme::ROW_ACCENT, px(0), 60., 2., theme::FONT_XL),
            MenuButtonVariant::Secondary => (theme::ROW, px(0), 60., 1., theme::FONT_MD),
        };
        let text = skin.idle.text;
        bsn! {
            @theme::button(skin)
            on(on_menu_button)
            Node {
                width: width,
                height: px(height),
                flex_grow: grow,
                border: UiRect::new(px(3), px(1), px(1), px(1)),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
            }
            Children [ @theme::display(label, font_size, text) ]
        }
    }
}

/// Runs the action of an activated menu button.
fn on_menu_button(
    activate: On<Activate>,
    buttons: Query<&MenuButton>,
    mut app_state: ResMut<NextState<AppState>>,
    mut exit: MessageWriter<AppExit>,
    mut settings: ResMut<GameSettings>,
    history: Res<ScoreHistory>,
) {
    let Ok(button) = buttons.get(activate.entity) else {
        return;
    };
    match button.action {
        // A first-time player learns the game before playing it; the
        // tutorial ends with its own PLAY button.
        MenuButtonAction::Play if settings.tutorial_before_play(!history.0.is_empty()) => {
            app_state.set(AppState::Tutorial)
        }
        MenuButtonAction::Play => app_state.set(AppState::Game),
        MenuButtonAction::Quit => {
            exit.write(AppExit::Success);
        }
        MenuButtonAction::IncreaseN => {
            let n = settings.n + 1;
            settings.set_n(n);
        }
        MenuButtonAction::DecreaseN => {
            let n = settings.n.saturating_sub(1);
            settings.set_n(n);
        }
    }
}
