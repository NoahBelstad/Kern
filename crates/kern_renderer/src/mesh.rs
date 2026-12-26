use crate::scene::Transform;
use glam::{Quat, Vec3};
use std::f32::consts::{PI, TAU};

#[repr(C)]
#[derive(Copy, Clone, Debug, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Vertex {
    pub position: [f32; 3],
    pub tex_coords: [f32; 2],
    pub normal: [f32; 3],
}

impl Vertex {
    pub fn desc() -> wgpu::VertexBufferLayout<'static> {
        wgpu::VertexBufferLayout {
            array_stride: std::mem::size_of::<Vertex>() as wgpu::BufferAddress,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &[
                wgpu::VertexAttribute {
                    offset: 0,
                    shader_location: 0,
                    format: wgpu::VertexFormat::Float32x3,
                },
                wgpu::VertexAttribute {
                    offset: std::mem::size_of::<[f32; 3]>() as wgpu::BufferAddress,
                    shader_location: 1,
                    format: wgpu::VertexFormat::Float32x2,
                },
                wgpu::VertexAttribute {
                    offset: std::mem::size_of::<[f32; 5]>() as wgpu::BufferAddress,
                    shader_location: 2,
                    format: wgpu::VertexFormat::Float32x3,
                },
            ],
        }
    }
}

#[derive(Clone, Debug)]
pub struct Mesh {
    pub vertices: Vec<Vertex>,
    pub indices: Vec<u16>,
}

impl Mesh {
    pub fn new(vertices: Vec<Vertex>, indices: Vec<u16>) -> Self {
        Self { vertices, indices }
    }

    pub fn cube() -> Self {
        Self::box_3d(1.0, 1.0, 1.0)
    }

    pub fn box_3d(width: f32, height: f32, depth: f32) -> Self {
        let (vertices, indices) = build_box_data(width, height, depth);
        Self { vertices, indices }
    }

    pub fn pyramid() -> Self {
        let (vertices, indices) = build_pyramid_data();
        Self { vertices, indices }
    }

    pub fn ball(radius: f32, sectors: u16, stacks: u16) -> Self {
        let (vertices, indices) = build_ball_data(radius, sectors.max(3), stacks.max(2));
        Self { vertices, indices }
    }

    pub fn cylinder(radius: f32, height: f32, segments: u16) -> Self {
        let (vertices, indices) = build_cylinder_data(radius, height, segments.max(3));
        Self { vertices, indices }
    }
}

pub struct Cube;

impl Cube {
    pub fn mesh() -> Mesh {
        Mesh::cube()
    }

    pub fn transform(position: Vec3, rotation: Quat, scale: Vec3) -> Transform {
        Transform {
            position,
            rotation,
            scale,
        }
    }
}

pub struct Box3D;

impl Box3D {
    pub fn mesh(width: f32, height: f32, depth: f32) -> Mesh {
        Mesh::box_3d(width, height, depth)
    }

    pub fn transform(position: Vec3, rotation: Quat, scale: Vec3) -> Transform {
        Transform {
            position,
            rotation,
            scale,
        }
    }
}

pub struct Pyramid;

impl Pyramid {
    pub fn mesh() -> Mesh {
        Mesh::pyramid()
    }

    pub fn transform(position: Vec3, rotation: Quat, scale: Vec3) -> Transform {
        Transform {
            position,
            rotation,
            scale,
        }
    }
}

pub struct Ball;

impl Ball {
    pub fn mesh(radius: f32, sectors: u16, stacks: u16) -> Mesh {
        Mesh::ball(radius, sectors, stacks)
    }

    pub fn transform(position: Vec3, rotation: Quat, scale: Vec3) -> Transform {
        Transform {
            position,
            rotation,
            scale,
        }
    }
}

pub struct Cylinder;

impl Cylinder {
    pub fn mesh(radius: f32, height: f32, segments: u16) -> Mesh {
        Mesh::cylinder(radius, height, segments)
    }

    pub fn transform(position: Vec3, rotation: Quat, scale: Vec3) -> Transform {
        Transform {
            position,
            rotation,
            scale,
        }
    }
}

fn build_box_data(width: f32, height: f32, depth: f32) -> (Vec<Vertex>, Vec<u16>) {
    let hx = width * 0.5;
    let hy = height * 0.5;
    let hz = depth * 0.5;

    let vertices = vec![
        // Front (+Z)
        Vertex {
            position: [-hx, hy, hz],
            tex_coords: [0.0, 0.0],
            normal: [0.0, 0.0, 1.0],
        },
        Vertex {
            position: [-hx, -hy, hz],
            tex_coords: [0.0, 1.0],
            normal: [0.0, 0.0, 1.0],
        },
        Vertex {
            position: [hx, -hy, hz],
            tex_coords: [1.0, 1.0],
            normal: [0.0, 0.0, 1.0],
        },
        Vertex {
            position: [hx, hy, hz],
            tex_coords: [1.0, 0.0],
            normal: [0.0, 0.0, 1.0],
        },
        // Back (-Z)
        Vertex {
            position: [hx, hy, -hz],
            tex_coords: [0.0, 0.0],
            normal: [0.0, 0.0, -1.0],
        },
        Vertex {
            position: [hx, -hy, -hz],
            tex_coords: [0.0, 1.0],
            normal: [0.0, 0.0, -1.0],
        },
        Vertex {
            position: [-hx, -hy, -hz],
            tex_coords: [1.0, 1.0],
            normal: [0.0, 0.0, -1.0],
        },
        Vertex {
            position: [-hx, hy, -hz],
            tex_coords: [1.0, 0.0],
            normal: [0.0, 0.0, -1.0],
        },
        // Top (+Y)
        Vertex {
            position: [-hx, hy, -hz],
            tex_coords: [0.0, 0.0],
            normal: [0.0, 1.0, 0.0],
        },
        Vertex {
            position: [-hx, hy, hz],
            tex_coords: [0.0, 1.0],
            normal: [0.0, 1.0, 0.0],
        },
        Vertex {
            position: [hx, hy, hz],
            tex_coords: [1.0, 1.0],
            normal: [0.0, 1.0, 0.0],
        },
        Vertex {
            position: [hx, hy, -hz],
            tex_coords: [1.0, 0.0],
            normal: [0.0, 1.0, 0.0],
        },
        // Bottom (-Y)
        Vertex {
            position: [-hx, -hy, hz],
            tex_coords: [0.0, 0.0],
            normal: [0.0, -1.0, 0.0],
        },
        Vertex {
            position: [-hx, -hy, -hz],
            tex_coords: [0.0, 1.0],
            normal: [0.0, -1.0, 0.0],
        },
        Vertex {
            position: [hx, -hy, -hz],
            tex_coords: [1.0, 1.0],
            normal: [0.0, -1.0, 0.0],
        },
        Vertex {
            position: [hx, -hy, hz],
            tex_coords: [1.0, 0.0],
            normal: [0.0, -1.0, 0.0],
        },
        // Right (+X)
        Vertex {
            position: [hx, hy, hz],
            tex_coords: [0.0, 0.0],
            normal: [1.0, 0.0, 0.0],
        },
        Vertex {
            position: [hx, -hy, hz],
            tex_coords: [0.0, 1.0],
            normal: [1.0, 0.0, 0.0],
        },
        Vertex {
            position: [hx, -hy, -hz],
            tex_coords: [1.0, 1.0],
            normal: [1.0, 0.0, 0.0],
        },
        Vertex {
            position: [hx, hy, -hz],
            tex_coords: [1.0, 0.0],
            normal: [1.0, 0.0, 0.0],
        },
        // Left (-X)
        Vertex {
            position: [-hx, hy, -hz],
            tex_coords: [0.0, 0.0],
            normal: [-1.0, 0.0, 0.0],
        },
        Vertex {
            position: [-hx, -hy, -hz],
            tex_coords: [0.0, 1.0],
            normal: [-1.0, 0.0, 0.0],
        },
        Vertex {
            position: [-hx, -hy, hz],
            tex_coords: [1.0, 1.0],
            normal: [-1.0, 0.0, 0.0],
        },
        Vertex {
            position: [-hx, hy, hz],
            tex_coords: [1.0, 0.0],
            normal: [-1.0, 0.0, 0.0],
        },
    ];

    let indices = vec![
        0, 1, 2, 0, 2, 3, 4, 5, 6, 4, 6, 7, 8, 9, 10, 8, 10, 11, 12, 13, 14, 12, 14, 15, 16, 17,
        18, 16, 18, 19, 20, 21, 22, 20, 22, 23,
    ];

    (vertices, indices)
}

fn build_pyramid_data() -> (Vec<Vertex>, Vec<u16>) {
    let apex = Vec3::new(0.0, 0.5, 0.0);
    let corners = [
        Vec3::new(-0.5, -0.5, 0.5),
        Vec3::new(0.5, -0.5, 0.5),
        Vec3::new(0.5, -0.5, -0.5),
        Vec3::new(-0.5, -0.5, -0.5),
    ];

    let mut vertices = vec![
        Vertex {
            position: [-0.5, -0.5, -0.5],
            tex_coords: [0.0, 0.0],
            normal: [0.0, -1.0, 0.0],
        },
        Vertex {
            position: [-0.5, -0.5, 0.5],
            tex_coords: [0.0, 1.0],
            normal: [0.0, -1.0, 0.0],
        },
        Vertex {
            position: [0.5, -0.5, 0.5],
            tex_coords: [1.0, 1.0],
            normal: [0.0, -1.0, 0.0],
        },
        Vertex {
            position: [0.5, -0.5, -0.5],
            tex_coords: [1.0, 0.0],
            normal: [0.0, -1.0, 0.0],
        },
    ];
    let mut indices = vec![0, 1, 2, 0, 2, 3];

    for i in 0..4 {
        let a = corners[i];
        let b = corners[(i + 1) % 4];
        let normal = (b - a).cross(apex - a).normalize();

        let base_idx = vertices.len() as u16;
        vertices.push(Vertex {
            position: a.to_array(),
            tex_coords: [0.0, 1.0],
            normal: normal.to_array(),
        });
        vertices.push(Vertex {
            position: b.to_array(),
            tex_coords: [1.0, 1.0],
            normal: normal.to_array(),
        });
        vertices.push(Vertex {
            position: apex.to_array(),
            tex_coords: [0.5, 0.0],
            normal: normal.to_array(),
        });

        indices.extend_from_slice(&[base_idx, base_idx + 1, base_idx + 2]);
    }

    (vertices, indices)
}

fn build_ball_data(radius: f32, sectors: u16, stacks: u16) -> (Vec<Vertex>, Vec<u16>) {
    let mut vertices = Vec::new();
    let mut indices = Vec::new();

    for i in 0..=stacks {
        let v = i as f32 / stacks as f32;
        let phi = v * PI;
        let sin_phi = phi.sin();
        let cos_phi = phi.cos();

        for j in 0..=sectors {
            let u = j as f32 / sectors as f32;
            let theta = u * TAU;
            let sin_theta = theta.sin();
            let cos_theta = theta.cos();

            let normal = Vec3::new(sin_phi * cos_theta, cos_phi, sin_phi * sin_theta).normalize();
            let position = normal * radius;

            vertices.push(Vertex {
                position: position.to_array(),
                tex_coords: [u, v],
                normal: normal.to_array(),
            });
        }
    }

    let stride = sectors + 1;
    for i in 0..stacks {
        for j in 0..sectors {
            let k1 = i * stride + j;
            let k2 = k1 + stride;

            if i != 0 {
                indices.push(k1);
                indices.push(k2);
                indices.push(k1 + 1);
            }
            if i != stacks - 1 {
                indices.push(k1 + 1);
                indices.push(k2);
                indices.push(k2 + 1);
            }
        }
    }

    (vertices, indices)
}

fn build_cylinder_data(radius: f32, height: f32, segments: u16) -> (Vec<Vertex>, Vec<u16>) {
    let hy = height * 0.5;
    let mut vertices = Vec::new();
    let mut indices = Vec::new();

    let side_start = vertices.len() as u16;
    for j in 0..=segments {
        let u = j as f32 / segments as f32;
        let theta = u * TAU;
        let cos_t = theta.cos();
        let sin_t = theta.sin();
        let normal = Vec3::new(cos_t, 0.0, sin_t).normalize();

        vertices.push(Vertex {
            position: [cos_t * radius, hy, sin_t * radius],
            tex_coords: [u, 0.0],
            normal: normal.to_array(),
        });
        vertices.push(Vertex {
            position: [cos_t * radius, -hy, sin_t * radius],
            tex_coords: [u, 1.0],
            normal: normal.to_array(),
        });
    }

    for j in 0..segments {
        let top0 = side_start + j * 2;
        let bot0 = top0 + 1;
        let top1 = top0 + 2;
        let bot1 = top0 + 3;

        indices.extend_from_slice(&[top0, top1, bot0, top1, bot1, bot0]);
    }

    let top_center_idx = vertices.len() as u16;
    vertices.push(Vertex {
        position: [0.0, hy, 0.0],
        tex_coords: [0.5, 0.5],
        normal: [0.0, 1.0, 0.0],
    });
    let top_ring_start = vertices.len() as u16;
    for j in 0..=segments {
        let theta = (j as f32 / segments as f32) * TAU;
        let cos_t = theta.cos();
        let sin_t = theta.sin();
        vertices.push(Vertex {
            position: [cos_t * radius, hy, sin_t * radius],
            tex_coords: [0.5 + 0.5 * cos_t, 0.5 + 0.5 * sin_t],
            normal: [0.0, 1.0, 0.0],
        });
    }
    for j in 0..segments {
        let a = top_ring_start + j;
        let b = top_ring_start + j + 1;
        indices.extend_from_slice(&[top_center_idx, b, a]);
    }

    let bot_center_idx = vertices.len() as u16;
    vertices.push(Vertex {
        position: [0.0, -hy, 0.0],
        tex_coords: [0.5, 0.5],
        normal: [0.0, -1.0, 0.0],
    });
    let bot_ring_start = vertices.len() as u16;
    for j in 0..=segments {
        let theta = (j as f32 / segments as f32) * TAU;
        let cos_t = theta.cos();
        let sin_t = theta.sin();
        vertices.push(Vertex {
            position: [cos_t * radius, -hy, sin_t * radius],
            tex_coords: [0.5 + 0.5 * cos_t, 0.5 - 0.5 * sin_t],
            normal: [0.0, -1.0, 0.0],
        });
    }
    for j in 0..segments {
        let a = bot_ring_start + j;
        let b = bot_ring_start + j + 1;
        indices.extend_from_slice(&[bot_center_idx, a, b]);
    }

    (vertices, indices)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vertex_desc_has_expected_stride_and_attributes() {
        let desc = Vertex::desc();
        assert_eq!(desc.step_mode, wgpu::VertexStepMode::Vertex);
        assert_eq!(desc.attributes.len(), 3);
        assert_eq!(
            desc.array_stride,
            std::mem::size_of::<Vertex>() as wgpu::BufferAddress
        );
    }

    #[test]
    fn ball_and_cylinder_clamp_low_segment_counts() {
        let ball = Mesh::ball(1.0, 1, 1);
        assert!(!ball.vertices.is_empty());
        assert!(!ball.indices.is_empty());

        let cyl = Mesh::cylinder(1.0, 2.0, 1);
        assert!(!cyl.vertices.is_empty());
        assert!(!cyl.indices.is_empty());
    }

    #[test]
    fn box_3d_scales_extents_with_dimensions() {
        let small = Mesh::box_3d(1.0, 1.0, 1.0);
        let wide = Mesh::box_3d(4.0, 1.0, 1.0);
        let max_x_small = small
            .vertices
            .iter()
            .map(|v| v.position[0].abs())
            .fold(0.0_f32, f32::max);
        let max_x_wide = wide
            .vertices
            .iter()
            .map(|v| v.position[0].abs())
            .fold(0.0_f32, f32::max);
        assert!((max_x_small - 0.5).abs() < 1e-5);
        assert!((max_x_wide - 2.0).abs() < 1e-5);
    }
}
