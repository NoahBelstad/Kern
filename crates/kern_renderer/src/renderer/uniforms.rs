use crate::scene::Light;
use glam::{Mat4, Vec3};

pub(crate) const SHADOW_NEAR: f32 = 0.2;
pub(crate) const SHADOW_FAR: f32 = 35.0;

#[repr(C)]
#[derive(Copy, Clone, Debug, bytemuck::Pod, bytemuck::Zeroable)]
pub(crate) struct CameraUniform {
    pub(crate) view_proj: [[f32; 4]; 4],
}

impl CameraUniform {
    pub(crate) fn from_matrix(m: Mat4) -> Self {
        Self {
            view_proj: m.to_cols_array_2d(),
        }
    }
}

#[repr(C)]
#[derive(Copy, Clone, Debug, bytemuck::Pod, bytemuck::Zeroable)]
pub(crate) struct LightUniform {
    pub(crate) position: [f32; 3],
    pub(crate) intensity: f32,
    pub(crate) color: [f32; 3],
    pub(crate) shadows_enabled: u32,
}

impl LightUniform {
    pub(crate) fn from_scene_light(light: Option<&Light>) -> Self {
        match light {
            Some(l) => Self {
                position: l.position.to_array(),
                intensity: l.intensity.max(0.0),
                color: l.color.to_array(),
                shadows_enabled: u32::from(l.shadows_enabled),
            },
            None => Self {
                position: [0.0, 0.0, 0.0],
                intensity: 0.0,
                color: [0.0, 0.0, 0.0],
                shadows_enabled: 0,
            },
        }
    }
}

#[repr(C)]
#[derive(Copy, Clone, Debug, bytemuck::Pod, bytemuck::Zeroable)]
pub(crate) struct ShadowUniform {
    pub(crate) view_proj: [[f32; 4]; 4],
    pub(crate) light_pos: [f32; 3],
    pub(crate) _pad: f32,
}

#[repr(C)]
#[derive(Copy, Clone, Debug, bytemuck::Pod, bytemuck::Zeroable)]
pub(crate) struct InstanceRaw {
    pub(crate) model: [[f32; 4]; 4],
}

impl InstanceRaw {
    pub(crate) fn from_matrix(m: Mat4) -> Self {
        Self {
            model: m.to_cols_array_2d(),
        }
    }

    pub(crate) fn desc() -> wgpu::VertexBufferLayout<'static> {
        wgpu::VertexBufferLayout {
            array_stride: std::mem::size_of::<InstanceRaw>() as wgpu::BufferAddress,
            step_mode: wgpu::VertexStepMode::Instance,
            attributes: &[
                wgpu::VertexAttribute {
                    offset: 0,
                    shader_location: 3,
                    format: wgpu::VertexFormat::Float32x4,
                },
                wgpu::VertexAttribute {
                    offset: std::mem::size_of::<[f32; 4]>() as wgpu::BufferAddress,
                    shader_location: 4,
                    format: wgpu::VertexFormat::Float32x4,
                },
                wgpu::VertexAttribute {
                    offset: std::mem::size_of::<[f32; 8]>() as wgpu::BufferAddress,
                    shader_location: 5,
                    format: wgpu::VertexFormat::Float32x4,
                },
                wgpu::VertexAttribute {
                    offset: std::mem::size_of::<[f32; 12]>() as wgpu::BufferAddress,
                    shader_location: 6,
                    format: wgpu::VertexFormat::Float32x4,
                },
            ],
        }
    }
}

pub(crate) fn cube_face_matrices(light_pos: Vec3) -> [Mat4; 6] {
    let proj = Mat4::perspective_rh(
        std::f32::consts::FRAC_PI_2,
        1.0,
        SHADOW_NEAR,
        SHADOW_FAR,
    );

    let faces: [(Vec3, Vec3); 6] = [
        (Vec3::X, Vec3::NEG_Y),
        (Vec3::NEG_X, Vec3::NEG_Y),
        (Vec3::Y, Vec3::NEG_Z),
        (Vec3::NEG_Y, Vec3::Z),
        (Vec3::Z, Vec3::NEG_Y),
        (Vec3::NEG_Z, Vec3::NEG_Y),
    ];

    faces.map(|(dir, up)| proj * Mat4::look_at_rh(light_pos, light_pos + dir, up))
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::Vec3;

    #[test]
    fn light_uniform_clamps_negative_intensity_and_handles_none() {
        let none_u = LightUniform::from_scene_light(None);
        assert_eq!(none_u.intensity, 0.0);
        assert_eq!(none_u.shadows_enabled, 0);

        let light = Light {
            position: Vec3::new(1.0, 2.0, 3.0),
            color: Vec3::new(0.5, 0.75, 1.0),
            intensity: -3.5,
            shadows_enabled: true,
        };
        let some_u = LightUniform::from_scene_light(Some(&light));
        assert_eq!(some_u.position, [1.0, 2.0, 3.0]);
        assert_eq!(some_u.color, [0.5, 0.75, 1.0]);
        assert_eq!(some_u.intensity, 0.0);
        assert_eq!(some_u.shadows_enabled, 1);
    }

    #[test]
    fn instance_raw_desc_has_four_vec4_attributes() {
        let layout = InstanceRaw::desc();
        assert_eq!(layout.step_mode, wgpu::VertexStepMode::Instance);
        assert_eq!(layout.attributes.len(), 4);
        assert_eq!(
            layout.array_stride,
            std::mem::size_of::<InstanceRaw>() as wgpu::BufferAddress
        );
    }

    #[test]
    fn cube_face_matrices_produces_six_finite_matrices() {
        let mats = cube_face_matrices(Vec3::new(0.0, 5.0, 0.0));
        assert_eq!(mats.len(), 6);
        for m in mats {
            for col in m.to_cols_array() {
                assert!(col.is_finite());
            }
        }
    }
}
