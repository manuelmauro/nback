use crate::state::AppState;
use bevy::prelude::*;

pub struct SplashPlugin;

impl Plugin for SplashPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(AppState::AssetLoading), setup);
    }
}

fn setup(mut commands: Commands) {
    commands.spawn_scene(bsn! {
        DespawnOnExit::<AppState>(AppState::AssetLoading)
        Node {
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            width: percent(100),
            height: percent(100),
        }
        Children [
            ImageNode { image: "embedded://icon.png" }
            Node { width: px(200) }
        ]
    });
}
