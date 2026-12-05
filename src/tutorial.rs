//! "How to play": five illustrated steps, each with a demonstration that
//! runs on the real board behind the panel.
//!
//! A step pairs a short text with a visual in the panel (a strip of the last
//! rounds drawn as mini grids, the answer keys lighting up on a match, the
//! scoring cases, the level rules) and a scripted cue sequence that the
//! board's tile plays in a loop.

use bevy::{
    input_focus::{AutoFocus, tab_navigation::TabGroup},
    prelude::*,
    ui_widgets::Activate,
};

use crate::{
    game::session::CueShown,
    nback::{Channel, ChannelSet, Cue, Letter, Position, Shape, stimulus::Hue},
    safe_area::SafeAreaRoot,
    settings::GameSettings,
    space::{BoardSlot, Tile},
    state::AppState,
    theme,
};

/// Seconds each demonstration cue stays on the board.
const STEP_SECONDS: f32 = 1.6;

pub struct TutorialPlugin;

impl Plugin for TutorialPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Page>()
            .add_systems(
                OnEnter(AppState::Tutorial),
                (reset, spawn_page, mark_seen).chain(),
            )
            .add_systems(
                Update,
                (
                    rebuild_on_page_change.run_if(resource_changed::<Page>),
                    play_demo,
                    draw_strip,
                    leave_on_escape,
                )
                    .chain()
                    .run_if(in_state(AppState::Tutorial)),
            );
    }
}

/// The step on screen, and the demonstration's progress.
#[derive(Resource, Default)]
struct Page {
    index: usize,
    /// How many cues of the demonstration have been shown.
    shown: usize,
    timer: Timer,
}

// Keyboard shortcuts mean nothing on a phone, so Android's text leaves them
// out.
const SPOT_THE_REPEAT: &str = if cfg!(target_os = "android") {
    "At level N, press POSITION when the tile lands where it was N rounds \
     ago. Here N is 2: compare with the grid two back."
} else {
    "At level N, press POSITION (A) when the tile lands where it was N \
     rounds ago. Here N is 2: compare with the grid two back."
};
const FOUR_KINDS_OF_CUE: &str = if cfg!(target_os = "android") {
    "The colour, the shape and a spoken letter can repeat too, each with \
     its own button. Here N is 1: compare with the round just before."
} else {
    "The colour (S), the shape (D) and a spoken letter (F) can repeat too, \
     each on its own key. Here N is 1: compare with the round just before."
};

/// What a step teaches, and how it shows it.
struct Step {
    title: &'static str,
    body: &'static str,
    visual: Visual,
    demo: Demo,
}

/// The visual in the panel under a step's text.
#[derive(Clone, Copy, PartialEq)]
enum Visual {
    /// The last rounds as mini grids.
    Strip,
    /// The strip, and the answer keys lighting up on a match.
    StripAndKeys,
    /// What counts for and against the score.
    Scoring,
    /// How the level changes between games.
    Levels,
}

/// A cue sequence for the board, played in a loop.
struct Demo {
    /// Rounds back a cue is compared with; 0 shows cues without matching.
    n: usize,
    channels: ChannelSet,
    cues: &'static [(Position, Hue, Shape)],
}

impl Demo {
    fn cue(&self, index: usize) -> Cue {
        let (position, hue, shape) = self.cues[index % self.cues.len()];
        Cue {
            position,
            hue,
            shape,
            letter: Letter::C,
        }
    }

    /// The channels on which cue `index` repeats the cue `n` rounds back.
    fn matches(&self, index: usize) -> ChannelSet {
        let mut matches = ChannelSet::EMPTY;
        if self.n == 0 || index < self.n {
            return matches;
        }
        let (now, back) = (self.cue(index), self.cue(index - self.n));
        for channel in self.channels.iter() {
            if now.value(channel) == back.value(channel) {
                matches.insert(channel);
            }
        }
        matches
    }
}

/// The visual channels to demonstrate; the letters stay silent.
const fn channels(position: bool, color: bool, shape: bool) -> ChannelSet {
    ChannelSet::from_flags([position, color, shape, false])
}

use Hue as H;
use Position as P;
use Shape as S;

/// Positions only, hopping around.
const WANDER: &[(Position, Hue, Shape)] = &[
    (P::TopLeft, H::Blue, S::Square),
    (P::Center, H::Blue, S::Square),
    (P::BottomRight, H::Blue, S::Square),
    (P::TopRight, H::Blue, S::Square),
    (P::BottomLeft, H::Blue, S::Square),
    (P::CenterLeft, H::Blue, S::Square),
    (P::TopCenter, H::Blue, S::Square),
    (P::CenterRight, H::Blue, S::Square),
];

/// Positions with a 2-back repeat every few rounds.
const TWO_BACK: &[(Position, Hue, Shape)] = &[
    (P::TopLeft, H::Blue, S::Square),
    (P::Center, H::Blue, S::Square),
    (P::TopLeft, H::Blue, S::Square),
    (P::BottomRight, H::Blue, S::Square),
    (P::TopLeft, H::Blue, S::Square),
    (P::CenterRight, H::Blue, S::Square),
    (P::BottomLeft, H::Blue, S::Square),
    (P::CenterRight, H::Blue, S::Square),
    (P::TopCenter, H::Blue, S::Square),
    (P::BottomLeft, H::Blue, S::Square),
];

/// Position, colour and shape, each repeating on its own (1-back).
const MIXED: &[(Position, Hue, Shape)] = &[
    (P::TopLeft, H::Red, S::Circle),
    (P::TopLeft, H::Blue, S::Triangle),
    (P::Center, H::Blue, S::Hexagon),
    (P::BottomRight, H::Yellow, S::Hexagon),
    (P::BottomRight, H::Yellow, S::Square),
    (P::TopCenter, H::Emerald, S::Square),
    (P::CenterLeft, H::Red, S::Pentagon),
    (P::CenterLeft, H::Orange, S::Pentagon),
];

const STEPS: [Step; 5] = [
    Step {
        title: "WATCH THE BOARD",
        body: "Every round, a tile lights up one of the nine squares. \
               Keep the last few in mind as they go by.",
        visual: Visual::Strip,
        demo: Demo {
            n: 0,
            channels: channels(true, false, false),
            cues: WANDER,
        },
    },
    Step {
        title: "SPOT THE REPEAT",
        body: SPOT_THE_REPEAT,
        visual: Visual::StripAndKeys,
        demo: Demo {
            n: 2,
            channels: channels(true, false, false),
            cues: TWO_BACK,
        },
    },
    Step {
        title: "FOUR KINDS OF CUE",
        body: FOUR_KINDS_OF_CUE,
        visual: Visual::StripAndKeys,
        demo: Demo {
            n: 1,
            channels: channels(true, true, true),
            cues: MIXED,
        },
    },
    Step {
        title: "ONLY PRESS ON A MATCH",
        body: "Your score is how well your presses line up with the real \
               repeats. A missed match and a press without one both count \
               against you.",
        visual: Visual::Scoring,
        demo: Demo {
            n: 2,
            channels: channels(true, false, false),
            cues: TWO_BACK,
        },
    },
    Step {
        title: "CLIMB THE LEVELS",
        body: "A game is 20 rounds plus N squared, three seconds each. \
               Your score decides the next game's level. Pick the cues to train in the \
               menu, then press PLAY.",
        visual: Visual::Levels,
        demo: Demo {
            n: 0,
            channels: channels(true, true, true),
            cues: MIXED,
        },
    },
];

/// The page's root node; rebuilt when the step changes.
#[derive(Component, Clone, Default)]
struct PageRoot;

/// A mini grid of the strip, `age` rounds old (0 is the current round).
#[derive(Component, Clone, Default)]
struct MiniGrid {
    age: usize,
}

/// One square of a [`MiniGrid`].
#[derive(Component, Clone, Default)]
struct MiniCell {
    age: usize,
    position: usize,
}

/// An answer key that lights up when its channel matches.
#[derive(Component, Clone, Default)]
struct KeyLight {
    channel: Channel,
}

#[derive(Clone, Copy, Default, PartialEq)]
enum Nav {
    #[default]
    Back,
    Next,
    Menu,
    Play,
}

#[derive(Component, Clone, Default)]
struct NavButton(Nav);

fn reset(mut page: ResMut<Page>) {
    *page = Page {
        timer: Timer::from_seconds(STEP_SECONDS, TimerMode::Repeating),
        ..default()
    };
}

/// Remembers that the player has seen "How to play", however they got here,
/// so that PLAY no longer shows it first.
fn mark_seen(mut settings: ResMut<GameSettings>) {
    if !settings.seen_tutorial {
        settings.seen_tutorial = true;
    }
}

fn rebuild_on_page_change(
    mut commands: Commands,
    page: Res<Page>,
    roots: Query<Entity, With<PageRoot>>,
) {
    if page.is_added() {
        return;
    }
    for root in &roots {
        commands.entity(root).despawn();
    }
    commands.run_system_cached(spawn_page);
}

fn spawn_page(mut commands: Commands, page: Res<Page>) {
    let index = page.index;
    let step = &STEPS[index];
    let last = index + 1 == STEPS.len();
    let counter = format!("STEP {} / {}", index + 1, STEPS.len());

    let (back_label, back) = if index == 0 {
        ("MENU", Nav::Menu)
    } else {
        ("BACK", Nav::Back)
    };
    let (next_label, next, next_skin) = if last {
        ("PLAY", Nav::Play, theme::ROW_ACCENT)
    } else {
        ("NEXT", Nav::Next, theme::ROW_ACCENT)
    };
    let dots: Vec<_> = (0..STEPS.len())
        .map(|i| {
            let (color, width) = if i == index {
                (theme::MINT, 22.0)
            } else {
                (theme::EDGE, 8.0)
            };
            bsn! {
                Node { width: px(width), height: px(8) }
                BackgroundColor(color)
            }
        })
        .collect();
    let visual = visual(step.visual, &step.demo);
    let (title, body) = (step.title, step.body);

    commands.spawn_scene(bsn! {
        PageRoot
        DespawnOnExit::<AppState>(AppState::Tutorial)
        SafeAreaRoot
        TabGroup
        Node {
            width: percent(100),
            height: percent(100),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            padding: UiRect::new(theme::SP_MD, theme::SP_MD, px(48), theme::SP_LG),
        }
        Children [
            Node {
                width: px(theme::PANEL_WIDTH),
                max_width: percent(100),
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::Center,
            }
            Children [
                @theme::caption("HOW TO PLAY")
                --
                @theme::caption(counter)
            ]
            --
            // The board plays the demonstration here.
            BoardSlot
            Node { flex_grow: 1. }
            --
            @theme::panel()
            Node { width: px(theme::PANEL_WIDTH), max_width: percent(100) }
            Children [
                @theme::display(title, theme::FONT_XL, theme::VIOLET)
                --
                @theme::text(body, theme::FONT_MD, theme::TEXT_MUTED)
                --
                @theme::rule()
                --
                {visual}
                --
                Node {
                    justify_content: JustifyContent::Center,
                    column_gap: px(6),
                    margin: UiRect::top(theme::SP_SM),
                }
                Children [ {dots} ]
                --
                Node { column_gap: px(12) }
                Children [
                    @nav_button(back_label, back, theme::ROW, 1.)
                    --
                    @nav_button(next_label, next, next_skin, 2.)
                    AutoFocus
                ]
            ]
        ]
    });
}

fn nav_button(label: &'static str, nav: Nav, skin: theme::Skin, grow: f32) -> impl Scene {
    let text = skin.idle.text;
    bsn! {
        @theme::button(skin)
        NavButton(nav)
        on(navigate)
        Node {
            width: px(0),
            flex_grow: grow,
            height: px(60),
            border: UiRect::new(px(3), px(1), px(1), px(1)),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
        }
        Children [ @theme::display(label, theme::FONT_LG, text) ]
    }
}

fn navigate(
    activate: On<Activate>,
    buttons: Query<&NavButton>,
    mut page: ResMut<Page>,
    mut next: ResMut<NextState<AppState>>,
) {
    let Ok(NavButton(nav)) = buttons.get(activate.entity) else {
        return;
    };
    match nav {
        Nav::Back => {
            let index = page.index.saturating_sub(1);
            turn(&mut page, index);
        }
        Nav::Next => {
            let index = (page.index + 1).min(STEPS.len() - 1);
            turn(&mut page, index);
        }
        Nav::Menu => next.set(AppState::Menu),
        Nav::Play => next.set(AppState::Game),
    }
}

fn turn(page: &mut Page, index: usize) {
    page.index = index;
    page.shown = 0;
    page.timer.reset();
}

fn leave_on_escape(keyboard: Res<ButtonInput<KeyCode>>, mut next: ResMut<NextState<AppState>>) {
    if keyboard.just_pressed(KeyCode::Escape) {
        next.set(AppState::Menu);
    }
}

/// The panel's visual for a step.
fn visual(visual: Visual, demo: &Demo) -> Box<dyn SceneList> {
    match visual {
        Visual::Strip => Box::new(bsn_list! { @strip(3) }),
        Visual::StripAndKeys => {
            let (strip_len, demonstrated) = (demo.n + 1, demo.channels);
            Box::new(bsn_list! {
                Node {
                    flex_direction: FlexDirection::Column,
                    row_gap: px(14),
                }
                Children [
                    @strip(strip_len)
                    --
                    @keys(demonstrated)
                ]
            })
        }
        Visual::Scoring => Box::new(bsn_list! { @scoring() }),
        Visual::Levels => Box::new(bsn_list! { @levels() }),
    }
}

/// Side of a square of a mini grid.
const CELL: f32 = 22.0;
/// Width of a mini grid: three squares, two gaps, the padding and the border.
const GRID: f32 = 3.0 * CELL + 2.0 * 3.0 + 2.0 * 6.0 + 2.0;
/// Space between two slots of the strip.
const SLOT_GAP: f32 = 20.0;
/// How far a grid moves to go from one slot to the next.
const SLOT: f32 = GRID + SLOT_GAP;
/// Room left around the grids by the strip's clipping.
const CLIP_SLACK: f32 = 2.0;
/// Seconds the strip takes to slide one slot to the left on a new cue.
const SLIDE_SECONDS: f32 = 0.35;

/// The row of mini grids that slides left under the fixed slot captions.
#[derive(Component, Clone, Default)]
struct StripReel {
    /// The number of slots on screen.
    count: usize,
}

/// The current round and the `count - 1` before it, oldest on the left.
///
/// The captions stay put; under them, a clipped reel holds one extra grid on
/// the left, the round that just left the strip, so that every new cue can
/// slide the whole reel one slot over (see [`draw_strip`]).
fn strip(count: usize) -> impl Scene {
    let captions: Vec<_> = (0..count)
        .rev()
        .map(|age| {
            let label = match age {
                0 => "NOW".to_string(),
                1 => "1 BACK".to_string(),
                n => format!("{n} BACK"),
            };
            bsn! {
                Node { width: px(GRID), justify_content: JustifyContent::Center }
                Children [ @theme::caption(label) ]
            }
        })
        .collect();
    let grids: Vec<_> = (0..=count).rev().map(mini_grid).collect();
    // A little wider than the grids, so that rounding to whole pixels never
    // shaves the border off the oldest one.
    let width = count as f32 * SLOT - SLOT_GAP + 2.0 * CLIP_SLACK;
    bsn! {
        Node {
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            row_gap: px(6),
        }
        Children [
            Node { column_gap: px(SLOT_GAP) }
            Children [ {captions} ]
            --
            Node { width: px(width), overflow: Overflow::clip() }
            Children [
                StripReel { count: {count} }
                Node {
                    flex_shrink: 0.,
                    margin: UiRect::left(px(CLIP_SLACK)),
                    column_gap: px(SLOT_GAP),
                }
                Children [ {grids} ]
            ]
        ]
    }
}

/// The mini grid showing the round `age` rounds old.
fn mini_grid(age: usize) -> impl Scene {
    let cells: Vec<_> = (0..9usize)
        .map(|position| {
            bsn! {
                MiniCell { age: {age}, position: {position} }
                Node { width: px(CELL), height: px(CELL) }
                BackgroundColor(theme::EDGE_FAINT)
            }
        })
        .collect();
    bsn! {
        MiniGrid { age: {age} }
        Node {
            flex_shrink: 0.,
            display: Display::Grid,
            grid_template_columns: { vec![RepeatedGridTrack::px(3, CELL)] },
            row_gap: px(3),
            column_gap: px(3),
            padding: UiRect::all(px(6)),
            border: UiRect::all(px(1)),
        }
        BorderColor::all(theme::EDGE)
        Children [ {cells} ]
    }
}

/// The answer keys of the demonstrated channels (no key letters on
/// Android); the letter's key stays dark, as the demonstration is silent.
fn keys(demonstrated: ChannelSet) -> impl Scene {
    let keys: Vec<_> = Channel::ALL
        .into_iter()
        .map(|channel| {
            let key = match channel {
                Channel::Position => "A",
                Channel::Color => "S",
                Channel::Shape => "D",
                Channel::Sound => "F",
            };
            let shown = demonstrated.contains(channel);
            let label = channel.label().to_uppercase();
            let text = if shown {
                theme::TEXT
            } else {
                theme::TEXT_FAINT
            };
            let key = (!cfg!(target_os = "android"))
                .then(|| bsn_list! { @theme::display(key, theme::FONT_SM, text) });
            bsn! {
                KeyLight { channel: { channel } }
                Node {
                    flex_grow: 1.,
                    flex_basis: px(0),
                    height: px(64),
                    flex_direction: FlexDirection::Column,
                    row_gap: px(4),
                    border: UiRect::new(px(1), px(1), px(3), px(1)),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                }
                BackgroundColor(theme::SURFACE_DEEP)
                BorderColor::all(theme::EDGE)
                BoxShadow::new(Color::NONE, px(0), px(0), px(0), px(18))
                Children [
                    @theme::display(label, theme::FONT_XS, text)
                    --
                    {key}
                ]
            }
        })
        .collect();
    bsn! {
        Node { column_gap: px(8) }
        Children [ {keys} ]
    }
}

/// The four cases of a round, and whether each helps the score.
fn scoring() -> impl Scene {
    let cases = [
        ("MATCH", "PRESSED", "HIT", theme::MINT),
        ("MATCH", "NOT PRESSED", "MISS", theme::MAGENTA),
        ("NO MATCH", "PRESSED", "FALSE ALARM", theme::MAGENTA),
        ("NO MATCH", "NOT PRESSED", "FINE", theme::TEXT_MUTED),
    ];
    let rows: Vec<_> = cases
        .into_iter()
        .map(|(round, press, verdict, color)| {
            bsn! {
                Node {
                    padding: UiRect::axes(px(12), px(8)),
                    border: UiRect::left(px(3)),
                    align_items: AlignItems::Center,
                }
                BorderColor::all(color)
                BackgroundColor(theme::SURFACE_DEEP)
                Children [
                    @theme::text(round, theme::FONT_SM, theme::TEXT)
                    Node { width: px(130) }
                    --
                    @theme::text(press, theme::FONT_SM, theme::TEXT_MUTED)
                    Node { flex_grow: 1. }
                    --
                    @theme::display(verdict, theme::FONT_SM, color)
                ]
            }
        })
        .collect();
    bsn! {
        Node {
            flex_direction: FlexDirection::Column,
            row_gap: px(6),
        }
        Children [ {rows} ]
    }
}

/// How the next game's level follows from the score.
fn levels() -> impl Scene {
    let rules = [
        ("80% OR MORE", "N + 1", theme::MINT),
        ("51 - 79%", "SAME N", theme::VIOLET),
        ("50% OR LESS", "N - 1", theme::MAGENTA),
    ];
    let rows: Vec<_> = rules
        .into_iter()
        .map(|(score, level, color)| {
            bsn! {
                Node {
                    padding: UiRect::axes(px(12), px(10)),
                    border: UiRect::left(px(3)),
                    justify_content: JustifyContent::SpaceBetween,
                    align_items: AlignItems::Center,
                }
                BorderColor::all(color)
                BackgroundColor(theme::SURFACE_DEEP)
                Children [
                    @theme::display(score, theme::FONT_MD, theme::TEXT)
                    --
                    @theme::display(level, theme::FONT_LG, color)
                ]
            }
        })
        .collect();
    bsn! {
        Node {
            flex_direction: FlexDirection::Column,
            row_gap: px(6),
        }
        Children [ {rows} ]
    }
}

/// Plays the step's cue sequence on the board's tile and lights the keys
/// that match.
fn play_demo(
    time: Res<Time>,
    mut page: ResMut<Page>,
    tile: Single<Entity, With<Tile>>,
    mut keys: Query<(
        &KeyLight,
        &mut BorderColor,
        &mut BackgroundColor,
        &mut BoxShadow,
    )>,
    mut commands: Commands,
) {
    let first = page.shown == 0;
    if !first
        && !page
            .bypass_change_detection()
            .timer
            .tick(time.delta())
            .just_finished()
    {
        return;
    }
    let step = &STEPS[page.index];
    let demo = &step.demo;
    let index = page.bypass_change_detection().shown;
    page.bypass_change_detection().shown += 1;

    commands.trigger(CueShown {
        entity: *tile,
        cue: demo.cue(index),
        channels: demo.channels,
    });

    let matches = demo.matches(index);
    for (key, mut border, mut bg, mut shadow) in &mut keys {
        let on = matches.contains(key.channel);
        *border = BorderColor::all(if on { theme::MINT } else { theme::EDGE });
        bg.0 = if on {
            Color::srgb(0.04, 0.16, 0.14)
        } else {
            theme::SURFACE_DEEP
        };
        if let Some(style) = shadow.0.first_mut() {
            style.color = if on { theme::GLOW_MINT } else { Color::NONE };
        }
    }
}

/// Mirrors the demonstration in the strip: each new cue slides the grids one
/// slot to the left, the oldest fading out and the new one fading in as NOW.
fn draw_strip(
    page: Res<Page>,
    mut reels: Query<(&StripReel, &mut Node)>,
    mut grids: Query<(&MiniGrid, &mut BorderColor)>,
    mut cells: Query<(&MiniCell, &mut BackgroundColor)>,
) {
    let Some(index) = page.shown.checked_sub(1) else {
        return;
    };
    let demo = &STEPS[page.index].demo;
    let slid = ease_out(page.timer.elapsed_secs() / SLIDE_SECONDS);
    let mut count = 0;
    for (reel, mut node) in &mut reels {
        count = reel.count;
        let left = px(-SLOT * slid);
        if node.left != left {
            node.left = left;
        }
    }
    // The grid leaving on the left fades out; the one arriving as NOW fades in.
    let opacity = |age: usize| match age {
        0 => slid,
        age if age == count => 1.0 - slid,
        _ => 1.0,
    };
    let matches = demo.matches(index);
    let compared = demo.n.max(1);
    for (grid, mut border) in &mut grids {
        let paired = !matches.is_empty() && (grid.age == 0 || grid.age == compared);
        // A matched pair lights up as the new cue settles into NOW.
        let color = if paired {
            theme::EDGE.mix(&theme::MINT, slid)
        } else {
            theme::EDGE
        };
        border.set_if_neq(BorderColor::all(
            color.with_alpha(color.alpha() * opacity(grid.age)),
        ));
    }
    let neutral = !demo.channels.contains(Channel::Color);
    for (cell, mut bg) in &mut cells {
        // Before the sequence has that many rounds, older grids stay empty.
        let cue = index
            .checked_sub(cell.age)
            .map(|shown| demo.cue(shown))
            .filter(|cue| cue.position.index() == cell.position);
        let color = match cue {
            None => theme::EDGE_FAINT,
            Some(_) if neutral => theme::TILE_NEUTRAL,
            Some(cue) => theme::TILE_COLORS[cue.hue.index()],
        };
        bg.set_if_neq(BackgroundColor(
            color.with_alpha(color.alpha() * opacity(cell.age)),
        ));
    }
}

/// Eases `t` (clamped to 0..=1) out: fast at first, settling gently.
fn ease_out(t: f32) -> f32 {
    1.0 - (1.0 - t.clamp(0.0, 1.0)).powi(3)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn demonstrations_have_the_matches_their_text_promises() {
        // Step 1 shows no matches at all.
        assert!((0..16).all(|i| STEPS[0].demo.matches(i).is_empty()));
        // Step 2 repeats a position two back, and only position.
        let two_back = &STEPS[1].demo;
        let hits: Vec<usize> = (0..10)
            .filter(|&i| !two_back.matches(i).is_empty())
            .collect();
        assert_eq!(hits, [2, 4, 7]);
        // Step 3 has matches on each of the three visual channels.
        let mixed = &STEPS[2].demo;
        for channel in [Channel::Position, Channel::Color, Channel::Shape] {
            assert!(
                (1..8).any(|i| mixed.matches(i).contains(channel)),
                "{channel:?}"
            );
        }
    }
}
