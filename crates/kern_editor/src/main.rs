use glam::Vec3;
use kern_renderer::{Camera, Renderer, Scene};
use kern_ui::{EditorUi, VIEWPORT_FORMAT};
use kern_window::{run_window, GraphicsContext, WindowConfig, WindowHost};
use std::time::Instant;
use winit::event::WindowEvent;

const EDITOR_CAMERA_NAME: &str = "Editor Camera";
const INITIAL_CAMERA_EYE: Vec3 = Vec3::new(14.0, 7.0, 0.0);
const INITIAL_CAMERA_TARGET: Vec3 = Vec3::new(0.0, 0.5, 0.0);

struct EditorApp {
    pub editor_camera_name: String,
    pub scene: Scene,
}

impl Default for EditorApp {
    fn default() -> Self {
        let mut scene = Scene::new();
        scene.camera = Camera {
            eye: INITIAL_CAMERA_EYE,
            target: INITIAL_CAMERA_TARGET,
            zfar: 300.0,
            ..Camera::default()
        };

        Self {
            editor_camera_name: EDITOR_CAMERA_NAME.to_string(),
            scene,
        }
    }
}

impl EditorApp {
    fn update(&mut self, _elapsed_secs: f32) {}
}

struct EditorHost {
    app: EditorApp,
    start_time: Instant,
    scene_renderer: Option<Renderer>,
    ui: Option<EditorUi>,
}

impl Default for EditorHost {
    fn default() -> Self {
        Self {
            app: EditorApp::default(),
            start_time: Instant::now(),
            scene_renderer: None,
            ui: None,
        }
    }
}

impl WindowHost for EditorHost {
    fn on_ready(&mut self, gfx: &GraphicsContext) {
        let scene_renderer = Renderer::new(&gfx.device, &gfx.queue, VIEWPORT_FORMAT, 1, 1);
        let ui = EditorUi::new(&gfx.window, &gfx.device, gfx.surface_format());
        self.scene_renderer = Some(scene_renderer);
        self.ui = Some(ui);
    }

    fn on_window_event(&mut self, gfx: &GraphicsContext, event: &WindowEvent) {
        if let Some(ui) = self.ui.as_mut() {
            let _ = ui.on_window_event(&gfx.window, event);
        }
    }

    fn on_redraw(&mut self, gfx: &mut GraphicsContext) {
        let elapsed = self.start_time.elapsed().as_secs_f32();
        self.app.update(elapsed);

        let (Some(scene_renderer), Some(ui)) = (self.scene_renderer.as_mut(), self.ui.as_mut())
        else {
            return;
        };

        let plan = ui.build_frame(&gfx.window);
        ui.prepare_viewports(&gfx.device, &plan);

        let vp_size = ui.scene_viewport.size();
        scene_renderer.render_to_view(
            &gfx.device,
            &gfx.queue,
            &self.app.scene,
            ui.scene_viewport.view(),
            vp_size[0],
            vp_size[1],
        );

        let Some(frame) = gfx.acquire_current_texture() else {
            return;
        };
        let surface_view = frame
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());

        ui.render_to_surface(
            &gfx.device,
            &gfx.queue,
            &surface_view,
            gfx.surface_size(),
            plan,
        );
        frame.present();
    }
}

fn main() {
    let cfg = WindowConfig {
        title: "Kern Engine - Editor Camera".to_string(),
    };
    run_window(cfg, EditorHost::default());
}
