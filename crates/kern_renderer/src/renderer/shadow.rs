use crate::mesh::Vertex;
use crate::renderer::batch::DrawBatch;
use crate::renderer::uniforms::{
    cube_face_matrices, InstanceRaw, ShadowUniform, SHADOW_FAR, SHADOW_NEAR,
};
use glam::Mat4;
use wgpu::util::DeviceExt;

pub(crate) const SHADOW_MAP_SIZE: u32 = 1024;

pub(crate) struct ShadowSystem {
    pub(crate) pipeline: wgpu::RenderPipeline,
    pub(crate) light_bind_group_layout: wgpu::BindGroupLayout,
    pub(crate) main_light_bind_group: wgpu::BindGroup,
    pub(crate) pass_light_bind_group: wgpu::BindGroup,
    pub(crate) face_views: [wgpu::TextureView; 6],
    pub(crate) face_buffers: [wgpu::Buffer; 6],
    pub(crate) face_bind_groups: [wgpu::BindGroup; 6],
}

impl ShadowSystem {
    pub(crate) fn new(
        device: &wgpu::Device,
        shader: &wgpu::ShaderModule,
        depth_format: wgpu::TextureFormat,
        texture_layout: &wgpu::BindGroupLayout,
        camera_bind_group_layout: &wgpu::BindGroupLayout,
        light_buffer: &wgpu::Buffer,
    ) -> Self {
        let _ = (SHADOW_NEAR, SHADOW_FAR);
        let shadow_cube_texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("shadow_cube_texture"),
            size: wgpu::Extent3d {
                width: SHADOW_MAP_SIZE,
                height: SHADOW_MAP_SIZE,
                depth_or_array_layers: 6,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: depth_format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        });

        let shadow_cube_view = shadow_cube_texture.create_view(&wgpu::TextureViewDescriptor {
            label: Some("shadow_cube_view"),
            format: Some(depth_format),
            dimension: Some(wgpu::TextureViewDimension::Cube),
            aspect: wgpu::TextureAspect::DepthOnly,
            base_mip_level: 0,
            mip_level_count: Some(1),
            base_array_layer: 0,
            array_layer_count: Some(6),
        });

        let dummy_shadow_cube_texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("dummy_shadow_cube_texture"),
            size: wgpu::Extent3d {
                width: 1,
                height: 1,
                depth_or_array_layers: 6,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: depth_format,
            usage: wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        });

        let dummy_shadow_cube_view =
            dummy_shadow_cube_texture.create_view(&wgpu::TextureViewDescriptor {
                label: Some("dummy_shadow_cube_view"),
                format: Some(depth_format),
                dimension: Some(wgpu::TextureViewDimension::Cube),
                aspect: wgpu::TextureAspect::DepthOnly,
                base_mip_level: 0,
                mip_level_count: Some(1),
                base_array_layer: 0,
                array_layer_count: Some(6),
            });

        let face_views = std::array::from_fn(|face| {
            shadow_cube_texture.create_view(&wgpu::TextureViewDescriptor {
                label: Some("shadow_face_view"),
                format: Some(depth_format),
                dimension: Some(wgpu::TextureViewDimension::D2),
                aspect: wgpu::TextureAspect::DepthOnly,
                base_mip_level: 0,
                mip_level_count: Some(1),
                base_array_layer: face as u32,
                array_layer_count: Some(1),
            })
        });

        let shadow_sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("shadow_sampler"),
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            address_mode_w: wgpu::AddressMode::ClampToEdge,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            mipmap_filter: wgpu::FilterMode::Nearest,
            compare: Some(wgpu::CompareFunction::LessEqual),
            ..Default::default()
        });

        let light_bind_group_layout =
            device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("light_bind_group_layout"),
                entries: &[
                    wgpu::BindGroupLayoutEntry {
                        binding: 0,
                        visibility: wgpu::ShaderStages::FRAGMENT,
                        ty: wgpu::BindingType::Buffer {
                            ty: wgpu::BufferBindingType::Uniform,
                            has_dynamic_offset: false,
                            min_binding_size: None,
                        },
                        count: None,
                    },
                    wgpu::BindGroupLayoutEntry {
                        binding: 1,
                        visibility: wgpu::ShaderStages::FRAGMENT,
                        ty: wgpu::BindingType::Texture {
                            multisampled: false,
                            view_dimension: wgpu::TextureViewDimension::Cube,
                            sample_type: wgpu::TextureSampleType::Depth,
                        },
                        count: None,
                    },
                    wgpu::BindGroupLayoutEntry {
                        binding: 2,
                        visibility: wgpu::ShaderStages::FRAGMENT,
                        ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Comparison),
                        count: None,
                    },
                ],
            });

        let main_light_bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("light_bind_group"),
            layout: &light_bind_group_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: light_buffer.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(&shadow_cube_view),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::Sampler(&shadow_sampler),
                },
            ],
        });

        let pass_light_bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("shadow_pass_light_bind_group"),
            layout: &light_bind_group_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: light_buffer.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(&dummy_shadow_cube_view),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::Sampler(&shadow_sampler),
                },
            ],
        });

        let face_bind_group_layout =
            device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("shadow_bind_group_layout"),
                entries: &[wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                }],
            });

        let initial_shadow_uniform = ShadowUniform {
            view_proj: Mat4::IDENTITY.to_cols_array_2d(),
            light_pos: [0.0, 0.0, 0.0],
            _pad: 0.0,
        };

        let face_buffers = std::array::from_fn(|_| {
            device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some("shadow_face_buffer"),
                contents: bytemuck::cast_slice(&[initial_shadow_uniform]),
                usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            })
        });

        let face_bind_groups = std::array::from_fn(|face| {
            device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("shadow_face_bind_group"),
                layout: &face_bind_group_layout,
                entries: &[wgpu::BindGroupEntry {
                    binding: 0,
                    resource: face_buffers[face].as_entire_binding(),
                }],
            })
        });

        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("shadow_pipeline_layout"),
            bind_group_layouts: &[
                texture_layout,
                camera_bind_group_layout,
                &light_bind_group_layout,
                &face_bind_group_layout,
            ],
            push_constant_ranges: &[],
        });

        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("shadow_cube_pipeline"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: shader,
                entry_point: "vs_shadow",
                compilation_options: Default::default(),
                buffers: &[Vertex::desc(), InstanceRaw::desc()],
            },
            fragment: Some(wgpu::FragmentState {
                module: shader,
                entry_point: "fs_shadow",
                compilation_options: Default::default(),
                targets: &[],
            }),
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleList,
                front_face: wgpu::FrontFace::Ccw,
                cull_mode: Some(wgpu::Face::Back),
                ..Default::default()
            },
            depth_stencil: Some(wgpu::DepthStencilState {
                format: depth_format,
                depth_write_enabled: true,
                depth_compare: wgpu::CompareFunction::Less,
                stencil: wgpu::StencilState::default(),
                bias: wgpu::DepthBiasState {
                    constant: 1,
                    slope_scale: 0.5,
                    clamp: 0.0,
                },
            }),
            multisample: wgpu::MultisampleState::default(),
            multiview: None,
            cache: None,
        });

        Self {
            pipeline,
            light_bind_group_layout,
            main_light_bind_group,
            pass_light_bind_group,
            face_views,
            face_buffers,
            face_bind_groups,
        }
    }

    pub(crate) fn update_matrices(&self, queue: &wgpu::Queue, light_pos: glam::Vec3) {
        let face_mats = cube_face_matrices(light_pos);
        for (face, mat) in face_mats.iter().enumerate() {
            let su = ShadowUniform {
                view_proj: mat.to_cols_array_2d(),
                light_pos: light_pos.to_array(),
                _pad: 0.0,
            };
            queue.write_buffer(&self.face_buffers[face], 0, bytemuck::cast_slice(&[su]));
        }
    }

    pub(crate) fn render_pass(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        camera_bind_group: &wgpu::BindGroup,
        batches: &[DrawBatch],
    ) {
        for face in 0..6 {
            let mut shadow_pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("shadow_face_pass"),
                color_attachments: &[],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &self.face_views[face],
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Clear(1.0),
                        store: wgpu::StoreOp::Store,
                    }),
                    stencil_ops: None,
                }),
                ..Default::default()
            });

            shadow_pass.set_pipeline(&self.pipeline);
            shadow_pass.set_bind_group(1, camera_bind_group, &[]);
            shadow_pass.set_bind_group(2, &self.pass_light_bind_group, &[]);
            shadow_pass.set_bind_group(3, &self.face_bind_groups[face], &[]);

            for batch in batches {
                if batch.instance_count == 0 || batch.gpu_mesh.num_indices == 0 {
                    continue;
                }
                shadow_pass.set_bind_group(0, &batch.texture_bind_group, &[]);
                shadow_pass.set_vertex_buffer(0, batch.gpu_mesh.vertex_buffer.slice(..));
                shadow_pass.set_vertex_buffer(1, batch.instance_buffer.slice(..));
                shadow_pass.set_index_buffer(
                    batch.gpu_mesh.index_buffer.slice(..),
                    wgpu::IndexFormat::Uint16,
                );
                shadow_pass.draw_indexed(0..batch.gpu_mesh.num_indices, 0, 0..batch.instance_count);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shadow_map_size_is_power_of_two() {
        assert!(SHADOW_MAP_SIZE.is_power_of_two());
        assert_eq!(SHADOW_MAP_SIZE, 1024);
    }
}
