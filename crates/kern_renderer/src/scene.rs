use crate::mesh::Mesh;
use crate::texture::TextureSource;
use glam::{Mat4, Quat, Vec3};

#[derive(Clone, Debug)]
pub struct Camera {
    pub eye: Vec3,
    pub target: Vec3,
    pub up: Vec3,
    pub fovy_deg: f32,
    pub znear: f32,
    pub zfar: f32,
}

impl Default for Camera {
    fn default() -> Self {
        Self {
            eye: Vec3::new(0.0, 65.0, 95.0),
            target: Vec3::ZERO,
            up: Vec3::Y,
            fovy_deg: 45.0,
            znear: 0.1,
            zfar: 500.0,
        }
    }
}

impl Camera {
    pub fn view_projection(&self, width: u32, height: u32) -> Mat4 {
        let aspect = width.max(1) as f32 / height.max(1) as f32;
        let view = Mat4::look_at_rh(self.eye, self.target, self.up);
        let proj = Mat4::perspective_rh(
            self.fovy_deg.to_radians(),
            aspect,
            self.znear,
            self.zfar,
        );
        proj * view
    }
}

#[derive(Clone, Debug)]
pub struct Light {
    pub position: Vec3,
    pub color: Vec3,
    pub intensity: f32,
    pub shadows_enabled: bool,
}

impl Default for Light {
    fn default() -> Self {
        Self {
            position: Vec3::new(0.0, 80.0, 0.0),
            color: Vec3::ONE,
            intensity: 4.0,
            shadows_enabled: true,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Transform {
    pub position: Vec3,
    pub rotation: Quat,
    pub scale: Vec3,
}

impl Default for Transform {
    fn default() -> Self {
        Self {
            position: Vec3::ZERO,
            rotation: Quat::IDENTITY,
            scale: Vec3::ONE,
        }
    }
}

impl Transform {
    pub fn to_matrix(&self) -> Mat4 {
        Mat4::from_scale_rotation_translation(self.scale, self.rotation, self.position)
    }
}

#[derive(Clone, Debug)]
pub struct MeshObject {
    pub mesh: Mesh,
    pub texture: TextureSource,
    pub transform: Transform,
}

#[derive(Default)]
pub struct Scene {
    pub camera: Camera,
    pub light: Option<Light>,
    pub objects: Vec<MeshObject>,
}

impl Scene {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn set_light(&mut self, light: Light) {
        self.light = Some(light);
    }

    pub fn add_mesh(
        &mut self,
        mesh: Mesh,
        texture: TextureSource,
        transform: Transform,
    ) -> usize {
        let id = self.objects.len();
        self.objects.push(MeshObject {
            mesh,
            texture,
            transform,
        });
        id
    }

    pub fn object_mut(&mut self, id: usize) -> Option<&mut MeshObject> {
        self.objects.get_mut(id)
    }
}
