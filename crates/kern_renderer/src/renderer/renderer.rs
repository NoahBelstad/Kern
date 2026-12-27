mod batch;
mod shadow;
mod uniforms;

use crate::mesh::Vertex;
use crate::scene::Scene;
use crate::texture::TextureCache;
use batch::{build_batches, build_overlay_batches};
use glam::Mat4;
use shadow::ShadowSystem;
use uniforms::{CameraUniform, InstanceRaw, LightUniform};
use wgpu::util::DeviceExt;

const DEPTH_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;

fn create_depth_view(device: &wgpu::Device, width: u32, height: u32) -> wgpu::TextureView {
    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("scene_depth_texture"),
        size: wgpu::Extent3d {
            width: width.max(1),
            height: height.max(1),
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: DEPTH_FORMAT,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
        view_formats: &[],
    });
    texture.create_view(&wgpu::TextureViewDescriptor::default())
}

fn build_scene_pipeline(
    device: &wgpu::Device,
    shader: &wgpu::ShaderModule,
    texture_layout: &wgpu::BindGroupLayout,
    camera_bind_group_layout: &wgpu::BindGroupLayout,
    light_bind_group_layout: &wgpu::BindGroupLayout,
    color_format: wgpu::TextureFormat,
    depth_compare: wgpu::CompareFunction,
    depth_write_enabled: bool,
    label: &'static str,
) -> wgpu::RenderPipeline {
    let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some("scene_pipeline_layout"),
        bind_group_layouts: &[
            texture_layout,
            camera_bind_group_layout,
            light_bind_group_layout,
        ],
        push_constant_ranges: &[],
    });

    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some(label),
        layout: Some(&pipeline_layout),
        vertex: wgpu::VertexState {
            module: shader,
            entry_point: "vs_main",
            compilation_options: Default::default(),
            buffers: &[Vertex::desc(), InstanceRaw::desc()],
        },
        fragment: Some(wgpu::FragmentState {
            module: shader,
            entry_point: "fs_main",
            compilation_options: Default::default(),
            targets: &[Some(wgpu::ColorTargetState {
                format: color_format,
                blend: Some(wgpu::BlendState::REPLACE),
                write_mask: wgpu::ColorWrites::ALL,
            })],
        }),
        primitive: wgpu::PrimitiveState {
            topology: wgpu::PrimitiveTopology::TriangleList,
            front_face: wgpu::FrontFace::Ccw,
            cull_mode: Some(wgpu::Face::Back),
            ..Default::default()
        },
        depth_stencil: Some(wgpu::DepthStencilState {
            format: DEPTH_FORMAT,
            depth_write_enabled,
            depth_compare,
            stencil: wgpu::StencilState::default(),
            bias: wgpu::DepthBiasState::default(),
        }),
        multisample: wgpu::MultisampleState::default(),
        multiview: None,
        cache: None,
    })
}

pub struct Renderer {
    pipeline: wgpu::RenderPipeline,
    overlay_pipeline: wgpu::RenderPipeline,
    shadows: ShadowSystem,
    texture_cache: TextureCache,
    camera_buffer: wgpu::Buffer,
    camera_bind_group: wgpu::BindGroup,
    light_buffer: wgpu::Buffer,
    depth_view: wgpu::TextureView,
    target_size: [u32; 2],
}

impl Renderer {
    pub fn new(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        color_format: wgpu::TextureFormat,
        width: u32,
        height: u32,
    ) -> Self {
        let w = width.max(1);
        let h = height.max(1);

        let texture_cache = TextureCache::new_with_queue(device, queue);

        let camera_uniform = CameraUniform::from_matrix(Mat4::IDENTITY);
        let camera_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("camera_buffer"),
            contents: bytemuck::cast_slice(&[camera_uniform]),
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        });

        let camera_bind_group_layout =
            device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("camera_bind_group_layout"),
                entries: &[wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::VERTEX,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                }],
            });

        let camera_bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("camera_bind_group"),
            layout: &camera_bind_group_layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: camera_buffer.as_entire_binding(),
            }],
        });

        let light_uniform = LightUniform::from_scene_light(None);
        let light_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("light_buffer"),
            contents: bytemuck::cast_slice(&[light_uniform]),
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        });

        let depth_view = create_depth_view(device, w, h);
        let shader = device.create_shader_module(wgpu::include_wgsl!("../shader.wgsl"));
        let texture_layout = texture_cache.layout();

        let shadows = ShadowSystem::new(
            device,
            &shader,
            DEPTH_FORMAT,
            texture_layout,
            &camera_bind_group_layout,
            &light_buffer,
        );

        let pipeline = build_scene_pipeline(
            device,
            &shader,
            texture_layout,
            &camera_bind_group_layout,
            &shadows.light_bind_group_layout,
            color_format,
            wgpu::CompareFunction::Less,
            true,
            "scene_lit_instanced_pipeline",
        );

        let overlay_pipeline = build_scene_pipeline(
            device,
            &shader,
            texture_layout,
            &camera_bind_group_layout,
            &shadows.light_bind_group_layout,
            color_format,
            wgpu::CompareFunction::Always,
            false,
            "scene_overlay_always_on_top_pipeline",
        );

        Self {
            pipeline,
            overlay_pipeline,
            shadows,
            texture_cache,
            camera_buffer,
            camera_bind_group,
            light_buffer,
            depth_view,
            target_size: [w, h],
        }
    }

    pub fn set_viewport_size(&mut self, device: &wgpu::Device, width: u32, height: u32) {
        let w = width.max(1);
        let h = height.max(1);
        if self.target_size != [w, h] {
            self.target_size = [w, h];
            self.depth_view = create_depth_view(device, w, h);
        }
    }

    pub fn render_to_view(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        scene: &Scene,
        target_view: &wgpu::TextureView,
        width: u32,
        height: u32,
    ) {
        let w = width.max(1);
        let h = height.max(1);
        self.set_viewport_size(device, w, h);

        let camera_uniform = CameraUniform::from_matrix(scene.camera.view_projection(w, h));
        queue.write_buffer(
            &self.camera_buffer,
            0,
            bytemuck::cast_slice(&[camera_uniform]),
        );

        let light_uniform = LightUniform::from_scene_light(scene.light.as_ref());
        queue.write_buffer(
            &self.light_buffer,
            0,
            bytemuck::cast_slice(&[light_uniform]),
        );

        let batches = build_batches(device, queue, &mut self.texture_cache, scene);
        let overlay_batches = build_overlay_batches(device, queue, &mut self.texture_cache, scene);

        let has_geometry = batches
            .iter()
            .any(|b| b.instance_count > 0 && b.gpu_mesh.num_indices > 0);
        let has_overlay = overlay_batches
            .iter()
            .any(|b| b.instance_count > 0 && b.gpu_mesh.num_indices > 0);

        let should_render_shadows = scene
            .light
            .as_ref()
            .is_some_and(|l| l.shadows_enabled && l.intensity > 0.0);

        if should_render_shadows {
            if let Some(light) = scene.light.as_ref() {
                self.shadows.update_matrices(queue, light.position);
            }
        }

        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("scene_encoder"),
        });

        if should_render_shadows && has_geometry {
            self.shadows
                .render_pass(&mut encoder, &self.camera_bind_group, &batches);
        }

        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("scene_pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: target_view,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color {
                            r: 0.06,
                            g: 0.07,
                            b: 0.10,
                            a: 1.0,
                        }),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &self.depth_view,
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Clear(1.0),
                        store: wgpu::StoreOp::Store,
                    }),
                    stencil_ops: None,
                }),
                ..Default::default()
            });

            if has_geometry {
                pass.set_pipeline(&self.pipeline);
                pass.set_bind_group(1, &self.camera_bind_group, &[]);
                pass.set_bind_group(2, &self.shadows.main_light_bind_group, &[]);

                for batch in &batches {
                    if batch.instance_count == 0 || batch.gpu_mesh.num_indices == 0 {
                        continue;
                    }
                    pass.set_bind_group(0, &batch.texture_bind_group, &[]);
                    pass.set_vertex_buffer(0, batch.gpu_mesh.vertex_buffer.slice(..));
                    pass.set_vertex_buffer(1, batch.instance_buffer.slice(..));
                    pass.set_index_buffer(
                        batch.gpu_mesh.index_buffer.slice(..),
                        wgpu::IndexFormat::Uint16,
                    );
                    pass.draw_indexed(0..batch.gpu_mesh.num_indices, 0, 0..batch.instance_count);
                }
            }

            if has_overlay {
                pass.set_pipeline(&self.overlay_pipeline);
                pass.set_bind_group(1, &self.camera_bind_group, &[]);
                pass.set_bind_group(2, &self.shadows.main_light_bind_group, &[]);

                for batch in &overlay_batches {
                    if batch.instance_count == 0 || batch.gpu_mesh.num_indices == 0 {
                        continue;
                    }
                    pass.set_bind_group(0, &batch.texture_bind_group, &[]);
                    pass.set_vertex_buffer(0, batch.gpu_mesh.vertex_buffer.slice(..));
                    pass.set_vertex_buffer(1, batch.instance_buffer.slice(..));
                    pass.set_index_buffer(
                        batch.gpu_mesh.index_buffer.slice(..),
                        wgpu::IndexFormat::Uint16,
                    );
                    pass.draw_indexed(0..batch.gpu_mesh.num_indices, 0, 0..batch.instance_count);
                }
            }
        }

        queue.submit(std::iter::once(encoder.finish()));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn depth_format_is_depth32_float() {
        assert_eq!(DEPTH_FORMAT, wgpu::TextureFormat::Depth32Float);
    }

    #[test]
    fn shader_wgsl_source_is_non_empty_and_contains_entry_points() {
        let wgsl = include_str!("../shader.wgsl");
        assert!(!wgsl.trim().is_empty());
        assert!(wgsl.contains("fn vs_main"));
        assert!(wgsl.contains("fn fs_main"));
        assert!(wgsl.contains("fn vs_shadow"));
        assert!(wgsl.contains("fn fs_shadow"));
    }
}
