pub mod scene_explorer;

use bevy::prelude::*;
use kern_object::SceneAsset;
use scene_explorer::{SceneExplorerState, spawn_scene_explorer};

#[derive(Resource, Debug, Clone, Default)]
pub struct ActiveScene(pub SceneAsset);

pub struct KernUiPlugin;

impl Plugin for KernUiPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<SceneExplorerState>()
            .init_resource::<ActiveScene>()
            .add_systems(Startup, setup_scene_explorer);
    }
}

fn setup_scene_explorer(
    mut commands: Commands,
    active_scene: Res<ActiveScene>,
    state: Res<SceneExplorerState>,
) {
    commands.spawn(Camera2d);
    spawn_scene_explorer(&mut commands, &active_scene.0, &state);
}
