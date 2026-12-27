pub mod components;
pub mod events;
pub mod resources;
pub mod systems;

use crate::components::*;
use crate::events::*;
#[cfg(not(target_arch = "wasm32"))]
use bevy::asset::LoadedFolder;
use bevy::asset::RecursiveDependencyLoadState;
use bevy::log;
use bevy::platform::collections::HashSet;
use bevy::prelude::*;
use bevy::state::state::FreelyMutableState;
use bevy_common_assets::ron::RonAssetPlugin;
use bevy_inventory_ui::{InventoryUiAssets, InventoryUiPlugin, InventoryUiSet};
use bevy_roguelike_combat::*;
use map_generator::*;
use rand::prelude::*;
use resources::*;
use std::marker::PhantomData;
use std::ops::Range;
use systems::action::*;
use systems::actor_stats::*;
use systems::camera::*;
use systems::fov::*;
use systems::input::*;
use systems::inventory::*;
use systems::map::*;
use systems::render::*;
use systems::turns::*;

// TODO: review all `as T` casting

#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub enum RoguelikeSet {
    Prep,
    Input,
    Action,
    PostAction,
    Render,
}

pub struct RoguelikePlugin<T> {
    /// Asset loading happens in this state. When it finishes it transitions to [`RoguelikePlugin::state_construct`]
    pub state_asset_load: T,
    pub state_construct: T,
    pub state_running: T,
}

pub trait StateNext: States + FreelyMutableState {
    fn next(&self) -> Option<Self>;
}

fn transition_next<T: StateNext>(state: &State<T>, next_state: &mut NextState<T>) {
    let current = state.get();
    if let Some(next) = current.next() {
        bevy::log::info!("transitioning state from {:?} to {:?}", current, next);
        next_state.set(next);
    } else {
        bevy::log::error!("no next state for {:?}.", current);
    }
}

#[cfg(not(target_arch = "wasm32"))]
#[derive(Resource, Default)]
pub struct AssetsLoading(pub Option<Handle<LoadedFolder>>);

#[cfg(target_arch = "wasm32")]
#[derive(Resource, Default)]
pub struct AssetsLoading(pub Vec<UntypedHandle>);

#[derive(Resource, Debug)]
pub struct MapEntities {
    map_id: Entity,
    enemies_id: Entity,
    items_id: Entity,
}

impl<T: StateNext> Plugin for RoguelikePlugin<T> {
    fn build(&self, app: &mut App) {
        let running = self.state_running.clone();
        app.add_plugins((
            InventoryUiPlugin::<_, RogueItemType, InventoryAssets> {
                state_running: running.clone(),
                phantom_1: PhantomData,
                phantom_2: PhantomData,
            },
            RoguelikeCombatPlugin::<_, RogueDamageKind, RogueAttributeType> {
                state_running: running.clone(),
                phantom_1: PhantomData,
                phantom_2: PhantomData,
            },
            RonAssetPlugin::<ItemTemplate>::new(&["item.ron"]),
            RonAssetPlugin::<ActorTemplate>::new(&["actor.ron"]),
            RonAssetPlugin::<MapTheme>::new(&["maptheme.ron"]),
            RonAssetPlugin::<InventoryTheme>::new(&["inventorytheme.ron"]),
            RonAssetPlugin::<CombatSettings>::new(&["combat.ron"]),
        ))
        .init_resource::<AssetsLoading>()
        .add_systems(Startup, (Self::rogue_setup, setup_camera))
        .add_systems(
            Update,
            Self::check_assets_ready.run_if(in_state(self.state_asset_load.clone())),
        )
        .add_systems(OnEnter(self.state_construct.clone()), Self::create_map)
        .configure_sets(
            Update,
            (
                RoguelikeSet::Prep,
                CombatSet::Prep,
                RoguelikeSet::Input,
                RoguelikeSet::Action,
                CombatSet::Action,
                CombatSet::PostAction,
                RoguelikeSet::PostAction,
                InventoryUiSet,
                RoguelikeSet::Render,
            )
                .chain()
                .run_if(in_state(running.clone())),
        )
        .add_systems(
            Update,
            (
                apply_position_to_transform,
                camera_set_focus_player,
                field_of_view_recompute,
                gather_action_points,
                turn_end_now_gather,
                stats_recompute::<RogueItemType>,
                attributes_update_field_of_view,
                field_of_view_set_visibility,
                actors_fill_text_info,
                item_fill_text_info::<RogueItemType>,
                camera_focus_smooth,
                camera_tween_step,
                equip_owned_add::<RogueItemType>,
                equip_owned_remove::<RogueItemType>,
                toggle_inventory_open_event_send::<RogueItemType>,
            )
                .in_set(RoguelikeSet::Prep),
        )
        .add_systems(
            Update,
            (input_player::<RogueItemType>, input_fov_rand).in_set(RoguelikeSet::Input),
        )
        .add_systems(
            Update,
            (act, try_move.after(act)).in_set(RoguelikeSet::Action),
        )
        .add_systems(
            Update,
            (
                action_completed,
                pick_up_items::<RogueItemType>,
                drop_item::<RogueItemType>,
                death_read::<RogueItemType>,
            )
                .in_set(RoguelikeSet::PostAction),
        )
        .add_systems(
            Update,
            (
                render_body,
                render_equiped_item::<RogueItemType>,
                unrender_unequiped_items,
                render_hud_health_bar,
            )
                .in_set(RoguelikeSet::Render),
        )
        .add_systems(OnExit(running), Self::cleanup_map)
        .register_type::<Vector2D>()
        .register_type::<RenderInfo>()
        .register_type::<RenderInfoEquiped>()
        .register_type::<MapTile>()
        .register_type::<TurnState>()
        .register_type::<Team>()
        .register_type::<MovingPlayer>()
        .register_type::<MovingRandom>()
        .register_type::<MovingFovRandom>()
        .register_type::<FieldOfView>()
        .register_type::<FieldOfViewDirty>()
        .register_type::<Quality>()
        .register_type::<HashSet<IVec2>>()
        .register_type::<Range<i32>>()
        .add_message::<MoveEvent>()
        .add_message::<ActEvent>()
        .add_message::<CameraFocusEvent>();

        log::info!("Loaded Roguelike Plugin");
    }
}

impl<T: StateNext> RoguelikePlugin<T> {
    fn check_assets_ready(
        server: Res<AssetServer>,
        loading: Option<Res<AssetsLoading>>,
        state: Res<State<T>>,
        mut next_state: ResMut<NextState<T>>,
    ) {
        enum LoadProgress {
            Loading,
            Loaded,
            Failed,
        }

        let Some(loading) = loading else {
            return;
        };

        #[cfg(not(target_arch = "wasm32"))]
        let progress = match loading
            .0
            .as_ref()
            .map(|handle| server.recursive_dependency_load_state(handle.id()))
        {
            Some(RecursiveDependencyLoadState::Failed(_)) => LoadProgress::Failed,
            Some(RecursiveDependencyLoadState::Loaded) => LoadProgress::Loaded,
            _ => LoadProgress::Loading,
        };

        #[cfg(target_arch = "wasm32")]
        let progress = if loading.0.iter().any(|h| {
            matches!(
                server.recursive_dependency_load_state(h.id()),
                RecursiveDependencyLoadState::Failed(_)
            )
        }) {
            LoadProgress::Failed
        } else if loading
            .0
            .iter()
            .all(|h| server.is_loaded_with_dependencies(h.id()))
        {
            LoadProgress::Loaded
        } else {
            LoadProgress::Loading
        };

        match progress {
            LoadProgress::Failed => {
                bevy::log::error!(
                    "Asset load failed. Check preceding warnings for more info. Transitioning to next state anyway (feeling adventurous)."
                );
                transition_next(&state, &mut next_state);
            }
            LoadProgress::Loaded => {
                transition_next(&state, &mut next_state);
            }
            LoadProgress::Loading => {
                bevy::log::info!("loading assets...");
            }
        }
    }

    fn cleanup_map(map_id: Res<MapEntities>, mut cmd: Commands) {
        cmd.entity(map_id.map_id).despawn();
        cmd.entity(map_id.enemies_id).despawn();
        // TODO: leave player items
        cmd.entity(map_id.items_id).despawn();
        cmd.remove_resource::<MapEntities>();
    }

    fn rogue_setup(
        asset_server: Res<AssetServer>,
        state: Res<State<T>>,
        mut next_state: ResMut<NextState<T>>,
        mut loading: ResMut<AssetsLoading>,
    ) {
        #[cfg(not(target_arch = "wasm32"))]
        {
            loading.0 = Some(asset_server.load_folder(""));
        }
        #[cfg(target_arch = "wasm32")]
        {
            let asset_files: Vec<&str> = vec_walk_dir::vec_walk_dir!("assets");
            for file in asset_files.into_iter() {
                loading
                    .0
                    .push(asset_server.load_builder().load_untyped(file).untyped());
            }
        }
        // NOTE: transitioning from Setup to AssetLoad
        transition_next(&state, &mut next_state);
    }

    #[allow(clippy::too_many_arguments)]
    pub fn create_map(
        mut cmd: Commands,
        state: Res<State<T>>,
        mut next_state: ResMut<NextState<T>>,
        map_options: Option<Res<MapOptions>>,
        asset_server: Res<AssetServer>,
        map_themes: Res<Assets<MapTheme>>,
        item_templates: Res<Assets<ItemTemplate>>,
        inventory_themes: Res<Assets<InventoryTheme>>,
        combat_settings: Res<Assets<CombatSettings>>,
        actor_templates: Res<Assets<ActorTemplate>>,
        mut cameras: Query<&mut Transform, With<Camera2d>>,
    ) {
        let options = match map_options {
            None => MapOptions::default(), // If no options is set we use the default one
            Some(o) => o.clone(),
        };

        // max u64: 18_446_744_073_709_551_615
        // let mut rng = StdRng::seed_from_u64(54155745465);
        let mut rng = StdRng::from_rng(&mut rand::rng());

        let map_generator = RandomMapGenerator {};
        let map = map_generator.generate(&mut rng, options.map_size);
        let info = MapInfo::from_map(&map, &mut rng);

        #[cfg(feature = "debug")]
        log::trace!("{}", map.to_colorized_string());
        #[cfg(feature = "debug")]
        log::info!("{}", info.to_colorized_string());

        for mut c in cameras.iter_mut() {
            let z = c.translation.z;
            let new_pos = options.to_world_position(info.camera_focus).extend(z);
            c.translation = new_pos;
        }

        let inventory_themes: Vec<_> = inventory_themes.iter().map(|(_, it)| it).collect();
        bevy::log::info!("inventory theme count: {}", inventory_themes.len());

        let inventory_theme = inventory_themes[rng.random_range(0..inventory_themes.len())];
        cmd.insert_resource(InventoryAssets {
            slot: asset_server.load(inventory_theme.slot.clone()),
            head_wear: asset_server.load(inventory_theme.head_wear.clone()),
            body_wear: asset_server.load(inventory_theme.body_wear.clone()),
            main_hand_gear: asset_server.load(inventory_theme.main_hand_gear.clone()),
            off_hand_gear: asset_server.load(inventory_theme.off_hand_gear.clone()),
            finger_wear: asset_server.load(inventory_theme.finger_wear.clone()),
            neck_wear: asset_server.load(inventory_theme.neck_wear.clone()),
            feet_wear: asset_server.load(inventory_theme.feet_wear.clone()),
        });
        cmd.insert_resource(InventoryUiAssets {
            slot: asset_server.load(inventory_theme.slot.clone()),
            hover_cursor_image: asset_server.load("sprites/gui/tooltip/cursor.png"),
            font: asset_server.load("fonts/pixeled.ttf"),
        });

        let map_themes: Vec<_> = map_themes.iter().map(|(_, it)| it).collect();
        let map_theme = map_themes[rng.random_range(0..map_themes.len())];
        let map_id = cmd
            .spawn((
                Transform::default(),
                Visibility::default(),
                Name::new("RogueMap"),
            ))
            .with_children(|rogue_map| {
                for (pt, tile) in map.enumerate() {
                    let texture = asset_server.load(match tile {
                        Tile::Wall => {
                            map_theme.wall[rng.random_range(0..map_theme.wall.len())].clone()
                        }
                        Tile::Floor => {
                            map_theme.floor[rng.random_range(0..map_theme.floor.len())].clone()
                        }
                    });
                    rogue_map.spawn((
                        Name::new(format!("Tile {}", pt)),
                        Vector2D::from(pt),
                        RenderInfo {
                            texture,
                            cosmetic_textures: vec![],
                            z: 0.,
                        },
                        match tile {
                            Tile::Wall => MapTile { is_passable: false },
                            Tile::Floor => MapTile { is_passable: true },
                        },
                    ));
                }
            })
            .id();

        let item_templates: Vec<_> = item_templates.iter().map(|(_, it)| it).collect();
        let items_id = cmd
            .spawn((
                Transform::default(),
                Visibility::default(),
                Name::new("Items"),
            ))
            .with_children(|cb| {
                for ipt in info.item_spawns.clone() {
                    let template = item_templates[rng.random_range(0..item_templates.len())];
                    let quality = Quality::roll(&mut rng);
                    let mut ecmd = cb.spawn(Vector2D::from(ipt));
                    spawn_item(
                        &mut ecmd,
                        asset_server.clone(),
                        template,
                        &quality,
                        &mut rng,
                    );
                }
            })
            .id();

        let combat_settings: Vec<_> = combat_settings.iter().map(|(_, it)| it).collect();
        bevy::log::info!("combat settings count: {}", combat_settings.len());
        let combat_settings = combat_settings[0];

        if let Some(player_template) =
            actor_templates.get(&asset_server.load("actors/human.actor.ron"))
        {
            let team_player = 1;
            cmd.spawn((
                Actor::new(
                    asset_server.clone(),
                    player_template,
                    combat_settings,
                    team_player,
                    info.player_start,
                ),
                MovingPlayer {},
            ));
        } else {
            bevy::log::error!("human actor template not found");
        }

        let actor_templates: Vec<_> = actor_templates.iter().map(|(_, it)| it).collect();
        let enemies_id = cmd
            .spawn((
                Transform::default(),
                Visibility::default(),
                Name::new("Enemies"),
            ))
            .with_children(|enms| {
                for mpt in info.monster_spawns.clone() {
                    let monster_template =
                        actor_templates[rng.random_range(0..actor_templates.len())];
                    let team_monster = 1 + rng.random_range(2..4);
                    enms.spawn((
                        Actor::new(
                            asset_server.clone(),
                            monster_template,
                            combat_settings,
                            team_monster,
                            mpt,
                        ),
                        MovingFovRandom {},
                    ));
                }
            })
            .id();

        cmd.insert_resource(RogueMap(map));
        cmd.insert_resource(info);
        cmd.insert_resource(RogueRng(rng));

        cmd.insert_resource(MapEntities {
            map_id,
            enemies_id,
            items_id,
        });

        // Release folder/loading handles now that all RON assets have been consumed.
        cmd.remove_resource::<AssetsLoading>();

        transition_next(&state, &mut next_state);
    }
}

fn setup_camera(mut cmd: Commands) {
    cmd.spawn(Camera2d);
}
