use bevy::prelude::*;
use bevy_asset_loader::asset_collection::AssetCollection;
use bevy_seedling::prelude::AudioSample;

use crate::nback::Letter;

/// Loaded before the menu so it never appears without text. The UI refers
/// to the fonts by path (`theme::FONT`, `theme::FONT_DISPLAY`); these handles
/// keep them loaded.
#[derive(AssetCollection, Resource)]
pub struct UiAssets {
    #[asset(path = "embedded://fonts/Rajdhani-SemiBold.ttf")]
    _body: Handle<Font>,
    #[asset(path = "embedded://fonts/Rajdhani-Bold.ttf")]
    _display: Handle<Font>,
}

#[derive(AssetCollection, Resource)]
pub struct AudioAssets {
    /// One clip per [`Letter`], in declaration order.
    #[asset(
        paths(
            "embedded://audio/c.wav",
            "embedded://audio/h.wav",
            "embedded://audio/k.wav",
            "embedded://audio/l.wav",
            "embedded://audio/q.wav",
            "embedded://audio/r.wav",
            "embedded://audio/s.wav",
            "embedded://audio/t.wav",
        ),
        collection(typed)
    )]
    letters: Vec<Handle<AudioSample>>,
    #[asset(path = "embedded://audio/drift.ogg")]
    drift: Handle<AudioSample>,
}

impl AudioAssets {
    pub fn letter(&self, letter: Letter) -> Handle<AudioSample> {
        self.letters[letter.index()].clone()
    }

    pub fn soundtrack(&self) -> Handle<AudioSample> {
        self.drift.clone()
    }
}
