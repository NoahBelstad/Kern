use kern_types::WindowConfig;
use std::borrow::Cow;
use std::sync::Arc;
use wgpu::{
    Adapter, CurrentSurfaceTexture, Device, Instance, PipelineCompilationOptions,
    PipelineLayoutDescriptor, PresentMode, Queue, RenderPipeline, RenderPipelineDescriptor,
    Surface, SurfaceConfiguration, TextureUsages,
};
use winit::application::ApplicationHandler;
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, EventLoop};
use winit::window::{Window, WindowId};

#[derive(Debug, Clone)]
pub struct ManagedWindowState {
    pub config: WindowConfig,
}

pub struct GpuContext<'a> {
    pub instance: Instance,
    pub surface: Surface<'a>,
    pub adapter: Adapter,
    pub device: Device,
    pub queue: Queue,
    pub config: SurfaceConfiguration,
    pub window_state: ManagedWindowState,
    pub pipeline: RenderPipeline,
}

impl<'a> GpuContext<'a> {
    pub fn resize(&mut self, width: u32, height: u32) {
        if width == 0 || height == 0 {
            return;
        }
        self.window_state.config.width = width;
        self.window_state.config.height = height;
        self.config.width = width;
        self.config.height = height;
        self.surface.configure(&self.device, &self.config);
    }
}

pub struct WindowManager {
    config: WindowConfig,
    on_app_ready: Option<Box<dyn FnOnce(&mut GpuContext<'static>)>>,
}

impl WindowManager {
    pub fn new(config: WindowConfig) -> Self {
        Self {
            config,
            on_app_ready: None,
        }
    }

    pub fn with_title(mut self, title: impl Into<String>) -> Self {
        self.config.title = title.into();
        self
    }

    pub fn with_size(mut self, width: u32, height: u32) -> Self {
        self.config.width = width;
        self.config.height = height;
        self
    }

    pub fn with_app<F>(mut self, f: F) -> Self
    where
        F: FnOnce(&mut GpuContext<'static>) + 'static,
    {
        self.on_app_ready = Some(Box::new(f));
        self
    }

    pub fn run(self) {
        let event_loop = EventLoop::new().expect("failed to create event loop");
        let mut runner = WindowRunner {
            config: self.config,
            on_app_ready: self.on_app_ready,
            window: None,
            gpu: None,
        };
        event_loop.run_app(&mut runner).expect("event loop failed");
    }
}

struct WindowRunner {
    config: WindowConfig,
    on_app_ready: Option<Box<dyn FnOnce(&mut GpuContext<'static>)>>,
    window: Option<Arc<Window>>,
    gpu: Option<GpuContext<'static>>,
}

impl ApplicationHandler for WindowRunner {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_some() {
            return;
        }

        let attrs = Window::default_attributes()
            .with_title(self.config.title.clone())
            .with_inner_size(winit::dpi::LogicalSize::new(
                self.config.width,
                self.config.height,
            ))
            .with_resizable(self.config.resizable);

        let window = Arc::new(
            event_loop
                .create_window(attrs)
                .expect("failed to create window"),
        );

        let gpu = pollster::block_on(init_wgpu(window.clone(), self.config.clone()));
        self.window = Some(window.clone());
        self.gpu = Some(gpu);

        if let (Some(setup), Some(gpu)) = (self.on_app_ready.take(), self.gpu.as_mut()) {
            setup(gpu);
        }

        window.request_redraw();
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        _window_id: WindowId,
        event: WindowEvent,
    ) {
        match event {
            WindowEvent::CloseRequested => {
                event_loop.exit();
            }
            WindowEvent::Resized(new_size) => {
                if let Some(gpu) = self.gpu.as_mut() {
                    gpu.resize(new_size.width, new_size.height);
                }
                if let Some(window) = self.window.as_ref() {
                    window.request_redraw();
                }
            }
            WindowEvent::RedrawRequested => {
                if let (Some(window), Some(gpu)) = (self.window.as_ref(), self.gpu.as_mut()) {
                    render_frame(gpu);
                    window.request_redraw();
                }
            }
            _ => {}
        }
    }
}

async fn init_wgpu(window: Arc<Window>, window_cfg: WindowConfig) -> GpuContext<'static> {
    let instance = Instance::default();
    let surface = instance
        .create_surface(window.clone())
        .expect("failed to create surface");

    let adapter = instance
        .request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            compatible_surface: Some(&surface),
            force_fallback_adapter: false,
            apply_limit_buckets: false,
        })
        .await
        .expect("failed to find suitable GPU adapter");

    println!("WGPU Adapter: {:?}", adapter.get_info());

    let (device, queue) = adapter
        .request_device(&wgpu::DeviceDescriptor::default())
        .await
        .expect("failed to create wgpu device");

    let size = window.inner_size();
    let width = size.width.max(1);
    let height = size.height.max(1);

    let mut config = surface
        .get_default_config(&adapter, width, height)
        .expect("surface unsupported by adapter");
    config.usage = TextureUsages::RENDER_ATTACHMENT;
    config.present_mode = PresentMode::Fifo;
    surface.configure(&device, &config);

    let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("Kern Triangle Shader"),
        source: wgpu::ShaderSource::Wgsl(Cow::Borrowed(
            r#"
            @vertex
            fn vs_main(@builtin(vertex_index) in_vertex_idx: u32) -> @builtin(position) vec4<f32> {
                var pos = array<vec2<f32>, 3>(
                    vec2<f32>(0.0, 0.5),
                    vec2<f32>(-0.5, -0.5),
                    vec2<f32>(0.5, -0.5),
                );
                let p = pos[in_vertex_idx];
                return vec4<f32>(p, 0.0, 1.0);
            }

            @fragment
            fn fs_main() -> @location(0) vec4<f32> {
                return vec4<f32>(0.9, 0.35, 0.2, 1.0);
            }
            "#,
        )),
    });

    let pipeline_layout = device.create_pipeline_layout(&PipelineLayoutDescriptor {
        label: Some("Kern Triangle Pipeline Layout"),
        bind_group_layouts: &[],
        immediate_size: 0,
    });

    let pipeline = device.create_render_pipeline(&RenderPipelineDescriptor {
        label: Some("Kern Triangle Pipeline"),
        layout: Some(&pipeline_layout),
        vertex: wgpu::VertexState {
            module: &shader,
            entry_point: Some("vs_main"),
            buffers: &[],
            compilation_options: PipelineCompilationOptions::default(),
        },
        fragment: Some(wgpu::FragmentState {
            module: &shader,
            entry_point: Some("fs_main"),
            targets: &[Some(wgpu::ColorTargetState {
                format: config.format,
                blend: Some(wgpu::BlendState::REPLACE),
                write_mask: wgpu::ColorWrites::ALL,
            })],
            compilation_options: PipelineCompilationOptions::default(),
        }),
        primitive: wgpu::PrimitiveState::default(),
        depth_stencil: None,
        multisample: wgpu::MultisampleState::default(),
        multiview_mask: None,
        cache: None,
    });

    GpuContext {
        instance,
        surface,
        adapter,
        device,
        queue,
        config,
        window_state: ManagedWindowState { config: window_cfg },
        pipeline,
    }
}

fn render_frame(gpu: &mut GpuContext<'_>) {
    let output = match gpu.surface.get_current_texture() {
        CurrentSurfaceTexture::Success(frame) | CurrentSurfaceTexture::Suboptimal(frame) => frame,
        CurrentSurfaceTexture::Lost | CurrentSurfaceTexture::Outdated => {
            gpu.surface.configure(&gpu.device, &gpu.config);
            return;
        }
        other => {
            eprintln!("surface texture status: {other:?}");
            return;
        }
    };

    let view = output
        .texture
        .create_view(&wgpu::TextureViewDescriptor::default());

    let mut encoder = gpu
        .device
        .create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("Kern Frame Encoder"),
        });

    {
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("Kern Main Pass"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &view,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color {
                        r: 0.12,
                        g: 0.14,
                        b: 0.18,
                        a: 1.0,
                    }),
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });

        pass.set_pipeline(&gpu.pipeline);
        pass.draw(0..3, 0..1);
    }

    gpu.queue.submit(std::iter::once(encoder.finish()));
}
