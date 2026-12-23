use kern_renderer::{Renderer, Scene};
use std::sync::Arc;
use std::time::Instant;
use winit::application::ApplicationHandler;
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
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

pub trait EngineApp {
    fn scene(&self) -> &Scene;
    fn scene_mut(&mut self) -> &mut Scene;
    fn update(&mut self, _elapsed_secs: f32) {}
}

struct Runner<A: EngineApp> {
    config: WindowConfig,
    app: A,
    window: Option<Arc<Window>>,
    renderer: Option<Renderer>,
    start_time: Instant,
}

impl<A: EngineApp> Runner<A> {
    fn new(config: WindowConfig, app: A) -> Self {
        Self {
            config,
            app,
            window: None,
            renderer: None,
            start_time: Instant::now(),
        }
    }
}

impl<A: EngineApp> ApplicationHandler for Runner<A> {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.renderer.is_some() {
            return;
        }

        let window = Arc::new(
            event_loop
                .create_window(Window::default_attributes().with_title(self.config.title.clone()))
                .expect("failed to create window"),
        );

        let renderer = pollster::block_on(Renderer::new(window.clone()));
        self.start_time = Instant::now();

        window.request_redraw();
        self.window = Some(window);
        self.renderer = Some(renderer);
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        let (Some(window), Some(renderer)) = (self.window.as_ref(), self.renderer.as_mut()) else {
            return;
        };

        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::Resized(size) => renderer.resize(size),
            WindowEvent::RedrawRequested => {
                let elapsed = self.start_time.elapsed().as_secs_f32();
                self.app.update(elapsed);
                renderer.render_scene(self.app.scene());
                window.request_redraw();
            }
            _ => {}
        }
    }
}

pub fn run_app<A: EngineApp>(config: WindowConfig, app: A) {
    let event_loop = EventLoop::new().expect("failed to create event loop");
    event_loop.set_control_flow(ControlFlow::Poll);

    let mut runner = Runner::new(config, app);
    event_loop.run_app(&mut runner).expect("event loop error");
}
