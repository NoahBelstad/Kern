use kern_types::WindowConfig;
use kern_window::WindowManager;

fn main() {
    WindowManager::new(WindowConfig::default())
        .with_title("Kern Studio")
        .with_size(1280, 720)
        .run();
}
