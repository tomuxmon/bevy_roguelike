use std::marker::PhantomData;

use crate::{
    draggable_ui::DraggableUi,
    systems::{
        despawn_hidden_world_hover_tips, equipment_update, inventory_update, on_world_hover_out,
        on_world_hover_over, on_world_hover_target_remove, sync_ui_panel_style,
        toggle_inventory_open,
    },
    ActiveInventoryDisplay, ActiveWorldHoverTip, Equipable, EquipmentDisplay, EquipmentDisplayNode,
    EquipmentDisplaySlot, EquipmentSlotContent, InventoryDisplayNode, InventoryDisplayOptions,
    InventoryDisplayOwner, InventoryDisplayPosition, InventoryDisplaySlot,
    InventoryDisplayToggleEvent, ItemTypeUiImage, UiPanelStyle, UiRenderInfo, UiStyledPanel,
    UiTextInfo, Unequipable, WorldHoverTipOf,
};
use bevy::prelude::*;
use bevy::sprite::{SpritePickingMode, SpritePickingSettings};
use bevy_inventory::{Equipment, Inventory, ItemDropEvent, ItemPickUpEvent, ItemType};

#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub struct InventoryUiSet;

pub struct InventoryUiPlugin<S, I: ItemType, T: ItemTypeUiImage<I>> {
    pub state_running: S,
    pub phantom_1: PhantomData<I>,
    pub phantom_2: PhantomData<T>,
}

impl<S, I: ItemType, T: ItemTypeUiImage<I>> InventoryUiPlugin<S, I, T> {
    pub fn new(state_running: S) -> Self {
        Self {
            state_running,
            phantom_1: PhantomData,
            phantom_2: PhantomData,
        }
    }
}

impl<S: States, I: ItemType, T: ItemTypeUiImage<I>> Plugin for InventoryUiPlugin<S, I, T> {
    fn build(&self, app: &mut App) {
        app.init_resource::<UiPanelStyle>()
            .insert_resource(SpritePickingSettings {
                picking_mode: SpritePickingMode::BoundingBox,
                ..default()
            })
            .configure_sets(
                Update,
                InventoryUiSet.run_if(in_state(self.state_running.clone())),
            )
            .add_systems(
                Update,
                (
                    toggle_inventory_open::<I>,
                    (equipment_update::<I, T>, inventory_update::<I>),
                    despawn_hidden_world_hover_tips,
                    sync_ui_panel_style.run_if(resource_changed::<UiPanelStyle>),
                )
                    .chain()
                    .in_set(InventoryUiSet),
            )
            .add_observer(on_world_hover_over)
            .add_observer(on_world_hover_out)
            .add_observer(on_world_hover_target_remove::<UiTextInfo>)
            .add_observer(on_world_hover_target_remove::<GlobalTransform>)
            .register_type::<I>()
            .register_type::<Inventory>()
            .register_type::<Equipment<I>>()
            .register_type::<EquipmentDisplay<I>>()
            .register_type::<InventoryDisplayOptions>()
            .register_type::<InventoryDisplayOwner>()
            .register_type::<ActiveInventoryDisplay>()
            .register_type::<InventoryDisplayPosition>()
            .register_type::<InventoryDisplayNode>()
            .register_type::<EquipmentDisplayNode>()
            .register_type::<InventoryDisplaySlot>()
            .register_type::<EquipmentSlotContent>()
            .register_type::<EquipmentDisplaySlot<I>>()
            .register_type::<Equipable>()
            .register_type::<Unequipable>()
            .register_type::<UiPanelStyle>()
            .register_type::<UiStyledPanel>()
            .register_type::<UiRenderInfo>()
            .register_type::<UiTextInfo>()
            .register_type::<DraggableUi>()
            .register_type::<WorldHoverTipOf>()
            .register_type::<ActiveWorldHoverTip>()
        .add_message::<InventoryDisplayToggleEvent>()
        .add_message::<ItemPickUpEvent>()
        .add_message::<ItemDropEvent>();

        bevy::log::info!("Loaded InventoryUiPlugin Plugin");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        assets::InventoryUiAssets, ActiveWorldHoverTip, EquipmentDisplay, InventoryDisplayOptions,
        InventoryDisplayOwner, UiHoverTip, UiRenderInfo, UiTextInfo, WorldHoverTipOf,
    };
    use bevy::picking::backend::HitData;
    use bevy::picking::pointer::{Location, PointerId};
    use bevy::state::app::StatesPlugin;
    use bevy::window::PrimaryWindow;
    use bevy_inventory::{Equipment, Inventory};
    use serde::{Deserialize, Serialize};

    #[derive(States, Default, Debug, Clone, Eq, PartialEq, Hash)]
    enum TestState {
        #[default]
        Running,
    }

    #[derive(
        Debug, Default, Copy, Clone, PartialEq, Eq, Hash, Component, Reflect, Serialize, Deserialize,
    )]
    #[reflect(Component)]
    enum TestItemType {
        #[default]
        Weapon,
    }
    impl ItemType for TestItemType {}

    #[derive(Resource, Default)]
    struct TestItemImages;
    impl ItemTypeUiImage<TestItemType> for TestItemImages {
        fn get_image(&self, _item_type: TestItemType) -> Handle<Image> {
            Handle::default()
        }
    }

    fn setup_app() -> (App, Entity, Entity) {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, StatesPlugin))
            .init_state::<TestState>()
            .insert_resource(InventoryDisplayOptions { tile_size: 32.0 })
            .insert_resource(InventoryUiAssets {
                slot: Handle::default(),
                hover_cursor_image: Handle::default(),
                font: Handle::default(),
            })
            .insert_resource(TestItemImages)
            .add_plugins(InventoryUiPlugin::<TestState, TestItemType, TestItemImages>::new(
                TestState::Running,
            ));

        app.world_mut().spawn((Window::default(), PrimaryWindow));

        let item = app
            .world_mut()
            .spawn((
                TestItemType::Weapon,
                UiRenderInfo::default(),
                UiTextInfo {
                    name: "Sword".to_string(),
                    titles_descriptions: vec![("Damage".to_string(), "10".to_string())],
                },
            ))
            .id();

        let mut inventory = Inventory::with_capacity(4);
        assert!(inventory.add(item));

        let mut equipment = Equipment::<TestItemType>::default();
        equipment.items.insert((TestItemType::Weapon, 0), None);

        let actor = app
            .world_mut()
            .spawn((
                EquipmentDisplay::<TestItemType>::default(),
                equipment,
                inventory,
            ))
            .id();

        (app, actor, item)
    }

    #[test]
    fn open_and_close_inventory_without_hover() {
        let (mut app, actor, _item) = setup_app();

        // Open inventory
        app.world_mut()
            .write_message(InventoryDisplayToggleEvent { actor });
        app.update();
        app.update();

        // Close inventory
        app.world_mut()
            .write_message(InventoryDisplayToggleEvent { actor });
        app.update();
        app.update();
    }

    #[test]
    fn open_hover_and_close_inventory() {
        let (mut app, actor, _item) = setup_app();

        // Open inventory
        app.world_mut()
            .write_message(InventoryDisplayToggleEvent { actor });
        app.update();
        app.update();

        // Find the spawned item UI node with UiHoverTip
        let item_ui = app
            .world_mut()
            .query_filtered::<Entity, With<UiHoverTip>>()
            .single(app.world())
            .expect("item UI entity should exist");

        // Ensure UiGlobalTransform is present (normally added by UiPlugin)
        app.world_mut()
            .entity_mut(item_ui)
            .insert(UiGlobalTransform::default());

        // Trigger PointerOver
        let pointer = Pointer::new(
            PointerId::Mouse,
            Location {
                target: bevy::camera::NormalizedRenderTarget::None {
                    width: 1000,
                    height: 600,
                },
                position: Vec2::new(100.0, 100.0),
            },
        );
        let hit = HitData::new(Entity::PLACEHOLDER, 0.0, None, None);
        app.world_mut().trigger(PointerOver {
            pointer: pointer.clone(),
            entity: item_ui,
            hit: hit.clone(),
        });
        app.update();

        assert!(
            app.world().get::<UiHoverTip>(item_ui).unwrap().hovered,
            "item UI should be hovered"
        );

        // Close inventory while hovered
        app.world_mut()
            .write_message(InventoryDisplayToggleEvent { actor });
        app.update();

        // Simulate PointerOut next frame (as bevy_picking does)
        app.world_mut().trigger(PointerOut {
            pointer,
            entity: item_ui,
            hit,
        });
        app.update();

        let remaining = app
            .world_mut()
            .query::<&InventoryDisplayOwner>()
            .iter(app.world())
            .count();
        assert_eq!(remaining, 0);
    }

    #[test]
    fn open_hover_equip_and_close_same_frame() {
        let (mut app, actor, item) = setup_app();

        // Open inventory
        app.world_mut()
            .write_message(InventoryDisplayToggleEvent { actor });
        app.update();

        // Find the spawned item UI node (populated on the same frame now!)
        let item_ui = app
            .world_mut()
            .query_filtered::<Entity, With<UiHoverTip>>()
            .single(app.world())
            .expect("item UI entity should exist immediately after opening");

        app.world_mut()
            .entity_mut(item_ui)
            .insert(UiGlobalTransform::default());

        let pointer = Pointer::new(
            PointerId::Mouse,
            Location {
                target: bevy::camera::NormalizedRenderTarget::None {
                    width: 1000,
                    height: 600,
                },
                position: Vec2::new(100.0, 100.0),
            },
        );
        let hit = HitData::new(Entity::PLACEHOLDER, 0.0, None, None);

        // Hover over item
        app.world_mut().trigger(PointerOver {
            pointer: pointer.clone(),
            entity: item_ui,
            hit: hit.clone(),
        });
        app.update();

        // Mutate inventory & equipment AND close inventory on the same frame
        assert!(app.world_mut().get_mut::<Inventory>(actor).unwrap().take(item));
        assert!(app
            .world_mut()
            .get_mut::<Equipment<TestItemType>>(actor)
            .unwrap()
            .add(item, &TestItemType::Weapon));
        app.world_mut()
            .write_message(InventoryDisplayToggleEvent { actor });
        app.update();

        // Trigger PointerOut after close
        app.world_mut().trigger(PointerOut {
            pointer,
            entity: item_ui,
            hit,
        });
        app.update();

        let remaining = app
            .world_mut()
            .query::<&InventoryDisplayOwner>()
            .iter(app.world())
            .count();
        assert_eq!(remaining, 0);
    }

    fn spawn_hovered_world_entity(app: &mut App) -> (Entity, Entity) {
        let monster = app
            .world_mut()
            .spawn((
                GlobalTransform::default(),
                UiTextInfo {
                    name: "Goblin".to_string(),
                    titles_descriptions: vec![],
                },
            ))
            .id();
        let tip_child = app.world_mut().spawn(Node::default()).id();
        let tip_entity = app
            .world_mut()
            .spawn((WorldHoverTipOf(monster), Node::default(), GlobalZIndex(99)))
            .add_child(tip_child)
            .id();
        (monster, tip_entity)
    }

    #[test]
    fn world_hovertip_despawns_when_entity_killed() {
        let (mut app, _actor, _item) = setup_app();
        let (monster, tip_entity) = spawn_hovered_world_entity(&mut app);

        assert!(app.world().get_entity(tip_entity).is_ok());

        // Monster dies (despawned); linked_spawn relationship despawns tooltip automatically
        app.world_mut().despawn(monster);
        app.update();

        assert!(
            app.world().get_entity(tip_entity).is_err(),
            "hover tip outline/tooltip should be despawned when monster is despawned"
        );
    }

    #[test]
    fn world_hovertip_despawns_when_text_info_or_transform_removed() {
        let (mut app, _actor, _item) = setup_app();

        let (monster, tip_a) = spawn_hovered_world_entity(&mut app);
        let (ground_item, tip_b) = spawn_hovered_world_entity(&mut app);

        // Monster leaves FOV (loses UiTextInfo), item is picked up (loses GlobalTransform)
        app.world_mut().entity_mut(monster).remove::<UiTextInfo>();
        app.world_mut()
            .entity_mut(ground_item)
            .remove::<GlobalTransform>();
        app.update();

        assert!(
            app.world().get_entity(tip_a).is_err(),
            "hover tip should be despawned when UiTextInfo is removed"
        );
        assert!(app.world().get::<ActiveWorldHoverTip>(monster).is_none());

        assert!(
            app.world().get_entity(tip_b).is_err(),
            "hover tip should be despawned when GlobalTransform is removed"
        );
        assert!(
            app.world()
                .get::<ActiveWorldHoverTip>(ground_item)
                .is_none()
        );
    }

    #[test]
    fn world_hovertip_despawns_on_pointer_out() {
        let (mut app, _actor, _item) = setup_app();
        let (monster, tip_entity) = spawn_hovered_world_entity(&mut app);

        let pointer = Pointer::new(
            PointerId::Mouse,
            Location {
                target: bevy::camera::NormalizedRenderTarget::None {
                    width: 1000,
                    height: 600,
                },
                position: Vec2::new(100.0, 100.0),
            },
        );
        let hit = HitData::new(Entity::PLACEHOLDER, 0.0, None, None);
        app.world_mut().trigger(PointerOut {
            pointer,
            entity: monster,
            hit,
        });
        app.update();

        assert!(app.world().get_entity(tip_entity).is_err());
        assert!(app.world().get::<ActiveWorldHoverTip>(monster).is_none());
    }

    #[test]
    fn toggle_event_after_invalid_actor_still_processes() {
        let (mut app, actor, _item) = setup_app();
        let invalid_actor = app.world_mut().spawn_empty().id();

        app.world_mut()
            .write_message(InventoryDisplayToggleEvent {
                actor: invalid_actor,
            });
        app.world_mut()
            .write_message(InventoryDisplayToggleEvent { actor });
        app.update();

        let opened = app
            .world_mut()
            .query::<&InventoryDisplayOwner>()
            .iter(app.world())
            .count();
        assert_eq!(opened, 1);
    }

    #[test]
    fn inventory_retains_dragged_position_after_close_and_reopen() {
        let (mut app, actor, _item) = setup_app();

        // Open inventory
        app.world_mut()
            .write_message(InventoryDisplayToggleEvent { actor });
        app.update();

        let (display_entity, initial_top, initial_right) = {
            let mut q = app
                .world_mut()
                .query_filtered::<(Entity, &Node), With<InventoryDisplayOwner>>();
            let (e, node) = q.single(app.world()).expect("inventory display should open");
            (e, node.top, node.right)
        };
        assert_eq!(initial_top, Val::Px(10.0));
        assert_eq!(initial_right, Val::Px(10.0));

        // Drag the inventory display
        let pointer = Pointer::new(
            PointerId::Mouse,
            Location {
                target: bevy::camera::NormalizedRenderTarget::None {
                    width: 1000,
                    height: 600,
                },
                position: Vec2::new(200.0, 200.0),
            },
        );
        app.world_mut().trigger(PointerDrag {
            pointer,
            entity: display_entity,
            button: PointerButton::Primary,
            distance: Vec2::new(-50.0, 40.0),
            delta: Vec2::new(-50.0, 40.0),
        });
        app.update();

        let dragged_node = app.world().get::<Node>(display_entity).unwrap();
        assert_eq!(dragged_node.top, Val::Px(50.0));
        assert_eq!(dragged_node.right, Val::Px(60.0));

        // Close inventory
        app.world_mut()
            .write_message(InventoryDisplayToggleEvent { actor });
        app.update();
        assert_eq!(
            app.world_mut()
                .query::<&InventoryDisplayOwner>()
                .iter(app.world())
                .count(),
            0
        );
        assert_eq!(
            app.world().get::<InventoryDisplayPosition>(actor),
            Some(&InventoryDisplayPosition {
                top: 50.0,
                right: 60.0,
            })
        );

        // Reopen inventory and verify position is retained
        app.world_mut()
            .write_message(InventoryDisplayToggleEvent { actor });
        app.update();

        let reopened_node = app
            .world_mut()
            .query_filtered::<&Node, With<InventoryDisplayOwner>>()
            .single(app.world())
            .expect("inventory display should reopen");
        assert_eq!(reopened_node.top, Val::Px(50.0));
        assert_eq!(reopened_node.right, Val::Px(60.0));
    }

    #[test]
    fn closing_inventory_of_despawned_actor_does_not_panic() {
        let (mut app, actor, _item) = setup_app();

        app.world_mut()
            .write_message(InventoryDisplayToggleEvent { actor });
        app.update();

        let display_entity = app
            .world_mut()
            .query_filtered::<Entity, With<InventoryDisplayOwner>>()
            .single(app.world())
            .expect("inventory display should open");

        // Despawn actor and inventory display together (as in death cleanup)
        app.world_mut().despawn(actor);
        app.world_mut().despawn(display_entity);
        app.update();
    }

    #[test]
    fn pointer_over_before_assets_loaded_does_not_panic() {
        #[derive(States, Default, Debug, Clone, Eq, PartialEq, Hash)]
        enum LoadState {
            #[default]
            Loading,
            Running,
        }

        let mut app = App::new();
        app.add_plugins((MinimalPlugins, StatesPlugin))
            .init_state::<LoadState>()
            .add_plugins(InventoryUiPlugin::<LoadState, TestItemType, TestItemImages>::new(
                LoadState::Running,
            ));

        // While in LoadState::Loading, InventoryUiAssets and InventoryDisplayOptions do not exist yet.
        let entity = app.world_mut().spawn_empty().id();
        let pointer = Pointer::new(
            PointerId::Mouse,
            Location {
                target: bevy::camera::NormalizedRenderTarget::None {
                    width: 1000,
                    height: 600,
                },
                position: Vec2::new(50.0, 50.0),
            },
        );
        let hit = HitData::new(Entity::PLACEHOLDER, 0.0, None, None);
        app.world_mut().trigger(PointerOver {
            pointer,
            entity,
            hit,
        });
        app.update();
    }

    #[test]
    fn inventory_uses_shared_ui_panel_style_and_updates_when_style_changes() {
        let (mut app, actor, _item) = setup_app();

        // Open inventory -> inherits default UiPanelStyle (1px border, 3px radius)
        app.world_mut()
            .write_message(InventoryDisplayToggleEvent { actor });
        app.update();

        let default_style = UiPanelStyle::default();
        let (node, border_color) = app
            .world_mut()
            .query_filtered::<(&Node, &BorderColor), With<InventoryDisplayOwner>>()
            .single(app.world())
            .expect("inventory display should spawn with shared style");
        assert_eq!(node.border, default_style.border_rect());
        assert_eq!(node.border_radius, default_style.border_radius());
        assert_eq!(*border_color, default_style.border_color());

        // Mutate shared UiPanelStyle -> live panel updates automatically
        let updated = UiPanelStyle {
            border_width: 2.0,
            border_color: Color::srgba(0.8, 0.9, 0.85, 0.6),
            border_radius: 5.0,
        };
        *app.world_mut().resource_mut::<UiPanelStyle>() = updated.clone();
        app.update();

        let (node, border_color) = app
            .world_mut()
            .query_filtered::<(&Node, &BorderColor), With<InventoryDisplayOwner>>()
            .single(app.world())
            .unwrap();
        assert_eq!(node.border, updated.border_rect());
        assert_eq!(node.border_radius, updated.border_radius());
        assert_eq!(*border_color, updated.border_color());
    }

    #[test]
    fn despawning_actor_automatically_despawns_open_inventory_via_relationship() {
        let (mut app, actor, _item) = setup_app();

        app.world_mut()
            .write_message(InventoryDisplayToggleEvent { actor });
        app.update();

        let display_entity = app
            .world()
            .get::<ActiveInventoryDisplay>(actor)
            .expect("actor should have ActiveInventoryDisplay relationship target")
            .display();
        assert!(app.world().get_entity(display_entity).is_ok());

        // Despawning the actor automatically despawns the linked inventory display
        app.world_mut().despawn(actor);
        app.update();

        assert!(
            app.world().get_entity(display_entity).is_err(),
            "linked_spawn should despawn open inventory display when actor despawns"
        );
    }

    #[test]
    fn world_hovertip_despawns_when_target_becomes_hidden() {
        let (mut app, _actor, _item) = setup_app();

        let monster = app
            .world_mut()
            .spawn((
                GlobalTransform::default(),
                InheritedVisibility::VISIBLE,
                UiTextInfo {
                    name: "Goblin".to_string(),
                    titles_descriptions: vec![],
                },
            ))
            .id();
        let tip = app
            .world_mut()
            .spawn((WorldHoverTipOf(monster), Node::default(), GlobalZIndex(99)))
            .id();
        app.update();
        assert!(app.world().get_entity(tip).is_ok());

        // Monster leaves FOV -> InheritedVisibility becomes HIDDEN -> tooltip despawns
        *app.world_mut().get_mut::<InheritedVisibility>(monster).unwrap() =
            InheritedVisibility::HIDDEN;
        app.update();

        assert!(
            app.world().get_entity(tip).is_err(),
            "world hovertip should despawn when target becomes hidden"
        );
    }

    #[test]
    fn inventory_ui_update_schedule_has_no_ambiguities() {
        use bevy::ecs::schedule::{LogLevel, ScheduleBuildSettings};

        let (mut app, _actor, _item) = setup_app();
        app.edit_schedule(Update, |schedule| {
            schedule.set_build_settings(ScheduleBuildSettings {
                ambiguity_detection: LogLevel::Error,
                ..default()
            });
        });
        app.update();
    }
}
