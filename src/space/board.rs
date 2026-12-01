//! The floating board: a dark slab with a neon frame, nine pads and two
//! orbit rings, and the glowing tile that shows each cue.
//!
//! The board is modelled in the game's layout units (see [`config`]) and
//! scaled down to meters by its root, so the grid maths stays readable.

use std::f32::consts::{FRAC_PI_4, TAU};

use bevy::prelude::*;

use crate::{
    config,
    game::session::CueShown,
    nback::{Channel, ChannelSet, Cue, Position, Shape, Stimulus},
    state::AppState,
    theme,
};

use super::glow;

/// Meters per layout unit.
const SCALE: f32 = 0.01;
/// Margin of the slab around the arena, in layout units.
const RIM: f32 = 26.0;
/// How far the board reaches from its center, in meters, for framing.
pub const RADIUS: f32 = (config::ARENA_SIZE / 2.0 + RIM + 12.0) * SCALE;

/// Height of the tile above the pads, in layout units.
const TILE_HOVER: f32 = 34.0;
/// Thickness of the tile, in layout units.
const TILE_DEPTH: f32 = 22.0;
/// Duration of the pop animation played when a cue appears.
const POP_SECONDS: f32 = 0.3;
/// Scale the tile pops in from.
const POP_START_SCALE: f32 = 0.6;
/// Seconds between cues of the idle demo behind the menu.
const DEMO_SECONDS: f32 = 1.6;

pub struct BoardPlugin;

impl Plugin for BoardPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<TileMeshes>()
            .add_systems(Startup, spawn_board)
            .add_observer(show_cue)
            .add_systems(OnEnter(AppState::Menu), show_tile)
            .add_systems(
                Update,
                (
                    float_board,
                    spin_rings,
                    animate_tile,
                    ease_pads,
                    demo.run_if(in_state(AppState::Menu)),
                ),
            );
    }
}

/// The root of the board; bobs and sways in place.
#[derive(Component)]
struct Board;

/// An orbit ring around the board, turning at its own speed. Rings dim
/// during a game so they never cut across the grid at full brightness.
#[derive(Component)]
struct Ring {
    axis: Vec3,
    speed: f32,
    material: Handle<StandardMaterial>,
    color: Color,
    strength: f32,
    /// Current share of `strength`, eased towards the state's target.
    level: f32,
}

/// Share of their brightness the rings keep during a game.
const RING_GAME_LEVEL: f32 = 0.15;

/// The pad under a grid cell; lights up under the tile.
#[derive(Component)]
struct Pad {
    position: Position,
    material: Handle<StandardMaterial>,
    /// Current glow, eased towards the target.
    glow: LinearRgba,
}

/// The tile showing the current cue. There is one for the whole run.
#[derive(Component)]
pub struct Tile {
    material: Handle<StandardMaterial>,
    light: Entity,
    pop: Timer,
    /// Where the tile is, and the glow under it.
    position: Position,
    color: Color,
}

/// One mesh per [`Shape`], sized so every shape fills a `TILE_SIZE` box.
#[derive(Resource)]
struct TileMeshes(Vec<Handle<Mesh>>);

impl TileMeshes {
    fn get(&self, shape: Shape) -> Handle<Mesh> {
        self.0[shape.index()].clone()
    }
}

impl FromWorld for TileMeshes {
    /// `RegularPolygon::new(r, n)` takes the *circumradius* (center → vertex),
    /// so each shape gets the radius that makes its largest dimension equal
    /// to `TILE_SIZE`. Shapes are extruded into slabs.
    fn from_world(world: &mut World) -> Self {
        let size = config::TILE_SIZE;
        let depth = TILE_DEPTH;
        let mut meshes = world.resource_mut::<Assets<Mesh>>();
        let handles = Shape::ALL
            .iter()
            .map(|shape| {
                meshes.add(match shape {
                    // bbox = 2r × 2r → r = size / 2
                    Shape::Circle => Mesh::from(Extrusion::new(Circle::new(size / 2.0), depth)),
                    // bbox = r√3 × 1.5r → width-limited
                    Shape::Triangle => {
                        Extrusion::new(RegularPolygon::new(size / 3_f32.sqrt(), 3), depth).into()
                    }
                    // rotated to stand on an edge: bbox = r√2 × r√2
                    Shape::Square => Mesh::from(Extrusion::new(
                        RegularPolygon::new(size / 2_f32.sqrt(), 4),
                        depth,
                    ))
                    .rotated_by(Quat::from_rotation_z(FRAC_PI_4)),
                    // bbox width = 2r·sin(72°)
                    Shape::Pentagon => Extrusion::new(
                        RegularPolygon::new(size / (2.0 * (TAU / 5.0).sin()), 5),
                        depth,
                    )
                    .into(),
                    // bbox = r√3 × 2r → height-limited
                    Shape::Hexagon => {
                        Extrusion::new(RegularPolygon::new(size / 2.0, 6), depth).into()
                    }
                })
            })
            .collect();
        TileMeshes(handles)
    }
}

/// Layout-space center of a grid cell, on the board's surface.
pub fn cell_center(position: Position) -> Vec3 {
    let (column, row) = position.grid();
    Vec3::new(f32::from(column), f32::from(row), 0.0) * config::CELL_PITCH
}

/// Glow of a pad with nothing on it.
fn pad_rest() -> LinearRgba {
    glow(theme::VIOLET, 0.05)
}

fn spawn_board(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    tile_meshes: Res<TileMeshes>,
) {
    let board = commands
        .spawn((
            Board,
            Transform::from_scale(Vec3::splat(SCALE)),
            Visibility::default(),
        ))
        .id();

    // The slab: dark, glossy metal, catching the tile's light.
    let slab_size = config::ARENA_SIZE + 2.0 * RIM;
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(slab_size, slab_size, 18.0))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb(0.035, 0.03, 0.07),
            metallic: 0.7,
            perceptual_roughness: 0.32,
            reflectance: 0.6,
            ..default()
        })),
        Transform::from_xyz(0.0, 0.0, -14.0),
        ChildOf(board),
    ));
    // A faint underside glow so the slab reads against the void.
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(slab_size - 30.0, slab_size - 30.0, 2.0))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::BLACK,
            emissive: glow(theme::MAGENTA, 0.6),
            ..default()
        })),
        Transform::from_xyz(0.0, 0.0, -24.0),
        ChildOf(board),
    ));

    // The neon frame around the arena, and a beacon at each corner.
    let frame = materials.add(StandardMaterial {
        base_color: Color::BLACK,
        emissive: glow(theme::VIOLET, 7.0),
        ..default()
    });
    let half = config::ARENA_SIZE / 2.0;
    let thickness = config::WALL_THICKNESS;
    let length = config::ARENA_SIZE + thickness;
    let vertical = meshes.add(Cuboid::new(thickness, length, thickness));
    let horizontal = meshes.add(Cuboid::new(length, thickness, thickness));
    for (mesh, x, y) in [
        (&vertical, -half, 0.0),
        (&vertical, half, 0.0),
        (&horizontal, 0.0, -half),
        (&horizontal, 0.0, half),
    ] {
        commands.spawn((
            Mesh3d(mesh.clone()),
            MeshMaterial3d(frame.clone()),
            Transform::from_xyz(x, y, 0.0),
            ChildOf(board),
        ));
    }
    let beacon_mesh = meshes.add(Cuboid::new(12.0, 12.0, 12.0));
    let beacon = materials.add(StandardMaterial {
        base_color: Color::BLACK,
        emissive: glow(theme::MINT, 9.0),
        ..default()
    });
    for (x, y) in [(-1.0, -1.0), (-1.0, 1.0), (1.0, -1.0), (1.0, 1.0)] {
        commands.spawn((
            Mesh3d(beacon_mesh.clone()),
            MeshMaterial3d(beacon.clone()),
            Transform::from_xyz(x * (half + RIM * 0.5), y * (half + RIM * 0.5), -4.0)
                .with_rotation(Quat::from_rotation_z(FRAC_PI_4)),
            ChildOf(board),
        ));
    }

    // The pads, each with its own material so it can light up.
    let pad_mesh = meshes.add(Cuboid::new(
        config::TILE_SIZE - 6.0,
        config::TILE_SIZE - 6.0,
        4.0,
    ));
    for &position in Position::ALL {
        let material = materials.add(StandardMaterial {
            base_color: Color::srgb(0.06, 0.05, 0.12),
            metallic: 0.2,
            perceptual_roughness: 0.5,
            emissive: pad_rest(),
            ..default()
        });
        commands.spawn((
            Pad {
                position,
                material: material.clone(),
                glow: pad_rest(),
            },
            Mesh3d(pad_mesh.clone()),
            MeshMaterial3d(material),
            Transform::from_translation(cell_center(position) - Vec3::Z * 3.0),
            ChildOf(board),
        ));
    }

    // Two thin rings orbiting the board, tilted like a gyroscope's.
    for (radius, color, strength, tilt, axis, speed) in [
        (300.0, theme::VIOLET, 2.2, 1.15, Vec3::Y, 0.18),
        (330.0, theme::MAGENTA, 1.6, -1.25, Vec3::X, -0.12),
    ] {
        let material = materials.add(StandardMaterial {
            base_color: Color::BLACK,
            emissive: glow(color, strength),
            ..default()
        });
        let mesh = Torus::new(radius - 1.5, radius + 1.5)
            .mesh()
            .minor_resolution(6)
            .major_resolution(96);
        commands.spawn((
            Ring {
                axis,
                speed,
                material: material.clone(),
                color,
                strength,
                level: 1.0,
            },
            Mesh3d(meshes.add(mesh)),
            MeshMaterial3d(material),
            Transform::from_rotation(Quat::from_rotation_x(tilt)),
            ChildOf(board),
        ));
    }

    // The tile, hidden until the menu shows, with a light that tints the
    // board around it.
    let material = materials.add(StandardMaterial {
        base_color: theme::TILE_NEUTRAL,
        emissive: glow(theme::TILE_NEUTRAL, 3.0),
        metallic: 0.1,
        perceptual_roughness: 0.25,
        ..default()
    });
    let light = commands
        .spawn((
            PointLight {
                color: theme::TILE_NEUTRAL,
                intensity: 60_000.0,
                range: 4.0,
                radius: 0.3,
                shadow_maps_enabled: false,
                ..default()
            },
            Transform::from_xyz(0.0, 0.0, 40.0),
        ))
        .id();
    commands
        .spawn((
            Tile {
                material: material.clone(),
                light,
                pop: Timer::from_seconds(POP_SECONDS, TimerMode::Once),
                position: Position::Center,
                color: theme::TILE_NEUTRAL,
            },
            Mesh3d(tile_meshes.get(Shape::Square)),
            MeshMaterial3d(material),
            Transform::from_xyz(0.0, 0.0, TILE_HOVER),
            Visibility::Hidden,
            ChildOf(board),
        ))
        .add_child(light);
}

fn show_tile(mut tile: Single<&mut Visibility, With<Tile>>) {
    **tile = Visibility::Inherited;
}

/// Applies a cue to the tile: position, shape, colour and pop. Channels that
/// are off keep a neutral look (centered, square, pale).
fn show_cue(
    cue_shown: On<CueShown>,
    mut tiles: Query<(&mut Tile, &mut Mesh3d)>,
    mut lights: Query<&mut PointLight>,
    meshes: Res<TileMeshes>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let Ok((mut tile, mut mesh)) = tiles.get_mut(cue_shown.entity) else {
        return;
    };
    let CueShown { cue, channels, .. } = *cue_shown;
    let look = CueLook::new(cue, channels);

    tile.position = look.position;
    tile.color = look.color;
    mesh.0 = meshes.get(look.shape);
    if let Some(mut material) = materials.get_mut(&tile.material) {
        material.base_color = look.color;
        material.emissive = glow(look.color, 3.0);
    }
    if let Ok(mut light) = lights.get_mut(tile.light) {
        light.color = look.color;
    }
    tile.pop.reset();
}

/// What the tile looks like for a cue under the enabled channels.
struct CueLook {
    position: Position,
    shape: Shape,
    color: Color,
}

impl CueLook {
    fn new(cue: Cue, channels: ChannelSet) -> Self {
        CueLook {
            position: if channels.contains(Channel::Position) {
                cue.position
            } else {
                Position::Center
            },
            shape: if channels.contains(Channel::Shape) {
                cue.shape
            } else {
                Shape::Square
            },
            color: if channels.contains(Channel::Color) {
                theme::TILE_COLORS[cue.hue.index()]
            } else {
                theme::TILE_NEUTRAL
            },
        }
    }
}

/// Pops the tile in, then lets it hover and rock gently over its pad.
fn animate_tile(time: Res<Time>, mut tiles: Query<(&mut Tile, &mut Transform)>) {
    let t = time.elapsed_secs();
    for (mut tile, mut transform) in &mut tiles {
        tile.pop.tick(time.delta());
        let pop = tile.pop.fraction();
        // Overshoots a little before settling.
        let eased = 1.0 - (1.0 - pop).powi(3);
        let overshoot = (pop * std::f32::consts::PI).sin() * 0.12;
        let scale = POP_START_SCALE + (1.0 - POP_START_SCALE) * eased + overshoot;

        let rise = (1.0 - eased) * 30.0;
        transform.translation =
            cell_center(tile.position) + Vec3::Z * (TILE_HOVER + rise + 4.0 * (t * 2.1).sin());
        transform.scale = Vec3::splat(scale);
        transform.rotation = Quat::from_rotation_x(0.08 * (t * 1.3).sin())
            * Quat::from_rotation_y(0.08 * (t * 1.7).cos());
    }
}

/// How fast pads fade in and out (per second).
const PAD_EASE_RATE: f32 = 9.0;

/// Lights the pad under the tile in the tile's colour; the others fade back.
fn ease_pads(
    time: Res<Time>,
    tile: Single<(&Tile, &Visibility)>,
    mut pads: Query<&mut Pad>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let (tile, visibility) = *tile;
    let t = 1.0 - (-PAD_EASE_RATE * time.delta_secs()).exp();
    for mut pad in &mut pads {
        let lit = *visibility != Visibility::Hidden && pad.position == tile.position;
        let target = if lit {
            glow(tile.color, 0.9)
        } else {
            pad_rest()
        };
        let current = pad.glow.to_vec4();
        let delta = target.to_vec4() - current;
        if delta.abs().max_element() < 0.001 {
            continue;
        }
        let next = current + delta * t;
        pad.glow = LinearRgba::from_vec4(next);
        if let Some(mut material) = materials.get_mut(&pad.material) {
            material.emissive = pad.glow;
        }
    }
}

/// Bobs and sways the board, as if it hung in a slow current.
fn float_board(time: Res<Time>, mut board: Single<&mut Transform, With<Board>>) {
    let t = time.elapsed_secs();
    board.translation = Vec3::new(0.0, 0.05 * (t * 0.7).sin(), 0.03 * (t * 0.5).cos());
    board.rotation = Quat::from_rotation_x(0.035 * (t * 0.45).sin())
        * Quat::from_rotation_y(0.04 * (t * 0.31).sin());
}

/// Turns the rings, and dims them while a game is on.
fn spin_rings(
    time: Res<Time>,
    state: Res<State<AppState>>,
    mut rings: Query<(&mut Ring, &mut Transform)>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let target = if *state.get() == AppState::Game {
        RING_GAME_LEVEL
    } else {
        1.0
    };
    let t = 1.0 - (-3.0 * time.delta_secs()).exp();
    for (mut ring, mut transform) in &mut rings {
        let turn = Quat::from_axis_angle(ring.axis, ring.speed * time.delta_secs());
        transform.rotation = turn * transform.rotation;

        if (ring.level - target).abs() > 0.001 {
            ring.level += (target - ring.level) * t;
            if let Some(mut material) = materials.get_mut(&ring.material) {
                material.emissive = glow(ring.color, ring.strength * ring.level);
            }
        }
    }
}

/// Behind the menu, the tile hops around the board on its own.
fn demo(
    time: Res<Time>,
    mut timer: Local<Option<Timer>>,
    tile: Single<Entity, With<Tile>>,
    mut commands: Commands,
) {
    let timer =
        timer.get_or_insert_with(|| Timer::from_seconds(DEMO_SECONDS, TimerMode::Repeating));
    if !timer.tick(time.delta()).just_finished() {
        return;
    }
    let mut rng = rand::rng();
    let mut channels = ChannelSet::ALL;
    channels.set(Channel::Sound, false);
    let cue = Cue {
        position: Position::random(&mut rng),
        hue: Stimulus::random(&mut rng),
        shape: Shape::random(&mut rng),
        letter: Stimulus::random(&mut rng),
    };
    commands.trigger(CueShown {
        entity: *tile,
        cue,
        channels,
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cell_centers_are_distinct_and_inside_the_arena() {
        let centers: Vec<Vec3> = Position::ALL.iter().map(|&p| cell_center(p)).collect();
        let limit = (config::ARENA_SIZE - config::TILE_SIZE) / 2.0;
        for (i, c) in centers.iter().enumerate() {
            assert!(c.x.abs() <= limit && c.y.abs() <= limit, "{c} outside");
            assert!(!centers[i + 1..].contains(c), "duplicate {c}");
        }
        assert_eq!(cell_center(Position::Center), Vec3::ZERO);
        assert_eq!(
            cell_center(Position::TopLeft),
            Vec3::new(-config::CELL_PITCH, config::CELL_PITCH, 0.0)
        );
    }

    #[test]
    fn disabled_channels_look_neutral() {
        let cue = Cue {
            position: Position::TopLeft,
            hue: Stimulus::ALL[0],
            shape: Shape::Circle,
            letter: Stimulus::ALL[0],
        };
        let mut channels = ChannelSet::EMPTY;
        channels.insert(Channel::Sound);
        let look = CueLook::new(cue, channels);
        assert_eq!(look.position, Position::Center);
        assert_eq!(look.shape, Shape::Square);
        assert_eq!(look.color, theme::TILE_NEUTRAL);

        let look = CueLook::new(cue, ChannelSet::ALL);
        assert_eq!(look.position, Position::TopLeft);
        assert_eq!(look.shape, Shape::Circle);
        assert_eq!(look.color, theme::TILE_COLORS[0]);
    }
}
