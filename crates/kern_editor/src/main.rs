use egui_wgpu::{Renderer as EguiRenderer, ScreenDescriptor};
use egui_winit::State as EguiWinitState;
use glam::{Quat, Vec3};
use kern_renderer::{Box3D, Camera, Cube, Light, Renderer, Scene, TextureSource, Transform};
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

const SCENE_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;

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
    egui_ctx: egui::Context,
    egui_state: Option<EguiWinitState>,
    egui_renderer: Option<EguiRenderer>,
    scene_texture_view: Option<wgpu::TextureView>,
    scene_texture_size: [u32; 2],
    scene_texture_id: Option<egui::TextureId>,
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
            egui_ctx: egui::Context::default(),
            egui_state: None,
            egui_renderer: None,
            scene_texture_view: None,
            scene_texture_size: [0, 0],
            scene_texture_id: None,
        }
    }
}

impl EditorHost {
    fn ensure_scene_texture(&mut self, width: u32, height: u32) {
        let w = width.max(1);
        let h = height.max(1);
        if self.scene_texture_size == [w, h] && self.scene_texture_id.is_some() {
            return;
        }
        let (Some(device), Some(egui_renderer)) =
            (self.device.as_ref(), self.egui_renderer.as_mut())
        else {
            return;
        };

        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("editor_scene_offscreen"),
            size: wgpu::Extent3d {
                width: w,
                height: h,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: SCENE_FORMAT,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        });
        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());

        let tex_id = match self.scene_texture_id {
            Some(existing_id) => {
                egui_renderer.update_egui_texture_from_wgpu_texture(
                    device,
                    &view,
                    wgpu::FilterMode::Linear,
                    existing_id,
                );
                existing_id
            }
            None => egui_renderer.register_native_texture(
                device,
                &view,
                wgpu::FilterMode::Linear,
            ),
        };

        if let Some(scene_renderer) = self.scene_renderer.as_mut() {
            scene_renderer.set_viewport_size(device, w, h);
        }

        self.scene_texture_view = Some(view);
        self.scene_texture_size = [w, h];
        self.scene_texture_id = Some(tex_id);
    }

    fn render_frame(&mut self) {
        let elapsed = self.start_time.elapsed().as_secs_f32();
        self.app.update(elapsed);

        let Some(window) = self.window.as_ref() else {
            return;
        };

        let raw_input = {
            let Some(egui_state) = self.egui_state.as_mut() else {
                return;
            };
            egui_state.take_egui_input(window)
        };
        let pixels_per_point = window.scale_factor() as f32;

        let mut desired_vp = self.scene_texture_size;
        let draw_tex_id = self.scene_texture_id;
        let mut viewport_rect = egui::Vec2::new(1.0, 1.0);

        let full_output = self.egui_ctx.run(raw_input, |ctx| {
            // Side panel: Explorer (currently empty)
            egui::SidePanel::left("explorer_panel")
                .default_width(240.0)
                .resizable(true)
                .show(ctx, |ui| {
                    ui.heading("Explorer");
                    ui.separator();
                });

            // Main panel: Scene viewport
            egui::CentralPanel::default().show(ctx, |ui| {
                ui.heading("Scene");
                ui.separator();

                let avail = ui.available_size();
                if avail.x > 1.0 && avail.y > 1.0 {
                    viewport_rect = avail;
                    let w = (avail.x * pixels_per_point).max(1.0) as u32;
                    let h = (avail.y * pixels_per_point).max(1.0) as u32;
                    desired_vp = [w, h];
                }

                if let Some(id) = draw_tex_id {
                    let sized = egui::load::SizedTexture::new(id, viewport_rect);
                    ui.add(egui::Image::new(sized));
                }
            });
        });

        self.ensure_scene_texture(desired_vp[0], desired_vp[1]);

        let (Some(device), Some(queue)) = (self.device.as_ref(), self.queue.as_ref()) else {
            return;
        };

        if let (Some(scene_renderer), Some(target_view)) = (
            self.scene_renderer.as_mut(),
            self.scene_texture_view.as_ref(),
        ) {
            scene_renderer.render_to_view(
                device,
                queue,
                &self.app.scene,
                target_view,
                self.scene_texture_size[0],
                self.scene_texture_size[1],
            );
        }

        let (Some(surface), Some(config), Some(egui_renderer)) = (
            self.surface.as_ref(),
            self.surface_config.as_ref(),
            self.egui_renderer.as_mut(),
        ) else {
            return;
        };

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

        let screen_descriptor = ScreenDescriptor {
            size_in_pixels: [config.width, config.height],
            pixels_per_point,
        };

        let primitives = self
            .egui_ctx
            .tessellate(full_output.shapes, pixels_per_point);

        for (id, image_delta) in &full_output.textures_delta.set {
            egui_renderer.update_texture(device, queue, *id, image_delta);
        }

        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("editor_egui_encoder"),
        });

        let user_cmd_bufs = egui_renderer.update_buffers(
            device,
            queue,
            &mut encoder,
            &primitives,
            &screen_descriptor,
        );

        {
            let egui_pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("egui_surface_pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &surface_view,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
            });
            let mut egui_pass = egui_pass.forget_lifetime();
            egui_renderer.render(&mut egui_pass, &primitives, &screen_descriptor);
        }

        for id in &full_output.textures_delta.free {
            egui_renderer.free_texture(id);
        }

        queue.submit(user_cmd_bufs.into_iter().chain(std::iter::once(encoder.finish())));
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

        let scene_renderer = Renderer::new(&device, &queue, SCENE_FORMAT, 1, 1);

        let egui_state = EguiWinitState::new(
            self.egui_ctx.clone(),
            egui::ViewportId::ROOT,
            &window,
            Some(window.scale_factor() as f32),
            None,
            None,
        );
        let egui_renderer = EguiRenderer::new(&device, format, None, 1, false);

        self.window = Some(window);
        self.instance = Some(instance);
        self.device = Some(device);
        self.queue = Some(queue);
        self.surface = Some(surface);
        self.surface_config = Some(config);
        self.scene_renderer = Some(scene_renderer);
        self.egui_state = Some(egui_state);
        self.egui_renderer = Some(egui_renderer);
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        _window_id: WindowId,
        event: WindowEvent,
    ) {
        if let (Some(window), Some(egui_state)) = (self.window.as_ref(), self.egui_state.as_mut()) {
            let _ = egui_state.on_window_event(window, &event);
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
