use glam::{Quat, Vec3};

pub const DEFAULT_PART_SIZE: Vec3 = Vec3::new(4.0, 1.0, 2.0);
pub const DEFAULT_PART_COLOR: Vec3 = Vec3::new(1.0, 0.0, 0.0);
pub const DEFAULT_LIGHT_POSITION: Vec3 = Vec3::new(10.0, 25.0, 12.0);
pub const DEFAULT_LIGHT_COLOR: Vec3 = Vec3::ONE;
pub const DEFAULT_LIGHT_INTENSITY: f32 = 4.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct NodeId(pub usize);

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum InstanceKind {
    Folder,
    Part {
        size: Vec3,
        position: Vec3,
        rotation: Quat,
        use_texture: bool,
        use_color: bool,
        color: Vec3,
    },
    Light {
        position: Vec3,
        color: Vec3,
        intensity: f32,
        shadows_enabled: bool,
    },
}

#[derive(Debug, Clone)]
pub struct Instance {
    pub id: NodeId,
    pub name: String,
    pub kind: InstanceKind,
    pub texture_path: String,
    pub parent: Option<NodeId>,
    pub children: Vec<NodeId>,
}

pub struct SceneTree {
    nodes: Vec<Option<Instance>>,
    roots: Vec<NodeId>,
    pub workspace_id: NodeId,
    pub selected: Option<NodeId>,
}

impl Default for SceneTree {
    fn default() -> Self {
        Self::new()
    }
}

impl SceneTree {
    pub fn new() -> Self {
        let mut tree = Self {
            nodes: Vec::new(),
            roots: Vec::new(),
            workspace_id: NodeId(0),
            selected: None,
        };

        let workspace_id = tree.alloc_node("Workspace".to_string(), InstanceKind::Folder, None);
        tree.workspace_id = workspace_id;
        tree.roots.push(workspace_id);
        tree
    }

    fn alloc_node(&mut self, name: String, kind: InstanceKind, parent: Option<NodeId>) -> NodeId {
        let id = NodeId(self.nodes.len());
        self.nodes.push(Some(Instance {
            id,
            name,
            kind,
            texture_path: String::new(),
            parent,
            children: Vec::new(),
        }));
        id
    }

    pub fn get(&self, id: NodeId) -> Option<&Instance> {
        self.nodes.get(id.0).and_then(|slot| slot.as_ref())
    }

    pub fn get_mut(&mut self, id: NodeId) -> Option<&mut Instance> {
        self.nodes.get_mut(id.0).and_then(|slot| slot.as_mut())
    }

    pub fn roots(&self) -> &[NodeId] {
        &self.roots
    }

    pub fn add_child(
        &mut self,
        parent: Option<NodeId>,
        name: impl Into<String>,
        kind: InstanceKind,
    ) -> Option<NodeId> {
        let parent_id = parent.unwrap_or(self.workspace_id);
        if self.get(parent_id).is_none() {
            return None;
        }

        let child_id = self.alloc_node(name.into(), kind, Some(parent_id));
        if let Some(parent_node) = self.get_mut(parent_id) {
            parent_node.children.push(child_id);
        }
        Some(child_id)
    }

    pub fn add_part(
        &mut self,
        parent: Option<NodeId>,
        name: impl Into<String>,
        size: Vec3,
        position: Vec3,
        rotation: Quat,
    ) -> Option<NodeId> {
        self.add_child(
            parent,
            name,
            InstanceKind::Part {
                size,
                position,
                rotation,
                use_texture: false,
                use_color: true,
                color: DEFAULT_PART_COLOR,
            },
        )
    }

    pub fn add_light(
        &mut self,
        parent: Option<NodeId>,
        name: impl Into<String>,
        position: Vec3,
        color: Vec3,
        intensity: f32,
        shadows_enabled: bool,
    ) -> Option<NodeId> {
        self.add_child(
            parent,
            name,
            InstanceKind::Light {
                position,
                color,
                intensity,
                shadows_enabled,
            },
        )
    }

    pub fn first_light(&self) -> Option<(Vec3, Vec3, f32, bool)> {
        for &root_id in &self.roots {
            if let Some(found) = self.find_light_recursive(root_id) {
                return Some(found);
            }
        }
        None
    }

    fn find_light_recursive(&self, node_id: NodeId) -> Option<(Vec3, Vec3, f32, bool)> {
        let node = self.get(node_id)?;
        if let InstanceKind::Light {
            position,
            color,
            intensity,
            shadows_enabled,
        } = node.kind
        {
            return Some((position, color, intensity, shadows_enabled));
        }
        for &child_id in &node.children {
            if let Some(found) = self.find_light_recursive(child_id) {
                return Some(found);
            }
        }
        None
    }

    pub fn remove(&mut self, node_id: NodeId) -> bool {
        if node_id == self.workspace_id {
            return false;
        }
        let Some(node) = self.get(node_id).cloned() else {
            return false;
        };

        match node.parent {
            Some(parent_id) => {
                if let Some(parent) = self.get_mut(parent_id) {
                    parent.children.retain(|&c| c != node_id);
                }
            }
            None => {
                self.roots.retain(|&r| r != node_id);
            }
        }

        for child_id in node.children {
            self.remove_subtree(child_id);
        }

        if let Some(slot) = self.nodes.get_mut(node_id.0) {
            *slot = None;
        }
        if self.selected == Some(node_id) {
            self.selected = None;
        }
        true
    }

    fn remove_subtree(&mut self, node_id: NodeId) {
        let Some(node) = self.get(node_id).cloned() else {
            return;
        };
        for child_id in node.children {
            self.remove_subtree(child_id);
        }
        if let Some(slot) = self.nodes.get_mut(node_id.0) {
            *slot = None;
        }
        if self.selected == Some(node_id) {
            self.selected = None;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_tree_has_workspace_root_and_no_selection() {
        let tree = SceneTree::new();
        assert_eq!(tree.roots(), &[tree.workspace_id]);
        assert!(tree.selected.is_none());

        let ws = tree.get(tree.workspace_id).expect("workspace should exist");
        assert_eq!(ws.name, "Workspace");
        assert_eq!(ws.kind, InstanceKind::Folder);
        assert!(ws.parent.is_none());
    }

    #[test]
    fn add_part_and_light_under_workspace() {
        let mut tree = SceneTree::new();
        let ws = tree.workspace_id;

        let part_id = tree
            .add_part(
                Some(ws),
                "Spawn",
                Vec3::ONE,
                Vec3::new(1.0, 2.0, 3.0),
                Quat::IDENTITY,
            )
            .expect("part should be added");
        let light_id = tree
            .add_light(
                Some(ws),
                "Sun",
                Vec3::new(0.0, 10.0, 0.0),
                Vec3::ONE,
                2.5,
                true,
            )
            .expect("light should be added");

        let ws_node = tree.get(ws).unwrap();
        assert_eq!(ws_node.children, vec![part_id, light_id]);
        assert_eq!(tree.get(part_id).unwrap().parent, Some(ws));
        assert_eq!(
            tree.first_light(),
            Some((Vec3::new(0.0, 10.0, 0.0), Vec3::ONE, 2.5, true))
        );
    }

    #[test]
    fn add_child_with_missing_parent_returns_none() {
        let mut tree = SceneTree::new();
        assert!(tree
            .add_child(Some(NodeId(9999)), "Orphan", InstanceKind::Folder)
            .is_none());
    }

    #[test]
    fn cannot_remove_workspace() {
        let mut tree = SceneTree::new();
        let ws = tree.workspace_id;
        assert!(!tree.remove(ws));
        assert!(tree.get(ws).is_some());
    }

    #[test]
    fn remove_deletes_entire_subtree_and_clears_selected_descendant() {
        let mut tree = SceneTree::new();
        let folder = tree
            .add_child(None, "Level1", InstanceKind::Folder)
            .unwrap();
        let child_part = tree
            .add_part(
                Some(folder),
                "Platform",
                DEFAULT_PART_SIZE,
                Vec3::ZERO,
                Quat::IDENTITY,
            )
            .unwrap();
        let grand_light = tree
            .add_light(Some(child_part), "Glow", Vec3::ZERO, Vec3::ONE, 1.0, false)
            .unwrap();

        tree.selected = Some(grand_light);
        assert!(tree.remove(folder));

        assert!(tree.get(folder).is_none());
        assert!(tree.get(child_part).is_none());
        assert!(tree.get(grand_light).is_none());
        assert!(tree.selected.is_none());
        assert_eq!(
            tree.get(tree.workspace_id).unwrap().children,
            Vec::<NodeId>::new()
        );
    }
}
