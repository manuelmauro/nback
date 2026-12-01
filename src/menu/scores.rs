//! Paginated table of past games.

use bevy::{prelude::*, ui_widgets::Activate};

use crate::{
    history::{ScoreHistory, ScoreRecord},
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
            width: px(theme::MENU_WIDTH),
            row_gap: theme::SP_SM,
        }
        Children [
            ScoreTable
            Node {
                flex_direction: FlexDirection::Column,
                padding: UiRect::all(theme::SP_SM),
            }
            BackgroundColor(theme::SURFACE)
            Children [ {rows} ]
            --
            {pagination}
        ]
    }
}

fn pagination(pages: usize) -> impl Scene {
    let info = page_label(0, pages);
    bsn! {
        Node {
            flex_direction: FlexDirection::Row,
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            column_gap: theme::SP_MD,
        }
        Children [
            @PageButton { @label: "‹", action: PageAction::Prev }
            --
            @theme::text(info, theme::FONT_SM, theme::TEXT_MUTED)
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
            @theme::styled_button(theme::menu_palette(theme::SURFACE))
            on(on_page_button)
            Node {
                width: px(40),
                height: px(36),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
            }
            Children [ @theme::text(label, theme::FONT_LG, theme::TEXT) ]
        }
    }
}

/// Header row followed by the rows of `page`.
fn score_rows(scores: &ScoreHistory, page: usize) -> Vec<impl Scene> {
    let header = ["N", "Time", "Score", "Date"].map(String::from);
    let mut rows = vec![table_row(header, Color::NONE, theme::TEXT_MUTED)];
    let records = scores
        .0
        .iter()
        .skip(page * SCORES_PER_PAGE)
        .take(SCORES_PER_PAGE);
    for (i, record) in records.enumerate() {
        let bg = if i % 2 == 0 {
            Color::NONE
        } else {
            theme::SURFACE_ALT
        };
        rows.push(table_row(score_cells(record), bg, theme::TEXT));
    }
    rows
}

/// Level, total play time, F1 score and date of a game.
fn score_cells(record: &ScoreRecord) -> [String; 4] {
    let seconds = record.total_rounds as f32 * record.round_duration;
    let date = record.played_at.get(..10).unwrap_or(&record.played_at);
    [
        record.n.to_string(),
        format!("{seconds:.0}s"),
        format!("{}%", record.f1_score_percent),
        date.to_string(),
    ]
}

fn table_row(cells: [String; 4], bg: Color, color: Color) -> impl Scene {
    let cells: Vec<_> = cells
        .into_iter()
        .map(|cell| {
            bsn! {
                @theme::text(cell, theme::FONT_SM, color)
                Node {
                    flex_basis: percent(25),
                    padding: UiRect::all(theme::SP_SM),
                    justify_content: JustifyContent::Center,
                }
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
    fn cells_show_level_time_score_and_date() {
        let record = ScoreRecord {
            n: 3,
            total_rounds: 29,
            round_duration: 3.0,
            f1_score_percent: 85,
            played_at: "2026-12-01 10:20:30".into(),
            ..Default::default()
        };
        assert_eq!(score_cells(&record), ["3", "87s", "85%", "2026-12-01"]);
    }

    #[test]
    fn short_or_missing_dates_do_not_panic() {
        let mut record = ScoreRecord::default();
        assert_eq!(score_cells(&record)[3], "");
        record.played_at = "2026".into();
        assert_eq!(score_cells(&record)[3], "2026");
        record.played_at = "2026-12-01ü".into();
        assert_eq!(score_cells(&record)[3], "2026-12-01");
    }
}
