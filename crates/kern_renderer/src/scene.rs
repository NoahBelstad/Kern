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
        let proj = Mat4::perspective_rh(self.fovy_deg.to_radians(), aspect, self.znear, self.zfar);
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
    pub overlay_objects: Vec<MeshObject>,
}

impl Scene {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn set_light(&mut self, light: Light) {
        self.light = Some(light);
    }

    pub fn add_mesh(&mut self, mesh: Mesh, texture: TextureSource, transform: Transform) -> usize {
        let id = self.objects.len();
        self.objects.push(MeshObject {
            mesh,
            texture,
            transform,
        });
        id
    }

    pub fn add_overlay_mesh(
        &mut self,
        mesh: Mesh,
        texture: TextureSource,
        transform: Transform,
    ) -> usize {
        let id = self.overlay_objects.len();
        self.overlay_objects.push(MeshObject {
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn camera_view_projection_is_finite_for_zero_dimensions() {
        let cam = Camera::default();
        let vp = cam.view_projection(0, 0);
        for val in vp.to_cols_array() {
            assert!(val.is_finite());
        }
    }

    #[test]
    fn scene_adds_light_and_meshes_and_allows_mutation() {
        let mut scene = Scene::new();
        assert!(scene.light.is_none());
        assert!(scene.objects.is_empty());
        assert!(scene.overlay_objects.is_empty());

        scene.set_light(Light::default());
        assert!(scene.light.is_some());

        let id0 = scene.add_mesh(
            Mesh::cube(),
            TextureSource::solid_rgba([255, 255, 255, 255]),
            Transform::default(),
        );
        let id1 = scene.add_mesh(
            Mesh::pyramid(),
            TextureSource::solid_rgba([128, 128, 128, 255]),
            Transform::default(),
        );
        assert_eq!(id0, 0);
        assert_eq!(id1, 1);
        assert_eq!(scene.objects.len(), 2);

        if let Some(obj) = scene.object_mut(id0) {
            obj.transform.position = Vec3::new(3.0, 4.0, 5.0);
        }
        assert_eq!(
            scene.objects[0].transform.position,
            Vec3::new(3.0, 4.0, 5.0)
        );
    }

    #[test]
    fn scene_adds_overlay_meshes_separately_from_scene_objects() {
        let mut scene = Scene::new();
        let overlay_id = scene.add_overlay_mesh(
            Mesh::cube(),
            TextureSource::solid_rgba([255, 0, 0, 255]),
            Transform::default(),
        );
        assert_eq!(overlay_id, 0);
        assert!(scene.objects.is_empty());
        assert_eq!(scene.overlay_objects.len(), 1);
    }
}
