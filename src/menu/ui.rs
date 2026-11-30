use bevy::{
    prelude::*,
    ui::Checked,
    ui_widgets::{Activate, ActivateOnPress, Checkbox},
};

use crate::{
    game::{score::ScoreHistory, settings::GameSettings},
    state::AppState,
    theme,
};

use super::{
    button::{MenuButtonAction, on_menu_button},
    checkbox::{
        CheckMark, CheckboxAction, checkbox_colors, on_checkbox_change, on_checked_insert,
        on_checked_remove,
    },
    text::NBackText,
};

const SCORES_PER_PAGE: usize = 5;

pub struct UiPlugin;

impl Plugin for UiPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(ScorePage(0))
            .add_systems(OnEnter(AppState::Menu), menu_ui)
            .add_systems(
                Update,
                rebuild_score_table
                    .run_if(in_state(AppState::Menu))
                    .run_if(resource_changed::<ScorePage>),
            );
    }
}

/// Current page index for the score history table.
#[derive(Resource)]
pub struct ScorePage(pub usize);

/// Marker for the score table container so we can rebuild it.
#[derive(Component, Clone, Default)]
struct ScoreTableContainer;

#[derive(Component, Clone, Default)]
enum PageAction {
    #[default]
    Prev,
    Next,
}

/// Marker for the page info text (e.g. "1 / 3").
#[derive(Component, Clone, Default)]
struct PageInfoText;

pub fn menu_ui(
    mut commands: Commands,
    settings: Res<GameSettings>,
    scores: Res<ScoreHistory>,
    mut page: ResMut<ScorePage>,
) {
    // Reset to first page when entering the menu (scores may have changed).
    page.0 = 0;

    commands.spawn_scene(bsn! {
        DespawnOnExit::<AppState>(AppState::Menu)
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
            Children [ @theme::text("Dual-N-Back", 72., theme::ACCENT) ]
            --
            // N selector section
            @card(n_selector_row(settings.n))
            --
            // Cue toggles section
            @card(cue_grid(&settings))
            --
            // Primary menu actions
            @wide_button("PLAY", MenuButtonAction::Play, 64., 32., theme::ACCENT, theme::BG)
            --
            @wide_button(
                "Quit",
                MenuButtonAction::Quit,
                48.,
                24.,
                theme::SURFACE_ALT,
                theme::TEXT_MUTED
            )
            --
            @score_section(&scores)
        ]
    });
}

// ── widgets ──────────────────────────────────────────────────────────

fn card(content: impl Scene) -> impl Scene {
    bsn! {
        Node {
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            width: px(360),
            padding: UiRect::all(theme::SP_LG),
            border_radius: BorderRadius::all(theme::RADIUS_LG),
        }
        BackgroundColor(theme::SURFACE)
        Children [ @content ]
    }
}

fn n_selector_row(n: usize) -> impl Scene {
    let n_back = format!("{n}-Back");
    bsn! {
        Node {
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            column_gap: theme::SP_LG,
        }
        Children [
            @round_button("-", MenuButtonAction::DecreaseN)
            --
            Node {
                min_width: px(120),
                justify_content: JustifyContent::Center,
            }
            Children [
                @theme::text(n_back, 48., theme::TEXT)
                NBackText
            ]
            --
            @round_button("+", MenuButtonAction::IncreaseN)
        ]
    }
}

fn round_button(label: &'static str, action: MenuButtonAction) -> impl Scene {
    let palette = theme::menu_palette(theme::SURFACE);
    bsn! {
        @theme::button()
        action
        palette
        on(on_menu_button)
        Node {
            width: px(52),
            height: px(52),
            border: UiRect::all(px(2)),
            border_radius: BorderRadius::all(theme::RADIUS_FULL),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
        }
        BackgroundColor(theme::SURFACE)
        BorderColor::all(theme::BORDER)
        Children [ @theme::text(label, 36., theme::TEXT) ]
    }
}

fn cue_grid(settings: &GameSettings) -> impl Scene {
    let (position, color, shape, sound) = (
        settings.position,
        settings.color,
        settings.shape,
        settings.sound,
    );
    bsn! {
        Node {
            display: Display::Grid,
            grid_template_columns: { vec![GridTrack::min_content(), GridTrack::fr(1.0)] },
            row_gap: theme::SP_MD,
            column_gap: theme::SP_LG,
        }
        Children [
            @checkbox(position, CheckboxAction::Position)
            --
            @cue_label("Position")
            --
            @checkbox(color, CheckboxAction::Color)
            --
            @cue_label("Color")
            --
            @checkbox(shape, CheckboxAction::Shape)
            --
            @cue_label("Shape")
            --
            @checkbox(sound, CheckboxAction::Sound)
            --
            @cue_label("Sound")
        ]
    }
}

fn checkbox(checked: bool, action: CheckboxAction) -> impl Scene {
    let (bg, mark_color) = checkbox_colors(checked);
    let checked = checked.then_some(bsn! { Checked });

    bsn! {
        Checkbox
        ActivateOnPress
        @{checked}
        action
        on(on_checkbox_change)
        on(on_checked_insert)
        on(on_checked_remove)
        Node {
            width: px(36),
            height: px(36),
            border: UiRect::all(px(2)),
            border_radius: BorderRadius::all(theme::RADIUS_SM),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
        }
        BorderColor::all(theme::BORDER)
        BackgroundColor(bg)
        Children [
            Node {
                width: px(16),
                height: px(16),
                border_radius: BorderRadius::all(theme::RADIUS_SM),
            }
            BackgroundColor(mark_color)
            CheckMark
        ]
    }
}

fn cue_label(label: &'static str) -> impl Scene {
    bsn! {
        @theme::text(label, 28., theme::TEXT)
        Node { align_self: AlignSelf::Center }
    }
}

/// Full-width primary menu action (Play / Quit).
fn wide_button(
    label: &'static str,
    action: MenuButtonAction,
    height: f32,
    font_size: f32,
    bg: Color,
    text: Color,
) -> impl Scene {
    let palette = theme::menu_palette(bg);
    bsn! {
        @theme::button()
        action
        palette
        on(on_menu_button)
        Node {
            width: px(360),
            height: px(height),
            border_radius: BorderRadius::all(theme::RADIUS_MD),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
        }
        BackgroundColor(bg)
        Children [ @theme::text(label, font_size, text) ]
    }
}

// ── score history ────────────────────────────────────────────────────

fn score_section(scores: &ScoreHistory) -> impl Scene {
    let total_pages = total_pages(scores.0.len());
    let rows = score_rows(scores, 0);
    let pagination = (total_pages > 1).then(|| bsn_list! { @pagination(total_pages) });

    bsn! {
        Node {
            flex_direction: FlexDirection::Column,
            width: px(360),
            row_gap: theme::SP_SM,
        }
        Children [
            // Table
            ScoreTableContainer
            Node {
                flex_direction: FlexDirection::Column,
                padding: UiRect::all(theme::SP_SM),
                border_radius: BorderRadius::all(theme::RADIUS_LG),
            }
            BackgroundColor(theme::SURFACE)
            Children [ {rows} ]
            --
            // Pagination controls
            {pagination}
        ]
    }
}

fn pagination(total_pages: usize) -> impl Scene {
    let info = format!("1 / {total_pages}");
    bsn! {
        Node {
            flex_direction: FlexDirection::Row,
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            column_gap: theme::SP_MD,
        }
        Children [
            @page_button("‹", PageAction::Prev)
            --
            @theme::text(info, 20., theme::TEXT_MUTED)
            PageInfoText
            --
            @page_button("›", PageAction::Next)
        ]
    }
}

fn page_button(label: &'static str, action: PageAction) -> impl Scene {
    bsn! {
        @theme::button()
        action
        on(on_page_button)
        Node {
            width: px(40),
            height: px(36),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            border_radius: BorderRadius::all(theme::RADIUS_SM),
        }
        BackgroundColor(theme::SURFACE)
        Children [ @theme::text(label, 28., theme::TEXT) ]
    }
}

/// Header row followed by the score rows for `page`.
fn score_rows(scores: &ScoreHistory, page: usize) -> impl SceneList {
    let header = ["N", "Time", "Score", "Date"].map(String::from);
    let mut rows = vec![table_row(header, Color::NONE, 22., theme::TEXT_MUTED)];

    let start = page * SCORES_PER_PAGE;
    let page_scores = scores.0.iter().skip(start).take(SCORES_PER_PAGE);

    for (i, score) in page_scores.enumerate() {
        let bg = if i % 2 == 0 {
            Color::NONE
        } else {
            theme::SURFACE_ALT
        };
        let date_short = score
            .played_at
            .get(..10)
            .unwrap_or(&score.played_at)
            .to_string();
        let cells = [
            format!("{}", score.n),
            format!("{:.0}s", score.total_rounds as f32 * score.round_duration),
            format!("{}%", score.f1_score_percent),
            date_short,
        ];
        rows.push(table_row(cells, bg, 20., theme::TEXT));
    }

    rows
}

fn table_row(cells: [String; 4], bg: Color, font_size: f32, color: Color) -> impl Scene {
    let cells: Vec<_> = cells
        .into_iter()
        .map(|cell| {
            bsn! {
                @theme::text(cell, font_size, color)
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
            border_radius: BorderRadius::all(theme::RADIUS_SM),
        }
        BackgroundColor(bg)
        Children [ {cells} ]
    }
}

fn total_pages(count: usize) -> usize {
    if count == 0 {
        1
    } else {
        count.div_ceil(SCORES_PER_PAGE)
    }
}

/// Move to the previous/next score page.
fn on_page_button(
    activate: On<Activate>,
    actions: Query<&PageAction>,
    scores: Res<ScoreHistory>,
    mut page: ResMut<ScorePage>,
) {
    let Ok(action) = actions.get(activate.entity) else {
        return;
    };
    let max_page = total_pages(scores.0.len()).saturating_sub(1);
    match action {
        PageAction::Prev => page.0 = page.0.saturating_sub(1),
        PageAction::Next => page.0 = (page.0 + 1).min(max_page),
    }
}

/// Rebuild the score table rows when the page changes.
fn rebuild_score_table(
    mut commands: Commands,
    page: Res<ScorePage>,
    scores: Res<ScoreHistory>,
    table_query: Query<(Entity, &Children), With<ScoreTableContainer>>,
    mut page_text: Query<&mut Text, With<PageInfoText>>,
) {
    let Ok((table_entity, children)) = table_query.single() else {
        return;
    };

    // Despawn old rows
    for child in children.iter() {
        commands.entity(child).despawn();
    }

    // Rebuild
    commands
        .entity(table_entity)
        .queue_spawn_related_scenes::<Children>(score_rows(&scores, page.0));

    // Update page info text
    let pages = total_pages(scores.0.len());
    if let Ok(mut text) = page_text.single_mut() {
        text.0 = format!("{} / {}", page.0 + 1, pages);
    }
}
