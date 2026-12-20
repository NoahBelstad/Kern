pub mod scene_explorer;

use kern_object::SceneAsset;
use kern_window::GpuContext;
use scene_explorer::{ExplorerIcons, SceneExplorerState};

#[derive(Debug, Clone, Default)]
pub struct ActiveScene(pub SceneAsset);

#[derive(Debug, Default)]
pub struct KernUiState {
    pub active_scene: ActiveScene,
    pub explorer_state: SceneExplorerState,
    pub icons: ExplorerIcons,
}

impl KernUiState {
    pub fn new(active_scene: ActiveScene) -> Self {
        Self {
            active_scene,
            explorer_state: SceneExplorerState::default(),
            icons: ExplorerIcons::load("../../assets"),
        }
    }

    pub fn setup(&mut self, _gpu: &GpuContext<'_>) {}
}
