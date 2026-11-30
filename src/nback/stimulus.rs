use rand::{
    Rng,
    seq::{IndexedRandom, IteratorRandom},
};

use super::Channel;

/// A finite set of stimulus values of one channel.
pub trait Stimulus: Copy + Eq + 'static {
    /// Every value, in a fixed order.
    const ALL: &'static [Self];

    /// Draws a value uniformly at random.
    fn random(rng: &mut impl Rng) -> Self {
        *Self::ALL.choose(rng).expect("stimulus sets are non-empty")
    }

    /// Draws a value uniformly at random among all values except `other`.
    fn random_except(other: Self, rng: &mut impl Rng) -> Self {
        Self::ALL
            .iter()
            .copied()
            .filter(|&v| v != other)
            .choose(rng)
            .expect("stimulus sets have at least two values")
    }
}

macro_rules! stimulus {
    ($(#[$meta:meta])* $name:ident { $($variant:ident),+ $(,)? }) => {
        $(#[$meta])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        pub enum $name { $($variant),+ }

        impl Stimulus for $name {
            const ALL: &'static [Self] = &[$($name::$variant),+];
        }

        impl $name {
            /// Position of this value in [`Stimulus::ALL`].
            pub fn index(self) -> usize {
                self as usize
            }
        }
    };
}

stimulus!(
    /// A cell of the 3×3 grid, row by row from the top left.
    Position {
        TopLeft,
        TopCenter,
        TopRight,
        CenterLeft,
        Center,
        CenterRight,
        BottomLeft,
        BottomCenter,
        BottomRight,
    }
);

stimulus!(
    /// One of the tile fill colors (see `theme::TILE_COLORS`).
    Hue {
        Red,
        Orange,
        Yellow,
        Emerald,
        Blue
    }
);

stimulus!(
    /// The tile outline.
    Shape {
        Circle,
        Triangle,
        Square,
        Pentagon,
        Hexagon,
    }
);

stimulus!(
    /// A spoken letter (the sound cue).
    Letter {
        C,
        H,
        K,
        L,
        Q,
        R,
        S,
        T
    }
);

impl Position {
    /// Grid column (-1 left, 0 center, 1 right) and row (1 top, 0 center,
    /// -1 bottom).
    pub fn grid(self) -> (i8, i8) {
        let i = self.index() as i8;
        (i % 3 - 1, 1 - i / 3)
    }
}

/// The stimulus shown in one round: one value per channel.
///
/// Values are generated for every channel; disabled channels are simply
/// neither scored nor presented.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cue {
    pub position: Position,
    pub hue: Hue,
    pub shape: Shape,
    pub letter: Letter,
}

impl Cue {
    /// The value index of `channel`, for comparing cues channel by channel.
    pub fn value(&self, channel: Channel) -> usize {
        match channel {
            Channel::Position => self.position.index(),
            Channel::Color => self.hue.index(),
            Channel::Shape => self.shape.index(),
            Channel::Sound => self.letter.index(),
        }
    }
}

#[cfg(test)]
mod tests {
    use rand::{SeedableRng, rngs::StdRng};

    use super::*;

    fn assert_uniform<T: Stimulus + std::fmt::Debug>(index: impl Fn(T) -> usize) {
        const DRAWS: usize = 90_000;
        let mut rng = StdRng::seed_from_u64(7);
        let mut counts = vec![0usize; T::ALL.len()];
        for _ in 0..DRAWS {
            counts[index(T::random(&mut rng))] += 1;
        }
        let expected = DRAWS as f64 / T::ALL.len() as f64;
        for (i, &count) in counts.iter().enumerate() {
            let deviation = (count as f64 - expected).abs() / expected;
            assert!(deviation < 0.05, "{:?}: {count} vs {expected}", T::ALL[i]);
        }
    }

    #[test]
    fn random_values_are_uniform() {
        assert_uniform::<Position>(Position::index);
        assert_uniform::<Hue>(Hue::index);
        assert_uniform::<Shape>(Shape::index);
        assert_uniform::<Letter>(Letter::index);
    }

    #[test]
    fn random_except_never_returns_the_excluded_value() {
        let mut rng = StdRng::seed_from_u64(1);
        for _ in 0..1000 {
            assert_ne!(Hue::random_except(Hue::Red, &mut rng), Hue::Red);
        }
    }

    #[test]
    fn index_matches_all_order() {
        for (i, p) in Position::ALL.iter().enumerate() {
            assert_eq!(p.index(), i);
        }
    }

    #[test]
    fn grid_cells_are_distinct_and_in_range() {
        let cells: Vec<_> = Position::ALL.iter().map(|p| p.grid()).collect();
        for (i, a) in cells.iter().enumerate() {
            assert!((-1..=1).contains(&a.0) && (-1..=1).contains(&a.1));
            assert!(!cells[i + 1..].contains(a), "duplicate cell {a:?}");
        }
        assert_eq!(Position::TopLeft.grid(), (-1, 1));
        assert_eq!(Position::Center.grid(), (0, 0));
        assert_eq!(Position::BottomRight.grid(), (1, -1));
    }
}
