use bevy::asset::AssetMetaCheck;
use bevy::prelude::*;
use bevy_inventory_ui::InventoryDisplayOptions;
use bevy_roguelike_plugin::{resources::*, RoguelikePlugin, StateNext};

#[derive(States, Default, Debug, Clone, Eq, PartialEq, Hash)]
pub enum AppState {
    #[default]
    Setup,
    AssetLoad,
    Construct,
    InGame,
    Pause,
    Reseting,
}

impl StateNext for AppState {
    fn next(&self) -> Option<Self> {
        match self {
            AppState::Setup => Some(AppState::AssetLoad),
            AppState::AssetLoad => Some(AppState::Construct),
            AppState::Construct => Some(AppState::InGame),
            AppState::InGame => Some(AppState::Pause),
            AppState::Pause => Some(AppState::InGame),
            AppState::Reseting => Some(AppState::Construct),
        }
    }
}

fn main() {
    let mut app = App::new();
    app.insert_resource(ClearColor(Color::BLACK))
        .add_plugins((
            DefaultPlugins
                .set(AssetPlugin {
                    meta_check: AssetMetaCheck::Never,
                    ..default()
                })
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        title: "rogue bevy".to_string(),
                        resolution: (1000, 600).into(),
                        ..default()
                    }),
                    ..default()
                })
                .set(ImagePlugin::default_nearest()),
            RoguelikePlugin {
                state_asset_load: AppState::AssetLoad,
                state_construct: AppState::Construct,
                state_running: AppState::InGame,
            },
        ))
        .init_state::<AppState>()
        .add_systems(Startup, set_options);

    #[cfg(feature = "debug")]
    {
        use bevy::ecs::schedule::{LogLevel, ScheduleBuildSettings};

        app.add_plugins((
            bevy_inspector_egui::bevy_egui::EguiPlugin::default(),
            bevy_inspector_egui::quick::WorldInspectorPlugin::new(),
        ))
        .edit_schedule(Update, |schedule| {
            schedule.set_build_settings(ScheduleBuildSettings {
                ambiguity_detection: LogLevel::Warn,
                ..default()
            });
        });
    }

    app.run();
}

fn set_options(mut cmd: Commands) {
    cmd.insert_resource(MapOptions {
        map_size: IVec2::new(80, 50),
        tile_size: 32.0,
    });
    cmd.insert_resource(InventoryDisplayOptions { tile_size: 32.0 });
}
