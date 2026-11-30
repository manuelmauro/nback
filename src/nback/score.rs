use super::{Channel, ChannelSet};

/// Confusion matrix of the player's answers (positive = "this is a match").
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Confusion {
    pub true_pos: usize,
    pub false_pos: usize,
    pub false_neg: usize,
    pub true_neg: usize,
}

impl Confusion {
    pub fn record(&mut self, answered: bool, is_match: bool) {
        match (answered, is_match) {
            (true, true) => self.true_pos += 1,
            (true, false) => self.false_pos += 1,
            (false, true) => self.false_neg += 1,
            (false, false) => self.true_neg += 1,
        }
    }

    pub fn correct(&self) -> usize {
        self.true_pos + self.true_neg
    }

    pub fn wrong(&self) -> usize {
        self.false_pos + self.false_neg
    }

    /// `2·tp / (2·tp + fp + fn)`; a perfect 1.0 only when there was nothing
    /// to find and nothing was claimed.
    pub fn f1(&self) -> f32 {
        let errors = self.false_pos + self.false_neg;
        if self.true_pos + errors == 0 {
            1.0
        } else {
            (2 * self.true_pos) as f32 / (2 * self.true_pos + errors) as f32
        }
    }

    /// [`Self::f1`] as a rounded percentage.
    pub fn f1_percent(&self) -> usize {
        (self.f1() * 100.0).round() as usize
    }
}

impl std::ops::Add for Confusion {
    type Output = Confusion;

    fn add(self, other: Confusion) -> Confusion {
        Confusion {
            true_pos: self.true_pos + other.true_pos,
            false_pos: self.false_pos + other.false_pos,
            false_neg: self.false_neg + other.false_neg,
            true_neg: self.true_neg + other.true_neg,
        }
    }
}

/// Per-channel confusion matrices of one game.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Score([Confusion; 4]);

impl Score {
    pub fn channel(&self, channel: Channel) -> Confusion {
        self.0[channel.index()]
    }

    pub fn record(&mut self, channel: Channel, answered: bool, is_match: bool) {
        self.0[channel.index()].record(answered, is_match);
    }

    /// The matrices of `channels` summed into one.
    pub fn total(&self, channels: ChannelSet) -> Confusion {
        channels
            .iter()
            .map(|c| self.channel(c))
            .fold(Confusion::default(), |a, b| a + b)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn confusion(true_pos: usize, false_pos: usize, false_neg: usize) -> Confusion {
        Confusion {
            true_pos,
            false_pos,
            false_neg,
            true_neg: 0,
        }
    }

    #[test]
    fn f1_without_positives_or_false_alarms_is_perfect() {
        let c = Confusion {
            true_neg: 10,
            ..default()
        };
        assert_eq!(c.f1(), 1.0);
        assert_eq!(Confusion::default().f1_percent(), 100);
    }

    #[test]
    fn f1_counts_false_alarms_even_without_matches() {
        assert_eq!(confusion(0, 2, 0).f1(), 0.0);
    }

    #[test]
    fn f1_mixed() {
        assert_eq!(confusion(3, 1, 1).f1(), 0.75);
        assert_eq!(confusion(0, 0, 3).f1(), 0.0);
    }

    #[test]
    fn f1_percent_rounds() {
        // 2·1 / (2·1 + 1) = 0.666… → 67, not 66.
        assert_eq!(confusion(1, 1, 0).f1_percent(), 67);
        // 2·2 / (2·2 + 1 + 0) = 0.8
        assert_eq!(confusion(2, 1, 0).f1_percent(), 80);
    }

    #[test]
    fn record_and_totals() {
        let mut score = Score::default();
        score.record(Channel::Position, true, true);
        score.record(Channel::Position, false, false);
        score.record(Channel::Color, true, false);
        score.record(Channel::Sound, false, true);

        let all = score.total(ChannelSet::ALL);
        assert_eq!((all.correct(), all.wrong()), (2, 2));
        let position = score.total([Channel::Position].into_iter().collect());
        assert_eq!(
            position,
            confusion(1, 0, 0)
                + Confusion {
                    true_neg: 1,
                    ..default()
                }
        );
    }

    fn default() -> Confusion {
        Confusion::default()
    }
}
