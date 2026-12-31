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
use bevy_roguelike_turns::{RoguelikeTurnsPlugin, TurnsSet};
use map_generator::*;
use rand::prelude::*;
use resources::*;
use std::ops::Range;
use systems::action::*;
use systems::actor_stats::*;
use systems::camera::*;
use systems::fov::*;
use systems::input::*;
use systems::inventory::*;
use systems::keybindings_ui::*;
use systems::map::*;
use systems::render::*;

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
    items_id: Entity,
}

#[derive(Resource, Debug, Clone)]
struct RunningState<T: States>(T);

impl<T: StateNext> Plugin for RoguelikePlugin<T> {
    fn build(&self, app: &mut App) {
        let running = self.state_running.clone();
        app.add_plugins((
            InventoryUiPlugin::<_, RogueItemType, InventoryAssets>::new(running.clone()),
            RoguelikeTurnsPlugin::new(running.clone()),
            RoguelikeCombatPlugin::<_, RogueDamageKind, RogueAttributeType>::new(running.clone()),
            RonAssetPlugin::<ItemTemplate>::new(&["item.ron"]),
            RonAssetPlugin::<ActorTemplate>::new(&["actor.ron"]),
            RonAssetPlugin::<MapTheme>::new(&["maptheme.ron"]),
            RonAssetPlugin::<InventoryTheme>::new(&["inventorytheme.ron"]),
            RonAssetPlugin::<CombatSettings>::new(&["combat.ron"]),
        ))
        .init_resource::<AssetsLoading>()
        .init_resource::<FovSettings>()
        .init_resource::<KeyBindings>()
        .init_resource::<KeybindingsOverlayState>()
        .insert_resource(RunningState(running.clone()))
        .add_systems(Startup, (Self::rogue_setup, setup_camera))
        .add_systems(
            Update,
            Self::check_assets_ready.run_if(in_state(self.state_asset_load.clone())),
        )
        .add_systems(OnEnter(self.state_construct.clone()), Self::create_map)
        .add_systems(OnEnter(running.clone()), spawn_keybindings_ui::<T>)
        .configure_sets(
            Update,
            (
                TurnsSet::Gather,
                RoguelikeSet::Prep,
                CombatSet::Prep,
                RoguelikeSet::Input,
                RoguelikeSet::Action,
                CombatSet::Action,
                TurnsSet::Spend,
                TurnsSet::Complete,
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
                (
                    sync_equipped_by::<RogueItemType>,
                    stats_recompute::<RogueItemType>,
                )
                    .chain(),
                toggle_inventory_open_event_send::<RogueItemType>,
                (
                    toggle_keybindings_ui,
                    sync_keybindings_visibility
                        .run_if(resource_changed::<KeybindingsOverlayState>),
                    sync_keybindings_rows.run_if(resource_changed::<KeyBindings>),
                )
                    .chain(),
            )
                .in_set(RoguelikeSet::Prep),
        )
        .add_systems(
            Update,
            (input_player::<RogueItemType>, input_fov_rand)
                .chain()
                .in_set(RoguelikeSet::Input),
        )
        .add_systems(
            Update,
            (act, try_move.after(act)).in_set(RoguelikeSet::Action),
        )
        .add_systems(
            Update,
            (
                pick_up_items::<RogueItemType>,
                drop_item::<RogueItemType>,
                death_read::<RogueItemType>,
            )
                .chain()
                .in_set(RoguelikeSet::PostAction),
        )
        .add_systems(
            Update,
            (
                apply_position_to_transform,
                field_of_view_recompute,
                field_of_view_set_visibility,
                (update_health_bars, actors_fill_text_info),
                camera_focus_player,
                camera_tween_step,
            )
                .chain()
                .in_set(RoguelikeSet::Render),
        )
        .add_observer(on_renderable_ready::<Vector2D>)
        .add_observer(on_renderable_ready::<RenderInfo>)
        .add_observer(on_equipped_by_add)
        .add_observer(on_equipped_by_remove)
        .add_observer(on_hit_points_add)
        .add_systems(OnExit(running), Self::cleanup_map)
        .register_type::<Actor>()
        .register_type::<Vector2D>()
        .register_type::<RenderInfo>()
        .register_type::<RenderInfoEquiped>()
        .register_type::<MapTile>()
        .register_type::<MapOptions>()
        .register_type::<Team>()
        .register_type::<MovingPlayer>()
        .register_type::<MovingFovRandom>()
        .register_type::<FieldOfView>()
        .register_type::<FovSettings>()
        .register_type::<KeyBindings>()
        .register_type::<KeybindingsOverlayState>()
        .register_type::<KeybindingsPanel>()
        .register_type::<KeybindingsToggleRow>()
        .register_type::<KeybindingsToggleKeyText>()
        .register_type::<KeybindingsRows>()
        .register_type::<Quality>()
        .register_type::<HealthBarOf>()
        .register_type::<HasHealthBar>()
        .register_type::<HealthBar>()
        .register_type::<EquippedBy>()
        .register_type::<EquippedItems>()
        .register_type::<EquippedVisualOf>()
        .register_type::<EquippedVisual>()
        .register_type::<CameraMoveTween>()
        .register_type::<HashSet<IVec2>>()
        .register_type::<Range<i32>>()
        .add_message::<MoveEvent>()
        .add_message::<ActEvent>();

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
                bevy::log::trace!("loading assets...");
            }
        }
    }

    fn cleanup_map(mut cmd: Commands) {
        // World entities (map, enemies, items, player, carried items) are despawned declaratively
        // via `DespawnOnExit(running)`. Remove the per-run map resources here.
        cmd.remove_resource::<MapEntities>();
        cmd.remove_resource::<RogueMap>();
        cmd.remove_resource::<MapInfo>();
        cmd.remove_resource::<RogueRng>();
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
    fn create_map(
        mut cmd: Commands,
        state: Res<State<T>>,
        running_state: Res<RunningState<T>>,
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
        let Some(&inventory_theme) = (!inventory_themes.is_empty())
            .then(|| &inventory_themes[rng.random_range(0..inventory_themes.len())])
        else {
            bevy::log::error!("no inventory themes loaded; aborting map creation");
            return;
        };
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
        let Some(&map_theme) = (!map_themes.is_empty())
            .then(|| &map_themes[rng.random_range(0..map_themes.len())])
        else {
            bevy::log::error!("no map themes loaded; aborting map creation");
            return;
        };
        if map_theme.wall.is_empty() || map_theme.floor.is_empty() {
            bevy::log::error!("map theme is missing wall or floor textures; aborting map creation");
            return;
        }
        let running = running_state.0.clone();

        cmd.spawn((
            Transform::default(),
            Visibility::default(),
            Name::new("RogueMap"),
            DespawnOnExit(running.clone()),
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
                    Sprite {
                        color: Color::WHITE,
                        custom_size: Some(Vec2::splat(options.tile_size)),
                        image: texture,
                        ..default()
                    },
                    Transform::from_translation(options.to_world_position(pt).extend(0.0)),
                    Visibility::Hidden,
                    match tile {
                        Tile::Wall => MapTile { is_passable: false },
                        Tile::Floor => MapTile { is_passable: true },
                    },
                ));
            }
        });

        let item_templates: Vec<_> = item_templates.iter().map(|(_, it)| it).collect();
        let items_id = cmd
            .spawn((
                Transform::default(),
                Visibility::default(),
                Name::new("Items"),
                DespawnOnExit(running.clone()),
            ))
            .with_children(|cb| {
                if item_templates.is_empty() {
                    bevy::log::warn!("no item templates loaded; skipping item spawns");
                } else {
                    for &ipt in &info.item_spawns {
                        let template = item_templates[rng.random_range(0..item_templates.len())];
                        let quality = Quality::roll(&mut rng);
                        // Tag each item individually with `DespawnOnExit` so carried/equipped
                        // items that detach from `items_id` still clean up on state exit.
                        let mut ecmd =
                            cb.spawn((Vector2D::from(ipt), DespawnOnExit(running.clone())));
                        spawn_item(&mut ecmd, &asset_server, template, &quality, &mut rng);
                    }
                }
            })
            .id();

        let combat_settings: Vec<_> = combat_settings.iter().map(|(_, it)| it).collect();
        bevy::log::info!("combat settings count: {}", combat_settings.len());
        let Some(&combat_settings) = combat_settings.first() else {
            bevy::log::error!("no combat settings loaded; aborting map creation");
            return;
        };

        if let Some(player_template) =
            actor_templates.get(&asset_server.load("actors/human.actor.ron"))
        {
            let team_player = 1;
            cmd.spawn((
                Actor::from_template(
                    &asset_server,
                    player_template,
                    combat_settings,
                    team_player,
                    info.player_start,
                ),
                MovingPlayer {},
                DespawnOnExit(running.clone()),
            ));
        } else {
            bevy::log::error!("human actor template not found");
        }

        let actor_templates: Vec<_> = actor_templates.iter().map(|(_, it)| it).collect();
        cmd.spawn((
            Transform::default(),
            Visibility::default(),
            Name::new("Enemies"),
            DespawnOnExit(running),
        ))
        .with_children(|enms| {
            if actor_templates.is_empty() {
                bevy::log::warn!("no actor templates loaded; skipping enemy spawns");
            } else {
                for &mpt in &info.monster_spawns {
                    let monster_template =
                        actor_templates[rng.random_range(0..actor_templates.len())];
                    let team_monster = 1 + rng.random_range(2..4);
                    enms.spawn((
                        Actor::from_template(
                            &asset_server,
                            monster_template,
                            combat_settings,
                            team_monster,
                            mpt,
                        ),
                        MovingFovRandom {},
                    ));
                }
            }
        });

        cmd.insert_resource(FovSettings {
            radius_formula: combat_settings.fov_radius_formula.clone(),
        });
        cmd.insert_resource(RogueMap(map));
        cmd.insert_resource(info);
        cmd.insert_resource(RogueRng(rng));

        cmd.insert_resource(MapEntities { items_id });

        // Release folder/loading handles now that all RON assets have been consumed.
        cmd.remove_resource::<AssetsLoading>();

        transition_next(&state, &mut next_state);
    }
}

fn setup_camera(mut cmd: Commands) {
    cmd.spawn(Camera2d);
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy_inventory::{Equipment, Inventory, ItemPickUpEvent};
    use bevy_roguelike_turns::SpendAPEvent;

    #[test]
    fn quality_roll_has_exact_expected_weights() {
        let mut counts = [0usize; 5];
        for roll in 0..100u8 {
            match Quality::from_roll(roll) {
                Quality::Broken => counts[0] += 1,
                Quality::Damaged => counts[1] += 1,
                Quality::Normal => counts[2] += 1,
                Quality::Masterwork => counts[3] += 1,
                Quality::Artifact => counts[4] += 1,
            }
        }
        assert_eq!(counts, [5, 20, 50, 20, 5]);
    }

    #[test]
    fn try_move_vacates_source_tile_for_subsequent_moves_same_frame() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .add_message::<MoveEvent>()
            .add_message::<SpendAPEvent>()
            .add_systems(Update, try_move);

        let actor_a = app
            .world_mut()
            .spawn((
                Vector2D::from(IVec2::new(1, 1)),
                Team::new(1),
                FieldOfView::default(),
            ))
            .id();
        let actor_b = app
            .world_mut()
            .spawn((
                Vector2D::from(IVec2::new(0, 1)),
                Team::new(1),
                FieldOfView::default(),
            ))
            .id();

        app.world_mut().write_message(MoveEvent {
            actor: actor_a,
            team: Team::new(1),
            from: IVec2::new(1, 1),
            to: IVec2::new(2, 1),
        });
        app.world_mut().write_message(MoveEvent {
            actor: actor_b,
            team: Team::new(1),
            from: IVec2::new(0, 1),
            to: IVec2::new(1, 1),
        });
        app.update();

        assert_eq!(**app.world().get::<Vector2D>(actor_a).unwrap(), IVec2::new(2, 1));
        assert_eq!(**app.world().get::<Vector2D>(actor_b).unwrap(), IVec2::new(1, 1));
    }

    #[test]
    fn input_fov_rand_targets_closest_item_and_does_not_pickup_from_afar() {
        let mut app = App::new();
        let map = EmptyGenerator {}.generate(&mut StdRng::seed_from_u64(1), IVec2::new(20, 20));
        app.add_plugins(MinimalPlugins)
            .insert_resource(RogueRng(StdRng::seed_from_u64(1)))
            .insert_resource(RogueMap(map))
            .add_message::<ActEvent>()
            .add_message::<ItemPickUpEvent>()
            .add_systems(Update, input_fov_rand);

        let mut visible = HashSet::default();
        for x in 1..15 {
            visible.insert(IVec2::new(x, 5));
        }

        let actor = app
            .world_mut()
            .spawn((
                Vector2D::from(IVec2::new(5, 5)),
                Team::new(2),
                TurnState::Act,
                FieldOfView {
                    radius: 10,
                    tiles_visible: visible,
                    tiles_revealed: HashSet::default(),
                },
                Inventory::with_capacity(4),
                MovingFovRandom,
            ))
            .id();

        // Far item to the right (+8) and closer item to the left (-3)
        app.world_mut()
            .spawn((Vector2D::from(IVec2::new(13, 5)), RogueItemType::MainHand));
        app.world_mut()
            .spawn((Vector2D::from(IVec2::new(2, 5)), RogueItemType::Head));

        app.update();

        let pickups: Vec<_> = app
            .world_mut()
            .resource_mut::<Messages<ItemPickUpEvent>>()
            .drain()
            .collect();
        assert!(
            pickups.is_empty(),
            "actor should not try to pick up an item 3 tiles away"
        );

        let acts: Vec<_> = app
            .world_mut()
            .resource_mut::<Messages<ActEvent>>()
            .drain()
            .collect();
        assert_eq!(acts.len(), 1);
        assert_eq!(acts[0].id, actor);
        assert_eq!(
            acts[0].delta,
            IVec2::new(-1, 0),
            "actor should step toward closer item at (2, 5)"
        );
    }

    #[test]
    fn picked_up_item_survives_items_container_despawn() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .add_message::<ItemPickUpEvent>()
            .add_systems(Update, pick_up_items::<RogueItemType>);

        let items_container = app.world_mut().spawn_empty().id();
        let sprite_child = app.world_mut().spawn_empty().id();
        let item = app
            .world_mut()
            .spawn((
                Vector2D::from(IVec2::new(3, 3)),
                RogueItemType::MainHand,
                Transform::default(),
                GlobalTransform::default(),
                Visibility::Visible,
                ChildOf(items_container),
            ))
            .add_child(sprite_child)
            .id();

        let picker = app
            .world_mut()
            .spawn((
                Vector2D::from(IVec2::new(3, 3)),
                Inventory::with_capacity(4),
                Equipment::<RogueItemType>::default(),
            ))
            .id();

        app.world_mut()
            .write_message(ItemPickUpEvent { picker });
        app.update();

        assert!(app.world().get::<ChildOf>(item).is_none());
        app.world_mut().despawn(items_container);
        app.update();

        assert!(
            app.world().get_entity(item).is_ok(),
            "picked-up item should survive map items container cleanup"
        );
    }

    #[test]
    fn field_of_view_radius_uses_formula_on_new_and_update() {
        let formula = LinearFormula::new(
            1000,
            [
                Multiplier {
                    multiplier: 34,
                    attribute: RogueAttributeType::Perception,
                },
                Multiplier {
                    multiplier: 10,
                    attribute: RogueAttributeType::Inteligence,
                },
            ],
        );

        let base_attrs = Attributes::<RogueAttributeType>::with_all(10);
        let mut fov = FieldOfView::new(&formula, &base_attrs);
        // MIN_RADIUS (2) + floor(10 * (10*34/1000 + 10*10/1000)) = 2 + 4 = 6
        assert_eq!(fov.radius, 6);

        let boosted = Attributes::<RogueAttributeType>::with_all(20);
        fov.update(&formula, &boosted);
        // MIN_RADIUS (2) + floor(10 * (20*34/1000 + 20*10/1000)) = 2 + 8 = 10
        assert_eq!(fov.radius, 10);
    }

    #[test]
    fn equipped_relationship_spawns_and_despawns_visual_via_observers() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(MapOptions::default())
            .add_systems(Update, sync_equipped_by::<RogueItemType>)
            .add_observer(on_equipped_by_add)
            .add_observer(on_equipped_by_remove);

        let item = app
            .world_mut()
            .spawn((
                RogueItemType::MainHand,
                RenderInfoEquiped {
                    texture: Handle::default(),
                    z: 4.0,
                },
            ))
            .id();

        let mut eq = Equipment::<RogueItemType>::default();
        eq.items.insert((RogueItemType::MainHand, 0), Some(item));
        let actor = app
            .world_mut()
            .spawn((Vector2D::from(IVec2::new(2, 2)), eq))
            .id();

        app.update();

        // EquippedBy & EquippedItems relationship populated, visual sprite spawned via observer
        assert_eq!(app.world().get::<EquippedBy>(item), Some(&EquippedBy(actor)));
        let visual_entity = app
            .world()
            .get::<EquippedVisual>(item)
            .expect("equipped visual should spawn on Add<EquippedBy>")
            .entity();
        assert!(app.world().get_entity(visual_entity).is_ok());

        // Unequipping removes EquippedBy and despawns the visual sprite
        app.world_mut()
            .get_mut::<Equipment<RogueItemType>>(actor)
            .unwrap()
            .take(item);
        app.update();

        assert!(app.world().get::<EquippedBy>(item).is_none());
        assert!(app.world().get::<EquippedVisual>(item).is_none());
        assert!(app.world().get_entity(visual_entity).is_err());
    }

    #[test]
    fn renderable_observer_spawns_on_add_and_re_renders_after_pickup_and_drop() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(MapOptions::default())
            .add_observer(on_renderable_ready::<Vector2D>)
            .add_observer(on_renderable_ready::<RenderInfo>);

        // Spawn with Vector2D first, then RenderInfo (matching create_map item spawn order)
        let item = app.world_mut().spawn(Vector2D::from(IVec2::new(4, 4))).id();
        app.world_mut().entity_mut(item).insert(RenderInfo {
            texture: Handle::default(),
            cosmetic_textures: vec![],
            z: 1.0,
        });
        app.update();

        assert!(app.world().get::<Visibility>(item).is_some());
        assert_eq!(app.world().get::<Children>(item).map(|c| c.len()), Some(1));

        // Simulate pickup: strip render components & children
        app.world_mut()
            .entity_mut(item)
            .despawn_related::<Children>()
            .remove::<(Vector2D, Transform, GlobalTransform, Visibility)>();
        app.update();
        assert!(app.world().get::<Visibility>(item).is_none());

        // Simulate drop: re-insert Vector2D -> observer re-renders sprite
        app.world_mut()
            .entity_mut(item)
            .insert(Vector2D::from(IVec2::new(5, 5)));
        app.update();
        assert!(app.world().get::<Visibility>(item).is_some());
        assert_eq!(app.world().get::<Children>(item).map(|c| c.len()), Some(1));
    }

    #[test]
    fn fov_recomputes_on_move_and_updates_single_entity_tile_visibility() {
        let mut app = App::new();
        let map = EmptyGenerator {}.generate(&mut StdRng::seed_from_u64(1), IVec2::new(10, 10));
        app.add_plugins(MinimalPlugins)
            .insert_resource(RogueMap(map))
            .insert_resource(FovSettings::default())
            .add_systems(
                Update,
                (field_of_view_recompute, field_of_view_set_visibility).chain(),
            );

        let tile = app
            .world_mut()
            .spawn((
                Vector2D::from(IVec2::new(3, 3)),
                Sprite::default(),
                Visibility::Hidden,
                MapTile { is_passable: true },
            ))
            .id();

        let player = app
            .world_mut()
            .spawn((
                MovingPlayer,
                Vector2D::from(IVec2::new(3, 3)),
                FieldOfView {
                    radius: 3,
                    ..default()
                },
            ))
            .id();

        app.update();

        assert_eq!(
            *app.world().get::<Visibility>(tile).unwrap(),
            Visibility::Visible
        );
        assert_eq!(
            app.world().get::<Sprite>(tile).unwrap().color,
            Color::WHITE
        );

        // Move player far away: tile stays revealed (Visible) but dimmed
        *app.world_mut().get_mut::<Vector2D>(player).unwrap() = Vector2D::from(IVec2::new(8, 8));
        app.update();

        assert_eq!(
            *app.world().get::<Visibility>(tile).unwrap(),
            Visibility::Visible
        );
        assert_ne!(
            app.world().get::<Sprite>(tile).unwrap().color,
            Color::WHITE
        );
    }

    #[test]
    fn health_bar_relationship_updates_on_hp_change_and_despawns_with_actor() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(MapOptions::default())
            .add_observer(on_hit_points_add)
            .add_systems(Update, update_health_bars);

        let attrs = Attributes::<RogueAttributeType>::with_all(10);
        let hp = HitPoints::new(LinearFormula::one(), LinearFormula::one(), &attrs);
        let actor = app.world_mut().spawn(hp).id();
        app.update();

        let bar_entity = app
            .world()
            .get::<HasHealthBar>(actor)
            .expect("HasHealthBar relationship should be populated by observer")
            .entity();
        assert_eq!(
            *app.world().get::<Visibility>(bar_entity).unwrap(),
            Visibility::Hidden
        );

        // Taking damage updates the linked health bar directly
        app.world_mut()
            .get_mut::<HitPoints<RogueAttributeType>>(actor)
            .unwrap()
            .apply(-10);
        app.update();

        assert_eq!(
            *app.world().get::<Visibility>(bar_entity).unwrap(),
            Visibility::Inherited
        );

        // Despawning the actor despawns the linked health bar via `linked_spawn`
        app.world_mut().despawn(actor);
        app.update();
        assert!(app.world().get_entity(bar_entity).is_err());
    }

    #[test]
    fn camera_focus_player_starts_tween_only_when_player_moves() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(MapOptions::default())
            .add_systems(Update, camera_focus_player);

        let options = MapOptions::default();
        let start_tile = IVec2::new(2, 2);
        let start_world = options.to_world_position(start_tile).extend(0.0);
        let cam = app
            .world_mut()
            .spawn((Camera2d, Transform::from_translation(start_world)))
            .id();
        let player = app
            .world_mut()
            .spawn((MovingPlayer, Vector2D::from(start_tile)))
            .id();

        // Already centered on start_tile -> no tween needed
        app.update();
        assert!(app.world().get::<CameraMoveTween>(cam).is_none());

        // Move player -> CameraMoveTween starts targeting the new tile
        let next_tile = IVec2::new(3, 2);
        *app.world_mut().get_mut::<Vector2D>(player).unwrap() = Vector2D::from(next_tile);
        app.update();

        let tween = app
            .world()
            .get::<CameraMoveTween>(cam)
            .expect("moving player should trigger camera tween");
        assert_eq!(tween.end, options.to_world_position(next_tile).extend(0.0));
    }

    #[test]
    fn actors_fill_text_info_updates_on_stat_change_without_fov() {
        use bevy_inventory_ui::UiTextInfo;
        use bevy_roguelike_turns::ActionPoints;

        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .add_systems(Update, actors_fill_text_info);

        let attrs = Attributes::<RogueAttributeType>::with_all(10);
        let actor = app
            .world_mut()
            .spawn((
                Name::new("Goblin"),
                Team::new(2),
                ActionPoints::new(100),
                HitPoints::new(LinearFormula::one(), LinearFormula::one(), &attrs),
                StatsComputed::<RogueDamageKind, RogueAttributeType>::default(),
            ))
            .id();

        app.update();
        let info = app
            .world()
            .get::<UiTextInfo>(actor)
            .expect("actor should receive UiTextInfo without needing FieldOfView");
        assert_eq!(info.name, "Goblin");
        assert!(info.titles_descriptions.iter().any(|(k, v)| k == "Speed" && v == "100"));

        // Changing ActionPoints refreshes UiTextInfo
        app.world_mut()
            .get_mut::<ActionPoints>(actor)
            .unwrap()
            .set_increment(140);
        app.update();

        let info = app.world().get::<UiTextInfo>(actor).unwrap();
        assert!(info.titles_descriptions.iter().any(|(k, v)| k == "Speed" && v == "140"));
    }

    #[test]
    fn roguelike_sets_update_schedule_has_no_ambiguities() {
        use bevy::ecs::schedule::{LogLevel, ScheduleBuildSettings};

        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<KeyBindings>()
            .init_resource::<KeybindingsOverlayState>()
            .init_resource::<FovSettings>()
            .init_resource::<MapOptions>()
            .insert_resource(RogueRng(StdRng::seed_from_u64(1)))
            .insert_resource(RogueMap(
                EmptyGenerator {}.generate(&mut StdRng::seed_from_u64(1), IVec2::new(8, 8)),
            ))
            .add_message::<ActEvent>()
            .add_message::<MoveEvent>()
            .add_message::<AttackEvent>()
            .add_message::<DeathEvent>()
            .add_message::<bevy_roguelike_turns::IdleEvent>()
            .add_message::<SpendAPEvent>()
            .add_message::<ItemPickUpEvent>()
            .add_message::<bevy_inventory::ItemDropEvent>()
            .add_message::<bevy_inventory_ui::InventoryDisplayToggleEvent>()
            .configure_sets(
                Update,
                (
                    RoguelikeSet::Prep,
                    RoguelikeSet::Input,
                    RoguelikeSet::Action,
                    RoguelikeSet::PostAction,
                    RoguelikeSet::Render,
                )
                    .chain(),
            )
            .add_systems(
                Update,
                (
                    (
                        sync_equipped_by::<RogueItemType>,
                        stats_recompute::<RogueItemType>,
                    )
                        .chain(),
                    toggle_inventory_open_event_send::<RogueItemType>,
                    (
                        toggle_keybindings_ui,
                        sync_keybindings_visibility
                            .run_if(resource_changed::<KeybindingsOverlayState>),
                        sync_keybindings_rows.run_if(resource_changed::<KeyBindings>),
                    )
                        .chain(),
                )
                    .in_set(RoguelikeSet::Prep),
            )
            .add_systems(
                Update,
                (input_player::<RogueItemType>, input_fov_rand)
                    .chain()
                    .in_set(RoguelikeSet::Input),
            )
            .add_systems(
                Update,
                (act, try_move.after(act)).in_set(RoguelikeSet::Action),
            )
            .add_systems(
                Update,
                (
                    pick_up_items::<RogueItemType>,
                    drop_item::<RogueItemType>,
                    death_read::<RogueItemType>,
                )
                    .chain()
                    .in_set(RoguelikeSet::PostAction),
            )
            .add_systems(
                Update,
                (
                    apply_position_to_transform,
                    field_of_view_recompute,
                    field_of_view_set_visibility,
                    (update_health_bars, actors_fill_text_info),
                    camera_focus_player,
                    camera_tween_step,
                )
                    .chain()
                    .in_set(RoguelikeSet::Render),
            );

        app.edit_schedule(Update, |schedule| {
            schedule.set_build_settings(ScheduleBuildSettings {
                ambiguity_detection: LogLevel::Error,
                ..default()
            });
        });
        app.update();
    }
}
