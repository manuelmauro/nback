use rand::{Rng, RngExt};

use super::{Channel, ChannelSet, Confusion, Cue, Score, Stimulus};

/// Probability that a channel's value is forced to repeat the one shown `n`
/// rounds earlier. Non-forced values never repeat it, so this is exactly the
/// share of match rounds (after the first `n` warm-up rounds).
pub const MATCH_PROBABILITY: f64 = 0.25;

/// Parameters of one game.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SessionConfig {
    pub n: usize,
    pub rounds: usize,
    pub channels: ChannelSet,
    pub match_probability: f64,
}

/// What happens after a round is scored.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Step {
    /// The next round starts with this cue.
    Next(Cue),
    /// That was the last round.
    Finished(Summary),
}

/// Result of a finished game.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Summary {
    pub n: usize,
    pub rounds: usize,
    pub channels: ChannelSet,
    pub score: Score,
}

impl Summary {
    /// The confusion matrix over all enabled channels.
    pub fn total(&self) -> Confusion {
        self.score.total(self.channels)
    }
}

/// One n-back game: the cue history, the player's answers and the score.
///
/// Round `i` is a match on a channel when its value equals the one of round
/// `i - n`. The first `n` rounds can't match and are not scored.
#[derive(Clone, Debug)]
pub struct NBackSession {
    config: SessionConfig,
    history: Vec<Cue>,
    answers: Vec<ChannelSet>,
    score: Score,
    finished: bool,
}

impl NBackSession {
    /// Starts a game; the first cue is available right away via
    /// [`Self::current_cue`].
    pub fn new(config: SessionConfig, rng: &mut impl Rng) -> Self {
        assert!(config.n >= 1, "n must be at least 1");
        assert!(config.rounds >= 1, "a game needs at least one round");
        let mut session = NBackSession {
            config,
            history: Vec::with_capacity(config.rounds),
            answers: Vec::with_capacity(config.rounds),
            score: Score::default(),
            finished: false,
        };
        session.push_cue(rng);
        session
    }

    #[cfg_attr(not(feature = "debug"), allow(dead_code))] // debug panel
    pub fn n(&self) -> usize {
        self.config.n
    }

    pub fn total_rounds(&self) -> usize {
        self.config.rounds
    }

    pub fn channels(&self) -> ChannelSet {
        self.config.channels
    }

    /// Zero-based index of the round being played.
    pub fn round(&self) -> usize {
        self.history.len() - 1
    }

    pub fn current_cue(&self) -> Cue {
        self.history[self.round()]
    }

    /// Channels the player marked as matching in the current round.
    #[cfg_attr(not(feature = "debug"), allow(dead_code))] // debug panel
    pub fn answers(&self) -> ChannelSet {
        self.answers[self.round()]
    }

    #[cfg_attr(not(feature = "debug"), allow(dead_code))] // debug panel
    pub fn score(&self) -> Score {
        self.score
    }

    /// Whether round `round` repeats round `round - n` on `channel`.
    pub fn is_match(&self, round: usize, channel: Channel) -> bool {
        round >= self.config.n
            && round < self.history.len()
            && self.history[round].value(channel)
                == self.history[round - self.config.n].value(channel)
    }

    /// Marks `channel` as matching in the current round. Answers for
    /// disabled channels or after the game ended are ignored; returns
    /// whether the answer was recorded.
    pub fn answer(&mut self, channel: Channel) -> bool {
        if self.finished || !self.config.channels.contains(channel) {
            return false;
        }
        let round = self.round();
        self.answers[round].insert(channel);
        true
    }

    /// Scores the current round and moves on to the next one.
    pub fn advance(&mut self, rng: &mut impl Rng) -> Step {
        if self.finished {
            return Step::Finished(self.summary());
        }

        let round = self.round();
        if round >= self.config.n {
            let answers = self.answers[round];
            for channel in self.config.channels.iter() {
                let is_match = self.is_match(round, channel);
                self.score
                    .record(channel, answers.contains(channel), is_match);
            }
        }

        if round + 1 >= self.config.rounds {
            self.finished = true;
            Step::Finished(self.summary())
        } else {
            self.push_cue(rng);
            Step::Next(self.current_cue())
        }
    }

    pub fn summary(&self) -> Summary {
        Summary {
            n: self.config.n,
            rounds: self.config.rounds,
            channels: self.config.channels,
            score: self.score,
        }
    }

    fn push_cue(&mut self, rng: &mut impl Rng) {
        let back = self
            .history
            .len()
            .checked_sub(self.config.n)
            .map(|i| self.history[i]);
        let p = self.config.match_probability;
        let cue = Cue {
            position: draw(back.map(|c| c.position), p, rng),
            hue: draw(back.map(|c| c.hue), p, rng),
            shape: draw(back.map(|c| c.shape), p, rng),
            letter: draw(back.map(|c| c.letter), p, rng),
        };
        self.history.push(cue);
        self.answers.push(ChannelSet::EMPTY);
    }
}

/// Repeats `back` with probability `p`, otherwise picks any other value. With
/// no value `n` rounds back (warm-up), picks uniformly.
fn draw<T: Stimulus>(back: Option<T>, p: f64, rng: &mut impl Rng) -> T {
    match back {
        Some(back) if rng.random_bool(p) => back,
        Some(back) => T::random_except(back, rng),
        None => T::random(rng),
    }
}

#[cfg(test)]
mod tests {
    use rand::{SeedableRng, rngs::StdRng};

    use super::*;
    use crate::nback::{Letter, Position, Shape, rounds_for, stimulus::Hue};

    fn config(n: usize, rounds: usize) -> SessionConfig {
        SessionConfig {
            n,
            rounds,
            channels: ChannelSet::ALL,
            match_probability: MATCH_PROBABILITY,
        }
    }

    fn rng() -> StdRng {
        StdRng::seed_from_u64(42)
    }

    /// Plays a whole game, answering through `answer(session, channel)`.
    fn play(
        session: &mut NBackSession,
        rng: &mut StdRng,
        answer: impl Fn(&NBackSession, Channel) -> bool,
    ) -> Summary {
        loop {
            for channel in Channel::ALL {
                if answer(session, channel) {
                    session.answer(channel);
                }
            }
            if let Step::Finished(summary) = session.advance(rng) {
                return summary;
            }
        }
    }

    /// Builds a session with a hand-written history.
    fn scripted(n: usize, positions: &[Position]) -> NBackSession {
        let mut session = NBackSession {
            config: SessionConfig {
                channels: [Channel::Position].into_iter().collect(),
                ..config(n, positions.len())
            },
            history: Vec::new(),
            answers: Vec::new(),
            score: Score::default(),
            finished: false,
        };
        for &position in positions {
            session.history.push(Cue {
                position,
                hue: Hue::Red,
                shape: Shape::Circle,
                letter: Letter::C,
            });
            session.answers.push(ChannelSet::EMPTY);
        }
        session
    }

    #[test]
    fn match_rate_is_the_configured_probability() {
        let mut rng = rng();
        let mut session = NBackSession::new(config(2, 100_000), &mut rng);
        while let Step::Next(_) = session.advance(&mut rng) {}

        let scored = session.total_rounds() - session.n();
        for channel in Channel::ALL {
            let matches = (session.n()..session.total_rounds())
                .filter(|&i| session.is_match(i, channel))
                .count();
            let rate = matches as f64 / scored as f64;
            assert!(
                (rate - MATCH_PROBABILITY).abs() < 0.01,
                "{channel:?}: match rate {rate}"
            );
        }
    }

    #[test]
    fn matches_refer_exactly_n_rounds_back() {
        use Position::*;
        let session = scripted(2, &[TopLeft, Center, TopLeft, TopLeft, Center]);
        let matches: Vec<_> = (0..5)
            .map(|i| session.is_match(i, Channel::Position))
            .collect();
        // Round 3 repeats round 2 (1-back) but not round 1, so no match.
        assert_eq!(matches, [false, false, true, false, false]);
    }

    #[test]
    fn warm_up_rounds_never_match() {
        let session = scripted(3, &[Position::Center; 6]);
        for i in 0..3 {
            assert!(!session.is_match(i, Channel::Position));
        }
        assert!(session.is_match(3, Channel::Position));
    }

    #[test]
    fn every_round_after_warm_up_is_scored() {
        let mut rng = rng();
        let rounds = rounds_for(2);
        let mut session = NBackSession::new(config(2, rounds), &mut rng);
        let summary = play(&mut session, &mut rng, |_, _| false);
        for channel in Channel::ALL {
            let c = summary.score.channel(channel);
            assert_eq!(c.correct() + c.wrong(), rounds - 2, "{channel:?}");
        }
        assert_eq!(session.round(), rounds - 1);
    }

    #[test]
    fn perfect_player_scores_100() {
        let mut rng = rng();
        let mut session = NBackSession::new(config(3, 60), &mut rng);
        let summary = play(&mut session, &mut rng, |s, ch| s.is_match(s.round(), ch));
        let total = summary.total();
        assert!(total.true_pos > 0);
        assert_eq!(total.wrong(), 0);
        assert_eq!(total.f1_percent(), 100);
    }

    #[test]
    fn spamming_every_answer_is_penalized() {
        let mut rng = rng();
        let mut session = NBackSession::new(config(2, 200), &mut rng);
        let summary = play(&mut session, &mut rng, |_, _| true);
        // tp ≈ 25%, fp ≈ 75% of rounds → F1 = 2·.25 / (2·.25 + .75) = 0.4
        assert!(summary.total().f1_percent() < 50);
    }

    /// Advances a [`scripted`] session, replacing the generated cue's
    /// position with the scripted one.
    fn advance_scripted(
        session: &mut NBackSession,
        rng: &mut StdRng,
        positions: &[Position],
    ) -> Step {
        let step = session.advance(rng);
        if let Step::Next(_) = step {
            let round = session.round();
            session.history[round].position = positions[round];
        }
        step
    }

    #[test]
    fn warm_up_answers_are_ignored() {
        let positions = [Position::Center; 3];
        let mut session = scripted(2, &positions);
        session.history.truncate(1);
        session.answers.truncate(1);
        let mut rng = rng();

        session.answer(Channel::Position);
        advance_scripted(&mut session, &mut rng, &positions);
        session.answer(Channel::Position);
        advance_scripted(&mut session, &mut rng, &positions);
        assert_eq!(
            session.score().channel(Channel::Position),
            Confusion::default()
        );

        session.answer(Channel::Position);
        let Step::Finished(summary) = advance_scripted(&mut session, &mut rng, &positions) else {
            panic!("three rounds should finish the game");
        };
        let c = summary.total();
        assert_eq!((c.true_pos, c.correct() + c.wrong()), (1, 1));
    }

    #[test]
    fn answers_only_count_for_the_current_round() {
        use Position::*;
        let positions = [Center, Center, TopLeft];
        let mut session = scripted(1, &positions);
        session.history.truncate(1);
        session.answers.truncate(1);
        let mut rng = rng();

        advance_scripted(&mut session, &mut rng, &positions); // round 0: warm-up
        session.answer(Channel::Position); // round 1 matches round 0
        advance_scripted(&mut session, &mut rng, &positions);
        assert!(session.answers().is_empty(), "answers reset each round");
        let Step::Finished(summary) = advance_scripted(&mut session, &mut rng, &positions) else {
            panic!("expected the end of the game");
        };
        let c = summary.total();
        assert_eq!((c.true_pos, c.true_neg, c.wrong()), (1, 1, 0));
    }

    #[test]
    fn disabled_channels_are_neither_answered_nor_scored() {
        let mut rng = rng();
        let channels = [Channel::Sound].into_iter().collect();
        let mut session = NBackSession::new(
            SessionConfig {
                channels,
                ..config(1, 10)
            },
            &mut rng,
        );
        assert!(!session.answer(Channel::Color));
        assert!(session.answer(Channel::Sound));
        let summary = play(&mut session, &mut rng, |_, _| true);
        assert_eq!(summary.score.channel(Channel::Color), Confusion::default());
        let sound = summary.score.channel(Channel::Sound);
        assert_eq!(sound.correct() + sound.wrong(), 9);
    }

    #[test]
    fn advancing_a_finished_game_is_stable() {
        let mut rng = rng();
        let mut session = NBackSession::new(config(1, 2), &mut rng);
        assert!(matches!(session.advance(&mut rng), Step::Next(_)));
        let first = session.advance(&mut rng);
        assert!(matches!(first, Step::Finished(_)));
        assert!(session.finished);
        assert!(!session.answer(Channel::Position));
        assert_eq!(session.advance(&mut rng), first);
    }

    #[test]
    fn same_seed_same_game() {
        let cues = |seed| {
            let mut rng = StdRng::seed_from_u64(seed);
            let mut session = NBackSession::new(config(2, 30), &mut rng);
            let mut cues = vec![session.current_cue()];
            while let Step::Next(cue) = session.advance(&mut rng) {
                cues.push(cue);
            }
            cues
        };
        assert_eq!(cues(5), cues(5));
        assert_ne!(cues(5), cues(6));
    }
}
