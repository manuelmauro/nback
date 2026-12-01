//! Design tokens and interaction palettes shared across the UI.

use bevy::{
    input_focus::{
        InputFocus, InputFocusVisible,
        tab_navigation::{TabIndex, TabNavigationPlugin},
    },
    picking::{
        cursor::{CursorIconPlugin, EntityCursor},
        hover::Hovered,
    },
    prelude::*,
    text::FontSourceTemplate,
    ui::Pressed,
    ui_widgets::{ActivateOnPress, Button},
    window::SystemCursorIcon,
};

/// The font used throughout the UI.
pub const FONT: &str = "embedded://fonts/FiraSans-Bold.ttf";

const NEON_RED: Color = Color::srgba(1.0, 98.0 / 255.0, 81.0 / 255.0, 1.0);
const NEON_RED_DIM: Color = Color::srgba(172.0 / 255.0, 64.0 / 255.0, 63.0 / 255.0, 1.0);
const NEON_YELLOW: Color = Color::srgba(252.0 / 255.0, 226.0 / 255.0, 8.0 / 255.0, 1.0);
const NEON_CYAN: Color = Color::srgba(8.0 / 255.0, 226.0 / 255.0, 252.0 / 255.0, 1.0);

pub const BG: Color = Color::srgba(8.0 / 255.0, 10.0 / 255.0, 14.0 / 255.0, 1.0);
pub const SURFACE: Color = Color::srgba(19.0 / 255.0, 24.0 / 255.0, 33.0 / 255.0, 0.96);
pub const SURFACE_ALT: Color = Color::srgba(25.0 / 255.0, 32.0 / 255.0, 43.0 / 255.0, 0.96);

pub const BORDER: Color = Color::srgba(172.0 / 255.0, 64.0 / 255.0, 63.0 / 255.0, 0.6);
pub const BORDER_HOVER: Color = Color::srgba(252.0 / 255.0, 226.0 / 255.0, 8.0 / 255.0, 0.95);
pub const BORDER_PRESS: Color = Color::srgba(8.0 / 255.0, 226.0 / 255.0, 252.0 / 255.0, 1.0);

pub const TEXT: Color = Color::srgb(0.95, 0.96, 0.98);
pub const TEXT_MUTED: Color = Color::srgb(0.80, 0.84, 0.88);
pub const TEXT_ACCENT: Color = NEON_YELLOW;
pub const TEXT_ON_ACCENT: Color = BG;

pub const ACCENT: Color = NEON_YELLOW;
pub const ACCENT_HOVER: Color = NEON_RED;
pub const ACCENT_PRESS: Color = NEON_CYAN;

pub const FOCUS_RING: Color = NEON_CYAN;
/// Dims the screen behind modal cards.
pub const OVERLAY: Color = Color::srgba(0.0, 0.0, 0.0, 0.6);

pub const GAME_BTN: Color = SURFACE_ALT;
pub const GAME_BTN_HOVER: Color = NEON_RED_DIM;
pub const GAME_BTN_PRESS: Color = NEON_RED;

pub const TIMER_TRACK: Color = SURFACE_ALT;
pub const TIMER_FILL: Color = NEON_RED;
/// Timer fill near the end of a round.
pub const TIMER_DANGER: Color = NEON_YELLOW;

/// Fill colors of the color cue, one per stimulus value.
pub const TILE_COLORS: [Color; 5] = [
    Color::srgb(0.94, 0.27, 0.27), // red
    Color::srgb(0.98, 0.45, 0.09), // orange
    Color::srgb(0.98, 0.80, 0.08), // yellow
    Color::srgb(0.06, 0.73, 0.51), // emerald
    Color::srgb(0.23, 0.51, 0.96), // blue
];
/// Tile fill while the color cue is disabled.
pub const TILE_NEUTRAL: Color = Color::srgb(0.52, 0.80, 0.09);
pub const WALL: Color = Color::WHITE;

// ── interaction palettes ───────────────────────────────────────────

#[derive(Component, Clone, Copy)]
pub struct ButtonPalette {
    pub idle_bg: Color,
    pub hover_bg: Color,
    pub pressed_bg: Color,
    pub idle_border: Color,
    pub hover_border: Color,
    pub pressed_border: Color,
}

impl ButtonPalette {
    pub const fn new(
        idle_bg: Color,
        hover_bg: Color,
        pressed_bg: Color,
        idle_border: Color,
        hover_border: Color,
        pressed_border: Color,
    ) -> Self {
        Self {
            idle_bg,
            hover_bg,
            pressed_bg,
            idle_border,
            hover_border,
            pressed_border,
        }
    }
}

pub const BUTTON_PRIMARY: ButtonPalette = ButtonPalette::new(
    ACCENT,
    ACCENT_HOVER,
    ACCENT_PRESS,
    BORDER_HOVER,
    BORDER_HOVER,
    BORDER_PRESS,
);

pub const BUTTON_SECONDARY: ButtonPalette = ButtonPalette::new(
    SURFACE,
    SURFACE_ALT,
    ACCENT_PRESS,
    BORDER,
    BORDER_HOVER,
    BORDER_PRESS,
);

/// Menu buttons keep their resting fill and tint to the accent colors on
/// hover/press.
pub const fn menu_palette(resting: Color) -> ButtonPalette {
    ButtonPalette::new(resting, ACCENT_HOVER, ACCENT_PRESS, BORDER, BORDER, BORDER)
}

pub const BUTTON_GAME: ButtonPalette = ButtonPalette::new(
    GAME_BTN,
    GAME_BTN_HOVER,
    GAME_BTN_PRESS,
    BORDER,
    BORDER_HOVER,
    BORDER_PRESS,
);

/// Visual interaction state of a button, derived from the headless widget's
/// [`Pressed`] marker and the picking [`Hovered`] component.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ButtonState {
    Idle,
    Hovered,
    Pressed,
}

impl ButtonState {
    pub fn new(pressed: bool, hovered: Hovered) -> Self {
        if pressed {
            Self::Pressed
        } else if hovered.get() {
            Self::Hovered
        } else {
            Self::Idle
        }
    }
}

impl ButtonPalette {
    /// Background and border colors for the given interaction state.
    pub fn colors(&self, state: ButtonState) -> (Color, Color) {
        match state {
            ButtonState::Pressed => (self.pressed_bg, self.pressed_border),
            ButtonState::Hovered => (self.hover_bg, self.hover_border),
            ButtonState::Idle => (self.idle_bg, self.idle_border),
        }
    }
}

/// Pointer cursor, keyboard focusability and focus ring shared by all
/// interactive widgets.
pub fn interactive() -> impl Scene {
    bsn! {
        EntityCursor::System(SystemCursorIcon::Pointer)
        TabIndex(0)
        FocusIndicator
    }
}

/// Turns a UI node into an interactive button: the headless widget (which
/// inserts/removes [`Pressed`] and triggers `Activate`) plus hover tracking.
/// Buttons activate on press-down, so attach actions with
/// `on(|activate: On<Activate>, ...| ...)`.
pub fn button() -> impl Scene {
    bsn! {
        @interactive()
        Button
        ActivateOnPress
        Hovered
    }
}

/// A [`button`] styled by `palette`, starting in its idle colors.
pub fn styled_button(palette: ButtonPalette) -> impl Scene {
    bsn! {
        @button()
        BackgroundColor({ palette.idle_bg })
        BorderColor::all({ palette.idle_border })
        palette
    }
}

/// A text node in the UI font.
pub fn text(content: impl Into<String>, size: f32, color: Color) -> impl Scene {
    let content: String = content.into();
    bsn! {
        Text(content)
        TextFont {
            font: FontSourceTemplate::Handle(FONT),
            font_size: FontSize::Px(size),
        }
        TextColor(color)
    }
}

/// Registers the system that keeps [`ButtonPalette`] buttons colored
/// according to their interaction state.
pub struct ThemePlugin;

impl Plugin for ThemePlugin {
    fn build(&self, app: &mut App) {
        // Pointer-click focus comes with `UiWidgetsPlugins` (part of `DefaultPlugins`).
        app.add_plugins((CursorIconPlugin, TabNavigationPlugin))
            .add_systems(Update, update_button_palettes)
            .add_systems(PostUpdate, update_focus_outlines);
    }
}

/// Marks a widget that shows a focus ring while it has keyboard focus.
#[derive(Component, Clone, Default)]
pub struct FocusIndicator;

/// Outlines the focused widget while focus is visible (i.e. after keyboard
/// navigation; pointer presses hide it again).
fn update_focus_outlines(
    mut commands: Commands,
    focus: Res<InputFocus>,
    focus_visible: Res<InputFocusVisible>,
    indicators: Query<Entity, With<FocusIndicator>>,
) {
    if !focus.is_changed() && !focus_visible.is_changed() {
        return;
    }
    let focused = focus.get().filter(|_| focus_visible.0);
    for entity in &indicators {
        if focused == Some(entity) {
            commands.entity(entity).insert(Outline {
                width: px(2),
                offset: px(2),
                color: FOCUS_RING,
            });
        } else {
            commands.entity(entity).remove::<Outline>();
        }
    }
}

type PaletteQuery<'w> = (
    Has<Pressed>,
    &'w Hovered,
    &'w ButtonPalette,
    &'w mut BackgroundColor,
    &'w mut BorderColor,
);

type PaletteChanged = Or<(Changed<Hovered>, Added<Pressed>, Changed<ButtonPalette>)>;

/// Restyles buttons whose hover or press state changed since the last run.
fn update_button_palettes(
    changed: Query<Entity, (With<Button>, PaletteChanged)>,
    mut released: RemovedComponents<Pressed>,
    mut buttons: Query<PaletteQuery, With<Button>>,
) {
    for entity in changed.iter().chain(released.read()) {
        if let Ok((pressed, hovered, palette, mut bg, mut border)) = buttons.get_mut(entity) {
            let (fill, stroke) = palette.colors(ButtonState::new(pressed, *hovered));
            bg.set_if_neq(BackgroundColor(fill));
            border.set_if_neq(BorderColor::all(stroke));
        }
    }
}

// ── typography ──────────────────────────────────────────────────────

pub const FONT_XS: f32 = 18.0;
pub const FONT_SM: f32 = 20.0;
pub const FONT_MD: f32 = 24.0;
pub const FONT_LG: f32 = 28.0;
pub const FONT_XL: f32 = 32.0;
pub const FONT_2XL: f32 = 36.0;
pub const FONT_3XL: f32 = 48.0;
pub const FONT_4XL: f32 = 64.0;
pub const FONT_5XL: f32 = 72.0;

// ── spacing ─────────────────────────────────────────────────────────

pub const SP_SM: Val = Val::Px(8.0);
pub const SP_MD: Val = Val::Px(16.0);
pub const SP_LG: Val = Val::Px(24.0);
pub const SP_XL: Val = Val::Px(32.0);

/// Width of the menu cards and full-width menu buttons.
pub const MENU_WIDTH: f32 = 360.0;

pub const STROKE_SM: Val = Val::Px(1.0);
pub const STROKE_MD: Val = Val::Px(2.0);
