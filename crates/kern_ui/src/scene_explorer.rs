use bevy::prelude::*;
use kern_object::{KernObject, ObjectKind, SceneAsset};
use kern_types::ObjectId;

#[derive(Resource, Debug, Clone)]
pub struct SceneExplorerState {
    pub full_screen: bool,
}

impl Default for SceneExplorerState {
    fn default() -> Self {
        Self { full_screen: true }
    }
}

#[derive(Component)]
pub struct SceneExplorerRoot;

pub fn panel_node(full_screen: bool) -> Node {
    if full_screen {
        Node {
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            padding: UiRect::all(Val::Px(16.0)),
            flex_direction: FlexDirection::Column,
            row_gap: Val::Px(6.0),
            ..default()
        }
    } else {
        // Later: swap to a docked side panel width (e.g. 280px)
        Node {
            width: Val::Px(280.0),
            height: Val::Percent(100.0),
            padding: UiRect::all(Val::Px(12.0)),
            flex_direction: FlexDirection::Column,
            row_gap: Val::Px(6.0),
            ..default()
        }
    }
}

fn kind_label(kind: &ObjectKind) -> &'static str {
    match kind {
        ObjectKind::Folder => "Folder",
        ObjectKind::Part { .. } => "Part",
        ObjectKind::Script(_) => "Script",
        ObjectKind::SceneInstance(_) => "SceneInstance",
    }
}

pub fn spawn_scene_explorer(
    commands: &mut Commands,
    scene: &SceneAsset,
    state: &SceneExplorerState,
) {
    let root_entity = commands
        .spawn((
            SceneExplorerRoot,
            panel_node(state.full_screen),
            BackgroundColor(Color::srgb(0.11, 0.12, 0.15)),
        ))
        .id();

    commands.entity(root_entity).with_children(|parent| {
        parent.spawn((
            Text::new(format!("Scene Explorer — Root Scene: {}", scene.name)),
            TextFont {
                font_size: FontSize::Rem(1.2),
                ..default()
            },
            TextColor(Color::WHITE),
        ));

        if scene.root_objects.is_empty() {
            parent.spawn((
                Text::new("  (No objects in root scene yet)"),
                TextFont {
                    font_size: FontSize::Rem(0.95),
                    ..default()
                },
                TextColor(Color::srgb(0.65, 0.68, 0.74)),
            ));
        } else {
            for &id in &scene.root_objects {
                spawn_object_branch(parent, scene, id, 0);
            }
        }
    });
}

fn spawn_object_branch(
    parent: &mut ChildSpawnerCommands,
    scene: &SceneAsset,
    object_id: ObjectId,
    depth: usize,
) {
    let Some(obj) = scene.get(object_id) else {
        return;
    };

    let indent = "  ".repeat(depth + 1);
    let root_tag = if obj.is_root_script() {
        " [Root Script]"
    } else {
        ""
    };

    parent.spawn((
        Text::new(format!(
            "{indent}{} ({}){root_tag}",
            obj.name,
            kind_label(&obj.kind)
        )),
        TextFont {
            font_size: FontSize::Rem(0.95),
            ..default()
        },
        TextColor(object_text_color(obj)),
    ));

    for &child_id in &obj.children {
        spawn_object_branch(parent, scene, child_id, depth + 1);
    }
}

fn object_text_color(obj: &KernObject) -> Color {
    match obj.kind {
        ObjectKind::Script(_) => Color::srgb(0.55, 0.85, 1.0),
        ObjectKind::SceneInstance(_) => Color::srgb(0.75, 0.95, 0.65),
        ObjectKind::Folder => Color::srgb(0.95, 0.82, 0.45),
        ObjectKind::Part { .. } => Color::srgb(0.9, 0.92, 0.96),
    }
}
