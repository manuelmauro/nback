//! Stars and nebulae: the backdrop, slowly turning.

use bevy::{
    asset::RenderAssetUsages,
    image::Image,
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};
use rand::{Rng, RngExt, SeedableRng, rngs::StdRng};

use crate::theme;

use super::glow;

pub struct SkyPlugin;

impl Plugin for SkyPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_sky)
            .add_systems(Update, turn_sky);
    }
}

/// The parent of every star and cloud; turns very slowly.
#[derive(Component)]
struct Sky;

const STAR_COUNT: usize = 900;
/// Stars sit on a shell between these distances (in meters) from the board.
const STAR_SHELL: (f32, f32) = (40.0, 110.0);
/// Radians per second the sky turns.
const SKY_SPIN: f32 = 0.006;

fn spawn_sky(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
) {
    // The same sky every run.
    let mut rng = StdRng::seed_from_u64(0x006e_6261_636b);
    let sky = commands
        .spawn((Sky, Transform::default(), Visibility::default()))
        .id();

    // Stars: a handful of tints and brightnesses, shared by all of them.
    let star_mesh = meshes.add(Sphere::new(1.0).mesh().ico(1).expect("valid subdivision"));
    let tints = [
        Color::WHITE,
        Color::WHITE,
        theme::VIOLET,
        theme::MINT,
        theme::MAGENTA,
    ];
    let star_materials: Vec<_> = tints
        .iter()
        .flat_map(|&tint| [1.5, 4.0, 10.0].map(|strength| (tint, strength)))
        .map(|(tint, strength)| {
            materials.add(StandardMaterial {
                base_color: Color::LinearRgba(glow(tint, strength)),
                unlit: true,
                fog_enabled: false,
                ..default()
            })
        })
        .collect();
    let stars: Vec<_> = (0..STAR_COUNT)
        .map(|_| {
            let direction = random_direction(&mut rng);
            let distance = rng.random_range(STAR_SHELL.0..STAR_SHELL.1);
            // Brighter stars are rarer.
            let tier = match rng.random::<f32>() {
                x if x < 0.75 => 0,
                x if x < 0.95 => 1,
                _ => 2,
            };
            let tint = rng.random_range(0..tints.len());
            let size = distance * rng.random_range(0.0007..0.0018);
            (
                Mesh3d(star_mesh.clone()),
                MeshMaterial3d(star_materials[tint * 3 + tier].clone()),
                Transform::from_translation(direction * distance).with_scale(Vec3::splat(size)),
                ChildOf(sky),
            )
        })
        .collect();
    commands.spawn_batch(stars);

    // Nebulae: big soft clouds of light far behind the board, added on top
    // of the black so they tint whatever is behind them.
    let quad = meshes.add(Rectangle::new(1.0, 1.0));
    let clouds = [
        (
            theme::VIOLET,
            0.55,
            Vec3::new(-22.0, 14.0, -70.0),
            95.0,
            0.3,
            1,
        ),
        (
            theme::MAGENTA,
            0.35,
            Vec3::new(30.0, -18.0, -80.0),
            80.0,
            -0.6,
            2,
        ),
        (
            theme::MINT,
            0.18,
            Vec3::new(10.0, 30.0, -95.0),
            70.0,
            1.1,
            3,
        ),
        (
            theme::VIOLET,
            0.30,
            Vec3::new(-35.0, -30.0, -60.0),
            60.0,
            2.0,
            4,
        ),
    ];
    for (tint, strength, position, size, roll, seed) in clouds {
        let texture = images.add(nebula_texture(seed));
        let material = materials.add(StandardMaterial {
            base_color: Color::LinearRgba(glow(tint, strength)),
            base_color_texture: Some(texture),
            alpha_mode: AlphaMode::Add,
            unlit: true,
            fog_enabled: false,
            double_sided: true,
            cull_mode: None,
            ..default()
        });
        commands.spawn((
            Mesh3d(quad.clone()),
            MeshMaterial3d(material),
            Transform::from_translation(position)
                .with_rotation(Quat::from_rotation_z(roll))
                .with_scale(Vec3::splat(size)),
            ChildOf(sky),
        ));
    }
}

fn turn_sky(time: Res<Time>, mut sky: Single<&mut Transform, With<Sky>>) {
    sky.rotate_y(SKY_SPIN * time.delta_secs());
}

fn random_direction(rng: &mut impl Rng) -> Vec3 {
    loop {
        let v = Vec3::new(
            rng.random_range(-1.0..1.0),
            rng.random_range(-1.0..1.0),
            rng.random_range(-1.0..1.0),
        );
        let length = v.length();
        if length > 0.01 && length <= 1.0 {
            return v / length;
        }
    }
}

const NEBULA_SIZE: u32 = 256;

/// A wispy white cloud on transparent black: fractal noise, warped and
/// faded out towards the edges so the quad never shows.
fn nebula_texture(seed: u32) -> Image {
    let size = NEBULA_SIZE as usize;
    let mut data = Vec::with_capacity(size * size * 4);
    for y in 0..size {
        for x in 0..size {
            let p = Vec2::new(x as f32, y as f32) / size as f32;
            let centered = p * 2.0 - 1.0;
            let warp = Vec2::new(fbm(p * 3.0, seed + 11), fbm(p * 3.0, seed + 23));
            let density = fbm(p * 4.0 + warp * 1.5, seed);
            let falloff = (1.0 - centered.length_squared()).clamp(0.0, 1.0).powf(1.6);
            let value = ((density - 0.35) * 1.8).clamp(0.0, 1.0).powf(1.4) * falloff;
            let alpha = (value * 255.0) as u8;
            data.extend_from_slice(&[255, 255, 255, alpha]);
        }
    }
    Image::new(
        Extent3d {
            width: NEBULA_SIZE,
            height: NEBULA_SIZE,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    )
}

/// Fractal value noise in `0..1`.
fn fbm(p: Vec2, seed: u32) -> f32 {
    let mut sum = 0.0;
    let mut amplitude = 0.5;
    let mut frequency = 1.0;
    for octave in 0..5 {
        sum += amplitude * value_noise(p * frequency, seed.wrapping_add(octave * 101));
        amplitude *= 0.5;
        frequency *= 2.0;
    }
    sum / (1.0 - 0.5_f32.powi(5))
}

fn value_noise(p: Vec2, seed: u32) -> f32 {
    let cell = p.floor();
    let f = p - cell;
    let smooth = f * f * (Vec2::splat(3.0) - 2.0 * f);
    let corner =
        |dx: f32, dy: f32| hash(cell.x as i32 + dx as i32, cell.y as i32 + dy as i32, seed);
    let top = corner(0.0, 0.0) + (corner(1.0, 0.0) - corner(0.0, 0.0)) * smooth.x;
    let bottom = corner(0.0, 1.0) + (corner(1.0, 1.0) - corner(0.0, 1.0)) * smooth.x;
    top + (bottom - top) * smooth.y
}

/// A lattice point's pseudo-random value in `0..1`.
fn hash(x: i32, y: i32, seed: u32) -> f32 {
    let mut h = (x as u32).wrapping_mul(0x27d4_eb2d)
        ^ (y as u32).wrapping_mul(0x1656_67b1)
        ^ seed.wrapping_mul(0x9e37_79b9);
    h ^= h >> 15;
    h = h.wrapping_mul(0x85eb_ca6b);
    h ^= h >> 13;
    h = h.wrapping_mul(0xc2b2_ae35);
    h ^= h >> 16;
    h as f32 / u32::MAX as f32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn noise_stays_in_range() {
        for i in 0..500 {
            let p = Vec2::new(i as f32 * 0.37, i as f32 * 0.11);
            let n = fbm(p, 7);
            assert!((0.0..=1.0).contains(&n), "{n}");
        }
    }

    #[test]
    fn nebula_fades_out_at_the_edges() {
        let image = nebula_texture(1);
        let data = image.data.expect("generated on the CPU");
        let alpha = |x: usize, y: usize| data[(y * NEBULA_SIZE as usize + x) * 4 + 3];
        assert_eq!(alpha(0, 0), 0);
        assert_eq!(alpha(NEBULA_SIZE as usize - 1, NEBULA_SIZE as usize / 2), 0);
    }
}
