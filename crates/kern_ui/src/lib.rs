mod explorer;
mod inspector;
mod toolbar;
mod viewport;

pub use explorer::{ExplorerAction, ExplorerItem, ExplorerKind};
pub use inspector::{InspectorEdit, InspectorKindData, InspectorSelection};
pub use toolbar::{GizmoMode, SnapSettings, ToolbarAction, ToolbarCategory};
pub use viewport::{ViewportTexture, VIEWPORT_FORMAT};

use egui_wgpu::{Renderer as EguiRenderer, ScreenDescriptor};
use egui_winit::State as EguiWinitState;
use explorer::draw_explorer_panel;
use inspector::draw_inspector_panel;
use toolbar::draw_top_toolbar;
use viewport::draw_viewport_panel;
use winit::event::WindowEvent;
use winit::window::Window;

pub struct UiFramePlan {
    pub scene_viewport_px: [u32; 2],
    pub scene_viewport_rect: [f32; 4],
    pub explorer_action: Option<ExplorerAction>,
    pub inspector_edit: Option<InspectorEdit>,
    pub toolbar_action: Option<ToolbarAction>,
    full_output: egui::FullOutput,
    pixels_per_point: f32,
}

pub struct EditorUi {
    ctx: egui::Context,
    state: EguiWinitState,
    renderer: EguiRenderer,
    pub scene_viewport: ViewportTexture,
    pub active_category: ToolbarCategory,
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
            active_category: ToolbarCategory::Home,
        }
    }

    pub fn on_window_event(&mut self, window: &Window, event: &WindowEvent) -> bool {
        self.state.on_window_event(window, event).consumed
    }

    pub fn wants_keyboard_input(&self) -> bool {
        self.ctx.wants_keyboard_input()
    }

    pub fn build_frame(
        &mut self,
        window: &Window,
        explorer_items: &[ExplorerItem],
        selection: Option<&InspectorSelection>,
        active_gizmo: GizmoMode,
        snap: SnapSettings,
    ) -> UiFramePlan {
        let raw_input = self.state.take_egui_input(window);
        let pixels_per_point = window.scale_factor() as f32;
        let mut scene_viewport_px = self.scene_viewport.size();
        let mut scene_viewport_rect = [0.0_f32; 4];
        let mut explorer_action = None;
        let mut inspector_edit = None;
        let mut toolbar_action = None;

        let scene_viewport = &self.scene_viewport;
        let active_category = self.active_category;

        let full_output = self.ctx.run(raw_input, |ctx| {
            draw_top_toolbar(
                ctx,
                active_category,
                active_gizmo,
                snap,
                &mut toolbar_action,
            );
            draw_inspector_panel(ctx, selection, &mut inspector_edit);
            draw_explorer_panel(ctx, explorer_items, &mut explorer_action);
            draw_viewport_panel(
                ctx,
                window,
                scene_viewport,
                &mut scene_viewport_px,
                &mut scene_viewport_rect,
            );
        });

        if let Some(ToolbarAction::SelectCategory(cat)) = toolbar_action {
            self.active_category = cat;
        }

        UiFramePlan {
            scene_viewport_px,
            scene_viewport_rect,
            explorer_action,
            inspector_edit,
            toolbar_action,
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
            self.renderer
                .update_texture(device, queue, *id, image_delta);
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

        queue.submit(
            user_cmd_bufs
                .into_iter()
                .chain(std::iter::once(encoder.finish())),
        );
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn fresh_egui_context_does_not_claim_keyboard_input() {
        let ctx = egui::Context::default();
        assert!(!ctx.wants_keyboard_input());
    }
}
