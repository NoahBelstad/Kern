use egui_wgpu::Renderer as EguiRenderer;
use winit::window::Window;

pub const VIEWPORT_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;

pub(crate) fn clamp_viewport_size(width: u32, height: u32) -> [u32; 2] {
    [width.max(1), height.max(1)]
}

pub(crate) fn compute_viewport_px(avail: egui::Vec2, pixels_per_point: f32) -> [u32; 2] {
    let scale = pixels_per_point.max(0.1);
    [
        (avail.x * scale).max(1.0) as u32,
        (avail.y * scale).max(1.0) as u32,
    ]
}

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
        let [w, h] = clamp_viewport_size(width, height);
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
        let [w, h] = clamp_viewport_size(width, height);
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some(label),
            size: wgpu::Extent3d {
                width: w,
                height: h,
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
        let [w, h] = clamp_viewport_size(width, height);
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

pub(crate) fn draw_viewport_panel(
    ctx: &egui::Context,
    window: &Window,
    scene_viewport: &ViewportTexture,
    scene_viewport_px: &mut [u32; 2],
    scene_viewport_rect: &mut [f32; 4],
) {
    let pixels_per_point = window.scale_factor() as f32;
    let scene_tex_id = scene_viewport.texture_id();

    egui::CentralPanel::default().show(ctx, |ui| {
        ui.heading("Scene");
        ui.separator();

        let avail = ui.available_size();
        if avail.x > 1.0 && avail.y > 1.0 {
            *scene_viewport_px = compute_viewport_px(avail, pixels_per_point);
            let sized = egui::load::SizedTexture::new(scene_tex_id, avail);
            let img_resp = ui.add(egui::Image::new(sized));
            let r = img_resp.rect;
            *scene_viewport_rect = [r.min.x, r.min.y, r.max.x, r.max.y];
        } else {
            *scene_viewport_rect = [0.0, 0.0, 0.0, 0.0];
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clamp_viewport_size_enforces_minimum_one() {
        assert_eq!(clamp_viewport_size(0, 0), [1, 1]);
        assert_eq!(clamp_viewport_size(0, 720), [1, 720]);
        assert_eq!(clamp_viewport_size(1280, 0), [1280, 1]);
        assert_eq!(clamp_viewport_size(1280, 720), [1280, 720]);
    }

    #[test]
    fn compute_viewport_px_applies_dpi_and_floors_at_one() {
        assert_eq!(
            compute_viewport_px(egui::vec2(800.0, 600.0), 1.5),
            [1200, 900]
        );
        assert_eq!(compute_viewport_px(egui::vec2(0.0, 0.0), 1.5), [1, 1]);
    }
}
