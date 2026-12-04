//! The main menu: the title over the floating board, and a console panel
//! with the level, the cue toggles, the score history and play/quit.

use bevy::{
    input_focus::{AutoFocus, tab_navigation::TabGroup},
    prelude::*,
    text::FontSourceTemplate,
    ui_widgets::Activate,
};

use crate::{
    history::ScoreHistory,
    music::{Muted, music_toggle},
    nback::Channel,
    safe_area::SafeAreaRoot,
    settings::GameSettings,
    space::BoardSlot,
    state::AppState,
    theme,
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

/// The "N-BACK" label of the level selector.
#[derive(Component, Clone, Default)]
struct LevelText;

fn level_label(n: usize) -> String {
    format!("{n}-BACK")
}

fn update_level_text(settings: Res<GameSettings>, mut text: Single<&mut Text, With<LevelText>>) {
    text.0 = level_label(settings.n);
}

fn spawn_menu(
    mut commands: Commands,
    settings: Res<GameSettings>,
    scores: Res<ScoreHistory>,
    muted: Res<Muted>,
) {
    // Quitting would only freeze the page in a browser, and Android apps
    // are left with the system's back and home gestures, not a button.
    let quit = (!cfg!(any(target_arch = "wasm32", target_os = "android"))).then(|| {
        bsn_list! {
            @MenuButton {
                @label: "QUIT",
                @variant: MenuButtonVariant::Secondary,
                action: MenuButtonAction::Quit,
            }
        }
    });

    // Keyboard shortcuts mean nothing on a phone.
    let shortcuts = (!cfg!(target_os = "android")).then(|| {
        bsn_list! {
            @theme::text("A S D F answer  ·  Esc pauses  ·  M music", theme::FONT_XS, theme::TEXT_FAINT)
            Node { margin: UiRect::top(theme::SP_SM) }
        }
    });

    commands.spawn_scene(bsn! {
        DespawnOnExit::<AppState>(AppState::Menu)
        SafeAreaRoot
        TabGroup
        Node {
            width: percent(100),
            height: percent(100),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            // Top: clear of the corner buttons (16 + 40), plus a gap.
            padding: UiRect::new(theme::SP_MD, theme::SP_MD, px(68), theme::SP_LG),
            row_gap: theme::SP_SM,
        }
        Children [
            // Top right, for players without an M key.
            Node {
                position_type: PositionType::Absolute,
                top: theme::SP_MD,
                right: theme::SP_MD,
            }
            Children [ @music_toggle(muted.0, 40.) ]
            --
            // Top left: the illustrated rules.
            Node {
                position_type: PositionType::Absolute,
                top: theme::SP_MD,
                left: theme::SP_MD,
            }
            Children [ @how_to_play_button() ]
            --
            @title()
            --
            // The board floats here, behind the UI.
            BoardSlot
            Node { flex_grow: 1. }
            --
            @theme::panel()
            Node { width: px(theme::PANEL_WIDTH), max_width: percent(100) }
            Children [
                @level_selector(settings.n)
                --
                @theme::rule()
                --
                @theme::caption("CUES")
                --
                @channel_grid(&settings)
                --
                @theme::rule()
                --
                @scores::score_section(&scores)
                --
                // Actions
                Node {
                    flex_direction: FlexDirection::Row,
                    column_gap: px(12),
                    margin: UiRect::top(theme::SP_SM),
                }
                Children [
                    @MenuButton {
                        @label: "PLAY",
                        @variant: MenuButtonVariant::Primary,
                        action: MenuButtonAction::Play,
                    }
                    AutoFocus
                    --
                    {quit}
                ]
            ]
            --
            {shortcuts}
        ]
    });
}

/// Opens the "How to play" steps.
fn how_to_play_button() -> impl Scene {
    let text = theme::ROW.idle.text;
    bsn! {
        @theme::button(theme::ROW)
        on(|_: On<Activate>, mut next: ResMut<NextState<AppState>>| next.set(AppState::Tutorial))
        Node {
            height: px(40),
            padding: UiRect::horizontal(px(16)),
            border: UiRect::new(px(3), px(1), px(1), px(1)),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
        }
        Children [ @theme::display("HOW TO PLAY", theme::FONT_SM, text) ]
    }
}

/// A kicker line and the game's name, its "N" in the accent colour.
fn title() -> impl Scene {
    let span = |content: &'static str, color: Color| {
        bsn! {
            TextSpan(content)
            TextFont {
                font: FontSourceTemplate::Handle(theme::FONT_DISPLAY),
                font_size: FontSize::Px(theme::FONT_3XL),
            }
            TextColor(color)
        }
    };
    bsn! {
        Node {
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            row_gap: theme::SP_XS,
        }
        Children [
            @theme::caption("WORKING MEMORY TRAINER")
            --
            @theme::display("DUAL ", theme::FONT_3XL, theme::VIOLET)
            Children [
                @span("N", theme::MAGENTA)
                --
                @span(" BACK", theme::VIOLET)
            ]
        ]
    }
}

/// `LEVEL        [-]  2-BACK  [+]`
fn level_selector(n: usize) -> impl Scene {
    let label = level_label(n);
    bsn! {
        Node {
            justify_content: JustifyContent::SpaceBetween,
            align_items: AlignItems::Center,
        }
        Children [
            @theme::caption("LEVEL")
            --
            Node {
                align_items: AlignItems::Center,
                column_gap: theme::SP_MD,
            }
            Children [
                @MenuButton { @label: "-", action: MenuButtonAction::DecreaseN }
                --
                Node {
                    min_width: px(150),
                    justify_content: JustifyContent::Center,
                }
                Children [
                    @theme::display(label, theme::FONT_2XL, theme::TEXT)
                    LevelText
                ]
                --
                @MenuButton { @label: "+", action: MenuButtonAction::IncreaseN }
            ]
        ]
    }
}

/// A toggle for every channel, two per row.
fn channel_grid(settings: &GameSettings) -> impl Scene {
    let toggles: Vec<_> = Channel::ALL
        .into_iter()
        .map(|channel| {
            let checked = settings.channels.contains(channel);
            let label = channel.label().to_uppercase();
            bsn! {
                @CueCheckbox {
                    @checked: checked,
                    @label: label,
                    channel: { channel },
                }
            }
        })
        .collect();
    bsn! {
        Node {
            display: Display::Grid,
            grid_template_columns: { vec![RepeatedGridTrack::fr(2, 1.0)] },
            row_gap: px(10),
            column_gap: px(10),
        }
        Children [ {toggles} ]
    }
}
