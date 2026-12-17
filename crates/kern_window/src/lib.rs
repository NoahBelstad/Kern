use bevy::prelude::*;
use bevy::window::{Window, WindowPlugin, WindowResolution};
use kern_types::WindowConfig;

#[derive(Resource, Debug, Clone)]
pub struct ManagedWindowState {
    pub config: WindowConfig,
}

pub struct WindowManager {
    config: WindowConfig,
}

impl WindowManager {
    pub fn new(config: WindowConfig) -> Self {
        Self { config }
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

    pub fn run(self) {
        let primary_window = Window {
            title: self.config.title.clone(),
            resolution: WindowResolution::new(self.config.width, self.config.height),
            resizable: self.config.resizable,
            ..default()
        };

        App::new()
            .insert_resource(ManagedWindowState {
                config: self.config,
            })
            .add_plugins(DefaultPlugins.set(WindowPlugin {
                primary_window: Some(primary_window),
                ..default()
            }))
            .add_systems(Startup, setup_viewport_camera)
            .run();
    }
}

fn setup_viewport_camera(mut commands: Commands) {
    commands.spawn((
        Camera3d::default(),
        Transform::from_xyz(8.0, 8.0, 12.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));
}
