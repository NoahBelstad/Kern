use bevy::prelude::*;
use kern_object::{KernObject, ObjectKind, SceneAsset};
use kern_types::ObjectId;
use std::collections::HashSet;

#[derive(Resource, Debug, Clone)]
pub struct SceneExplorerState {
    pub full_screen: bool,
    pub expanded: HashSet<ObjectId>,
    pub selected: Option<ObjectId>,
}

impl Default for SceneExplorerState {
    fn default() -> Self {
        Self {
            full_screen: true,
            expanded: HashSet::new(),
            selected: None,
        }
    }
}

#[derive(Resource, Debug, Clone)]
pub struct ExplorerIcons {
    pub folder: Handle<Image>,
    pub part: Handle<Image>,
    pub script: Handle<Image>,
    pub scene: Handle<Image>,
}

impl ExplorerIcons {
    pub fn load(asset_server: &AssetServer) -> Self {
        Self {
            folder: asset_server.load("icons/folder.png"),
            part: asset_server.load("icons/part.png"),
            script: asset_server.load("icons/script.png"),
            scene: asset_server.load("icons/scene.png"),
        }
    }

    pub fn handle_for(&self, kind: &ObjectKind) -> Handle<Image> {
        match kind {
            ObjectKind::Folder => self.folder.clone(),
            ObjectKind::Part { .. } => self.part.clone(),
            ObjectKind::Script(_) => self.script.clone(),
            ObjectKind::SceneInstance(_) => self.scene.clone(),
        }
    }
}

#[derive(Component)]
pub struct SceneExplorerRoot;

pub fn panel_node(full_screen: bool) -> Node {
    if full_screen {
        Node {
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            flex_direction: FlexDirection::Column,
            overflow: Overflow::clip(),
            ..default()
        }
    } else {
        Node {
            width: Val::Px(280.0),
            height: Val::Percent(100.0),
            flex_direction: FlexDirection::Column,
            border: UiRect::right(Val::Px(1.0)),
            overflow: Overflow::clip(),
            ..default()
        }
    }
}

pub fn spawn_scene_explorer(
    commands: &mut Commands,
    scene: &SceneAsset,
    state: &SceneExplorerState,
    icons: &ExplorerIcons,
) {
    let panel_bg = Color::srgb(0.145, 0.149, 0.161);
    let header_bg = Color::srgb(0.176, 0.180, 0.196);
    let border_col = Color::srgb(0.102, 0.106, 0.118);

    let root_entity = commands
        .spawn((
            SceneExplorerRoot,
            panel_node(state.full_screen),
            BackgroundColor(panel_bg),
            BorderColor::all(border_col),
        ))
        .id();

    commands.entity(root_entity).with_children(|parent| {
        // Centered "Explorer" header bar (no filter bar)
        parent
            .spawn((
                Node {
                    width: Val::Percent(100.0),
                    height: Val::Px(28.0),
                    padding: UiRect::horizontal(Val::Px(10.0)),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    border: UiRect::bottom(Val::Px(1.0)),
                    ..default()
                },
                BackgroundColor(header_bg),
                BorderColor::all(border_col),
            ))
            .with_children(|header| {
                header.spawn((
                    Text::new("Explorer"),
                    TextFont {
                        font_size: FontSize::Px(13.0),
                        ..default()
                    },
                    TextColor(Color::srgb(0.82, 0.83, 0.85)),
                ));
            });

        // Tree body
        parent
            .spawn((Node {
                width: Val::Percent(100.0),
                flex_grow: 1.0,
                padding: UiRect::top(Val::Px(4.0)),
                flex_direction: FlexDirection::Column,
                ..default()
            },))
            .with_children(|tree| {
                for &id in &scene.root_objects {
                    spawn_object_row(tree, scene, state, icons, id, 0);
                }
            });
    });
}

fn spawn_object_row(
    parent: &mut ChildSpawnerCommands,
    scene: &SceneAsset,
    state: &SceneExplorerState,
    icons: &ExplorerIcons,
    object_id: ObjectId,
    depth: usize,
) {
    let Some(obj) = scene.get(object_id) else {
        return;
    };

    let has_children = !obj.children.is_empty();
    let is_expanded = state.expanded.contains(&obj.id);
    let is_selected = state.selected == Some(obj.id);

    let row_bg = if is_selected {
        Color::srgb(0.22, 0.23, 0.26)
    } else {
        Color::NONE
    };

    parent
        .spawn((
            Node {
                width: Val::Percent(100.0),
                height: Val::Px(24.0),
                padding: UiRect {
                    left: Val::Px(6.0 + (depth as f32) * 16.0),
                    right: Val::Px(8.0),
                    top: Val::Px(2.0),
                    bottom: Val::Px(2.0),
                },
                column_gap: Val::Px(6.0),
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(row_bg),
        ))
        .with_children(|row| {
            let arrow = if !has_children {
                ""
            } else if is_expanded {
                "v"
            } else {
                ">"
            };

            row.spawn((Node {
                width: Val::Px(12.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },))
                .with_children(|arrow_box| {
                    arrow_box.spawn((
                        Text::new(arrow),
                        TextFont {
                            font_size: FontSize::Px(10.0),
                            ..default()
                        },
                        TextColor(Color::srgb(0.75, 0.76, 0.78)),
                    ));
                });

            row.spawn((
                Node {
                    width: Val::Px(16.0),
                    height: Val::Px(16.0),
                    ..default()
                },
                ImageNode::new(icons.handle_for(&obj.kind)),
            ));

            row.spawn((
                Text::new(format_object_label(obj)),
                TextFont {
                    font_size: FontSize::Px(13.0),
                    ..default()
                },
                TextColor(Color::srgb(0.84, 0.85, 0.87)),
            ));
        });

    if has_children && is_expanded {
        for &child_id in &obj.children {
            spawn_object_row(parent, scene, state, icons, child_id, depth + 1);
        }
    }
}

fn format_object_label(obj: &KernObject) -> String {
    if obj.is_root_script() {
        format!("{} [Root Script]", obj.name)
    } else {
        obj.name.clone()
    }
}
