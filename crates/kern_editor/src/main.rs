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
const FLOOR_TOP_Y: f32 = 0.0;

struct EditorApp {
    scene: Scene,
    cube_id: usize,
    cube_base_y: f32,
}

impl Default for EditorApp {
    fn default() -> Self {
        let mut scene = Scene::new();

        let cube_base_y = FLOOR_TOP_Y + CUBE_SIZE * 0.5 + CUBE_LIFT_Y;
        let light_pos = Vec3::new(10.0, 18.0, 10.0);

        scene.camera = Camera {
            eye: Vec3::new(ORBIT_RADIUS, ORBIT_HEIGHT, 0.0),
            target: Vec3::new(0.0, cube_base_y, 0.0),
            zfar: 300.0,
            ..Camera::default()
        };

        scene.set_light(Light {
            position: light_pos,
            color: Vec3::new(1.0, 0.96, 0.88),
            intensity: 14.0,
            shadows_enabled: true,
        });

        let tex = TextureSource::DefaultCrate;

        scene.add_mesh(
            Box3D::mesh(FLOOR_WIDTH, FLOOR_THICKNESS, FLOOR_DEPTH),
            tex.clone(),
            Transform {
                position: Vec3::new(0.0, FLOOR_TOP_Y - FLOOR_THICKNESS * 0.5, 0.0),
                rotation: Quat::IDENTITY,
                scale: Vec3::ONE,
            },
        );

        let initial_cube_pos = Vec3::new(0.0, cube_base_y, 0.0);
        let cube_id = scene.add_mesh(
            Cube::mesh(),
            tex,
            Transform {
                position: initial_cube_pos,
                rotation: Quat::IDENTITY,
                scale: Vec3::splat(CUBE_SIZE),
            },
        );

        Self {
            scene,
            cube_id,
            cube_base_y,
        }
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

        let cube_x = (elapsed_secs * 0.8).sin() * 4.0;
        if let Some(obj) = self.scene.object_mut(self.cube_id) {
            obj.transform.position = Vec3::new(cube_x, self.cube_base_y, 0.0);
        }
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
