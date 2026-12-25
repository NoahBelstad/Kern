use glam::Vec3;
use kern_renderer::Camera;
use winit::event::{ElementState, KeyEvent, MouseButton, MouseScrollDelta};
use winit::keyboard::{KeyCode, PhysicalKey};

const LOOK_SENSITIVITY: f32 = 0.0035;
const ORBIT_SENSITIVITY: f32 = 0.004;
const PAN_SENSITIVITY: f32 = 0.002;
const FLY_SPEED: f32 = 12.0;
const SHIFT_FLY_MULTIPLIER: f32 = 2.0;
const MIN_DISTANCE: f32 = 1.0;
const MAX_DISTANCE: f32 = 250.0;

#[derive(Default)]
struct HeldKeys {
    w: bool,
    a: bool,
    s: bool,
    d: bool,
    q: bool,
    e: bool,
    shift: bool,
    alt: bool,
}

pub struct StudioCameraController {
    yaw: f32,
    pitch: f32,
    distance: f32,
    right_mouse_down: bool,
    middle_mouse_down: bool,
    left_mouse_down: bool,
    last_cursor: Option<(f64, f64)>,
    keys: HeldKeys,
}

impl StudioCameraController {
    pub fn from_camera(camera: &Camera) -> Self {
        let offset = camera.eye - camera.target;
        let distance = offset.length().clamp(MIN_DISTANCE, MAX_DISTANCE);
        let dir = if offset.length_squared() > 1e-6 {
            offset.normalize()
        } else {
            Vec3::new(0.0, 0.25, 1.0).normalize()
        };

        let pitch = dir.y.clamp(-1.0, 1.0).asin();
        let yaw = dir.x.atan2(dir.z);

        Self {
            yaw,
            pitch,
            distance,
            right_mouse_down: false,
            middle_mouse_down: false,
            left_mouse_down: false,
            last_cursor: None,
            keys: HeldKeys::default(),
        }
    }

    pub fn focus_on(&mut self, camera: &mut Camera, point: Vec3) {
        camera.target = point;
        self.distance = self.distance.clamp(6.0, 35.0);
        self.apply_from_target(camera);
    }

    pub fn on_cursor_moved(&mut self, camera: &mut Camera, x: f64, y: f64, viewport_active: bool) {
        let prev = self.last_cursor.replace((x, y));
        let Some((px, py)) = prev else {
            return;
        };

        if !viewport_active {
            return;
        }

        let dx = (x - px) as f32;
        let dy = (y - py) as f32;
        if dx == 0.0 && dy == 0.0 {
            return;
        }

        if self.middle_mouse_down {
            let (_, right, up) = self.basis_vectors(camera);
            let pan_scale = (self.distance.max(4.0)) * PAN_SENSITIVITY;
            let delta = (-right * dx + up * dy) * pan_scale;
            camera.eye += delta;
            camera.target += delta;
            return;
        }

        if self.right_mouse_down {
            self.yaw -= dx * LOOK_SENSITIVITY;
            self.pitch = (self.pitch + dy * LOOK_SENSITIVITY).clamp(-1.54, 1.54);
            self.apply_from_eye(camera);
            return;
        }

        if self.keys.alt && self.left_mouse_down {
            self.yaw -= dx * ORBIT_SENSITIVITY;
            self.pitch = (self.pitch + dy * ORBIT_SENSITIVITY).clamp(-1.54, 1.54);
            self.apply_from_target(camera);
        }
    }

    pub fn on_mouse_button(
        &mut self,
        button: MouseButton,
        state: ElementState,
        viewport_hovered: bool,
    ) {
        let pressed = state == ElementState::Pressed;
        match button {
            MouseButton::Right => {
                if pressed {
                    if viewport_hovered {
                        self.right_mouse_down = true;
                    }
                } else {
                    self.right_mouse_down = false;
                }
            }
            MouseButton::Middle => {
                if pressed {
                    if viewport_hovered {
                        self.middle_mouse_down = true;
                    }
                } else {
                    self.middle_mouse_down = false;
                }
            }
            MouseButton::Left => {
                if pressed {
                    if viewport_hovered {
                        self.left_mouse_down = true;
                    }
                } else {
                    self.left_mouse_down = false;
                }
            }
            _ => {}
        }
    }

    pub fn on_mouse_wheel(
        &mut self,
        camera: &mut Camera,
        delta: MouseScrollDelta,
        viewport_hovered: bool,
        egui_wants_keyboard: bool,
    ) {
        if !viewport_hovered || egui_wants_keyboard {
            return;
        }

        let scroll_y = match delta {
            MouseScrollDelta::LineDelta(_, y) => y,
            MouseScrollDelta::PixelDelta(pos) => (pos.y as f32) * 0.02,
        };

        if scroll_y == 0.0 {
            return;
        }

        let zoom_factor = (1.0 - scroll_y * 0.12).clamp(0.4, 2.0);
        self.distance = (self.distance * zoom_factor).clamp(MIN_DISTANCE, MAX_DISTANCE);
        self.apply_from_target(camera);
    }

    pub fn on_key_event(&mut self, event: &KeyEvent) {
        let pressed = event.state == ElementState::Pressed;
        match event.physical_key {
            PhysicalKey::Code(code) => self.set_key_pressed(code, pressed),
            _ => {}
        }
    }

    pub(crate) fn set_key_pressed(&mut self, code: KeyCode, pressed: bool) {
        match code {
            KeyCode::KeyW => self.keys.w = pressed,
            KeyCode::KeyA => self.keys.a = pressed,
            KeyCode::KeyS => self.keys.s = pressed,
            KeyCode::KeyD => self.keys.d = pressed,
            KeyCode::KeyQ => self.keys.q = pressed,
            KeyCode::KeyE => self.keys.e = pressed,
            KeyCode::ShiftLeft | KeyCode::ShiftRight => {
                self.keys.shift = pressed;
            }
            KeyCode::AltLeft | KeyCode::AltRight => {
                self.keys.alt = pressed;
            }
            _ => {}
        }
    }

    pub fn clear_inputs_on_unfocus(&mut self) {
        self.right_mouse_down = false;
        self.middle_mouse_down = false;
        self.left_mouse_down = false;
        self.keys = HeldKeys::default();
    }

    pub fn update(
        &mut self,
        camera: &mut Camera,
        dt_secs: f32,
        viewport_active: bool,
        egui_wants_keyboard: bool,
    ) {
        if egui_wants_keyboard {
            return;
        }

        let fly_active = self.right_mouse_down || viewport_active;
        if !fly_active {
            return;
        }

        let mut move_dir = Vec3::ZERO;
        let (forward, right, world_up) = self.basis_vectors(camera);

        if self.keys.w {
            move_dir += forward;
        }
        if self.keys.s {
            move_dir -= forward;
        }
        if self.keys.d {
            move_dir += right;
        }
        if self.keys.a {
            move_dir -= right;
        }
        if self.keys.e {
            move_dir += world_up;
        }
        if self.keys.q {
            move_dir -= world_up;
        }

        if move_dir.length_squared() > 1e-6 {
            let speed_mult = if self.keys.shift {
                SHIFT_FLY_MULTIPLIER
            } else {
                1.0
            };
            let step = move_dir.normalize() * FLY_SPEED * speed_mult * dt_secs.min(0.1);
            camera.eye += step;
            camera.target += step;
        }
    }

    fn offset_dir(&self) -> Vec3 {
        let cos_pitch = self.pitch.cos();
        Vec3::new(
            self.yaw.sin() * cos_pitch,
            self.pitch.sin(),
            self.yaw.cos() * cos_pitch,
        )
        .normalize()
    }

    fn apply_from_eye(&self, camera: &mut Camera) {
        let look_dir = -self.offset_dir();
        camera.target = camera.eye + look_dir * self.distance;
    }

    fn apply_from_target(&self, camera: &mut Camera) {
        camera.eye = camera.target + self.offset_dir() * self.distance;
    }

    fn basis_vectors(&self, camera: &Camera) -> (Vec3, Vec3, Vec3) {
        let to_eye = self.offset_dir();
        let forward = (-to_eye).normalize_or_zero();
        let world_up = if camera.up.length_squared() > 1e-6 {
            camera.up.normalize()
        } else {
            Vec3::Y
        };
        let right = forward.cross(world_up).normalize_or_zero();
        let up = right.cross(forward).normalize_or_zero();
        (forward, right, up)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn from_camera_clamps_distance() {
        let mut cam = Camera::default();
        cam.target = Vec3::ZERO;
        cam.eye = Vec3::new(0.0, 0.0, 0.1);
        let ctrl = StudioCameraController::from_camera(&cam);
        assert!((ctrl.distance - MIN_DISTANCE).abs() < 1e-5);
    }

    #[test]
    fn focus_on_updates_target_and_clamps_distance() {
        let mut cam = Camera::default();
        cam.target = Vec3::ZERO;
        cam.eye = Vec3::new(0.0, 0.0, 100.0);
        let mut ctrl = StudioCameraController::from_camera(&cam);

        let goal = Vec3::new(5.0, 2.0, -3.0);
        ctrl.focus_on(&mut cam, goal);

        assert_eq!(cam.target, goal);
        assert!((ctrl.distance - 35.0).abs() < 1e-5);
    }

    #[test]
    fn wheel_zoom_respects_hover_and_egui_focus() {
        let mut cam = Camera::default();
        cam.target = Vec3::ZERO;
        cam.eye = Vec3::new(0.0, 0.0, 10.0);
        let mut ctrl = StudioCameraController::from_camera(&cam);
        let initial_dist = ctrl.distance;

        ctrl.on_mouse_wheel(&mut cam, MouseScrollDelta::LineDelta(0.0, 2.0), true, true);
        assert!((ctrl.distance - initial_dist).abs() < 1e-5);

        ctrl.on_mouse_wheel(&mut cam, MouseScrollDelta::LineDelta(0.0, 2.0), true, false);
        assert!(ctrl.distance < initial_dist);
    }

    #[test]
    fn update_moves_forward_with_w_and_stops_on_unfocus() {
        let mut cam = Camera::default();
        cam.target = Vec3::ZERO;
        cam.eye = Vec3::new(0.0, 0.0, 10.0);
        let mut ctrl = StudioCameraController::from_camera(&cam);

        ctrl.set_key_pressed(KeyCode::KeyW, true);
        let eye_before = cam.eye;
        ctrl.update(&mut cam, 0.1, true, false);
        assert!(cam.eye.z < eye_before.z);

        ctrl.clear_inputs_on_unfocus();
        let eye_after_unfocus = cam.eye;
        ctrl.update(&mut cam, 0.1, true, false);
        assert_eq!(cam.eye, eye_after_unfocus);
    }
}
