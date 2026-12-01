//! Difficulty rules: allowed n-back levels, game length and adaptive
//! level changes between games.

pub const MIN_N: usize = 1;
/// Upper bound for the level; keeps games (`rounds_for(MAX_N)` rounds) finite.
pub const MAX_N: usize = 9;

/// Rounds every game has on top of the level-dependent part.
const BASE_ROUNDS: usize = 20;
/// An F1 score at or above this (in percent) promotes to the next level.
const PROMOTE_AT_PERCENT: usize = 80;
/// An F1 score at or below this (in percent) demotes to the previous level.
const DEMOTE_AT_PERCENT: usize = 50;

pub fn clamp_n(n: usize) -> usize {
    n.clamp(MIN_N, MAX_N)
}

/// Number of rounds in a game at level `n` (the classic `20 + n²`).
pub fn rounds_for(n: usize) -> usize {
    BASE_ROUNDS + n * n
}

/// The level to play after finishing a game at level `n` with the given F1
/// score.
pub fn next_n(n: usize, f1_percent: usize) -> usize {
    let n = if f1_percent >= PROMOTE_AT_PERCENT {
        n + 1
    } else if f1_percent <= DEMOTE_AT_PERCENT {
        n.saturating_sub(1)
    } else {
        n
    };
    clamp_n(n)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rounds_formula() {
        assert_eq!(rounds_for(1), 21);
        assert_eq!(rounds_for(2), 24);
        assert_eq!(rounds_for(3), 29);
    }

    #[test]
    fn progression_moves_up_down_and_stays() {
        assert_eq!(next_n(2, 80), 3);
        assert_eq!(next_n(2, 100), 3);
        assert_eq!(next_n(2, 79), 2);
        assert_eq!(next_n(2, 51), 2);
        assert_eq!(next_n(2, 50), 1);
        assert_eq!(next_n(3, 0), 2);
    }

    #[test]
    fn progression_is_clamped() {
        assert_eq!(next_n(MIN_N, 0), MIN_N);
        assert_eq!(next_n(MAX_N, 100), MAX_N);
        assert_eq!(next_n(0, 60), MIN_N);
        assert_eq!(next_n(MAX_N + 5, 60), MAX_N);
        assert_eq!(clamp_n(0), MIN_N);
    }
}
