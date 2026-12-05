//! The 3D scene behind every screen: a board floating in deep space.
//!
//! One scene lives for the whole run. A camera rig eases between framings,
//! the board high on the screen and turning slowly behind the menu, and
//! square in front of the player during a game. Neon parts are HDR emissive
//! so the camera's bloom makes them glow; a vignette darkens the edges.

use bevy::{
    camera::{Exposure, Hdr},
    core_pipeline::tonemapping::Tonemapping,
    post_process::{bloom::Bloom, effect_stack::Vignette},
    prelude::*,
    ui::UiGlobalTransform,
    window::PrimaryWindow,
};

use crate::{state::AppState, theme};

pub mod board;
mod sky;

pub use board::Tile;

pub struct SpacePlugin;

impl Plugin for SpacePlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(ClearColor(theme::VOID))
            .insert_resource(GlobalAmbientLight {
                color: theme::VIOLET,
                brightness: 60.0,
                ..default()
            })
            .add_plugins((board::BoardPlugin, sky::SkyPlugin))
            .add_systems(Startup, spawn_camera)
            .add_systems(Update, follow_rig);
    }
}

/// The free space of a screen's layout where the board should float. The
/// camera centres the board in it, on any window shape, but keeps it no
/// higher than the screen's framing puts it, and clear of what comes below
/// the slot.
#[derive(Component, Clone, Default)]
pub struct BoardSlot;

/// Vertical field of view of the camera.
const FOV: f32 = 0.6;
/// How fast the camera eases between framings (per second).
const RIG_EASE_RATE: f32 = 2.5;

/// Where the camera looks at the board from, and where the board sits on
/// screen. Angles in radians; screen positions in normalized device
/// coordinates (−1 bottom … 1 top).
#[derive(Clone, Copy, PartialEq)]
struct Framing {
    /// Tilt of the board away from the viewer (0 = facing the camera).
    pitch: f32,
    /// Amplitude of a slow side-to-side orbit.
    sway: f32,
    /// Height of the board's center on screen.
    center: f32,
    /// Half the board's height on screen, at most; narrow windows shrink it
    /// so the board always fits horizontally.
    size: f32,
}

impl Framing {
    /// Behind the menu: high on the screen, small, tilted and turning.
    const MENU: Framing = Framing {
        pitch: 0.9,
        sway: 0.45,
        center: 0.48,
        size: 0.24,
    };

    /// Behind "How to play": high on the screen like the menu, larger and
    /// turned less, so the demonstration reads.
    const TUTORIAL: Framing = Framing {
        pitch: 0.55,
        sway: 0.15,
        center: 0.5,
        size: 0.27,
    };

    /// During a game: centered, large, gently tilted so it reads as a
    /// floating slab rather than a flat picture.
    const GAME: Framing = Framing {
        pitch: 0.36,
        sway: 0.0,
        center: 0.02,
        size: 0.5,
    };

    /// Behind the progress chart: the board glides up out of view and
    /// leaves the chart alone in space.
    const PROGRESS: Framing = Framing {
        pitch: 0.9,
        sway: 0.45,
        center: 1.9,
        size: 0.24,
    };

    fn for_state(state: AppState) -> Framing {
        match state {
            AppState::AssetLoading | AppState::Menu => Framing::MENU,
            AppState::Tutorial => Framing::TUTORIAL,
            AppState::Game => Framing::GAME,
            AppState::Progress => Framing::PROGRESS,
        }
    }

    fn lerp(self, other: Framing, t: f32) -> Framing {
        let mix = |a: f32, b: f32| a + (b - a) * t;
        Framing {
            pitch: mix(self.pitch, other.pitch),
            sway: mix(self.sway, other.sway),
            center: mix(self.center, other.center),
            size: mix(self.size, other.size),
        }
    }
}

/// The camera, and the framing it is currently easing through.
#[derive(Component)]
struct Rig(Framing);

fn spawn_camera(mut commands: Commands) {
    commands.spawn((
        Camera3d::default(),
        Hdr,
        Projection::Perspective(PerspectiveProjection {
            fov: FOV,
            ..default()
        }),
        Tonemapping::TonyMcMapface,
        Exposure::default(),
        Bloom {
            intensity: 0.28,
            low_frequency_boost: 0.75,
            ..Bloom::NATURAL
        },
        Vignette {
            intensity: 0.85,
            radius: 0.85,
            smoothness: 3.0,
            color: Color::srgb(0.01, 0.0, 0.03),
            ..default()
        },
        Rig(Framing::MENU),
        Transform::from_xyz(0.0, 0.0, 10.0),
        // MSAA makes some Android GPUs panic (bevyengine/bevy#8229).
        #[cfg(target_os = "android")]
        Msaa::Off,
    ));
}

/// Moves the camera so the board sits where the current framing wants it.
fn follow_rig(
    time: Res<Time>,
    state: Res<State<AppState>>,
    window: Single<&Window, With<PrimaryWindow>>,
    camera: Single<(&mut Rig, &mut Transform)>,
    slot: Option<Single<(&ComputedNode, &UiGlobalTransform), With<BoardSlot>>>,
) {
    let (mut rig, mut transform) = camera.into_inner();
    let aspect = (window.width() / window.height().max(1.0)).max(0.1);
    let mut target = Framing::for_state(*state.get());
    if let Some(slot) = slot {
        let (node, slot_transform) = *slot;
        let height = window.physical_height() as f32;
        if node.size().y > 0.0 && height > 0.0 {
            // Physical pixels from the top to normalized device coordinates.
            let to_ndc = |y: f32| 1.0 - 2.0 * y / height;
            let middle = slot_transform.translation.y;
            let bottom = middle + node.size().y / 2.0;
            // The board's half height on screen; see `distance` below.
            let half = target.size.min(0.8 * aspect);
            target.center = to_ndc(middle).max(to_ndc(bottom) + half).min(target.center);
        }
    }
    let t = 1.0 - (-RIG_EASE_RATE * time.delta_secs()).exp();
    rig.0 = rig.0.lerp(target, t);
    let framing = rig.0;

    let tan_half = (FOV / 2.0).tan();
    let radius = board::RADIUS;
    // Far enough that the board is at most `size` tall and always fits
    // across the window, with a margin.
    let distance = (radius / (framing.size * tan_half)).max(radius / (0.8 * tan_half * aspect));

    let yaw = framing.sway * (time.elapsed_secs() * 0.21).sin();
    let rotation = Quat::from_rotation_y(yaw) * Quat::from_rotation_x(framing.pitch);
    // Aim below (or above) the board so it appears at `center` on screen.
    let up = rotation * Vec3::Y;
    let aim = -up * framing.center * distance * tan_half;
    *transform = Transform {
        translation: aim + rotation * Vec3::Z * distance,
        rotation,
        ..default()
    };
}

/// Turns a colour into an HDR emissive of the given strength.
pub fn glow(color: Color, strength: f32) -> LinearRgba {
    let c = color.to_linear();
    LinearRgba::new(c.red * strength, c.green * strength, c.blue * strength, 1.0)
}
