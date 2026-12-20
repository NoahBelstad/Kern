use kern_object::{KernObject, ObjectKind, SceneAsset};
use kern_types::ObjectId;
use std::collections::HashSet;
use std::path::PathBuf;

#[derive(Debug, Clone)]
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

#[derive(Debug, Clone, Default)]
pub struct ExplorerIcons {
    pub folder: PathBuf,
    pub part: PathBuf,
    pub script: PathBuf,
    pub scene: PathBuf,
}

impl ExplorerIcons {
    pub fn load(asset_root: impl Into<PathBuf>) -> Self {
        let root = asset_root.into();
        Self {
            folder: root.join("icons/folder.png"),
            part: root.join("icons/part.png"),
            script: root.join("icons/script.png"),
            scene: root.join("icons/scene.png"),
        }
    }

    pub fn path_for(&self, kind: &ObjectKind) -> &PathBuf {
        match kind {
            ObjectKind::Folder => &self.folder,
            ObjectKind::Part { .. } => &self.part,
            ObjectKind::Script(_) => &self.script,
            ObjectKind::SceneInstance(_) => &self.scene,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ExplorerRect {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RgbaColor {
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32,
}

impl RgbaColor {
    pub const fn rgb(r: f32, g: f32, b: f32) -> Self {
        Self { r, g, b, a: 1.0 }
    }

    pub const fn rgba(r: f32, g: f32, b: f32, a: f32) -> Self {
        Self { r, g, b, a }
    }

    pub const TRANSPARENT: Self = Self::rgba(0.0, 0.0, 0.0, 0.0);
}

#[derive(Debug, Clone)]
pub struct ExplorerRow {
    pub id: ObjectId,
    pub depth: usize,
    pub arrow: &'static str,
    pub icon_path: PathBuf,
    pub label: String,
    pub selected: bool,
    pub row_bg: RgbaColor,
    pub rect: ExplorerRect,
}

#[derive(Debug, Clone)]
pub struct SceneExplorerLayout {
    pub panel_rect: ExplorerRect,
    pub header_rect: ExplorerRect,
    pub panel_bg: RgbaColor,
    pub header_bg: RgbaColor,
    pub border_color: RgbaColor,
    pub rows: Vec<ExplorerRow>,
}

pub fn panel_width(viewport_width: f32, full_screen: bool) -> f32 {
    if full_screen {
        viewport_width
    } else {
        viewport_width.min(280.0)
    }
}

pub fn build_scene_explorer_layout(
    scene: &SceneAsset,
    state: &SceneExplorerState,
    icons: &ExplorerIcons,
    viewport_width: f32,
    viewport_height: f32,
) -> SceneExplorerLayout {
    let panel_bg = RgbaColor::rgb(0.145, 0.149, 0.161);
    let header_bg = RgbaColor::rgb(0.176, 0.180, 0.196);
    let border_color = RgbaColor::rgb(0.102, 0.106, 0.118);

    let width = panel_width(viewport_width, state.full_screen);
    let panel_rect = ExplorerRect {
        x: 0.0,
        y: 0.0,
        width,
        height: viewport_height,
    };

    let header_height = 28.0;
    let header_rect = ExplorerRect {
        x: 0.0,
        y: 0.0,
        width,
        height: header_height,
    };

    let mut rows = Vec::new();
    let mut next_y = header_height + 4.0;
    let row_height = 24.0;

    for &id in &scene.root_objects {
        collect_object_rows(
            scene,
            state,
            icons,
            id,
            0,
            width,
            row_height,
            &mut next_y,
            &mut rows,
        );
    }

    SceneExplorerLayout {
        panel_rect,
        header_rect,
        panel_bg,
        header_bg,
        border_color,
        rows,
    }
}

#[allow(clippy::too_many_arguments)]
fn collect_object_rows(
    scene: &SceneAsset,
    state: &SceneExplorerState,
    icons: &ExplorerIcons,
    object_id: ObjectId,
    depth: usize,
    panel_width: f32,
    row_height: f32,
    next_y: &mut f32,
    out: &mut Vec<ExplorerRow>,
) {
    let Some(obj) = scene.get(object_id) else {
        return;
    };

    let has_children = !obj.children.is_empty();
    let is_expanded = state.expanded.contains(&obj.id);
    let is_selected = state.selected == Some(obj.id);

    let row_bg = if is_selected {
        RgbaColor::rgb(0.22, 0.23, 0.26)
    } else {
        RgbaColor::TRANSPARENT
    };

    let arrow = if !has_children {
        ""
    } else if is_expanded {
        "v"
    } else {
        ">"
    };

    let rect = ExplorerRect {
        x: 6.0 + (depth as f32) * 16.0,
        y: *next_y,
        width: (panel_width - (14.0 + (depth as f32) * 16.0)).max(0.0),
        height: row_height,
    };

    out.push(ExplorerRow {
        id: obj.id,
        depth,
        arrow,
        icon_path: icons.path_for(&obj.kind).clone(),
        label: format_object_label(obj),
        selected: is_selected,
        row_bg,
        rect,
    });

    *next_y += row_height;

    if has_children && is_expanded {
        for &child_id in &obj.children {
            collect_object_rows(
                scene,
                state,
                icons,
                child_id,
                depth + 1,
                panel_width,
                row_height,
                next_y,
                out,
            );
        }
    }
}

pub fn format_object_label(obj: &KernObject) -> String {
    if obj.is_root_script() {
        format!("{} [Root Script]", obj.name)
    } else {
        obj.name.clone()
    }
}
