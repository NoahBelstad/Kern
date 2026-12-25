use std::future::Future;
use std::pin::pin;
use std::sync::Arc;
use std::task::{Context, Poll, Wake, Waker};
use winit::application::ApplicationHandler;
use winit::dpi::PhysicalSize;
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, EventLoop};
use winit::window::{Window, WindowId};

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

pub(crate) fn next_surface_size(new_size: PhysicalSize<u32>) -> Option<[u32; 2]> {
    if new_size.width == 0 || new_size.height == 0 {
        return None;
    }
    Some([new_size.width.max(1), new_size.height.max(1)])
}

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

pub struct GraphicsContext {
    pub window: Arc<Window>,
    #[allow(dead_code)]
    instance: wgpu::Instance,
    pub device: wgpu::Device,
    pub queue: wgpu::Queue,
    surface: wgpu::Surface<'static>,
    pub config: wgpu::SurfaceConfiguration,
}

impl GraphicsContext {
    pub fn new(event_loop: &ActiveEventLoop, window_cfg: WindowConfig) -> Self {
        let attrs = Window::default_attributes().with_title(window_cfg.title);
        let window = Arc::new(
            event_loop
                .create_window(attrs)
                .expect("failed to create window"),
        );

        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
            backends: wgpu::Backends::all(),
            ..Default::default()
        });

        let surface = instance
            .create_surface(window.clone())
            .expect("failed to create surface");

        let adapter = block_on_local(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            compatible_surface: Some(&surface),
            force_fallback_adapter: false,
        }))
        .expect("no suitable GPU adapter found");

        let (device, queue) = block_on_local(adapter.request_device(
            &wgpu::DeviceDescriptor {
                label: Some("Editor Device"),
                required_features: wgpu::Features::empty(),
                required_limits: wgpu::Limits::default(),
                memory_hints: Default::default(),
            },
            None,
        ))
        .expect("failed to create device");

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

        Self {
            window,
            instance,
            device,
            queue,
            surface,
            config,
        }
    }

    pub fn resize(&mut self, new_size: PhysicalSize<u32>) {
        let Some([w, h]) = next_surface_size(new_size) else {
            return;
        };
        self.config.width = w;
        self.config.height = h;
        self.surface.configure(&self.device, &self.config);
    }

    pub fn surface_format(&self) -> wgpu::TextureFormat {
        self.config.format
    }

    pub fn surface_size(&self) -> [u32; 2] {
        [self.config.width, self.config.height]
    }

    pub fn acquire_current_texture(&mut self) -> Option<wgpu::SurfaceTexture> {
        match self.surface.get_current_texture() {
            Ok(frame) => Some(frame),
            Err(wgpu::SurfaceError::Outdated | wgpu::SurfaceError::Lost) => {
                self.surface.configure(&self.device, &self.config);
                None
            }
            Err(e) => {
                eprintln!("surface error: {e:?}");
                None
            }
        }
    }
}

pub trait WindowHost {
    fn on_ready(&mut self, gfx: &GraphicsContext);
    fn on_window_event(&mut self, gfx: &GraphicsContext, event: &WindowEvent);
    fn on_redraw(&mut self, gfx: &mut GraphicsContext);
}

struct WindowRunner<H: WindowHost> {
    config: WindowConfig,
    host: H,
    gfx: Option<GraphicsContext>,
}

impl<H: WindowHost> ApplicationHandler for WindowRunner<H> {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.gfx.is_some() {
            return;
        }
        let cfg = WindowConfig {
            title: self.config.title.clone(),
        };
        let gfx = GraphicsContext::new(event_loop, cfg);
        self.host.on_ready(&gfx);
        self.gfx = Some(gfx);
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        _window_id: WindowId,
        event: WindowEvent,
    ) {
        let Some(gfx) = self.gfx.as_mut() else {
            return;
        };

        self.host.on_window_event(gfx, &event);

        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::Resized(new_size) => {
                gfx.resize(new_size);
            }
            WindowEvent::RedrawRequested => {
                self.host.on_redraw(gfx);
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

pub fn run_window<H: WindowHost>(config: WindowConfig, host: H) {
    let event_loop = EventLoop::new().expect("failed to create event loop");
    let mut runner = WindowRunner {
        config,
        host,
        gfx: None,
    };
    let _ = event_loop.run_app(&mut runner);
}

#[cfg(test)]
mod tests {
    use super::*;

    struct YieldOnceFuture {
        yielded: bool,
    }

    impl Future for YieldOnceFuture {
        type Output = u32;

        fn poll(mut self: std::pin::Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
            if !self.yielded {
                self.yielded = true;
                cx.waker().wake_by_ref();
                Poll::Pending
            } else {
                Poll::Ready(42)
            }
        }
    }

    #[test]
    fn window_config_default_has_kern_engine_title() {
        let cfg = WindowConfig::default();
        assert_eq!(cfg.title, "Kern Engine");
    }

    #[test]
    fn next_surface_size_rejects_zero_dimensions() {
        assert_eq!(next_surface_size(PhysicalSize::new(0, 600)), None);
        assert_eq!(next_surface_size(PhysicalSize::new(800, 0)), None);
        assert_eq!(next_surface_size(PhysicalSize::new(0, 0)), None);
        assert_eq!(
            next_surface_size(PhysicalSize::new(1280, 720)),
            Some([1280, 720])
        );
    }

    #[test]
    fn block_on_local_resolves_immediate_and_yielding_futures() {
        assert_eq!(block_on_local(async { "ready" }), "ready");
        assert_eq!(block_on_local(YieldOnceFuture { yielded: false }), 42);
    }
}
