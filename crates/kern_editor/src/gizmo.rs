use glam::{Mat4, Quat, Vec3};
use kern_renderer::{Camera, Mesh, Vertex};
use std::f32::consts::FRAC_PI_2;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GizmoAxis {
    X,
    Y,
    Z,
}

impl GizmoAxis {
    pub const ALL: [GizmoAxis; 3] = [GizmoAxis::X, GizmoAxis::Y, GizmoAxis::Z];

    pub fn dir(self) -> Vec3 {
        match self {
            GizmoAxis::X => Vec3::X,
            GizmoAxis::Y => Vec3::Y,
            GizmoAxis::Z => Vec3::Z,
        }
    }

    pub fn tip_rotation(self) -> Quat {
        match self {
            GizmoAxis::X => Quat::from_rotation_z(-FRAC_PI_2),
            GizmoAxis::Y => Quat::IDENTITY,
            GizmoAxis::Z => Quat::from_rotation_x(FRAC_PI_2),
        }
    }

    pub fn color(self, highlighted: bool) -> [u8; 4] {
        if highlighted {
            return [255, 230, 60, 255];
        }
        match self {
            GizmoAxis::X => [225, 65, 65, 255],
            GizmoAxis::Y => [75, 210, 85, 255],
            GizmoAxis::Z => [75, 130, 240, 255],
        }
    }
}

pub fn arrow_tip_mesh() -> Mesh {
    let base_y = -0.5_f32;
    let tip_y = 0.5_f32;
    let h = 0.5_f32;

    let b0 = Vec3::new(-h, base_y, -h);
    let b1 = Vec3::new(h, base_y, -h);
    let b2 = Vec3::new(h, base_y, h);
    let b3 = Vec3::new(-h, base_y, h);
    let apex = Vec3::new(0.0, tip_y, 0.0);

    let mut vertices = Vec::new();
    let mut indices: Vec<u16> = Vec::new();

    let mut push_tri = |p0: Vec3,
                        p1: Vec3,
                        p2: Vec3,
                        tc0: [f32; 2],
                        tc1: [f32; 2],
                        tc2: [f32; 2]| {
        let normal = (p1 - p0).cross(p2 - p0).normalize_or_zero();
        let base_idx = vertices.len() as u16;
        vertices.push(Vertex {
            position: p0.to_array(),
            normal: normal.to_array(),
            tex_coords: tc0,
        });
        vertices.push(Vertex {
            position: p1.to_array(),
            normal: normal.to_array(),
            tex_coords: tc1,
        });
        vertices.push(Vertex {
            position: p2.to_array(),
            normal: normal.to_array(),
            tex_coords: tc2,
        });
        indices.extend_from_slice(&[base_idx, base_idx + 1, base_idx + 2]);
    };

    push_tri(b0, apex, b1, [0.0, 0.0], [0.5, 1.0], [1.0, 0.0]);
    push_tri(b1, apex, b2, [0.0, 0.0], [0.5, 1.0], [1.0, 0.0]);
    push_tri(b2, apex, b3, [0.0, 0.0], [0.5, 1.0], [1.0, 0.0]);
    push_tri(b3, apex, b0, [0.0, 0.0], [0.5, 1.0], [1.0, 0.0]);

    push_tri(b0, b2, b1, [0.0, 0.0], [1.0, 1.0], [1.0, 0.0]);
    push_tri(b0, b3, b2, [0.0, 0.0], [0.0, 1.0], [1.0, 1.0]);

    Mesh::new(vertices, indices)
}

#[derive(Debug, Clone, Copy)]
pub struct Ray {
    pub origin: Vec3,
    pub dir: Vec3,
}

#[derive(Debug, Clone, Copy)]
struct DragState {
    axis: GizmoAxis,
    start_object_pos: Vec3,
    start_axis_t: f32,
}

#[derive(Debug, Default)]
pub struct MovementGizmo {
    pub hovered: Option<GizmoAxis>,
    drag: Option<DragState>,
}

impl MovementGizmo {
    pub fn is_dragging(&self) -> bool {
        self.drag.is_some()
    }

    pub fn active_axis(&self) -> Option<GizmoAxis> {
        self.drag.map(|d| d.axis).or(self.hovered)
    }

    pub fn clear(&mut self) {
        self.hovered = None;
        self.drag = None;
    }

    pub fn handle_scale(camera: &Camera, origin: Vec3) -> f32 {
        let dist = (camera.eye - origin).length().max(0.5);
        (dist * 0.14).clamp(0.4, 25.0)
    }

    pub fn ray_from_viewport_cursor(
        camera: &Camera,
        cursor_logical: (f64, f64),
        viewport_rect_logical: [f32; 4],
        viewport_px: [u32; 2],
    ) -> Option<Ray> {
        let [min_x, min_y, max_x, max_y] = viewport_rect_logical;
        let width = max_x - min_x;
        let height = max_y - min_y;
        if width <= 1.0 || height <= 1.0 {
            return None;
        }

        let cx = cursor_logical.0 as f32;
        let cy = cursor_logical.1 as f32;
        if cx < min_x || cx > max_x || cy < min_y || cy > max_y {
            return None;
        }

        let u = (cx - min_x) / width;
        let v = (cy - min_y) / height;
        let ndc_x = u * 2.0 - 1.0;
        let ndc_y = 1.0 - v * 2.0;

        let aspect = (viewport_px[0].max(1) as f32) / (viewport_px[1].max(1) as f32);
        let up = if camera.up.length_squared() > 1e-6 {
            camera.up.normalize()
        } else {
            Vec3::Y
        };
        let view = Mat4::look_at_rh(camera.eye, camera.target, up);
        let zfar = camera.zfar.max(100.0);
        let proj = Mat4::perspective_rh(45.0_f32.to_radians(), aspect, 0.1, zfar);
        let inv_vp = (proj * view).inverse();

        let near_clip = Vec3::new(ndc_x, ndc_y, 0.0);
        let far_clip = Vec3::new(ndc_x, ndc_y, 1.0);
        let near_world = inv_vp.project_point3(near_clip);
        let far_world = inv_vp.project_point3(far_clip);
        let dir = (far_world - near_world).normalize_or_zero();

        if dir.length_squared() <= 1e-6 {
            return None;
        }

        Some(Ray {
            origin: camera.eye,
            dir,
        })
    }

    pub fn pick_axis(&self, ray: Ray, camera: &Camera, origin: Vec3) -> Option<GizmoAxis> {
        let scale = Self::handle_scale(camera, origin);
        let axis_len = scale * 1.25;
        let hit_radius = (scale * 0.16).max(0.08);

        let mut best: Option<(GizmoAxis, f32)> = None;
        for axis in GizmoAxis::ALL {
            let axis_dir = axis.dir();
            let seg_end = origin + axis_dir * axis_len;
            let dist = ray_to_segment_distance(ray, origin, seg_end);
            if dist <= hit_radius {
                let is_closer = best.map(|(_, d)| dist < d).unwrap_or(true);
                if is_closer {
                    best = Some((axis, dist));
                }
            }
        }

        best.map(|(axis, _)| axis)
    }

    pub fn update_hover(&mut self, ray: Option<Ray>, camera: &Camera, target_pos: Option<Vec3>) {
        if self.drag.is_some() {
            return;
        }
        self.hovered = match (ray, target_pos) {
            (Some(r), Some(pos)) => self.pick_axis(r, camera, pos),
            _ => None,
        };
    }

    pub fn begin_drag(&mut self, ray: Ray, camera: &Camera, origin: Vec3) -> bool {
        let Some(axis) = self.pick_axis(ray, camera, origin) else {
            return false;
        };
        let Some(t) = closest_t_on_axis(ray, origin, axis.dir()) else {
            return false;
        };

        self.hovered = Some(axis);
        self.drag = Some(DragState {
            axis,
            start_object_pos: origin,
            start_axis_t: t,
        });
        true
    }

    pub fn update_drag(&mut self, ray: Ray) -> Option<Vec3> {
        let drag = self.drag?;
        let current_t = closest_t_on_axis(ray, drag.start_object_pos, drag.axis.dir())?;
        let delta_t = current_t - drag.start_axis_t;
        Some(drag.start_object_pos + drag.axis.dir() * delta_t)
    }

    pub fn end_drag(&mut self) {
        self.drag = None;
    }

    pub fn axis_transforms(&self, camera: &Camera, origin: Vec3) -> [(GizmoAxis, Vec3, Quat, Vec3); 3] {
        let scale = Self::handle_scale(camera, origin);
        let shaft_len = scale * 1.0;
        let shaft_thickness = (scale * 0.045).max(0.02);

        let x_pos = origin + Vec3::X * (shaft_len * 0.5);
        let x_scale = Vec3::new(shaft_len, shaft_thickness, shaft_thickness);

        let y_pos = origin + Vec3::Y * (shaft_len * 0.5);
        let y_scale = Vec3::new(shaft_thickness, shaft_len, shaft_thickness);

        let z_pos = origin + Vec3::Z * (shaft_len * 0.5);
        let z_scale = Vec3::new(shaft_thickness, shaft_thickness, shaft_len);

        [
            (GizmoAxis::X, x_pos, Quat::IDENTITY, x_scale),
            (GizmoAxis::Y, y_pos, Quat::IDENTITY, y_scale),
            (GizmoAxis::Z, z_pos, Quat::IDENTITY, z_scale),
        ]
    }

    pub fn tip_transforms(&self, camera: &Camera, origin: Vec3) -> [(GizmoAxis, Vec3, Quat, Vec3); 3] {
        let scale = Self::handle_scale(camera, origin);
        let shaft_len = scale * 1.0;
        let tip_len = scale * 0.28;
        let tip_width = (scale * 0.16).max(0.07);

        let center_offset = shaft_len + tip_len * 0.5;
        let arrow_scale = Vec3::new(tip_width, tip_len, tip_width);

        [
            (
                GizmoAxis::X,
                origin + Vec3::X * center_offset,
                GizmoAxis::X.tip_rotation(),
                arrow_scale,
            ),
            (
                GizmoAxis::Y,
                origin + Vec3::Y * center_offset,
                GizmoAxis::Y.tip_rotation(),
                arrow_scale,
            ),
            (
                GizmoAxis::Z,
                origin + Vec3::Z * center_offset,
                GizmoAxis::Z.tip_rotation(),
                arrow_scale,
            ),
        ]
    }
}

fn closest_t_on_axis(ray: Ray, axis_origin: Vec3, axis_dir: Vec3) -> Option<f32> {
    let u = axis_dir.normalize_or_zero();
    let v = ray.dir.normalize_or_zero();
    let w0 = axis_origin - ray.origin;

    let a = u.dot(u);
    let b = u.dot(v);
    let c = v.dot(v);
    let d = u.dot(w0);
    let e = v.dot(w0);

    let denom = a * c - b * b;
    if denom.abs() < 1e-6 {
        return None;
    }

    Some((b * e - c * d) / denom)
}

fn ray_to_segment_distance(ray: Ray, seg_a: Vec3, seg_b: Vec3) -> f32 {
    let seg = seg_b - seg_a;
    let seg_len_sq = seg.length_squared();
    if seg_len_sq < 1e-8 {
        return ray_to_point_distance(ray, seg_a);
    }

    let u = seg / seg_len_sq.sqrt();
    let v = ray.dir.normalize_or_zero();
    let w0 = seg_a - ray.origin;

    let a = u.dot(u);
    let b = u.dot(v);
    let c = v.dot(v);
    let d = u.dot(w0);
    let e = v.dot(w0);

    let denom = a * c - b * b;
    let sc = if denom.abs() < 1e-6 {
        0.0
    } else {
        ((b * e - c * d) / denom).clamp(0.0, seg_len_sq.sqrt())
    };

    let closest_on_seg = seg_a + u * sc;
    ray_to_point_distance(ray, closest_on_seg)
}

fn ray_to_point_distance(ray: Ray, pt: Vec3) -> f32 {
    let to_pt = pt - ray.origin;
    let proj = to_pt.dot(ray.dir).max(0.0);
    let closest = ray.origin + ray.dir * proj;
    (pt - closest).length()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_camera() -> Camera {
        Camera {
            eye: Vec3::new(10.0, 10.0, 10.0),
            target: Vec3::ZERO,
            up: Vec3::Y,
            fovy_deg: 45.0,
            znear: 0.1,
            zfar: 200.0,
        }
    }

    #[test]
    fn arrow_tip_mesh_has_valid_vertices_and_indices() {
        let mesh = arrow_tip_mesh();
        assert!(!mesh.vertices.is_empty());
        assert!(!mesh.indices.is_empty());
        assert_eq!(mesh.indices.len() % 3, 0);

        let max_idx = mesh.vertices.len() as u16;
        for &idx in &mesh.indices {
            assert!(idx < max_idx);
        }
    }

    #[test]
    fn pick_axis_hits_x_axis_and_misses_distant_ray() {
        let cam = test_camera();
        let origin = Vec3::ZERO;
        let gizmo = MovementGizmo::default();

        let hit_ray = Ray {
            origin: Vec3::new(0.5, 0.0, 5.0),
            dir: -Vec3::Z,
        };
        assert_eq!(gizmo.pick_axis(hit_ray, &cam, origin), Some(GizmoAxis::X));

        let miss_ray = Ray {
            origin: Vec3::new(50.0, 50.0, 50.0),
            dir: Vec3::X,
        };
        assert_eq!(gizmo.pick_axis(miss_ray, &cam, origin), None);
    }

    #[test]
    fn drag_constrains_motion_to_picked_axis() {
        let cam = test_camera();
        let origin = Vec3::ZERO;
        let mut gizmo = MovementGizmo::default();

        let start_ray = Ray {
            origin: Vec3::new(0.5, 0.0, 5.0),
            dir: -Vec3::Z,
        };
        assert!(gizmo.begin_drag(start_ray, &cam, origin));
        assert!(gizmo.is_dragging());

        let move_ray = Ray {
            origin: Vec3::new(2.0, 1.5, 4.0),
            dir: -Vec3::Z,
        };
        let pos = gizmo.update_drag(move_ray).expect("should compute dragged pos");
        assert!((pos.x - 2.0).abs() < 1e-4);
        assert_eq!(pos.y, 0.0);
        assert_eq!(pos.z, 0.0);

        gizmo.end_drag();
        assert!(!gizmo.is_dragging());
    }
}
