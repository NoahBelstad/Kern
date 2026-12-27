use crate::mesh::Mesh;
use crate::renderer::uniforms::InstanceRaw;
use crate::scene::{MeshObject, Scene};
use crate::texture::TextureCache;
use std::sync::Arc;
use wgpu::util::DeviceExt;

pub(crate) struct GpuMesh {
    pub(crate) vertex_buffer: wgpu::Buffer,
    pub(crate) index_buffer: wgpu::Buffer,
    pub(crate) num_indices: u32,
}

pub(crate) struct DrawBatch {
    pub(crate) gpu_mesh: GpuMesh,
    pub(crate) texture_bind_group: Arc<wgpu::BindGroup>,
    pub(crate) instance_buffer: wgpu::Buffer,
    pub(crate) instance_count: u32,
}

pub(crate) fn upload_mesh(device: &wgpu::Device, mesh: &Mesh) -> GpuMesh {
    let vertex_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some("Mesh Vertex Buffer"),
        contents: bytemuck::cast_slice(&mesh.vertices),
        usage: wgpu::BufferUsages::VERTEX,
    });

    let index_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some("Mesh Index Buffer"),
        contents: bytemuck::cast_slice(&mesh.indices),
        usage: wgpu::BufferUsages::INDEX,
    });

    GpuMesh {
        vertex_buffer,
        index_buffer,
        num_indices: mesh.indices.len() as u32,
    }
}

fn build_batches_from_slice(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    texture_cache: &mut TextureCache,
    objects: &[MeshObject],
    label: &'static str,
) -> Vec<DrawBatch> {
    let mut batches = Vec::new();

    for obj in objects {
        if obj.mesh.vertices.is_empty() || obj.mesh.indices.is_empty() {
            continue;
        }

        let texture_bind_group = texture_cache.get_or_create(device, queue, &obj.texture);
        let gpu_mesh = upload_mesh(device, &obj.mesh);
        let instance = InstanceRaw::from_matrix(obj.transform.to_matrix());

        let instance_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some(label),
            contents: bytemuck::cast_slice(&[instance]),
            usage: wgpu::BufferUsages::VERTEX,
        });

        batches.push(DrawBatch {
            gpu_mesh,
            texture_bind_group,
            instance_buffer,
            instance_count: 1,
        });
    }

    batches
}

pub(crate) fn build_batches(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    texture_cache: &mut TextureCache,
    scene: &Scene,
) -> Vec<DrawBatch> {
    build_batches_from_slice(
        device,
        queue,
        texture_cache,
        &scene.objects,
        "Object Instance Buffer",
    )
}

pub(crate) fn build_overlay_batches(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    texture_cache: &mut TextureCache,
    scene: &Scene,
) -> Vec<DrawBatch> {
    build_batches_from_slice(
        device,
        queue,
        texture_cache,
        &scene.overlay_objects,
        "Overlay Instance Buffer",
    )
}
