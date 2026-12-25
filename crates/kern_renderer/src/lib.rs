mod mesh;

#[path = "renderer/renderer.rs"]
mod renderer;

mod scene;
mod texture;

pub use mesh::{Ball, Box3D, Cube, Cylinder, Mesh, Pyramid, Vertex};
pub use renderer::Renderer;
pub use scene::{Camera, Light, MeshObject, Scene, Transform};
pub use texture::TextureSource;

#[cfg(test)]
mod tests {
    use super::*;
    use glam::{Quat, Vec3};

    #[test]
    fn primitive_helpers_build_non_empty_meshes() {
        let cube = Cube::mesh();
        assert!(!cube.vertices.is_empty());
        assert!(!cube.indices.is_empty());

        let pyramid = Pyramid::mesh();
        assert!(!pyramid.vertices.is_empty());
        assert!(!pyramid.indices.is_empty());

        let ball = Ball::mesh(2.0, 8, 6);
        assert!(!ball.vertices.is_empty());
        assert!(!ball.indices.is_empty());

        let cylinder = Cylinder::mesh(1.5, 4.0, 12);
        assert!(!cylinder.vertices.is_empty());
        assert!(!cylinder.indices.is_empty());

        let t = Cube::transform(Vec3::ONE, Quat::IDENTITY, Vec3::splat(2.0));
        assert_eq!(t.position, Vec3::ONE);
        assert_eq!(t.scale, Vec3::splat(2.0));
    }
}
