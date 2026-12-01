use bevy::{input_focus::tab_navigation::TabGroup, prelude::*};

use crate::{settings::GameSettings, state::AppState, theme};

use super::{
    GameSystems,
    answer::answer_button,
    session::{CueShown, Session},
};

/// Share of the round after which the timer bar switches to the danger color.
const TIMER_DANGER_FRACTION: f32 = 0.8;

pub struct HudPlugin;

impl Plugin for HudPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(AppState::Game), spawn_hud)
            .add_observer(update_round_text)
            .add_systems(Update, update_timer_bar.in_set(GameSystems::Present));
    }
}

/// The "round/total" counter.
#[derive(Component, Clone, Default)]
struct RoundText;

/// The fill node of the timer progress bar.
#[derive(Component, Clone, Default)]
struct TimerBar;

fn spawn_hud(mut commands: Commands, settings: Res<GameSettings>) {
    let n_back = format!("{}-Back", settings.n);
    let round = round_label(1, settings.rounds());
    let answer_buttons: Vec<_> = settings.channels.iter().map(answer_button).collect();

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
            // Top bar: level and round counter
            Node {
                flex_direction: FlexDirection::Row,
                justify_content: JustifyContent::SpaceBetween,
                width: percent(100),
            }
            Children [
                @theme::text(n_back, theme::FONT_2XL, theme::TEXT_ACCENT)
                --
                @theme::text(round, theme::FONT_2XL, theme::TEXT)
                RoundText
            ]
            --
            // Timer progress bar
            Node {
                width: percent(100),
                height: px(8),
                margin: UiRect::vertical(theme::SP_SM),
                border: UiRect::all(theme::STROKE_SM),
            }
            BackgroundColor(theme::TIMER_TRACK)
            BorderColor::all(theme::BORDER)
            Children [
                Node {
                    width: percent(0),
                    height: percent(100),
                }
                BackgroundColor(theme::TIMER_FILL)
                TimerBar
            ]
            --
            // Spacer
            Node { flex_grow: 1. }
            --
            // One answer button per enabled channel
            Node {
                flex_direction: FlexDirection::Row,
                column_gap: theme::SP_SM,
                width: percent(100),
            }
            Children [ {answer_buttons} ]
        ]
    });
}

fn round_label(round: usize, total: usize) -> String {
    format!("{round}/{total}")
}

fn update_round_text(
    _: On<CueShown>,
    sessions: Query<&Session>,
    mut texts: Query<&mut Text, With<RoundText>>,
) {
    let (Ok(session), Ok(mut text)) = (sessions.single(), texts.single_mut()) else {
        return;
    };
    text.0 = round_label(session.game.round() + 1, session.game.total_rounds());
}

fn update_timer_bar(
    session: Single<&Session>,
    bar: Single<(&mut Node, &mut BackgroundColor), With<TimerBar>>,
) {
    let fraction = session.timer.fraction();
    let (mut node, mut color) = bar.into_inner();
    node.width = percent(fraction * 100.0);
    color.set_if_neq(BackgroundColor(if fraction < TIMER_DANGER_FRACTION {
        theme::TIMER_FILL
    } else {
        theme::TIMER_DANGER
    }));
}
