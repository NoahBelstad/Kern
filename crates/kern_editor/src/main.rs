mod camera_controller;
mod gizmo;
mod scene_sync;
mod scene_tree;

use camera_controller::StudioCameraController;
use gizmo::{GizmoMode, ObjectGizmo, Ray, MIN_PART_SIZE};
use glam::{Mat4, Quat, Vec3};
use kern_renderer::{Camera, Renderer, Scene, Transform};
use kern_ui::{
    EditorUi, ExplorerAction, ExplorerItem, ExplorerKind, GizmoMode as UiGizmoMode, InspectorEdit,
    InspectorKindData, InspectorSelection, SnapSettings, ToolbarAction, VIEWPORT_FORMAT,
};
use kern_window::{run_window, GraphicsContext, WindowConfig, WindowHost};
use scene_sync::sync_tree_and_gizmo_to_renderer_scene;
use scene_tree::{
    InstanceKind, NodeId, SceneTree, DEFAULT_LIGHT_COLOR, DEFAULT_LIGHT_INTENSITY,
    DEFAULT_LIGHT_POSITION, DEFAULT_PART_SIZE,
};
use std::time::Instant;
use winit::event::{ElementState, MouseButton, WindowEvent};
use winit::keyboard::{KeyCode, PhysicalKey};

const INITIAL_CAMERA_EYE: Vec3 = Vec3::new(14.0, 7.0, 0.0);
const INITIAL_CAMERA_TARGET: Vec3 = Vec3::new(0.0, 0.5, 0.0);

fn gizmo_to_ui(mode: GizmoMode) -> UiGizmoMode {
    match mode {
        GizmoMode::Select => UiGizmoMode::Select,
        GizmoMode::Move => UiGizmoMode::Move,
        GizmoMode::Scale => UiGizmoMode::Size,
        GizmoMode::Rotate => UiGizmoMode::Rotate,
    }
}

fn ui_to_gizmo(mode: UiGizmoMode) -> GizmoMode {
    match mode {
        UiGizmoMode::Select => GizmoMode::Select,
        UiGizmoMode::Move => GizmoMode::Move,
        UiGizmoMode::Size => GizmoMode::Scale,
        UiGizmoMode::Rotate => GizmoMode::Rotate,
    }
}

fn snap_changed_scalar(old_val: f32, new_val: f32, step: f32) -> f32 {
    if step <= 0.0 || !step.is_finite() {
        return new_val;
    }
    if (new_val - old_val).abs() <= 1e-5 {
        return old_val;
    }
    (new_val / step).round() * step
}

fn snap_changed_vec3(old_v: Vec3, new_v: Vec3, step: f32) -> Vec3 {
    Vec3::new(
        snap_changed_scalar(old_v.x, new_v.x, step),
        snap_changed_scalar(old_v.y, new_v.y, step),
        snap_changed_scalar(old_v.z, new_v.z, step),
    )
}

fn snap_changed_quat_euler(old_q: Quat, new_q: Quat, step_deg: f32) -> Quat {
    if step_deg <= 0.0 || !step_deg.is_finite() {
        return new_q.normalize();
    }
    let (ox, oy, oz) = old_q.normalize().to_euler(glam::EulerRot::XYZ);
    let (nx, ny, nz) = new_q.normalize().to_euler(glam::EulerRot::XYZ);

    let ox_deg = ox.to_degrees();
    let oy_deg = oy.to_degrees();
    let oz_deg = oz.to_degrees();

    let sx = snap_changed_scalar(ox_deg, nx.to_degrees(), step_deg).to_radians();
    let sy = snap_changed_scalar(oy_deg, ny.to_degrees(), step_deg).to_radians();
    let sz = snap_changed_scalar(oz_deg, nz.to_degrees(), step_deg).to_radians();

    Quat::from_euler(glam::EulerRot::XYZ, sx, sy, sz).normalize()
}

/// Slab ray-AABB intersection in local space (`box_min`, `box_max`).
/// Returns distance `t >= 0.0` along `ray` if hit.
fn ray_aabb_hit(ray: Ray, box_min: Vec3, box_max: Vec3) -> Option<f32> {
    let mut tmin = 0.0_f32;
    let mut tmax = f32::INFINITY;

    for axis in 0..3 {
        let origin_c = ray.origin[axis];
        let dir_c = ray.dir[axis];
        let min_c = box_min[axis];
        let max_c = box_max[axis];

        if dir_c.abs() < 1e-6 {
            if origin_c < min_c || origin_c > max_c {
                return None;
            }
        } else {
            let inv_d = 1.0 / dir_c;
            let mut t1 = (min_c - origin_c) * inv_d;
            let mut t2 = (max_c - origin_c) * inv_d;
            if t1 > t2 {
                std::mem::swap(&mut t1, &mut t2);
            }
            tmin = tmin.max(t1);
            tmax = tmax.min(t2);
            if tmin > tmax {
                return None;
            }
        }
    }

    Some(tmin)
}

/// Ray vs oriented box (OBB) intersection.
fn ray_obb_hit(ray: Ray, center: Vec3, rotation: Quat, size: Vec3) -> Option<f32> {
    let rot = rotation.normalize();
    let inv_rot = rot.inverse();
    let local_ray = Ray {
        origin: inv_rot * (ray.origin - center),
        dir: (inv_rot * ray.dir).normalize_or_zero(),
    };
    if local_ray.dir.length_squared() <= 1e-6 {
        return None;
    }
    let half = size * 0.5;
    ray_aabb_hit(local_ray, -half, half)
}

struct EditorApp {
    pub scene: Scene,
    pub scene_tree: SceneTree,
    pub camera_controller: StudioCameraController,
    pub gizmo: ObjectGizmo,
    pub snap: SnapSettings,
}

impl Default for EditorApp {
    fn default() -> Self {
        let mut scene = Scene::new();
        scene.camera = Camera {
            eye: INITIAL_CAMERA_EYE,
            target: INITIAL_CAMERA_TARGET,
            zfar: 300.0,
            ..Camera::default()
        };

        let camera_controller = StudioCameraController::from_camera(&scene.camera);

        let mut scene_tree = SceneTree::new();
        let workspace_id = scene_tree.workspace_id;
        scene_tree.add_light(
            Some(workspace_id),
            "Light",
            DEFAULT_LIGHT_POSITION,
            DEFAULT_LIGHT_COLOR,
            DEFAULT_LIGHT_INTENSITY,
            true,
        );
        scene_tree.add_part(
            Some(workspace_id),
            "Part",
            DEFAULT_PART_SIZE,
            Vec3::new(0.0, 0.5, 0.0),
            Quat::IDENTITY,
        );

        Self {
            scene,
            scene_tree,
            camera_controller,
            gizmo: ObjectGizmo::default(),
            snap: SnapSettings::default(),
        }
    }
}

impl EditorApp {
    fn update(
        &mut self,
        dt_secs: f32,
        viewport_hovered: bool,
        viewport_dragging: bool,
        egui_wants_keyboard: bool,
    ) {
        self.camera_controller.update(
            &mut self.scene.camera,
            dt_secs,
            (viewport_hovered || viewport_dragging) && !self.gizmo.is_dragging(),
            egui_wants_keyboard,
        );
        let camera = self.scene.camera.clone();
        sync_tree_and_gizmo_to_renderer_scene(
            &self.scene_tree,
            &camera,
            &self.gizmo,
            &mut self.scene,
        );
    }

    fn pick_part_node(&self, ray: Ray) -> Option<NodeId> {
        let mut best: Option<(NodeId, f32)> = None;
        for &root_id in self.scene_tree.roots() {
            self.pick_part_recursive(root_id, Mat4::IDENTITY, ray, &mut best);
        }
        best.map(|(id, _)| id)
    }

    fn pick_part_recursive(
        &self,
        node_id: NodeId,
        parent_world: Mat4,
        ray: Ray,
        best: &mut Option<(NodeId, f32)>,
    ) {
        let Some(node) = self.scene_tree.get(node_id) else {
            return;
        };

        let next_parent_world = match node.kind {
            InstanceKind::Folder | InstanceKind::Light { .. } => parent_world,
            InstanceKind::Part {
                size,
                position,
                rotation,
                ..
            } => {
                let local_transform = Transform {
                    position,
                    rotation,
                    scale: size,
                };
                let world_matrix = parent_world * local_transform.to_matrix();
                let (world_scale, world_rot, world_pos) =
                    world_matrix.to_scale_rotation_translation();

                if let Some(dist) = ray_obb_hit(ray, world_pos, world_rot, world_scale) {
                    let is_closer = best.map(|(_, d)| dist < d).unwrap_or(true);
                    if is_closer {
                        *best = Some((node_id, dist));
                    }
                }

                Mat4::from_translation(world_pos) * Mat4::from_quat(world_rot)
            }
        };

        for &child_id in &node.children {
            self.pick_part_recursive(child_id, next_parent_world, ray, best);
        }
    }

    fn handle_viewport_click(&mut self, ray: Ray) {
        let hit = self.pick_part_node(ray);
        match self.gizmo.mode {
            GizmoMode::Select => {
                // In Select mode, clicking empty space clears selection.
                self.scene_tree.selected = hit;
            }
            GizmoMode::Move | GizmoMode::Scale | GizmoMode::Rotate => {
                // In transform modes, clicking a part selects it (leaving selection if empty).
                if let Some(id) = hit {
                    self.scene_tree.selected = Some(id);
                }
            }
        }
    }

    pub fn selected_position(&self) -> Option<Vec3> {
        let selected_id = self.scene_tree.selected?;
        let node = self.scene_tree.get(selected_id)?;
        match node.kind {
            InstanceKind::Part { position, .. } | InstanceKind::Light { position, .. } => {
                Some(position)
            }
            InstanceKind::Folder => None,
        }
    }

    pub fn selected_part_transform(&self) -> Option<(Vec3, Vec3, Quat)> {
        let selected_id = self.scene_tree.selected?;
        let node = self.scene_tree.get(selected_id)?;
        match node.kind {
            InstanceKind::Part {
                position,
                size,
                rotation,
                ..
            } => Some((position, size, rotation)),
            InstanceKind::Light { .. } | InstanceKind::Folder => None,
        }
    }

    pub fn set_selected_position(&mut self, new_pos: Vec3, shift_held: bool) {
        let Some(selected_id) = self.scene_tree.selected else {
            return;
        };
        let Some(node) = self.scene_tree.get_mut(selected_id) else {
            return;
        };
        match &mut node.kind {
            InstanceKind::Part { position, .. } | InstanceKind::Light { position, .. } => {
                *position = if !shift_held && self.snap.move_enabled {
                    snap_changed_vec3(*position, new_pos, self.snap.move_step)
                } else {
                    new_pos
                };
            }
            InstanceKind::Folder => {}
        }
    }

    pub fn set_selected_part_size(&mut self, new_size: Vec3, shift_held: bool) {
        let Some(selected_id) = self.scene_tree.selected else {
            return;
        };
        let Some(node) = self.scene_tree.get_mut(selected_id) else {
            return;
        };
        if let InstanceKind::Part { size, .. } = &mut node.kind {
            let candidate = if !shift_held && self.snap.scale_enabled {
                snap_changed_vec3(*size, new_size, self.snap.scale_step)
            } else {
                new_size
            };
            *size = Vec3::new(
                candidate.x.max(MIN_PART_SIZE),
                candidate.y.max(MIN_PART_SIZE),
                candidate.z.max(MIN_PART_SIZE),
            );
        }
    }

    pub fn set_selected_part_rotation(&mut self, new_rotation: Quat, shift_held: bool) {
        let Some(selected_id) = self.scene_tree.selected else {
            return;
        };
        let Some(node) = self.scene_tree.get_mut(selected_id) else {
            return;
        };
        if let InstanceKind::Part { rotation, .. } = &mut node.kind {
            *rotation = if !shift_held && self.snap.rotate_enabled {
                snap_changed_quat_euler(*rotation, new_rotation, self.snap.rotate_deg)
            } else {
                new_rotation.normalize()
            };
        }
    }

    fn focus_selected(&mut self) {
        let Some(selected_id) = self.scene_tree.selected else {
            return;
        };
        let Some(node) = self.scene_tree.get(selected_id) else {
            return;
        };

        let focus_point = match node.kind {
            InstanceKind::Part { position, .. } => Some(position),
            InstanceKind::Light { position, .. } => Some(position),
            InstanceKind::Folder => None,
        };

        if let Some(pt) = focus_point {
            self.camera_controller.focus_on(&mut self.scene.camera, pt);
        }
    }

    fn build_explorer_items(&self) -> Vec<ExplorerItem> {
        let mut out = Vec::new();
        for &root_id in self.scene_tree.roots() {
            self.collect_item(root_id, 0, &mut out);
        }
        out
    }

    fn collect_item(&self, node_id: NodeId, depth: usize, out: &mut Vec<ExplorerItem>) {
        let Some(node) = self.scene_tree.get(node_id) else {
            return;
        };

        let kind = match node.kind {
            InstanceKind::Folder => ExplorerKind::Folder,
            InstanceKind::Part { .. } => ExplorerKind::Part,
            InstanceKind::Light { .. } => ExplorerKind::Light,
        };

        out.push(ExplorerItem {
            id: node.id.0,
            name: node.name.clone(),
            kind,
            depth,
            selected: self.scene_tree.selected == Some(node.id),
            is_workspace: node.id == self.scene_tree.workspace_id,
        });

        for &child_id in &node.children {
            self.collect_item(child_id, depth + 1, out);
        }
    }

    fn build_inspector_selection(&self) -> Option<InspectorSelection> {
        let selected_id = self.scene_tree.selected?;
        let node = self.scene_tree.get(selected_id)?;

        let kind = match node.kind {
            InstanceKind::Folder => InspectorKindData::Folder,
            InstanceKind::Part {
                size,
                position,
                rotation,
                use_texture,
                use_color,
                color,
            } => {
                let (rx, ry, rz) = rotation.to_euler(glam::EulerRot::XYZ);
                InspectorKindData::Part {
                    size: size.to_array(),
                    position: position.to_array(),
                    rotation_deg: [rx.to_degrees(), ry.to_degrees(), rz.to_degrees()],
                    use_texture,
                    texture_path: node.texture_path.clone(),
                    use_color,
                    color: color.to_array(),
                }
            }
            InstanceKind::Light {
                position,
                color,
                intensity,
                shadows_enabled,
            } => InspectorKindData::Light {
                position: position.to_array(),
                color: color.to_array(),
                intensity,
                shadows_enabled,
            },
        };

        Some(InspectorSelection {
            id: node.id.0,
            name: node.name.clone(),
            kind,
            is_workspace: node.id == self.scene_tree.workspace_id,
        })
    }

    fn apply_explorer_action(&mut self, action: ExplorerAction) {
        match action {
            ExplorerAction::Select(raw_id) => {
                let id = NodeId(raw_id);
                if self.scene_tree.get(id).is_some() {
                    self.scene_tree.selected = Some(id);
                }
            }
            ExplorerAction::AddFolder { parent_id } => {
                let parent = NodeId(parent_id);
                if let Some(new_id) =
                    self.scene_tree
                        .add_child(Some(parent), "Folder", InstanceKind::Folder)
                {
                    self.scene_tree.selected = Some(new_id);
                }
            }
            ExplorerAction::AddPart { parent_id } => {
                let parent = NodeId(parent_id);
                if let Some(new_id) = self.scene_tree.add_part(
                    Some(parent),
                    "Part",
                    DEFAULT_PART_SIZE,
                    Vec3::ZERO,
                    Quat::IDENTITY,
                ) {
                    self.scene_tree.selected = Some(new_id);
                }
            }
            ExplorerAction::AddLight { parent_id } => {
                let parent = NodeId(parent_id);
                if let Some(new_id) = self.scene_tree.add_light(
                    Some(parent),
                    "Light",
                    DEFAULT_LIGHT_POSITION,
                    DEFAULT_LIGHT_COLOR,
                    DEFAULT_LIGHT_INTENSITY,
                    true,
                ) {
                    self.scene_tree.selected = Some(new_id);
                }
            }
            ExplorerAction::Delete(raw_id) => {
                let id = NodeId(raw_id);
                let _ = self.scene_tree.remove(id);
            }
        }
    }

    fn apply_inspector_edit(&mut self, edit: InspectorEdit) {
        match edit {
            InspectorEdit::Rename { id, name } => {
                let node_id = NodeId(id);
                if node_id == self.scene_tree.workspace_id {
                    return;
                }
                if let Some(node) = self.scene_tree.get_mut(node_id) {
                    node.name = name;
                }
            }
            InspectorEdit::PartTransform {
                id,
                size,
                position,
                rotation_deg,
            } => {
                let node_id = NodeId(id);
                if let Some(node) = self.scene_tree.get_mut(node_id) {
                    if let InstanceKind::Part {
                        size: s,
                        position: p,
                        rotation: r,
                        ..
                    } = &mut node.kind
                    {
                        *s = Vec3::new(
                            size[0].max(MIN_PART_SIZE),
                            size[1].max(MIN_PART_SIZE),
                            size[2].max(MIN_PART_SIZE),
                        );
                        *p = Vec3::from_array(position);
                        *r = Quat::from_euler(
                            glam::EulerRot::XYZ,
                            rotation_deg[0].to_radians(),
                            rotation_deg[1].to_radians(),
                            rotation_deg[2].to_radians(),
                        );
                    }
                }
            }
            InspectorEdit::PartAppearance {
                id,
                use_texture,
                texture_path,
                use_color,
                color,
            } => {
                let node_id = NodeId(id);
                if let Some(node) = self.scene_tree.get_mut(node_id) {
                    if let InstanceKind::Part {
                        use_texture: ut,
                        use_color: uc,
                        color: c,
                        ..
                    } = &mut node.kind
                    {
                        *ut = use_texture;
                        *uc = use_color;
                        *c = Vec3::from_array(color);
                    }
                    node.texture_path = texture_path;
                }
            }
            InspectorEdit::LightProps {
                id,
                position,
                color,
                intensity,
                shadows_enabled,
            } => {
                let node_id = NodeId(id);
                if let Some(node) = self.scene_tree.get_mut(node_id) {
                    if let InstanceKind::Light {
                        position: p,
                        color: c,
                        intensity: i,
                        shadows_enabled: shd,
                    } = &mut node.kind
                    {
                        *p = Vec3::from_array(position);
                        *c = Vec3::from_array(color);
                        *i = intensity;
                        *shd = shadows_enabled;
                    }
                }
            }
        }
    }

    fn apply_toolbar_action(&mut self, action: ToolbarAction) {
        match action {
            ToolbarAction::SetGizmoMode(mode) => {
                self.gizmo.set_mode(ui_to_gizmo(mode));
            }
            ToolbarAction::SetSnapSettings(snap) => {
                self.snap = snap;
            }
            ToolbarAction::SelectCategory(_) => {}
        }
    }
}

struct EditorHost {
    app: EditorApp,
    last_frame_time: Instant,
    scene_renderer: Option<Renderer>,
    ui: Option<EditorUi>,
    cursor_logical: Option<(f64, f64)>,
    viewport_rect_logical: [f32; 4],
    viewport_dragging: bool,
    egui_wants_keyboard: bool,
    shift_held: bool,
}

impl Default for EditorHost {
    fn default() -> Self {
        Self {
            app: EditorApp::default(),
            last_frame_time: Instant::now(),
            scene_renderer: None,
            ui: None,
            cursor_logical: None,
            viewport_rect_logical: [0.0; 4],
            viewport_dragging: false,
            egui_wants_keyboard: false,
            shift_held: false,
        }
    }
}

impl EditorHost {
    fn is_cursor_in_viewport(&self) -> bool {
        let Some((x, y)) = self.cursor_logical else {
            return false;
        };
        let [min_x, min_y, max_x, max_y] = self.viewport_rect_logical;
        let xf = x as f32;
        let yf = y as f32;
        xf >= min_x && xf <= max_x && yf >= min_y && yf <= max_y
    }

    fn current_ray(&self) -> Option<Ray> {
        let cursor = self.cursor_logical?;
        let vp_px = self.ui.as_ref()?.scene_viewport.size();
        ObjectGizmo::ray_from_viewport_cursor(
            &self.app.scene.camera,
            cursor,
            self.viewport_rect_logical,
            vp_px,
        )
    }
}

impl WindowHost for EditorHost {
    fn on_ready(&mut self, gfx: &GraphicsContext) {
        let scene_renderer = Renderer::new(&gfx.device, &gfx.queue, VIEWPORT_FORMAT, 1, 1);
        let ui = EditorUi::new(&gfx.window, &gfx.device, gfx.surface_format());
        gfx.window.set_cursor_visible(true);
        self.scene_renderer = Some(scene_renderer);
        self.ui = Some(ui);
        self.last_frame_time = Instant::now();
    }

    fn on_window_event(&mut self, gfx: &GraphicsContext, event: &WindowEvent) {
        if let Some(ui) = self.ui.as_mut() {
            let _ = ui.on_window_event(&gfx.window, event);
            self.egui_wants_keyboard = ui.wants_keyboard_input();
        }

        let hovered = self.is_cursor_in_viewport();
        let active = hovered || self.viewport_dragging;

        match event {
            WindowEvent::ModifiersChanged(modifiers) => {
                self.shift_held = modifiers.state().shift_key();
            }
            WindowEvent::CursorMoved { position, .. } => {
                let scale = gfx.window.scale_factor();
                let lx = position.x / scale;
                let ly = position.y / scale;
                self.cursor_logical = Some((lx, ly));

                let shift = self.shift_held;
                let ray = self.current_ray();
                if let Some(r) = ray {
                    if let Some(new_pos) = self.app.gizmo.update_move_drag(r) {
                        self.app.set_selected_position(new_pos, shift);
                    } else if let Some(new_rot) = self.app.gizmo.update_rotate_drag(r) {
                        self.app.set_selected_part_rotation(new_rot, shift);
                    } else if let Some(origin) =
                        self.app.selected_part_transform().map(|(pos, _, _)| pos)
                    {
                        if let Some(new_size) = self.app.gizmo.update_scale_drag(r, origin) {
                            self.app.set_selected_part_size(new_size, shift);
                        } else {
                            self.app.gizmo.update_hover(
                                Some(r),
                                &self.app.scene.camera,
                                self.app.selected_position(),
                                true,
                            );
                        }
                    } else {
                        self.app.gizmo.update_hover(
                            Some(r),
                            &self.app.scene.camera,
                            self.app.selected_position(),
                            false,
                        );
                    }
                } else {
                    self.app.gizmo.update_hover(
                        None,
                        &self.app.scene.camera,
                        self.app.selected_position(),
                        self.app.selected_part_transform().is_some(),
                    );
                }

                if !self.app.gizmo.is_dragging() {
                    self.app.camera_controller.on_cursor_moved(
                        &mut self.app.scene.camera,
                        lx,
                        ly,
                        active,
                    );
                }
            }
            WindowEvent::MouseInput { state, button, .. } => {
                let mut started_gizmo_drag = false;
                let mut click_ray: Option<Ray> = None;

                if *button == MouseButton::Left && *state == ElementState::Pressed && hovered {
                    if let Some(ray) = self.current_ray() {
                        click_ray = Some(ray);
                        match self.app.gizmo.mode {
                            GizmoMode::Select => {}
                            GizmoMode::Move => {
                                if let Some(pos) = self.app.selected_position() {
                                    started_gizmo_drag = self.app.gizmo.begin_move_drag(
                                        ray,
                                        &self.app.scene.camera,
                                        pos,
                                    );
                                }
                            }
                            GizmoMode::Scale => {
                                if let Some((pos, size, _)) = self.app.selected_part_transform() {
                                    started_gizmo_drag = self.app.gizmo.begin_scale_drag(
                                        ray,
                                        &self.app.scene.camera,
                                        pos,
                                        size,
                                    );
                                }
                            }
                            GizmoMode::Rotate => {
                                if let Some((pos, _, rot)) = self.app.selected_part_transform() {
                                    started_gizmo_drag = self.app.gizmo.begin_rotate_drag(
                                        ray,
                                        &self.app.scene.camera,
                                        pos,
                                        rot,
                                    );
                                }
                            }
                        }

                        if !started_gizmo_drag {
                            self.app.handle_viewport_click(ray);
                        }
                    }
                }

                if *button == MouseButton::Left && *state == ElementState::Released {
                    self.app.gizmo.end_drag();
                    let _ = click_ray;
                }

                if *button == MouseButton::Right {
                    if *state == ElementState::Pressed && hovered {
                        gfx.window.set_cursor_visible(false);
                    } else if *state == ElementState::Released {
                        gfx.window.set_cursor_visible(true);
                    }
                }
                if *state == ElementState::Pressed && hovered && !started_gizmo_drag {
                    self.viewport_dragging = true;
                } else if *state == ElementState::Released {
                    self.viewport_dragging = false;
                }

                if !started_gizmo_drag && !self.app.gizmo.is_dragging() {
                    self.app
                        .camera_controller
                        .on_mouse_button(*button, *state, hovered);
                }
            }
            WindowEvent::MouseWheel { delta, .. } => {
                self.app.camera_controller.on_mouse_wheel(
                    &mut self.app.scene.camera,
                    *delta,
                    hovered,
                    self.egui_wants_keyboard,
                );
            }
            WindowEvent::KeyboardInput { event: key_ev, .. } => {
                if matches!(
                    key_ev.physical_key,
                    PhysicalKey::Code(KeyCode::ShiftLeft) | PhysicalKey::Code(KeyCode::ShiftRight)
                ) {
                    self.shift_held = key_ev.state == ElementState::Pressed;
                }

                self.app.camera_controller.on_key_event(key_ev);
                if key_ev.state == ElementState::Pressed
                    && !key_ev.repeat
                    && !self.egui_wants_keyboard
                {
                    match key_ev.physical_key {
                        PhysicalKey::Code(KeyCode::Digit1) => {
                            self.app.gizmo.set_mode(GizmoMode::Select);
                        }
                        PhysicalKey::Code(KeyCode::Digit2) => {
                            self.app.gizmo.set_mode(GizmoMode::Move);
                        }
                        PhysicalKey::Code(KeyCode::Digit3) => {
                            self.app.gizmo.set_mode(GizmoMode::Scale);
                        }
                        PhysicalKey::Code(KeyCode::Digit4) => {
                            self.app.gizmo.set_mode(GizmoMode::Rotate);
                        }
                        PhysicalKey::Code(KeyCode::KeyF) if hovered => {
                            self.app.focus_selected();
                        }
                        _ => {}
                    }
                }
            }
            WindowEvent::Focused(false) => {
                gfx.window.set_cursor_visible(true);
                self.viewport_dragging = false;
                self.shift_held = false;
                self.app.gizmo.clear();
                self.app.camera_controller.clear_inputs_on_unfocus();
            }
            _ => {}
        }
    }

    fn on_redraw(&mut self, gfx: &mut GraphicsContext) {
        let now = Instant::now();
        let dt_secs = (now - self.last_frame_time).as_secs_f32();
        self.last_frame_time = now;

        let hovered = self.is_cursor_in_viewport();
        self.app.update(
            dt_secs,
            hovered,
            self.viewport_dragging,
            self.egui_wants_keyboard,
        );

        let (Some(scene_renderer), Some(ui)) = (self.scene_renderer.as_mut(), self.ui.as_mut())
        else {
            return;
        };

        let explorer_items = self.app.build_explorer_items();
        let selection = self.app.build_inspector_selection();
        let mut plan = ui.build_frame(
            &gfx.window,
            &explorer_items,
            selection.as_ref(),
            gizmo_to_ui(self.app.gizmo.mode),
            self.app.snap,
        );
        self.viewport_rect_logical = plan.scene_viewport_rect;
        self.egui_wants_keyboard = ui.wants_keyboard_input();

        if let Some(action) = plan.explorer_action.take() {
            self.app.apply_explorer_action(action);
        }
        if let Some(edit) = plan.inspector_edit.take() {
            self.app.apply_inspector_edit(edit);
        }
        if let Some(action) = plan.toolbar_action.take() {
            self.app.apply_toolbar_action(action);
        }

        ui.prepare_viewports(&gfx.device, &plan);

        let vp_size = ui.scene_viewport.size();
        scene_renderer.render_to_view(
            &gfx.device,
            &gfx.queue,
            &self.app.scene,
            ui.scene_viewport.view(),
            vp_size[0],
            vp_size[1],
        );

        let Some(frame) = gfx.acquire_current_texture() else {
            return;
        };
        let surface_view = frame
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());

        ui.render_to_surface(
            &gfx.device,
            &gfx.queue,
            &surface_view,
            gfx.surface_size(),
            plan,
        );
        frame.present();
    }
}

fn main() {
    let cfg = WindowConfig {
        title: "Kern Engine".to_string(),
    };
    run_window(cfg, EditorHost::default());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_app_creates_workspace_with_light_and_part() {
        let app = EditorApp::default();
        let items = app.build_explorer_items();
        assert_eq!(items.len(), 3);
        assert_eq!(items[0].name, "Workspace");
        assert!(items[0].is_workspace);
        assert_eq!(items[0].depth, 0);
        assert_eq!(items[1].depth, 1);
        assert_eq!(items[2].depth, 1);
    }

    #[test]
    fn explorer_actions_add_select_and_delete_nodes() {
        let mut app = EditorApp::default();
        let ws_id = app.scene_tree.workspace_id.0;

        app.apply_explorer_action(ExplorerAction::AddPart { parent_id: ws_id });
        let selected_id = app
            .scene_tree
            .selected
            .expect("new part should be selected");
        assert!(app.scene_tree.get(selected_id).is_some());

        app.apply_explorer_action(ExplorerAction::Delete(selected_id.0));
        assert!(app.scene_tree.get(selected_id).is_none());
        assert!(app.scene_tree.selected.is_none());
    }

    #[test]
    fn inspector_edits_protect_workspace_and_clamp_part_size() {
        let mut app = EditorApp::default();
        let ws_id = app.scene_tree.workspace_id;

        app.apply_inspector_edit(InspectorEdit::Rename {
            id: ws_id.0,
            name: "HackedWorkspace".to_string(),
        });
        assert_eq!(app.scene_tree.get(ws_id).unwrap().name, "Workspace");

        let part_id = app
            .scene_tree
            .add_part(Some(ws_id), "Box", Vec3::ONE, Vec3::ZERO, Quat::IDENTITY)
            .unwrap();
        app.apply_inspector_edit(InspectorEdit::PartTransform {
            id: part_id.0,
            size: [-5.0, 0.0, 2.0],
            position: [1.0, 2.0, 3.0],
            rotation_deg: [0.0, 90.0, 0.0],
        });

        let node = app.scene_tree.get(part_id).unwrap();
        match node.kind {
            InstanceKind::Part { size, position, .. } => {
                assert_eq!(size, Vec3::new(0.01, 0.01, 2.0));
                assert_eq!(position, Vec3::new(1.0, 2.0, 3.0));
            }
            _ => panic!("expected Part"),
        }
    }

    #[test]
    fn cursor_in_viewport_checks_inclusive_bounds() {
        let mut host = EditorHost::default();
        host.viewport_rect_logical = [100.0, 50.0, 500.0, 400.0];

        host.cursor_logical = Some((100.0, 50.0));
        assert!(host.is_cursor_in_viewport());

        host.cursor_logical = Some((99.9, 50.0));
        assert!(!host.is_cursor_in_viewport());
    }

    #[test]
    fn snapping_only_snaps_changed_axis() {
        let mut app = EditorApp::default();
        app.snap.move_enabled = true;
        app.snap.move_step = 1.0;

        let ws_id = app.scene_tree.workspace_id;
        let part_id = app
            .scene_tree
            .add_part(
                Some(ws_id),
                "SnapPart",
                Vec3::ONE,
                Vec3::new(0.25, 1.0, 1.0),
                Quat::IDENTITY,
            )
            .unwrap();
        app.scene_tree.selected = Some(part_id);

        app.set_selected_position(Vec3::new(0.25, 1.8, 1.0), false);
        assert_eq!(app.selected_position(), Some(Vec3::new(0.25, 2.0, 1.0)));
    }
    
    #[test]
    fn click_to_select_picks_closest_part_and_clears_on_miss_in_select_mode() {
        let mut app = EditorApp::default();
        let ws_id = app.scene_tree.workspace_id;

        let near_part = app
            .scene_tree
            .add_part(
                Some(ws_id),
                "Near",
                Vec3::splat(2.0),
                Vec3::new(0.0, 0.0, 5.0),
                Quat::IDENTITY,
            )
            .unwrap();
        let _far_part = app
            .scene_tree
            .add_part(
                Some(ws_id),
                "Far",
                Vec3::splat(2.0),
                Vec3::new(0.0, 0.0, 15.0),
                Quat::IDENTITY,
            )
            .unwrap();

        app.gizmo.set_mode(GizmoMode::Select);
        // Start at z = 2.0 so it clears the default Part at z in [-1.0, 1.0]
        let hit_ray = Ray {
            origin: Vec3::new(0.0, 0.0, 2.0),
            dir: Vec3::Z,
        };
        app.handle_viewport_click(hit_ray);
        assert_eq!(app.scene_tree.selected, Some(near_part));

        let miss_ray = Ray {
            origin: Vec3::new(0.0, 50.0, 0.0),
            dir: Vec3::Z,
        };
        app.handle_viewport_click(miss_ray);
        assert_eq!(app.scene_tree.selected, None);
    }
}
