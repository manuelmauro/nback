use bevy::prelude::*;

#[derive(Clone, Copy, Default, Eq, PartialEq, Debug, Hash, States)]
pub enum AppState {
    #[default]
    AssetLoading,
    Menu,
    /// The illustrated "How to play" steps.
    Tutorial,
    Game,
    /// The chart of past games.
    Progress,
}
