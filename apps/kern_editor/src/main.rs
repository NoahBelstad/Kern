use kern_object::{ObjectKind, SceneAsset};
use kern_types::WindowConfig;
use kern_ui::{ActiveScene, KernUiPlugin};
use kern_window::WindowManager;

fn main() {
    let mut root_scene = SceneAsset::new("RootScene");
    root_scene.add_root_object("Workspace", ObjectKind::Folder);

    WindowManager::new(WindowConfig::default())
        .with_title("Kern Studio")
        .with_size(1280, 720)
        .with_app(move |app| {
            app.insert_resource(ActiveScene(root_scene))
                .add_plugins(KernUiPlugin);
        })
        .run();
}
