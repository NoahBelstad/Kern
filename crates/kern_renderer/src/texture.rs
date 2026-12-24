use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;

const DEFAULT_CRATE_BYTES: &[u8] = include_bytes!("../assets/crate.png");

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum TextureSource {
    DefaultCrate,
    File(PathBuf),
    Embedded(&'static [u8]),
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
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            address_mode_w: wgpu::AddressMode::ClampToEdge,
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
    }
}
