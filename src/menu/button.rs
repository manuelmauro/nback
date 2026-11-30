use bevy::{prelude::*, ui_widgets::Activate};

use crate::{game::settings::GameSettings, state::AppState, theme};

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
    Round,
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
            MenuButtonVariant::Round => (52., 52., 2., 36., theme::SURFACE, theme::TEXT),
            MenuButtonVariant::Primary => (360., 64., 0., 32., theme::ACCENT, theme::BG),
            MenuButtonVariant::Secondary => {
                (360., 48., 0., 24., theme::SURFACE_ALT, theme::TEXT_MUTED)
            }
        };
        let radius = match props.variant {
            MenuButtonVariant::Round => theme::RADIUS_FULL,
            _ => theme::RADIUS_MD,
        };
        let palette = theme::menu_palette(bg);
        bsn! {
            @theme::button()
            on(on_menu_button)
            Node {
                width: px(width),
                height: px(height),
                border: UiRect::all(px(border)),
                border_radius: BorderRadius::all(radius),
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
            settings.n += 1;
            settings.set_rounds_from_n();
        }
        MenuButtonAction::DecreaseN => {
            settings.n = settings.n.saturating_sub(1).max(1);
            settings.set_rounds_from_n();
        }
    }
}
