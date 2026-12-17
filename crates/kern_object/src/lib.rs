use kern_types::{ObjectId, TransformData, Vec3Data};

#[derive(Debug, Clone, PartialEq)]
pub struct ScriptData {
    pub source_path: String,
    pub enabled: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SceneInstanceData {
    pub scene_path: String,
    pub transform_override: Option<TransformData>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ObjectKind {
    Folder,
    Part { size: Vec3Data, anchored: bool },
    Script(ScriptData),
    SceneInstance(SceneInstanceData),
}

#[derive(Debug, Clone, PartialEq)]
pub struct KernObject {
    pub id: ObjectId,
    pub name: String,
    pub parent: Option<ObjectId>,
    pub children: Vec<ObjectId>,
    pub transform: TransformData,
    pub kind: ObjectKind,
}

impl KernObject {
    pub fn new(id: ObjectId, name: impl Into<String>, kind: ObjectKind) -> Self {
        Self {
            id,
            name: name.into(),
            parent: None,
            children: Vec::new(),
            transform: TransformData {
                position: Vec3Data::ZERO,
                rotation_deg: Vec3Data::ZERO,
                scale: Vec3Data::ONE,
            },
            kind,
        }
    }

    pub fn is_root_script(&self) -> bool {
        self.parent.is_none() && matches!(self.kind, ObjectKind::Script(_))
    }
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct SceneAsset {
    pub name: String,
    pub next_id: u64,
    pub root_objects: Vec<ObjectId>,
    pub objects: Vec<KernObject>,
}

impl SceneAsset {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            next_id: 1,
            root_objects: Vec::new(),
            objects: Vec::new(),
        }
    }

    pub fn alloc_id(&mut self) -> ObjectId {
        let id = ObjectId(self.next_id);
        self.next_id += 1;
        id
    }

    pub fn add_root_object(&mut self, name: impl Into<String>, kind: ObjectKind) -> ObjectId {
        let id = self.alloc_id();
        let obj = KernObject::new(id, name, kind);
        self.root_objects.push(id);
        self.objects.push(obj);
        id
    }

    pub fn get(&self, id: ObjectId) -> Option<&KernObject> {
        self.objects.iter().find(|obj| obj.id == id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use kern_types::Vec3Data;

    #[test]
    fn root_scene_adds_objects_and_root_script() {
        let mut scene = SceneAsset::new("RootScene");

        let folder_id = scene.add_root_object("Workspace", ObjectKind::Folder);
        let part_id = scene.add_root_object(
            "Baseplate",
            ObjectKind::Part {
                size: Vec3Data {
                    x: 64.0,
                    y: 1.0,
                    z: 64.0,
                },
                anchored: true,
            },
        );
        let script_id = scene.add_root_object(
            "WorldInit",
            ObjectKind::Script(ScriptData {
                source_path: "scripts/world_init.lua".to_string(),
                enabled: true,
            }),
        );

        assert_ne!(folder_id, part_id);
        assert_eq!(scene.root_objects, vec![folder_id, part_id, script_id]);
        assert_eq!(scene.objects.len(), 3);

        let script_obj = scene.get(script_id).expect("script should exist");
        assert!(script_obj.is_root_script());
    }
}
