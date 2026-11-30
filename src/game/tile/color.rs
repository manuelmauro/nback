use bevy::prelude::*;
use rand::{
    Rng, RngExt,
    distr::{Distribution, StandardUniform},
};

use crate::theme;

#[derive(Component, Clone, Debug, Default, PartialEq)]
pub enum TileColor {
    A,
    B,
    C,
    D,
    E,
    #[default]
    None,
}

impl Distribution<TileColor> for StandardUniform {
    fn sample<R: Rng + ?Sized>(&self, rng: &mut R) -> TileColor {
        match rng.random_range(0..=5) {
            0 => TileColor::A,
            1 => TileColor::B,
            2 => TileColor::C,
            3 => TileColor::D,
            _ => TileColor::E,
        }
    }
}

impl From<&TileColor> for Color {
    fn from(c: &TileColor) -> Self {
        match c {
            TileColor::A => theme::TILE_COLORS[0],
            TileColor::B => theme::TILE_COLORS[1],
            TileColor::C => theme::TILE_COLORS[2],
            TileColor::D => theme::TILE_COLORS[3],
            TileColor::E => theme::TILE_COLORS[4],
            TileColor::None => theme::TILE_NEUTRAL,
        }
    }
}
