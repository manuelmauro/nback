/// One stimulus dimension the player has to track.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Channel {
    #[default]
    Position,
    Color,
    Shape,
    Sound,
}

impl Channel {
    pub const ALL: [Channel; 4] = [
        Channel::Position,
        Channel::Color,
        Channel::Shape,
        Channel::Sound,
    ];

    /// Stable index into per-channel arrays (and the order of [`Self::ALL`]).
    pub const fn index(self) -> usize {
        self as usize
    }

    /// Human-readable name shown in the UI.
    pub const fn label(self) -> &'static str {
        match self {
            Channel::Position => "Position",
            Channel::Color => "Color",
            Channel::Shape => "Shape",
            Channel::Sound => "Sound",
        }
    }
}

/// A set of [`Channel`]s, e.g. the channels enabled for a game or the
/// channels the player marked as matching in a round.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct ChannelSet([bool; 4]);

impl ChannelSet {
    pub const ALL: ChannelSet = ChannelSet([true; 4]);
    pub const EMPTY: ChannelSet = ChannelSet([false; 4]);

    /// A set from one flag per channel, in [`Channel::ALL`] order.
    pub const fn from_flags(flags: [bool; 4]) -> ChannelSet {
        ChannelSet(flags)
    }

    pub const fn contains(self, channel: Channel) -> bool {
        self.0[channel.index()]
    }

    pub fn set(&mut self, channel: Channel, enabled: bool) {
        self.0[channel.index()] = enabled;
    }

    pub fn insert(&mut self, channel: Channel) {
        self.set(channel, true);
    }

    /// One bit per channel, bit `i` for `Channel::ALL[i]`; how the set is
    /// stored.
    pub fn bits(self) -> u8 {
        self.0
            .iter()
            .enumerate()
            .fold(0, |bits, (i, &on)| bits | (u8::from(on) << i))
    }

    /// The inverse of [`Self::bits`]; higher bits are ignored.
    pub fn from_bits(bits: u8) -> ChannelSet {
        ChannelSet(std::array::from_fn(|i| bits & (1 << i) != 0))
    }

    pub fn is_empty(self) -> bool {
        self == Self::EMPTY
    }

    /// The channels in this set, in [`Channel::ALL`] order.
    pub fn iter(self) -> impl Iterator<Item = Channel> {
        Channel::ALL.into_iter().filter(move |&c| self.contains(c))
    }
}

impl FromIterator<Channel> for ChannelSet {
    fn from_iter<I: IntoIterator<Item = Channel>>(iter: I) -> Self {
        let mut set = ChannelSet::EMPTY;
        for channel in iter {
            set.insert(channel);
        }
        set
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bits_round_trip() {
        for bits in 0..16 {
            assert_eq!(ChannelSet::from_bits(bits).bits(), bits);
        }
        assert_eq!(ChannelSet::ALL.bits(), 0b1111);
        let colour_and_sound: ChannelSet = [Channel::Color, Channel::Sound].into_iter().collect();
        assert_eq!(colour_and_sound.bits(), 0b1010);
    }

    #[test]
    fn index_matches_all_order() {
        for (i, channel) in Channel::ALL.into_iter().enumerate() {
            assert_eq!(channel.index(), i);
        }
    }

    #[test]
    fn set_operations() {
        let mut set = ChannelSet::EMPTY;
        assert!(set.is_empty());
        set.insert(Channel::Shape);
        set.insert(Channel::Position);
        assert_eq!(set.iter().count(), 2);
        assert!(set.contains(Channel::Shape) && !set.contains(Channel::Color));
        assert_eq!(
            set.iter().collect::<Vec<_>>(),
            [Channel::Position, Channel::Shape]
        );
        set.set(Channel::Shape, false);
        assert_eq!(set, [Channel::Position].into_iter().collect());
        assert_eq!(ChannelSet::ALL.iter().count(), 4);
    }
}
