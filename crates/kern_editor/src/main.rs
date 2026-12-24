use glam::{Quat, Vec3};
use kern_renderer::{Box3D, Camera, Cube, Light, Renderer, Scene, TextureSource, Transform};
use kern_ui::{EditorUi, VIEWPORT_FORMAT};
use kern_window::WindowConfig;
use std::future::Future;
use std::pin::pin;
use std::sync::Arc;
use std::task::{Context, Poll, Wake, Waker};
use std::time::Instant;
use winit::application::ApplicationHandler;
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, EventLoop};
use winit::window::{Window, WindowId};

struct NoopWaker;
impl Wake for NoopWaker {
    fn wake(self: Arc<Self>) {}
    fn wake_by_ref(self: &Arc<Self>) {}
}

fn block_on_local<F: Future>(fut: F) -> F::Output {
    let mut fut = pin!(fut);
    let waker = Waker::from(Arc::new(NoopWaker));
    let mut cx = Context::from_waker(&waker);
    loop {
        match fut.as_mut().poll(&mut cx) {
            Poll::Ready(val) => return val,
            Poll::Pending => std::hint::spin_loop(),
        }
    }
}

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
    window: Option<Arc<Window>>,
    instance: Option<wgpu::Instance>,
    device: Option<wgpu::Device>,
    queue: Option<wgpu::Queue>,
    surface: Option<wgpu::Surface<'static>>,
    surface_config: Option<wgpu::SurfaceConfiguration>,
    scene_renderer: Option<Renderer>,
    ui: Option<EditorUi>,
}

impl Default for EditorHost {
    fn default() -> Self {
        Self {
            app: EditorApp::default(),
            start_time: Instant::now(),
            window: None,
            instance: None,
            device: None,
            queue: None,
            surface: None,
            surface_config: None,
            scene_renderer: None,
            ui: None,
        }
    }
}

impl EditorHost {
    fn render_frame(&mut self) {
        let elapsed = self.start_time.elapsed().as_secs_f32();
        self.app.update(elapsed);

        let (Some(window), Some(device), Some(queue), Some(surface), Some(config), Some(ui)) = (
            self.window.as_ref(),
            self.device.as_ref(),
            self.queue.as_ref(),
            self.surface.as_ref(),
            self.surface_config.as_ref(),
            self.ui.as_mut(),
        ) else {
            return;
        };

        let plan = ui.build_frame(window);
        ui.prepare_viewports(device, &plan);

        let vp_size = ui.scene_viewport.size();
        if let Some(scene_renderer) = self.scene_renderer.as_mut() {
            scene_renderer.render_to_view(
                device,
                queue,
                &self.app.scene,
                ui.scene_viewport.view(),
                vp_size[0],
                vp_size[1],
            );
        }

        let frame = match surface.get_current_texture() {
            Ok(frame) => frame,
            Err(wgpu::SurfaceError::Outdated | wgpu::SurfaceError::Lost) => {
                surface.configure(device, config);
                return;
            }
            Err(e) => {
                eprintln!("surface error: {e:?}");
                return;
            }
        };
        let surface_view = frame
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());

        ui.render_to_surface(
            device,
            queue,
            &surface_view,
            [config.width, config.height],
            plan,
        );
        frame.present();
    }
}

impl ApplicationHandler for EditorHost {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_some() {
            return;
        }
        let cfg = WindowConfig {
            title: "Kern Engine - Ground & Cube".to_string(),
        };
        let attrs = Window::default_attributes().with_title(cfg.title);
        let window = Arc::new(event_loop.create_window(attrs).expect("create window"));

        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
            backends: wgpu::Backends::all(),
            ..Default::default()
        });
        let surface = instance.create_surface(window.clone()).expect("create surface");
        let adapter = block_on_local(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            compatible_surface: Some(&surface),
            force_fallback_adapter: false,
        }))
        .expect("request adapter");

        let (device, queue) = block_on_local(adapter.request_device(
            &wgpu::DeviceDescriptor {
                label: Some("Editor Device"),
                required_features: wgpu::Features::empty(),
                required_limits: wgpu::Limits::default(),
                memory_hints: Default::default(),
            },
            None,
        ))
        .expect("request device");

        let size = window.inner_size();
        let caps = surface.get_capabilities(&adapter);
        let format = caps
            .formats
            .iter()
            .copied()
            .find(|f| f.is_srgb())
            .unwrap_or(caps.formats[0]);

        let config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format,
            width: size.width.max(1),
            height: size.height.max(1),
            present_mode: wgpu::PresentMode::Fifo,
            alpha_mode: caps.alpha_modes[0],
            view_formats: vec![],
            desired_maximum_frame_latency: 2,
        };
        surface.configure(&device, &config);

        let scene_renderer = Renderer::new(&device, &queue, VIEWPORT_FORMAT, 1, 1);
        let ui = EditorUi::new(&window, &device, format);

        self.window = Some(window);
        self.instance = Some(instance);
        self.device = Some(device);
        self.queue = Some(queue);
        self.surface = Some(surface);
        self.surface_config = Some(config);
        self.scene_renderer = Some(scene_renderer);
        self.ui = Some(ui);
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        _window_id: WindowId,
        event: WindowEvent,
    ) {
        if let (Some(window), Some(ui)) = (self.window.as_ref(), self.ui.as_mut()) {
            let _ = ui.on_window_event(window, &event);
        }

        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::Resized(new_size) => {
                if let (Some(surface), Some(device), Some(config)) = (
                    self.surface.as_ref(),
                    self.device.as_ref(),
                    self.surface_config.as_mut(),
                ) {
                    if new_size.width > 0 && new_size.height > 0 {
                        config.width = new_size.width;
                        config.height = new_size.height;
                        surface.configure(device, config);
                    }
                }
            }
            WindowEvent::RedrawRequested => {
                self.render_frame();
            }
            _ => {}
        }
    }

    fn about_to_wait(&mut self, _event_loop: &ActiveEventLoop) {
        if let Some(window) = self.window.as_ref() {
            window.request_redraw();
        }
    }
}

fn main() {
    let event_loop = EventLoop::new().expect("create event loop");
    let mut host = EditorHost::default();
    let _ = event_loop.run_app(&mut host);
}
