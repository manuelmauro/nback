//! The player's progress: a neon chart of the level and score of recent
//! games, floating in space where the board was, over a panel of totals
//! and of each cue's recent accuracy.

use bevy::{input_focus::tab_navigation::TabGroup, prelude::*, ui_widgets::Activate};

use crate::{
    history::{ScoreHistory, ScoreRecord},
    nback::{
        Channel,
        progression::{MAX_N, MIN_N},
    },
    safe_area::SafeAreaRoot,
    state::AppState,
    theme,
};

/// Games the chart shows, the most recent ones.
const CHART_GAMES: usize = 30;
/// Games the averages are taken over.
const RECENT_GAMES: usize = 10;

pub struct ProgressPlugin;

impl Plugin for ProgressPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(AppState::Progress), spawn_screen)
            .add_systems(
                Update,
                (draw_chart, leave_on_escape).run_if(in_state(AppState::Progress)),
            );
    }
}

/// Where the chart is drawn; redrawn whenever its size changes.
#[derive(Component, Clone, Default)]
struct ChartArea {
    /// The size it was last drawn at, in logical pixels.
    drawn_at: Vec2,
}

fn spawn_screen(mut commands: Commands, history: Res<ScoreHistory>) {
    let games = history.0.len();
    let subtitle = match games {
        0 => String::new(),
        1 => "1 GAME".to_string(),
        n => format!("LAST {} GAMES", n.min(CHART_GAMES)),
    };
    let chart: Box<dyn SceneList> = if games == 0 {
        Box::new(bsn_list! {
            @theme::text(
                "Play a game, and your level and score will be tracked here.",
                theme::FONT_MD,
                theme::TEXT_MUTED,
            )
            Node { margin: UiRect::vertical(px(40)) }
        })
    } else {
        Box::new(bsn_list! {
            @legend()
            --
            ChartArea
            Node {
                flex_grow: 1.,
                width: percent(100),
                min_height: px(200),
                margin: UiRect::top(theme::SP_MD),
            }
        })
    };
    let summary = summary_panel(&history.0);

    commands.spawn_scene(bsn! {
        DespawnOnExit::<AppState>(AppState::Progress)
        SafeAreaRoot
        TabGroup
        Node {
            width: percent(100),
            height: percent(100),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            padding: UiRect::new(theme::SP_MD, theme::SP_MD, px(48), theme::SP_LG),
            row_gap: theme::SP_MD,
        }
        Children [
            Node {
                width: px(theme::PANEL_WIDTH),
                max_width: percent(100),
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::Center,
            }
            Children [
                @theme::caption("PROGRESS")
                --
                @theme::caption(subtitle)
            ]
            --
            // The chart floats in space, with no panel behind it.
            Node {
                flex_grow: 1.,
                width: px(theme::PANEL_WIDTH),
                max_width: percent(100),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                // Room for the axis labels on the sides, and some space
                // before the panel.
                padding: UiRect::new(px(28), px(28), px(0), px(28)),
            }
            Children [ {chart} ]
            --
            @theme::panel()
            Node { width: px(theme::PANEL_WIDTH), max_width: percent(100) }
            Children [
                {summary}
                --
                Node {
                    flex_direction: FlexDirection::Row,
                    column_gap: px(12),
                    margin: UiRect::top(theme::SP_SM),
                }
                Children [
                    @nav_button("MENU", theme::ROW)
                    on(to_menu)
                    --
                    @nav_button("PLAY", theme::ROW_ACCENT)
                    on(to_game)
                ]
            ]
        ]
    });
}

/// The two series' names, in their colours.
fn legend() -> impl Scene {
    let entry = |label: &'static str, color: Color| {
        bsn! {
            Node { align_items: AlignItems::Center, column_gap: px(8) }
            Children [
                Node { width: px(14), height: px(4) }
                BackgroundColor(color)
                BoxShadow::new(color.with_alpha(0.6), px(0), px(0), px(0), px(8))
                --
                @theme::caption(label)
            ]
        }
    };
    bsn! {
        Node { width: percent(100), justify_content: JustifyContent::Center, column_gap: px(28) }
        Children [
            @entry("LEVEL", theme::VIOLET)
            --
            @entry("SCORE", theme::MINT)
        ]
    }
}

fn nav_button(label: &'static str, skin: theme::Skin) -> impl Scene {
    let text = skin.idle.text;
    bsn! {
        @theme::button(skin)
        Node {
            width: px(0),
            flex_grow: 1.,
            height: px(60),
            border: UiRect::new(px(3), px(1), px(1), px(1)),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
        }
        Children [ @theme::display(label, theme::FONT_LG, text) ]
    }
}

fn to_menu(_: On<Activate>, mut next: ResMut<NextState<AppState>>) {
    next.set(AppState::Menu);
}

fn to_game(_: On<Activate>, mut next: ResMut<NextState<AppState>>) {
    next.set(AppState::Game);
}

fn leave_on_escape(keyboard: Res<ButtonInput<KeyCode>>, mut next: ResMut<NextState<AppState>>) {
    if keyboard.just_pressed(KeyCode::Escape) {
        next.set(AppState::Menu);
    }
}

// ── summary ─────────────────────────────────────────────────────────

/// Totals over all saved games, and recent averages per cue.
#[derive(Debug, PartialEq)]
struct Summary {
    best_level: Option<usize>,
    games: usize,
    /// Mean F1 score of the last [`RECENT_GAMES`] games.
    recent_score: Option<usize>,
    /// Mean F1 score of each cue over the last [`RECENT_GAMES`] games that
    /// trained it, in `Channel::ALL` order.
    recent_cues: [Option<usize>; 4],
}

/// `games` is newest first, as in [`ScoreHistory`].
fn summarize(games: &[ScoreRecord]) -> Summary {
    let recent = &games[..games.len().min(RECENT_GAMES)];
    Summary {
        best_level: games.iter().map(|g| g.n).max(),
        games: games.len(),
        recent_score: mean(recent.iter().map(|g| g.f1_score_percent)),
        recent_cues: Channel::ALL.map(|channel| {
            mean(
                games
                    .iter()
                    .filter_map(|g| g.channel_score(channel))
                    .take(RECENT_GAMES),
            )
        }),
    }
}

fn mean(values: impl Iterator<Item = usize>) -> Option<usize> {
    let (sum, count) = values.fold((0, 0), |(sum, count), v| (sum + v, count + 1));
    (count > 0).then(|| (sum as f32 / count as f32).round() as usize)
}

fn summary_panel(games: &[ScoreRecord]) -> impl SceneList {
    let summary = summarize(games);
    let dash = || "—".to_string();
    let stats = [
        (
            "BEST LEVEL",
            summary
                .best_level
                .map_or_else(dash, |n| format!("{n}-BACK")),
        ),
        ("GAMES", summary.games.to_string()),
        (
            "RECENT SCORE",
            summary.recent_score.map_or_else(dash, |s| format!("{s}%")),
        ),
    ]
    .map(|(label, value)| {
        bsn! {
            Node {
                flex_grow: 1.,
                flex_basis: px(0),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: px(4),
            }
            Children [
                @theme::display(value, theme::FONT_XL, theme::TEXT)
                --
                @theme::caption(label)
            ]
        }
    });
    let bars: Vec<_> = Channel::ALL
        .into_iter()
        .map(|channel| cue_bar(channel, summary.recent_cues[channel.index()]))
        .collect();
    bsn_list! {
        Node { justify_content: JustifyContent::SpaceBetween }
        Children [ {stats.into_iter().collect::<Vec<_>>()} ]
        --
        @theme::rule()
        --
        @theme::caption(format!("CUE ACCURACY · LAST {RECENT_GAMES} GAMES"))
        --
        Node { flex_direction: FlexDirection::Column, row_gap: px(10) }
        Children [ {bars} ]
    }
}

/// A cue's name, a bar filled to its recent score, and the score.
fn cue_bar(channel: Channel, score: Option<usize>) -> impl Scene {
    let label = channel.label().to_uppercase();
    let (fill, value, text) = match score {
        Some(score) => (score.min(100) as f32, format!("{score}%"), theme::TEXT),
        None => (0.0, "—".to_string(), theme::TEXT_FAINT),
    };
    bsn! {
        Node { align_items: AlignItems::Center, column_gap: px(12) }
        Children [
            @theme::display(label, theme::FONT_XS, text)
            Node { width: px(90) }
            --
            Node { flex_grow: 1., height: px(8) }
            BackgroundColor(theme::TIMER_TRACK)
            Children [
                Node { width: percent(fill), height: percent(100) }
                BackgroundColor(theme::MINT)
                BoxShadow::new(theme::GLOW_MINT, px(0), px(0), px(0), px(10))
            ]
            --
            @theme::text(value, theme::FONT_SM, text)
            Node { width: px(48), justify_content: JustifyContent::End }
        ]
    }
}

// ── chart ───────────────────────────────────────────────────────────

/// Points of the chart in logical pixels, inside a `size` area, oldest game
/// on the left: the level's step line and the score's dots.
#[derive(Debug, PartialEq)]
struct Plot {
    /// Lowest and highest level on the axis.
    levels: (usize, usize),
    level: Vec<Vec2>,
    score: Vec<Vec2>,
}

/// `games` is newest first, as in [`ScoreHistory`].
fn plot(games: &[ScoreRecord], size: Vec2) -> Plot {
    let games: Vec<_> = games.iter().take(CHART_GAMES).rev().collect();
    let low = games.iter().map(|g| g.n).min().unwrap_or(MIN_N);
    let high = games.iter().map(|g| g.n).max().unwrap_or(MIN_N);
    // Room above and below the line, and at least three levels of range.
    let low = low.saturating_sub(1).max(MIN_N);
    let high = (high + 1).min(MAX_N).max(low + 2);
    let x = |i: usize| {
        if games.len() < 2 {
            size.x / 2.0
        } else {
            size.x * i as f32 / (games.len() - 1) as f32
        }
    };
    let level_y = |n: usize| size.y * (1.0 - (n - low) as f32 / (high - low) as f32);
    let score_y = |s: usize| size.y * (1.0 - s.min(100) as f32 / 100.0);
    Plot {
        levels: (low, high),
        level: games
            .iter()
            .enumerate()
            .map(|(i, g)| Vec2::new(x(i), level_y(g.n.clamp(low, high))))
            .collect(),
        score: games
            .iter()
            .enumerate()
            .map(|(i, g)| Vec2::new(x(i), score_y(g.f1_score_percent)))
            .collect(),
    }
}

/// Redraws a chart when it is first laid out and whenever it is resized.
fn draw_chart(
    mut commands: Commands,
    history: Res<ScoreHistory>,
    mut charts: Query<(Entity, &ComputedNode, &mut ChartArea)>,
) {
    for (entity, node, mut chart) in &mut charts {
        let size = node.size() * node.inverse_scale_factor();
        if size.x < 1.0 || size.y < 1.0 || size.abs_diff_eq(chart.drawn_at, 0.5) {
            continue;
        }
        chart.drawn_at = size;
        let plot = plot(&history.0, size);
        commands
            .entity(entity)
            .despawn_related::<Children>()
            .queue_spawn_related_scenes::<Children>(chart_parts(&plot, size));
    }
}

fn chart_parts(plot: &Plot, size: Vec2) -> Vec<Box<dyn Scene>> {
    let mut parts: Vec<Box<dyn Scene>> = Vec::new();
    let (low, high) = plot.levels;
    // A faint guide and a label at every level.
    for n in low..=high {
        let y = size.y * (1.0 - (n - low) as f32 / (high - low) as f32);
        parts.push(Box::new(line(
            Vec2::new(0.0, y),
            Vec2::new(size.x, y),
            1.0,
            theme::EDGE_FAINT,
            0.0,
        )));
        parts.push(Box::new(axis_label(n.to_string(), y, true)));
    }
    for score in [0, 50, 100] {
        let y = size.y * (1.0 - score as f32 / 100.0);
        parts.push(Box::new(axis_label(format!("{score}%"), y, false)));
    }
    // The level as steps: across at each game's level, then up or down.
    for pair in plot.level.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        let corner = Vec2::new(b.x, a.y);
        parts.push(Box::new(line(a, corner, 3.0, theme::VIOLET, 12.0)));
        if corner != b {
            parts.push(Box::new(line(corner, b, 3.0, theme::VIOLET, 12.0)));
        }
    }
    // The score as a thin line through glowing dots.
    for pair in plot.score.windows(2) {
        parts.push(Box::new(line(
            pair[0],
            pair[1],
            1.5,
            theme::MINT.with_alpha(0.5),
            0.0,
        )));
    }
    let last = plot.score.len().saturating_sub(1);
    for (i, &point) in plot.score.iter().enumerate() {
        let side = if i == last { 12.0 } else { 7.0 };
        parts.push(Box::new(dot(point, side)));
    }
    parts
}

/// A straight line from `a` to `b`, with a glow if `glow` is above zero.
fn line(a: Vec2, b: Vec2, thickness: f32, color: Color, glow: f32) -> impl Scene {
    let length = a.distance(b);
    let middle = (a + b) / 2.0;
    let angle = (b - a).to_angle();
    // Lines are laid out flat around their middle, then turned.
    let (left, top) = (middle.x - length / 2.0, middle.y - thickness / 2.0);
    let shadow = color.with_alpha(if glow > 0.0 { 0.55 } else { 0.0 });
    bsn! {
        Node {
            position_type: PositionType::Absolute,
            left: px(left),
            top: px(top),
            width: px(length + thickness),
            height: px(thickness),
        }
        BackgroundColor(color)
        BoxShadow::new(shadow, px(0), px(0), px(0), px(glow))
        UiTransform { rotation: { Rot2::radians(angle) } }
    }
}

/// A square marker of the score, like a lit tile.
fn dot(center: Vec2, side: f32) -> impl Scene {
    bsn! {
        Node {
            position_type: PositionType::Absolute,
            left: px(center.x - side / 2.0),
            top: px(center.y - side / 2.0),
            width: px(side),
            height: px(side),
        }
        BackgroundColor(theme::MINT)
        BoxShadow::new(theme::GLOW_MINT, px(0), px(0), px(0), px(12))
    }
}

/// A value on an axis: levels on the left, scores on the right.
fn axis_label(text: String, y: f32, left_side: bool) -> impl Scene {
    let color = if left_side {
        theme::VIOLET
    } else {
        theme::MINT.with_alpha(0.7)
    };
    let (left, right) = if left_side {
        (px(-28), Val::Auto)
    } else {
        (Val::Auto, px(-30))
    };
    bsn! {
        @theme::text(text, theme::FONT_XS, color)
        Node {
            position_type: PositionType::Absolute,
            left: {left},
            right: {right},
            top: px(y - 10.0),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::nback::ChannelSet;

    fn game(n: usize, f1_score_percent: usize) -> ScoreRecord {
        ScoreRecord {
            n,
            f1_score_percent,
            ..Default::default()
        }
    }

    #[test]
    fn summary_of_no_games() {
        assert_eq!(
            summarize(&[]),
            Summary {
                best_level: None,
                games: 0,
                recent_score: None,
                recent_cues: [None; 4],
            }
        );
    }

    #[test]
    fn summary_averages_recent_games_and_cues_that_were_trained() {
        let mut games: Vec<_> = (0..15).map(|i| game(2 + i % 3, 60)).collect();
        games[0].f1_score_percent = 90;
        games[0].channels = Some(ChannelSet::ALL);
        games[0].channel_f1 = [Some(90), Some(80), None, None];
        games[1].channel_f1 = [Some(70), None, None, None];
        let summary = summarize(&games);
        assert_eq!(summary.best_level, Some(4));
        assert_eq!(summary.games, 15);
        assert_eq!(summary.recent_score, Some(63));
        assert_eq!(summary.recent_cues, [Some(80), Some(80), None, None]);
    }

    #[test]
    fn plot_is_oldest_first_and_inside_the_area() {
        // Newest first: the player went from 2-back to 3-back.
        let games = [game(3, 100), game(2, 0)];
        let plot = plot(&games, Vec2::new(300.0, 200.0));
        assert_eq!(plot.levels, (1, 4));
        assert_eq!(plot.level[0].x, 0.0);
        assert_eq!(plot.level[1].x, 300.0);
        assert!(
            plot.level[1].y < plot.level[0].y,
            "a higher level is higher up"
        );
        assert_eq!(
            plot.score,
            vec![Vec2::new(0.0, 200.0), Vec2::new(300.0, 0.0)]
        );
    }

    #[test]
    fn a_single_game_is_centred() {
        let plot = plot(&[game(1, 50)], Vec2::new(300.0, 200.0));
        assert_eq!(plot.levels, (1, 3));
        assert_eq!(plot.score, vec![Vec2::new(150.0, 100.0)]);
    }

    #[test]
    fn the_chart_shows_the_most_recent_games() {
        let games: Vec<_> = (0..50).map(|i| game(1, i)).collect();
        let plot = plot(&games, Vec2::new(290.0, 100.0));
        assert_eq!(plot.score.len(), CHART_GAMES);
        // The newest game (score 0) is on the right.
        assert_eq!(plot.score.last(), Some(&Vec2::new(290.0, 100.0)));
    }
}
