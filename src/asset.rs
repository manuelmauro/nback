use bevy::prelude::*;
use bevy_asset_loader::asset_collection::AssetCollection;
use bevy_kira_audio::AudioSource;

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
            "embedded://audio/c.ogg",
            "embedded://audio/h.ogg",
            "embedded://audio/k.ogg",
            "embedded://audio/l.ogg",
            "embedded://audio/q.ogg",
            "embedded://audio/r.ogg",
            "embedded://audio/s.ogg",
            "embedded://audio/t.ogg",
        ),
        collection(typed)
    )]
    letters: Vec<Handle<AudioSource>>,
}

impl AudioAssets {
    pub fn letter(&self, letter: Letter) -> Handle<AudioSource> {
        self.letters[letter.index()].clone()
    }
}
