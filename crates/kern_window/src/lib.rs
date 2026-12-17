use bevy::prelude::*;
use bevy::window::{Window, WindowPlugin, WindowResolution};
use kern_types::WindowConfig;

#[derive(Resource, Debug, Clone)]
pub struct ManagedWindowState {
    pub config: WindowConfig,
}

pub struct WindowManager {
    config: WindowConfig,
    on_app_ready: Option<Box<dyn FnOnce(&mut App)>>,
}

impl WindowManager {
    pub fn new(config: WindowConfig) -> Self {
        Self {
            config,
            on_app_ready: None,
        }
    }

    pub fn with_title(mut self, title: impl Into<String>) -> Self {
        self.config.title = title.into();
        self
    }

    pub fn with_size(mut self, width: u32, height: u32) -> Self {
        self.config.width = width;
        self.config.height = height;
        self
    }

    pub fn with_app<F>(mut self, f: F) -> Self
    where
        F: FnOnce(&mut App) + 'static,
    {
        self.on_app_ready = Some(Box::new(f));
        self
    }

    pub fn run(self) {
        let primary_window = Window {
            title: self.config.title.clone(),
            resolution: WindowResolution::new(self.config.width, self.config.height),
            resizable: self.config.resizable,
            ..default()
        };

        let mut app = App::new();
        app.insert_resource(ManagedWindowState {
            config: self.config,
        })
        .add_plugins(
            DefaultPlugins
                .set(WindowPlugin {
                    primary_window: Some(primary_window),
                    ..default()
                })
                .set(AssetPlugin {
                    file_path: "../../assets".into(),
                    ..default()
                }),
        )
        .add_systems(Startup, setup_viewport_camera);

        if let Some(setup) = self.on_app_ready {
            setup(&mut app);
        }

        app.run();
    }
}

fn setup_viewport_camera(mut commands: Commands) {
    commands.spawn((
        Camera3d::default(),
        Transform::from_xyz(8.0, 8.0, 12.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));
}
