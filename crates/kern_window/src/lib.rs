use kern_renderer::Scene;

pub struct WindowConfig {
    pub title: String,
}

impl Default for WindowConfig {
    fn default() -> Self {
        Self {
            title: "Kern Engine".to_string(),
        }
    }
}

pub trait EngineApp {
    fn scene(&self) -> &Scene;
    fn scene_mut(&mut self) -> &mut Scene;
    fn update(&mut self, _elapsed_secs: f32) {}
}
