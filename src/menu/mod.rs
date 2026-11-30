//! The main menu: level selector, channel toggles, play/quit and the score
//! history.

use bevy::{
    input_focus::{AutoFocus, tab_navigation::TabGroup},
    prelude::*,
};

use crate::{
    history::ScoreHistory, nback::Channel, settings::GameSettings, state::AppState, theme,
};

use self::{
    button::{MenuButton, MenuButtonAction, MenuButtonVariant},
    checkbox::CueCheckbox,
};

mod button;
mod checkbox;
mod scores;

pub struct MenuPlugin;

impl Plugin for MenuPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(AppState::Menu), spawn_menu)
            .add_systems(
                Update,
                update_level_text
                    .run_if(in_state(AppState::Menu))
                    .run_if(resource_changed::<GameSettings>),
            );
    }
}

/// The "N-Back" label of the level selector.
#[derive(Component, Clone, Default)]
struct LevelText;

fn level_label(n: usize) -> String {
    format!("{n}-Back")
}

fn update_level_text(settings: Res<GameSettings>, mut text: Single<&mut Text, With<LevelText>>) {
    text.0 = level_label(settings.n);
}

fn spawn_menu(mut commands: Commands, settings: Res<GameSettings>, scores: Res<ScoreHistory>) {
    // Quitting would only freeze the page in a browser.
    let quit = (!cfg!(target_arch = "wasm32")).then(|| {
        bsn_list! {
            @MenuButton {
                @label: "Quit",
                @variant: MenuButtonVariant::Secondary,
                action: MenuButtonAction::Quit,
            }
        }
    });

    commands.spawn_scene(bsn! {
        DespawnOnExit::<AppState>(AppState::Menu)
        TabGroup
        Node {
            width: percent(100),
            height: percent(100),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            padding: UiRect::all(theme::SP_MD),
            row_gap: theme::SP_SM,
        }
        Children [
            // Title
            Node {
                justify_content: JustifyContent::Center,
                padding: UiRect::vertical(theme::SP_LG),
            }
            Children [ @theme::text("Dual-N-Back", theme::FONT_5XL, theme::ACCENT) ]
            --
            @card(level_selector(settings.n))
            --
            @card(channel_grid(&settings))
            --
            @MenuButton {
                @label: "PLAY",
                @variant: MenuButtonVariant::Primary,
                action: MenuButtonAction::Play,
            }
            AutoFocus
            --
            {quit}
            --
            @scores::score_section(&scores)
        ]
    });
}

fn card(content: impl Scene) -> impl Scene {
    bsn! {
        Node {
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            width: px(theme::MENU_WIDTH),
            padding: UiRect::all(theme::SP_LG),
        }
        BackgroundColor(theme::SURFACE)
        Children [ @content ]
    }
}

/// `-  N-Back  +`
fn level_selector(n: usize) -> impl Scene {
    let label = level_label(n);
    bsn! {
        Node {
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            column_gap: theme::SP_LG,
        }
        Children [
            @MenuButton { @label: "-", action: MenuButtonAction::DecreaseN }
            --
            Node {
                min_width: px(120),
                justify_content: JustifyContent::Center,
            }
            Children [
                @theme::text(label, theme::FONT_3XL, theme::TEXT)
                LevelText
            ]
            --
            @MenuButton { @label: "+", action: MenuButtonAction::IncreaseN }
        ]
    }
}

/// A checkbox and label for every channel.
fn channel_grid(settings: &GameSettings) -> impl Scene {
    let cells: Vec<Box<dyn SceneList>> = Channel::ALL
        .into_iter()
        .map(|channel| {
            let checked = settings.channels.contains(channel);
            let label = channel.label();
            Box::new(bsn_list! {
                @CueCheckbox { @checked: checked, channel: { channel } }
                --
                @theme::text(label, theme::FONT_LG, theme::TEXT)
                Node { align_self: AlignSelf::Center }
            }) as Box<dyn SceneList>
        })
        .collect();
    bsn! {
        Node {
            display: Display::Grid,
            grid_template_columns: { vec![GridTrack::min_content(), GridTrack::fr(1.0)] },
            row_gap: theme::SP_MD,
            column_gap: theme::SP_LG,
        }
        Children [ {cells} ]
    }
}
