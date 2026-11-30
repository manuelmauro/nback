use bevy::prelude::*;
use bevy_asset_loader::asset_collection::AssetCollection;
use bevy_kira_audio::AudioSource;

use crate::nback::Letter;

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
