use crate::gizmo::{arrow_tip_mesh, torus_mesh, GizmoMode, ObjectGizmo};
use crate::scene_tree::{InstanceKind, NodeId, SceneTree};
use glam::{Mat4, Quat, Vec3};
use kern_renderer::{Camera, Cube, Light, Scene, TextureSource, Transform};
use std::path::PathBuf;

fn rgb_to_rgba8(rgb: Vec3) -> [u8; 4] {
    [
        (rgb.x.clamp(0.0, 1.0) * 255.0).round() as u8,
        (rgb.y.clamp(0.0, 1.0) * 255.0).round() as u8,
        (rgb.z.clamp(0.0, 1.0) * 255.0).round() as u8,
        255,
    ]
}

fn part_texture_source(
    use_texture: bool,
    texture_path: &str,
    use_color: bool,
    color: Vec3,
) -> TextureSource {
    let trimmed = texture_path.trim();
    let base_tex = if trimmed.is_empty() {
        TextureSource::DefaultCrate
    } else {
        TextureSource::File(PathBuf::from(trimmed))
    };

    match (use_texture, use_color) {
        (true, false) => base_tex,
        (false, true) => TextureSource::solid_rgba(rgb_to_rgba8(color)),
        (true, true) => base_tex.tinted(rgb_to_rgba8(color)),
        (false, false) => TextureSource::solid_rgba([255, 255, 255, 255]),
    }
}

pub fn sync_tree_to_renderer_scene(tree: &SceneTree, scene: &mut Scene) {
    scene.objects.clear();

    for &root_id in tree.roots() {
        sync_node(tree, root_id, Mat4::IDENTITY, scene);
    }

    scene.light = tree
        .first_light()
        .map(|(position, color, intensity, shadows_enabled)| Light {
            position,
            color,
            intensity,
            shadows_enabled,
        });
}

pub fn sync_tree_and_gizmo_to_renderer_scene(
    tree: &SceneTree,
    camera: &Camera,
    gizmo: &ObjectGizmo,
    scene: &mut Scene,
) {
    sync_tree_to_renderer_scene(tree, scene);
    scene.overlay_objects.clear();

    let origin =
        match gizmo.mode {
            GizmoMode::Select => None,
            GizmoMode::Move => {
                tree.selected
                    .and_then(|id| tree.get(id))
                    .and_then(|node| match node.kind {
                        InstanceKind::Part { position, .. }
                        | InstanceKind::Light { position, .. } => Some(position),
                        InstanceKind::Folder => None,
                    })
            }
            GizmoMode::Scale | GizmoMode::Rotate => tree
                .selected
                .and_then(|id| tree.get(id))
                .and_then(|node| match node.kind {
                    InstanceKind::Part { position, .. } => Some(position),
                    InstanceKind::Light { .. } | InstanceKind::Folder => None,
                }),
        };

    let Some(pos) = origin else {
        return;
    };

    let active = gizmo.active_axis();

    match gizmo.mode {
        GizmoMode::Select => {}
        GizmoMode::Move => {
            for (axis, shaft_pos, rot, scale) in gizmo.axis_transforms(camera, pos) {
                let tex = TextureSource::solid_rgba(axis.color(active == Some(axis)));
                scene.add_overlay_mesh(
                    Cube::mesh(),
                    tex,
                    Transform {
                        position: shaft_pos,
                        rotation: rot,
                        scale,
                    },
                );
            }
            let tip_mesh = arrow_tip_mesh();
            for (axis, tip_pos, rot, scale) in gizmo.move_tip_transforms(camera, pos) {
                let tex = TextureSource::solid_rgba(axis.color(active == Some(axis)));
                scene.add_overlay_mesh(
                    tip_mesh.clone(),
                    tex,
                    Transform {
                        position: tip_pos,
                        rotation: rot,
                        scale,
                    },
                );
            }
        }
        GizmoMode::Scale => {
            for (axis, shaft_pos, rot, scale) in gizmo.axis_transforms(camera, pos) {
                let tex = TextureSource::solid_rgba(axis.color(active == Some(axis)));
                scene.add_overlay_mesh(
                    Cube::mesh(),
                    tex,
                    Transform {
                        position: shaft_pos,
                        rotation: rot,
                        scale,
                    },
                );
            }
            for (axis, box_pos, rot, scale) in gizmo.scale_box_transforms(camera, pos) {
                let tex = TextureSource::solid_rgba(axis.color(active == Some(axis)));
                scene.add_overlay_mesh(
                    Cube::mesh(),
                    tex,
                    Transform {
                        position: box_pos,
                        rotation: rot,
                        scale,
                    },
                );
            }
        }
        GizmoMode::Rotate => {
            let ring_mesh = torus_mesh(0.045);
            for (axis, ring_pos, rot, scale) in gizmo.rotate_ring_transforms(camera, pos) {
                let tex = TextureSource::solid_rgba(axis.color(active == Some(axis)));
                scene.add_overlay_mesh(
                    ring_mesh.clone(),
                    tex,
                    Transform {
                        position: ring_pos,
                        rotation: rot,
                        scale,
                    },
                );
            }
        }
    }
}

fn sync_node(tree: &SceneTree, node_id: NodeId, parent_world: Mat4, scene: &mut Scene) {
    let Some(node) = tree.get(node_id) else {
        return;
    };

    let next_parent_world = match node.kind {
        InstanceKind::Folder | InstanceKind::Light { .. } => parent_world,
        InstanceKind::Part {
            size,
            position,
            rotation,
            use_texture,
            use_color,
            color,
        } => {
            let local_transform = Transform {
                position,
                rotation,
                scale: size,
            };
            let world_matrix = parent_world * local_transform.to_matrix();
            let (world_scale, world_rot, world_pos) = world_matrix.to_scale_rotation_translation();

            let texture = part_texture_source(use_texture, &node.texture_path, use_color, color);

            scene.add_mesh(
                Cube::mesh(),
                texture,
                Transform {
                    position: world_pos,
                    rotation: world_rot,
                    scale: world_scale,
                },
            );

            Mat4::from_rotation_translation(Quat::IDENTITY, Vec3::ZERO)
                * Mat4::from_translation(world_pos)
                * Mat4::from_quat(world_rot)
        }
    };

    for &child_id in &node.children {
        sync_node(tree, child_id, next_parent_world, scene);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rgb_to_rgba8_clamps_and_rounds() {
        assert_eq!(rgb_to_rgba8(Vec3::new(0.0, 0.5, 1.0)), [0, 128, 255, 255]);
        assert_eq!(rgb_to_rgba8(Vec3::new(-0.5, 2.0, 0.25)), [0, 255, 64, 255]);
    }

    #[test]
    fn part_texture_source_handles_flags_and_empty_path() {
        assert_eq!(
            part_texture_source(true, "   ", false, Vec3::ONE),
            TextureSource::DefaultCrate
        );
        assert_eq!(
            part_texture_source(true, "assets/brick.png", false, Vec3::ONE),
            TextureSource::File(PathBuf::from("assets/brick.png"))
        );
        assert_eq!(
            part_texture_source(false, "", true, Vec3::new(1.0, 0.0, 0.0)),
            TextureSource::solid_rgba([255, 0, 0, 255])
        );
        assert_eq!(
            part_texture_source(false, "", false, Vec3::new(1.0, 0.0, 0.0)),
            TextureSource::solid_rgba([255, 255, 255, 255])
        );
    }

    #[test]
    fn sync_tree_adds_parts_and_syncs_first_light() {
        let mut tree = SceneTree::new();
        let ws = tree.workspace_id;
        tree.add_part(Some(ws), "PartA", Vec3::ONE, Vec3::ZERO, Quat::IDENTITY);
        tree.add_part(
            Some(ws),
            "PartB",
            Vec3::ONE,
            Vec3::new(2.0, 0.0, 0.0),
            Quat::IDENTITY,
        );
        tree.add_light(
            Some(ws),
            "Light1",
            Vec3::new(3.0, 4.0, 5.0),
            Vec3::ONE,
            6.0,
            true,
        );

        let mut scene = Scene::new();
        sync_tree_to_renderer_scene(&tree, &mut scene);

        assert_eq!(scene.objects.len(), 2);
        let light = scene.light.expect("light should be synced");
        assert_eq!(light.position, Vec3::new(3.0, 4.0, 5.0));
        assert_eq!(light.intensity, 6.0);
        assert!(light.shadows_enabled);
    }
}
