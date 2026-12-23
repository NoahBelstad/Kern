use glam::{Quat, Vec3};
use kern_renderer::{Box3D, Camera, Cube, Light, Scene, TextureSource, Transform};
use kern_window::{run_app, EngineApp, WindowConfig};

const ORBIT_RADIUS: f32 = 14.0;
const ORBIT_HEIGHT: f32 = 7.0;
const ORBIT_SPEED_RAD_PER_SEC: f32 = 0.35;

const FLOOR_WIDTH: f32 = 80.0;
const FLOOR_THICKNESS: f32 = 0.2;
const FLOOR_DEPTH: f32 = 80.0;

const CUBE_SIZE: f32 = 1.0;
const CUBE_LIFT_Y: f32 = 0.0;

struct EditorApp {
    scene: Scene,
}

impl Default for EditorApp {
    fn default() -> Self {
        let mut scene = Scene::new();

        let cube_y = CUBE_SIZE * 0.5 + CUBE_LIFT_Y;

        scene.camera = Camera {
            eye: Vec3::new(ORBIT_RADIUS, ORBIT_HEIGHT, 0.0),
            target: Vec3::new(0.0, cube_y, 0.0),
            zfar: 300.0,
            ..Camera::default()
        };

        scene.set_light(Light {
            position: Vec3::new(10.0, 18.0, 10.0),
            color: Vec3::new(1.0, 0.96, 0.88),
            intensity: 14.0,
            shadows_enabled: true,
        });

        let tex = TextureSource::DefaultCrate;
        let floor_top_y = 0.0;

        // Wide ground with top surface at y = 0.0
        scene.add_mesh(
            Box3D::mesh(FLOOR_WIDTH, FLOOR_THICKNESS, FLOOR_DEPTH),
            tex.clone(),
            Transform {
                position: Vec3::new(0.0, floor_top_y - FLOOR_THICKNESS * 0.5, 0.0),
                rotation: Quat::IDENTITY,
                scale: Vec3::ONE,
            },
        );

        // Cube resting flush on top of the ground
        scene.add_mesh(
            Cube::mesh(),
            tex,
            Transform {
                position: Vec3::new(0.0, floor_top_y + cube_y, 0.0),
                rotation: Quat::IDENTITY,
                scale: Vec3::splat(CUBE_SIZE),
            },
        );

        Self { scene }
    }
}

impl EngineApp for EditorApp {
    fn scene(&self) -> &Scene {
        &self.scene
    }

    fn scene_mut(&mut self) -> &mut Scene {
        &mut self.scene
    }

    fn update(&mut self, elapsed_secs: f32) {
        let angle = elapsed_secs * ORBIT_SPEED_RAD_PER_SEC;
        self.scene.camera.eye = Vec3::new(
            angle.cos() * ORBIT_RADIUS,
            ORBIT_HEIGHT,
            angle.sin() * ORBIT_RADIUS,
        );
    }
}

fn main() {
    run_app(
        WindowConfig {
            title: "Kern Engine - Ground & Cube".to_string(),
        },
        EditorApp::default(),
    );
}
