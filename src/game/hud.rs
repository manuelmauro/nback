use bevy::{input_focus::tab_navigation::TabGroup, prelude::*, ui_widgets::Activate};

use crate::{safe_area::SafeAreaRoot, settings::GameSettings, state::AppState, theme};

use super::{
    GameSystems,
    answer::answer_button,
    phase::GamePhase,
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
    let n_back = format!("{}-BACK", settings.n);
    let round = round_label(1, settings.rounds());
    let answer_buttons: Vec<_> = settings.channels.iter().map(answer_button).collect();

    commands.spawn_scene(bsn! {
        DespawnOnExit::<AppState>(AppState::Game)
        SafeAreaRoot
        TabGroup
        Node {
            width: percent(100),
            height: percent(100),
            flex_direction: FlexDirection::Column,
            padding: UiRect::new(theme::SP_LG, theme::SP_LG, theme::SP_XL, theme::SP_LG),
        }
        Children [
            // Top bar: level, pause button and round counter
            Node {
                flex_direction: FlexDirection::Row,
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::Center,
                width: percent(100),
            }
            Children [
                Node {
                    flex_direction: FlexDirection::Column,
                    flex_grow: 1.,
                    flex_basis: px(0),
                }
                Children [
                    @theme::caption("LEVEL")
                    --
                    @theme::display(n_back, theme::FONT_2XL, theme::VIOLET)
                ]
                --
                @pause_button()
                --
                Node {
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::FlexEnd,
                    flex_grow: 1.,
                    flex_basis: px(0),
                }
                Children [
                    @theme::caption("ROUND")
                    --
                    @theme::display(round, theme::FONT_2XL, theme::TEXT)
                    RoundText
                ]
            ]
            --
            // Timer progress bar
            Node {
                width: percent(100),
                height: px(4),
                margin: UiRect::vertical(theme::SP_SM),
            }
            BackgroundColor(theme::TIMER_TRACK)
            Children [
                Node {
                    width: percent(0),
                    height: percent(100),
                }
                BackgroundColor(theme::TIMER_FILL)
                BoxShadow::new(theme::GLOW_VIOLET, px(0), px(0), px(0), px(12))
                TimerBar
            ]
            --
            // Spacer: the board floats here
            Node { flex_grow: 1. }
            --
            // One answer button per enabled channel
            Node {
                flex_direction: FlexDirection::Row,
                column_gap: px(10),
                width: percent(100),
            }
            Children [ {answer_buttons} ]
        ]
    });
}

/// Pauses the game; the touch screen's Esc key.
fn pause_button() -> impl Scene {
    let bar = || {
        bsn! {
            Node { width: px(6), height: px(22) }
            BackgroundColor(theme::VIOLET)
        }
    };
    bsn! {
        @theme::button(theme::KEY)
        on(|_: On<Activate>, mut next: ResMut<NextState<GamePhase>>| next.set(GamePhase::Paused))
        Node {
            width: px(56),
            height: px(56),
            border: UiRect::new(px(3), px(1), px(1), px(1)),
            column_gap: px(7),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
        }
        Children [ @bar() -- @bar() ]
    }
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
    bar: Single<(&mut Node, &mut BackgroundColor, &mut BoxShadow), With<TimerBar>>,
) {
    let fraction = session.timer.fraction();
    let (mut node, mut color, mut shadow) = bar.into_inner();
    node.width = percent(fraction * 100.0);
    let (fill, glow) = if fraction < TIMER_DANGER_FRACTION {
        (theme::TIMER_FILL, theme::GLOW_VIOLET)
    } else {
        (theme::TIMER_DANGER, theme::GLOW_MAGENTA)
    };
    color.set_if_neq(BackgroundColor(fill));
    if let Some(style) = shadow.0.first_mut()
        && style.color != glow
    {
        style.color = glow;
    }
}
