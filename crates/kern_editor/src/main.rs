use glam::{Quat, Vec3};
use kern_renderer::{Box3D, Camera, Cube, Light, Renderer, Scene, TextureSource, Transform};
use kern_ui::{EditorUi, VIEWPORT_FORMAT};
use kern_window::{GraphicsContext, WindowConfig};
use std::time::Instant;
use winit::application::ApplicationHandler;
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, EventLoop};
use winit::window::WindowId;

const ORBIT_RADIUS: f32 = 14.0;
const ORBIT_HEIGHT: f32 = 7.0;
const ORBIT_SPEED_RAD_PER_SEC: f32 = 0.35;

const FLOOR_WIDTH: f32 = 80.0;
const FLOOR_THICKNESS: f32 = 0.2;
const FLOOR_DEPTH: f32 = 80.0;

const CUBE_SIZE: f32 = 1.0;
const CUBE_LIFT_Y: f32 = 0.0;
const FLOOR_TOP_Y: f32 = 0.0;

struct EditorApp {
    scene: Scene,
    cube_id: usize,
    cube_base_y: f32,
}

impl Default for EditorApp {
    fn default() -> Self {
        let mut scene = Scene::new();

        let cube_base_y = FLOOR_TOP_Y + CUBE_SIZE * 0.5 + CUBE_LIFT_Y;
        let light_pos = Vec3::new(10.0, 18.0, 10.0);

        scene.camera = Camera {
            eye: Vec3::new(ORBIT_RADIUS, ORBIT_HEIGHT, 0.0),
            target: Vec3::new(0.0, cube_base_y, 0.0),
            zfar: 300.0,
            ..Camera::default()
        };

        scene.set_light(Light {
            position: light_pos,
            color: Vec3::new(1.0, 0.96, 0.88),
            intensity: 14.0,
            shadows_enabled: true,
        });

        let tex = TextureSource::DefaultCrate;

        scene.add_mesh(
            Box3D::mesh(FLOOR_WIDTH, FLOOR_THICKNESS, FLOOR_DEPTH),
            tex.clone(),
            Transform {
                position: Vec3::new(0.0, FLOOR_TOP_Y - FLOOR_THICKNESS * 0.5, 0.0),
                rotation: Quat::IDENTITY,
                scale: Vec3::ONE,
            },
        );

        let initial_cube_pos = Vec3::new(0.0, cube_base_y, 0.0);
        let cube_id = scene.add_mesh(
            Cube::mesh(),
            tex,
            Transform {
                position: initial_cube_pos,
                rotation: Quat::IDENTITY,
                scale: Vec3::splat(CUBE_SIZE),
            },
        );

        Self {
            scene,
            cube_id,
            cube_base_y,
        }
    }
}

impl EditorApp {
    fn update(&mut self, elapsed_secs: f32) {
        let angle = elapsed_secs * ORBIT_SPEED_RAD_PER_SEC;
        self.scene.camera.eye = Vec3::new(
            angle.cos() * ORBIT_RADIUS,
            ORBIT_HEIGHT,
            angle.sin() * ORBIT_RADIUS,
        );

        let cube_x = (elapsed_secs * 0.8).sin() * 4.0;
        if let Some(obj) = self.scene.object_mut(self.cube_id) {
            obj.transform.position = Vec3::new(cube_x, self.cube_base_y, 0.0);
        }
    }
}

struct EditorHost {
    app: EditorApp,
    start_time: Instant,
    gfx: Option<GraphicsContext>,
    scene_renderer: Option<Renderer>,
    ui: Option<EditorUi>,
}

impl Default for EditorHost {
    fn default() -> Self {
        Self {
            app: EditorApp::default(),
            start_time: Instant::now(),
            gfx: None,
            scene_renderer: None,
            ui: None,
        }
    }
}

impl EditorHost {
    fn render_frame(&mut self) {
        let elapsed = self.start_time.elapsed().as_secs_f32();
        self.app.update(elapsed);

        let (Some(gfx), Some(scene_renderer), Some(ui)) = (
            self.gfx.as_mut(),
            self.scene_renderer.as_mut(),
            self.ui.as_mut(),
        ) else {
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

impl ApplicationHandler for EditorHost {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.gfx.is_some() {
            return;
        }
        let cfg = WindowConfig {
            title: "Kern Engine - Ground & Cube".to_string(),
        };
        let gfx = GraphicsContext::new(event_loop, cfg);
        let scene_renderer = Renderer::new(&gfx.device, &gfx.queue, VIEWPORT_FORMAT, 1, 1);
        let ui = EditorUi::new(&gfx.window, &gfx.device, gfx.surface_format());

        self.gfx = Some(gfx);
        self.scene_renderer = Some(scene_renderer);
        self.ui = Some(ui);
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        _window_id: WindowId,
        event: WindowEvent,
    ) {
        if let (Some(gfx), Some(ui)) = (self.gfx.as_ref(), self.ui.as_mut()) {
            let _ = ui.on_window_event(&gfx.window, &event);
        }

        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::Resized(new_size) => {
                if let Some(gfx) = self.gfx.as_mut() {
                    gfx.resize(new_size);
                }
            }
            WindowEvent::RedrawRequested => {
                self.render_frame();
            }
            _ => {}
        }
    }

    fn about_to_wait(&mut self, _event_loop: &ActiveEventLoop) {
        if let Some(gfx) = self.gfx.as_ref() {
            gfx.window.request_redraw();
        }
    }
}

fn main() {
    let event_loop = EventLoop::new().expect("create event loop");
    let mut host = EditorHost::default();
    let _ = event_loop.run_app(&mut host);
}
