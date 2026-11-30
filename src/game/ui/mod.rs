use bevy::{input_focus::tab_navigation::TabGroup, prelude::*};

use crate::{state::AppState, theme};

use self::{
    button::{AnswerButton, ButtonAction},
    text::{CurrentRoundText, TimerBar, round_system, timer_bar_system},
};

use super::settings::GameSettings;

pub mod button;
pub mod text;

pub struct UiPlugin;

impl Plugin for UiPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(AppState::Game), game_ui)
            .add_systems(
                Update,
                (round_system, timer_bar_system).run_if(in_state(AppState::Game)),
            );
    }
}

pub fn game_ui(mut commands: Commands, settings: Res<GameSettings>) {
    let n_back = format!("{}-Back", settings.n);

    commands.spawn_scene(bsn! {
        DespawnOnExit::<AppState>(AppState::Game)
        TabGroup
        Node {
            width: percent(100),
            height: percent(100),
            flex_direction: FlexDirection::Column,
            padding: UiRect::all(theme::SP_MD),
        }
        Children [
            // Top bar: N-Back + Round counter
            Node {
                flex_direction: FlexDirection::Row,
                justify_content: JustifyContent::SpaceBetween,
                width: percent(100),
            }
            Children [
                @theme::text(n_back, 36., theme::TEXT_ACCENT)
                --
                @theme::text("", 36., theme::TEXT)
                CurrentRoundText
            ]
            --
            // Timer progress bar
            Node {
                width: percent(100),
                height: px(8),
                margin: UiRect::vertical(theme::SP_SM),
                border: UiRect::all(theme::STROKE_SM),
                border_radius: BorderRadius::all(theme::RADIUS_FULL),
            }
            BackgroundColor(theme::TIMER_TRACK)
            BorderColor::all(theme::BORDER)
            Children [
                Node {
                    width: percent(0),
                    height: percent(100),
                    border_radius: BorderRadius::all(theme::RADIUS_FULL),
                }
                BackgroundColor(theme::TIMER_FILL)
                TimerBar
            ]
            --
            // Spacer
            Node { flex_grow: 1. }
            --
            // Action buttons
            Node {
                flex_direction: FlexDirection::Row,
                column_gap: theme::SP_SM,
                width: percent(100),
            }
            Children [
                @AnswerButton {
                    @label: "Pos (A)",
                    action: ButtonAction::SamePosition,
                    shortcut: { Some(KeyCode::KeyA) },
                }
                --
                @AnswerButton {
                    @label: "Col (S)",
                    action: ButtonAction::SameColor,
                    shortcut: { Some(KeyCode::KeyS) },
                }
                --
                @AnswerButton {
                    @label: "Shp (D)",
                    action: ButtonAction::SameShape,
                    shortcut: { Some(KeyCode::KeyD) },
                }
                --
                @AnswerButton {
                    @label: "Snd (F)",
                    action: ButtonAction::SameSound,
                    shortcut: { Some(KeyCode::KeyF) },
                }
            ]
        ]
    });
}
