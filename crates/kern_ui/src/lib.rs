pub mod scene_explorer;

use bevy::prelude::*;
use kern_object::SceneAsset;
use scene_explorer::{ExplorerIcons, SceneExplorerState, spawn_scene_explorer};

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
    asset_server: Res<AssetServer>,
    active_scene: Res<ActiveScene>,
    state: Res<SceneExplorerState>,
) {
    let icons = ExplorerIcons::load(&asset_server);
    spawn_scene_explorer(&mut commands, &active_scene.0, &state, &icons);
    commands.insert_resource(icons);
}
