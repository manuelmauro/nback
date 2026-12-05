//! Paginated table of past games.

use bevy::{
    prelude::*,
    ui_widgets::{Activate, ActivateOnPress, Button},
};

use crate::{
    history::{ScoreHistory, ScoreRecord},
    nback::{Channel, ChannelSet},
    state::AppState,
    theme,
};

const SCORES_PER_PAGE: usize = 5;

/// The table body; holds the page it shows.
#[derive(Component, Clone, Default)]
struct ScoreTable {
    page: usize,
}

/// The "page / pages" label.
#[derive(Component, Clone, Default)]
struct PageInfoText;

#[derive(Clone, Default)]
enum PageAction {
    #[default]
    Prev,
    Next,
}

pub fn score_section(scores: &ScoreHistory) -> impl Scene {
    let pages = total_pages(scores.0.len());
    let rows = score_rows(scores, 0);
    let pagination = (pages > 1).then(|| bsn_list! { @pagination(pages) });

    bsn! {
        Node {
            flex_direction: FlexDirection::Column,
            row_gap: theme::SP_SM,
        }
        Children [
            Node {
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::Center,
                min_height: px(32),
            }
            Children [
                @theme::caption("HISTORY")
                --
                Node { align_items: AlignItems::Center, column_gap: px(12) }
                Children [
                    @progress_button()
                    --
                    {pagination}
                ]
            ]
            --
            // Tapping the table opens the progress chart too.
            ScoreTable
            @theme::interactive()
            Button
            ActivateOnPress
            on(open_progress)
            Node { flex_direction: FlexDirection::Column }
            Children [ {rows} ]
        ]
    }
}

/// Opens the chart of past games.
fn progress_button() -> impl Scene {
    bsn! {
        @theme::button(theme::KEY)
        on(open_progress)
        Node {
            height: px(32),
            padding: UiRect::horizontal(px(10)),
            border: UiRect::new(px(3), px(1), px(1), px(1)),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
        }
        Children [ @theme::display("PROGRESS", theme::FONT_XS, theme::VIOLET) ]
    }
}

fn open_progress(_: On<Activate>, mut next: ResMut<NextState<AppState>>) {
    next.set(AppState::Progress);
}

fn pagination(pages: usize) -> impl Scene {
    let info = page_label(0, pages);
    bsn! {
        Node {
            flex_direction: FlexDirection::Row,
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            column_gap: theme::SP_SM,
        }
        Children [
            @PageButton { @label: "‹", action: PageAction::Prev }
            --
            @theme::text(info, theme::FONT_SM, theme::TEXT_MUTED)
            Node { min_width: px(56), justify_content: JustifyContent::Center }
            PageInfoText
            --
            @PageButton { @label: "›", action: PageAction::Next }
        ]
    }
}

/// Previous/next button of the pagination.
#[derive(SceneComponent, Clone, Default)]
#[scene(PageButtonProps)]
struct PageButton {
    action: PageAction,
}

#[derive(Default)]
struct PageButtonProps {
    label: String,
}

impl PageButton {
    fn scene(props: PageButtonProps) -> impl Scene {
        let label = props.label;
        bsn! {
            @theme::button(theme::KEY)
            on(on_page_button)
            Node {
                width: px(36),
                height: px(32),
                border: UiRect::new(px(3), px(1), px(1), px(1)),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
            }
            Children [ @theme::display(label, theme::FONT_MD, theme::VIOLET) ]
        }
    }
}

/// What one cell of the table shows.
enum Cell {
    Text(String, Color),
    /// The cues trained, lit in a tiny grid; `None` when the game predates
    /// this record.
    Cues(Option<ChannelSet>),
}

/// Widths of the columns, in percent: level, cues, score, level change,
/// date.
const COLUMNS: [f32; 5] = [12.0, 26.0, 20.0, 18.0, 24.0];

/// Header row followed by the rows of `page`.
fn score_rows(scores: &ScoreHistory, page: usize) -> Vec<impl Scene> {
    let header = ["N", "CUES", "SCORE", "LEVEL", "DATE"]
        .map(|title| Cell::Text(title.to_string(), theme::TEXT_FAINT));
    let mut rows = vec![table_row(header, Color::NONE)];
    let records = scores
        .0
        .iter()
        .skip(page * SCORES_PER_PAGE)
        .take(SCORES_PER_PAGE);
    for (i, record) in records.enumerate() {
        let bg = if i % 2 == 0 {
            theme::EDGE_FAINT.with_alpha(0.08)
        } else {
            Color::NONE
        };
        rows.push(table_row(score_cells(record), bg));
    }
    if scores.0.is_empty() {
        let faint = |text: &str| Cell::Text(text.to_string(), theme::TEXT_FAINT);
        let empty = [
            faint("—"),
            faint("—"),
            faint("—"),
            faint("—"),
            faint("no games"),
        ];
        rows.push(table_row(empty, Color::NONE));
    }
    rows
}

/// Level, cues, F1 score, level change and date of a game.
fn score_cells(record: &ScoreRecord) -> [Cell; 5] {
    let (change, change_color) = level_change_label(record.level_change());
    [
        Cell::Text(record.n.to_string(), theme::TEXT),
        Cell::Cues(record.channels),
        Cell::Text(format!("{}%", record.f1_score_percent), theme::TEXT),
        Cell::Text(change.to_string(), change_color),
        Cell::Text(short_date(&record.played_at), theme::TEXT_MUTED),
    ]
}

/// `+1` up a level, `=` the same, `-1` down.
fn level_change_label(change: i32) -> (&'static str, Color) {
    match change.signum() {
        1 => ("+1", theme::MINT),
        -1 => ("-1", theme::MAGENTA),
        _ => ("=", theme::TEXT_MUTED),
    }
}

/// `2026-12-04 10:20:30` → `Dec 4`; anything unexpected is shown as is.
fn short_date(played_at: &str) -> String {
    const MONTHS: [&str; 12] = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    let month = played_at.get(5..7).and_then(|m| m.parse::<usize>().ok());
    let day = played_at.get(8..10).and_then(|d| d.parse::<usize>().ok());
    match (month, day) {
        (Some(month @ 1..=12), Some(day)) => format!("{} {day}", MONTHS[month - 1]),
        _ => played_at.get(..10).unwrap_or(played_at).to_string(),
    }
}

fn table_row(cells: [Cell; 5], bg: Color) -> impl Scene {
    let cells: Vec<_> = cells
        .into_iter()
        .zip(COLUMNS)
        .map(|(cell, width)| {
            let content: Box<dyn SceneList> = match cell {
                Cell::Text(text, color) => {
                    Box::new(bsn_list! { @theme::text(text, theme::FONT_SM, color) })
                }
                Cell::Cues(channels) => Box::new(cue_grid(channels)),
            };
            bsn! {
                Node {
                    flex_basis: percent(width),
                    padding: UiRect::axes(px(4), px(5)),
                    justify_content: JustifyContent::Center,
                }
                Children [ {content} ]
            }
        })
        .collect();

    bsn! {
        Node {
            flex_direction: FlexDirection::Row,
            align_items: AlignItems::Center,
        }
        BackgroundColor(bg)
        Children [ {cells} ]
    }
}

/// The cues trained, as a tiny 2×2 grid laid out like the menu's cue
/// toggles (position, colour / shape, sound), lit for those that were on.
fn cue_grid(channels: Option<ChannelSet>) -> impl SceneList {
    let Some(channels) = channels else {
        return vec![
            Box::new(bsn! { @theme::text("—", theme::FONT_SM, theme::TEXT_FAINT) })
                as Box<dyn Scene>,
        ];
    };
    let squares: Vec<_> = Channel::ALL
        .into_iter()
        .map(|channel| {
            let (fill, glow) = if channels.contains(channel) {
                (theme::MINT, theme::GLOW_MINT)
            } else {
                (theme::EDGE_FAINT, Color::NONE)
            };
            bsn! {
                Node { width: px(8), height: px(8) }
                BackgroundColor(fill)
                BoxShadow::new(glow, px(0), px(0), px(0), px(6))
            }
        })
        .collect();
    vec![Box::new(bsn! {
        Node {
            display: Display::Grid,
            grid_template_columns: { vec![RepeatedGridTrack::px(2, 8.0)] },
            row_gap: px(3),
            column_gap: px(3),
        }
        Children [ {squares} ]
    }) as Box<dyn Scene>]
}

fn total_pages(count: usize) -> usize {
    count.div_ceil(SCORES_PER_PAGE).max(1)
}

fn page_label(page: usize, pages: usize) -> String {
    format!("{} / {pages}", page + 1)
}

/// Moves to the previous/next page and rebuilds the table rows.
fn on_page_button(
    activate: On<Activate>,
    buttons: Query<&PageButton>,
    scores: Res<ScoreHistory>,
    mut table: Single<(Entity, &mut ScoreTable, &Children)>,
    mut info: Single<&mut Text, With<PageInfoText>>,
    mut commands: Commands,
) {
    let Ok(button) = buttons.get(activate.entity) else {
        return;
    };
    let (table_entity, ref mut table, children) = *table;
    let pages = total_pages(scores.0.len());
    let page = match button.action {
        PageAction::Prev => table.page.saturating_sub(1),
        PageAction::Next => (table.page + 1).min(pages - 1),
    };
    if page == table.page {
        return;
    }
    table.page = page;
    info.0 = page_label(page, pages);
    for child in children.iter() {
        commands.entity(child).despawn();
    }
    commands
        .entity(table_entity)
        .queue_spawn_related_scenes::<Children>(score_rows(&scores, page));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn page_count() {
        assert_eq!(total_pages(0), 1);
        assert_eq!(total_pages(1), 1);
        assert_eq!(total_pages(5), 1);
        assert_eq!(total_pages(6), 2);
        assert_eq!(total_pages(50), 10);
    }

    #[test]
    fn dates_are_short() {
        assert_eq!(short_date("2026-12-04 10:20:30"), "Dec 4");
        assert_eq!(short_date("2026-01-31 00:00:00"), "Jan 31");
    }

    #[test]
    fn short_or_missing_dates_do_not_panic() {
        assert_eq!(short_date(""), "");
        assert_eq!(short_date("2026"), "2026");
        assert_eq!(short_date("2026-13-01"), "2026-13-01");
        assert_eq!(short_date("2026-12-0ü"), "2026-12-0ü");
    }

    #[test]
    fn level_changes_follow_the_promotion_rules() {
        let record = |n, f1_score_percent| ScoreRecord {
            n,
            f1_score_percent,
            ..Default::default()
        };
        assert_eq!(level_change_label(record(3, 85).level_change()).0, "+1");
        assert_eq!(level_change_label(record(3, 65).level_change()).0, "=");
        assert_eq!(level_change_label(record(3, 40).level_change()).0, "-1");
        // Already at the lowest level: no way down.
        assert_eq!(level_change_label(record(1, 10).level_change()).0, "=");
    }
}
