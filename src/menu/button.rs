use bevy::{prelude::*, ui_widgets::Activate};

use crate::{settings::GameSettings, state::AppState, theme};

#[derive(Clone, Default)]
pub enum MenuButtonAction {
    #[default]
    Play,
    Quit,
    IncreaseN,
    DecreaseN,
}

/// Visual style of a [`MenuButton`].
#[derive(Clone, Copy, Default)]
pub enum MenuButtonVariant {
    /// Square stepper button (the N -/+ controls).
    #[default]
    Stepper,
    /// Full-width accent button (Play).
    Primary,
    /// Full-width muted button (Quit).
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
        let (width, height, border, font_size, bg, text) = match props.variant {
            MenuButtonVariant::Stepper => {
                (52., 52., 2., theme::FONT_2XL, theme::SURFACE, theme::TEXT)
            }
            MenuButtonVariant::Primary => (360., 64., 0., theme::FONT_XL, theme::ACCENT, theme::BG),
            MenuButtonVariant::Secondary => (
                360.,
                48.,
                0.,
                theme::FONT_MD,
                theme::SURFACE_ALT,
                theme::TEXT_MUTED,
            ),
        };
        let palette = theme::menu_palette(bg);
        bsn! {
            @theme::button()
            on(on_menu_button)
            Node {
                width: px(width),
                height: px(height),
                border: UiRect::all(px(border)),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
            }
            BackgroundColor(bg)
            BorderColor::all(theme::BORDER)
            palette
            Children [ @theme::text(label, font_size, text) ]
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
) {
    let Ok(button) = buttons.get(activate.entity) else {
        return;
    };
    match button.action {
        MenuButtonAction::Play => {
            app_state.set(AppState::Game);
        }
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
