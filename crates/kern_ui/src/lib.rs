use egui_wgpu::{Renderer as EguiRenderer, ScreenDescriptor};
use egui_winit::State as EguiWinitState;
use std::sync::Arc;
use winit::event::WindowEvent;
use winit::window::Window;

pub const VIEWPORT_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;

pub struct ViewportTexture {
    view: wgpu::TextureView,
    size: [u32; 2],
    texture_id: egui::TextureId,
}

impl ViewportTexture {
    pub fn new(
        device: &wgpu::Device,
        egui_renderer: &mut EguiRenderer,
        label: &'static str,
        width: u32,
        height: u32,
    ) -> Self {
        let w = width.max(1);
        let h = height.max(1);
        let view = Self::create_view(device, label, w, h);
        let texture_id =
            egui_renderer.register_native_texture(device, &view, wgpu::FilterMode::Linear);
        Self {
            view,
            size: [w, h],
            texture_id,
        }
    }

    fn create_view(
        device: &wgpu::Device,
        label: &'static str,
        width: u32,
        height: u32,
    ) -> wgpu::TextureView {
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some(label),
            size: wgpu::Extent3d {
                width: width.max(1),
                height: height.max(1),
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: VIEWPORT_FORMAT,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        });
        texture.create_view(&wgpu::TextureViewDescriptor::default())
    }

    pub fn ensure_size(
        &mut self,
        device: &wgpu::Device,
        egui_renderer: &mut EguiRenderer,
        label: &'static str,
        width: u32,
        height: u32,
    ) {
        let w = width.max(1);
        let h = height.max(1);
        if self.size == [w, h] {
            return;
        }
        let view = Self::create_view(device, label, w, h);
        egui_renderer.update_egui_texture_from_wgpu_texture(
            device,
            &view,
            wgpu::FilterMode::Linear,
            self.texture_id,
        );
        self.view = view;
        self.size = [w, h];
    }

    pub fn view(&self) -> &wgpu::TextureView {
        &self.view
    }

    pub fn size(&self) -> [u32; 2] {
        self.size
    }

    pub fn texture_id(&self) -> egui::TextureId {
        self.texture_id
    }
}

pub struct UiFramePlan {
    pub scene_viewport_px: [u32; 2],
    full_output: egui::FullOutput,
    pixels_per_point: f32,
}

pub struct EditorUi {
    ctx: egui::Context,
    state: EguiWinitState,
    renderer: EguiRenderer,
    pub scene_viewport: ViewportTexture,
}

impl EditorUi {
    pub fn new(
        window: &Window,
        device: &wgpu::Device,
        surface_format: wgpu::TextureFormat,
    ) -> Self {
        let ctx = egui::Context::default();
        let state = EguiWinitState::new(
            ctx.clone(),
            egui::ViewportId::ROOT,
            window,
            Some(window.scale_factor() as f32),
            None,
            None,
        );
        let mut renderer = EguiRenderer::new(device, surface_format, None, 1, false);
        let scene_viewport =
            ViewportTexture::new(device, &mut renderer, "scene_viewport_offscreen", 1, 1);

        Self {
            ctx,
            state,
            renderer,
            scene_viewport,
        }
    }

    pub fn on_window_event(&mut self, window: &Window, event: &WindowEvent) -> bool {
        self.state.on_window_event(window, event).consumed
    }

    pub fn build_frame(&mut self, window: &Window) -> UiFramePlan {
        let raw_input = self.state.take_egui_input(window);
        let pixels_per_point = window.scale_factor() as f32;
        let scene_tex_id = self.scene_viewport.texture_id();
        let mut scene_viewport_px = self.scene_viewport.size();

        let full_output = self.ctx.run(raw_input, |ctx| {
            egui::SidePanel::left("explorer_panel")
                .default_width(240.0)
                .resizable(true)
                .show(ctx, |ui| {
                    ui.heading("Explorer");
                    ui.separator();
                });

            egui::CentralPanel::default().show(ctx, |ui| {
                ui.heading("Scene");
                ui.separator();

                let avail = ui.available_size();
                if avail.x > 1.0 && avail.y > 1.0 {
                    scene_viewport_px = [
                        (avail.x * pixels_per_point).max(1.0) as u32,
                        (avail.y * pixels_per_point).max(1.0) as u32,
                    ];
                    let sized = egui::load::SizedTexture::new(scene_tex_id, avail);
                    ui.add(egui::Image::new(sized));
                }
            });
        });

        UiFramePlan {
            scene_viewport_px,
            full_output,
            pixels_per_point,
        }
    }

    pub fn prepare_viewports(&mut self, device: &wgpu::Device, plan: &UiFramePlan) {
        self.scene_viewport.ensure_size(
            device,
            &mut self.renderer,
            "scene_viewport_offscreen",
            plan.scene_viewport_px[0],
            plan.scene_viewport_px[1],
        );
    }

    pub fn render_to_surface(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        surface_view: &wgpu::TextureView,
        surface_size: [u32; 2],
        plan: UiFramePlan,
    ) {
        let screen_descriptor = ScreenDescriptor {
            size_in_pixels: surface_size,
            pixels_per_point: plan.pixels_per_point,
        };

        let primitives = self
            .ctx
            .tessellate(plan.full_output.shapes, plan.pixels_per_point);

        for (id, image_delta) in &plan.full_output.textures_delta.set {
            self.renderer.update_texture(device, queue, *id, image_delta);
        }

        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("editor_egui_encoder"),
        });

        let user_cmd_bufs = self.renderer.update_buffers(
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
                    view: surface_view,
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
            self.renderer
                .render(&mut egui_pass, &primitives, &screen_descriptor);
        }

        for id in &plan.full_output.textures_delta.free {
            self.renderer.free_texture(id);
        }

        queue.submit(user_cmd_bufs.into_iter().chain(std::iter::once(encoder.finish())));
    }
}
