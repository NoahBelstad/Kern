use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;

const DEFAULT_CRATE_BYTES: &[u8] = include_bytes!("../assets/crate.png");

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum TextureSource {
    DefaultCrate,
    File(PathBuf),
    Embedded(&'static [u8]),
    Generated {
        width: u32,
        height: u32,
        rgba: Vec<u8>,
    },
    Tinted {
        base: Box<TextureSource>,
        tint: [u8; 4],
    },
}

impl TextureSource {
    pub fn solid_rgba(rgba: [u8; 4]) -> Self {
        Self::Generated {
            width: 1,
            height: 1,
            rgba: rgba.to_vec(),
        }
    }

    pub fn checkerboard(cells: u32, a: [u8; 4], b: [u8; 4]) -> Self {
        let size = cells.max(1);
        let mut rgba = Vec::with_capacity((size * size * 4) as usize);
        for y in 0..size {
            for x in 0..size {
                let px = if (x + y) % 2 == 0 { a } else { b };
                rgba.extend_from_slice(&px);
            }
        }
        Self::Generated {
            width: size,
            height: size,
            rgba,
        }
    }

    pub fn tinted(self, tint: [u8; 4]) -> Self {
        Self::Tinted {
            base: Box::new(self),
            tint,
        }
    }
}

pub(crate) struct TextureCache {
    layout: wgpu::BindGroupLayout,
    sampler: wgpu::Sampler,
    entries: HashMap<TextureSource, Arc<wgpu::BindGroup>>,
}

impl TextureCache {
    pub(crate) fn new_with_queue(device: &wgpu::Device, queue: &wgpu::Queue) -> Self {
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("Texture Sampler"),
            address_mode_u: wgpu::AddressMode::Repeat,
            address_mode_v: wgpu::AddressMode::Repeat,
            address_mode_w: wgpu::AddressMode::Repeat,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            mipmap_filter: wgpu::FilterMode::Nearest,
            ..Default::default()
        });

        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("texture_bind_group_layout"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        multisampled: false,
                        view_dimension: wgpu::TextureViewDimension::D2,
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
            ],
        });

        let mut cache = Self {
            layout,
            sampler,
            entries: HashMap::new(),
        };

        let _ = cache.get_or_create(device, queue, &TextureSource::DefaultCrate);
        cache
    }

    pub(crate) fn layout(&self) -> &wgpu::BindGroupLayout {
        &self.layout
    }

    pub(crate) fn get_or_create(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        source: &TextureSource,
    ) -> Arc<wgpu::BindGroup> {
        if let Some(bg) = self.entries.get(source) {
            return Arc::clone(bg);
        }

        let rgba = load_rgba_image(source);
        let (img_w, img_h) = rgba.dimensions();

        let texture_size = wgpu::Extent3d {
            width: img_w.max(1),
            height: img_h.max(1),
            depth_or_array_layers: 1,
        };

        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("Scene Texture"),
            size: texture_size,
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8UnormSrgb,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });

        queue.write_texture(
            wgpu::ImageCopyTexture {
                texture: &texture,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            &rgba,
            wgpu::ImageDataLayout {
                offset: 0,
                bytes_per_row: Some(4 * img_w.max(1)),
                rows_per_image: Some(img_h.max(1)),
            },
            texture_size,
        );

        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
        let bind_group = Arc::new(device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("scene_texture_bind_group"),
            layout: &self.layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(&view),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Sampler(&self.sampler),
                },
            ],
        }));

        self.entries.insert(source.clone(), Arc::clone(&bind_group));
        bind_group
    }
}

fn load_rgba_image(source: &TextureSource) -> image::RgbaImage {
    match source {
        TextureSource::DefaultCrate => image::load_from_memory(DEFAULT_CRATE_BYTES)
            .expect("failed to load default crate.png")
            .to_rgba8(),
        TextureSource::Embedded(bytes) => image::load_from_memory(bytes)
            .expect("failed to load embedded texture")
            .to_rgba8(),
        TextureSource::File(path) => {
            let bytes = std::fs::read(path)
                .unwrap_or_else(|e| panic!("failed to read texture {}: {e}", path.display()));
            image::load_from_memory(&bytes)
                .unwrap_or_else(|e| panic!("failed to decode texture {}: {e}", path.display()))
                .to_rgba8()
        }
        TextureSource::Generated {
            width,
            height,
            rgba,
        } => {
            let w = (*width).max(1);
            let h = (*height).max(1);
            image::RgbaImage::from_raw(w, h, rgba.clone()).unwrap_or_else(|| {
                image::RgbaImage::from_pixel(w, h, image::Rgba([255, 255, 255, 255]))
            })
        }
        TextureSource::Tinted { base, tint } => {
            let mut img = load_rgba_image(base);
            for px in img.pixels_mut() {
                px[0] = ((px[0] as u16 * tint[0] as u16) / 255) as u8;
                px[1] = ((px[1] as u16 * tint[1] as u16) / 255) as u8;
                px[2] = ((px[2] as u16 * tint[2] as u16) / 255) as u8;
                px[3] = ((px[3] as u16 * tint[3] as u16) / 255) as u8;
            }
            img
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn solid_and_checkerboard_generate_expected_dimensions_and_rgba() {
        match TextureSource::solid_rgba([10, 20, 30, 255]) {
            TextureSource::Generated {
                width,
                height,
                rgba,
            } => {
                assert_eq!((width, height), (1, 1));
                assert_eq!(rgba, vec![10, 20, 30, 255]);
            }
            _ => panic!("expected Generated"),
        }

        let cb = TextureSource::checkerboard(2, [255, 0, 0, 255], [0, 0, 255, 255]);
        match cb {
            TextureSource::Generated {
                width,
                height,
                rgba,
            } => {
                assert_eq!((width, height), (2, 2));
                assert_eq!(rgba.len(), 2 * 2 * 4);
                assert_eq!(&rgba[0..4], &[255, 0, 0, 255]);
                assert_eq!(&rgba[4..8], &[0, 0, 255, 255]);
            }
            _ => panic!("expected Generated"),
        }
    }

    #[test]
    fn load_rgba_image_loads_default_crate_and_applies_tint() {
        let base_img = load_rgba_image(&TextureSource::DefaultCrate);
        assert!(base_img.width() > 0 && base_img.height() > 0);

        let tinted_src = TextureSource::solid_rgba([200, 100, 50, 255]).tinted([128, 255, 0, 255]);
        let tinted_img = load_rgba_image(&tinted_src);
        let px = tinted_img.get_pixel(0, 0);
        assert_eq!(px[0], ((200_u16 * 128) / 255) as u8);
        assert_eq!(px[1], ((100_u16 * 255) / 255) as u8);
        assert_eq!(px[2], 0);
        assert_eq!(px[3], 255);
    }
}
