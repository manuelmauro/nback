use std::f32::consts::{FRAC_PI_4, TAU};

use bevy::prelude::*;
use bevy_kira_audio::prelude::*;

use crate::{
    asset::AudioAssets,
    config,
    nback::{Channel, Position, Shape, Stimulus},
    state::AppState,
    theme,
};

use super::{GameSystems, session::CueShown};

/// Duration of the pop animation played when a cue appears.
const POP_SECONDS: f32 = 0.25;
/// Scale the tile pops in from.
const POP_START_SCALE: f32 = 0.8;

pub struct TilePlugin;

impl Plugin for TilePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<TileMeshes>()
            .init_resource::<TileMaterial>()
            .add_observer(show_cue)
            .add_systems(Update, animate_pop.in_set(GameSystems::Present));
    }
}

/// The game tile that displays the current cue.
#[derive(Component, Clone, Default)]
#[require(TilePop)]
pub struct Tile;

/// Pop-in animation, restarted for every cue.
#[derive(Component)]
pub struct TilePop(Timer);

impl Default for TilePop {
    fn default() -> Self {
        TilePop(Timer::from_seconds(POP_SECONDS, TimerMode::Once))
    }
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
    /// to `TILE_SIZE`.
    fn from_world(world: &mut World) -> Self {
        let size = config::TILE_SIZE;
        let mut meshes = world.resource_mut::<Assets<Mesh>>();
        let handles = Shape::ALL
            .iter()
            .map(|shape| {
                meshes.add(match shape {
                    // bbox = 2r × 2r → r = size / 2
                    Shape::Circle => Mesh::from(Circle::new(size / 2.0)),
                    // bbox = r√3 × 1.5r → width-limited
                    Shape::Triangle => RegularPolygon::new(size / 3_f32.sqrt(), 3).into(),
                    // rotated to stand on an edge: bbox = r√2 × r√2
                    Shape::Square => Mesh::from(RegularPolygon::new(size / 2_f32.sqrt(), 4))
                        .rotated_by(Quat::from_rotation_z(FRAC_PI_4)),
                    // bbox width = 2r·sin(72°)
                    Shape::Pentagon => {
                        RegularPolygon::new(size / (2.0 * (TAU / 5.0).sin()), 5).into()
                    }
                    // bbox = r√3 × 2r → height-limited
                    Shape::Hexagon => RegularPolygon::new(size / 2.0, 6).into(),
                })
            })
            .collect();
        TileMeshes(handles)
    }
}

/// The tile's material, recolored for every cue.
#[derive(Resource)]
pub struct TileMaterial(Handle<ColorMaterial>);

impl FromWorld for TileMaterial {
    fn from_world(world: &mut World) -> Self {
        let mut materials = world.resource_mut::<Assets<ColorMaterial>>();
        TileMaterial(materials.add(ColorMaterial::from_color(theme::TILE_NEUTRAL)))
    }
}

/// The tile scene; its look is set by the first [`CueShown`].
pub fn tile(material: &TileMaterial) -> impl Scene {
    let material = material.0.clone();
    bsn! {
        Tile
        Mesh2d
        MeshMaterial2d::<ColorMaterial>(material)
        Transform
        DespawnOnExit::<AppState>(AppState::Game)
    }
}

/// World-space center of a grid cell.
pub fn cell_center(position: Position) -> Vec3 {
    let (column, row) = position.grid();
    Vec3::new(f32::from(column), f32::from(row), 0.0) * config::CELL_PITCH
}

/// Applies a cue to its tile: position, shape, color, sound and pop.
fn show_cue(
    cue_shown: On<CueShown>,
    mut tiles: Query<(&mut Transform, &mut Mesh2d, &mut TilePop)>,
    meshes: Res<TileMeshes>,
    material: Res<TileMaterial>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    audio: Res<Audio>,
    sounds: Res<AudioAssets>,
) {
    let Ok((mut transform, mut mesh, mut pop)) = tiles.get_mut(cue_shown.entity) else {
        return;
    };
    let CueShown { cue, channels, .. } = *cue_shown;

    transform.translation = if channels.contains(Channel::Position) {
        cell_center(cue.position)
    } else {
        Vec3::ZERO
    };
    mesh.0 = meshes.get(if channels.contains(Channel::Shape) {
        cue.shape
    } else {
        Shape::Square
    });
    if let Some(mut color) = materials.get_mut(&material.0) {
        color.color = if channels.contains(Channel::Color) {
            theme::TILE_COLORS[cue.hue.index()]
        } else {
            theme::TILE_NEUTRAL
        };
    }
    if channels.contains(Channel::Sound) {
        audio.play(sounds.letter(cue.letter));
    }
    pop.0.reset();
}

/// Scales the tile from `POP_START_SCALE` up to 1 after each cue.
fn animate_pop(time: Res<Time>, mut tiles: Query<(&mut Transform, &mut TilePop)>) {
    for (mut transform, mut pop) in &mut tiles {
        if !pop.0.is_finished() {
            pop.0.tick(time.delta());
            let scale = POP_START_SCALE + (1.0 - POP_START_SCALE) * pop.0.fraction();
            transform.scale = Vec3::splat(scale);
        }
    }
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
}
