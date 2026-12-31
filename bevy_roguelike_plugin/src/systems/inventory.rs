use crate::{components::*, resources::KeyBindings, MapEntities};
use bevy::prelude::*;
use bevy_inventory::{Equipment, Inventory, ItemDropEvent, ItemPickUpEvent, ItemType};
use bevy_inventory_ui::{EquipmentDisplay, InventoryDisplayToggleEvent};

#[allow(clippy::type_complexity)]
pub fn pick_up_items<I: ItemType>(
    mut cmd: Commands,
    mut pick_up_item_reader: MessageReader<ItemPickUpEvent>,
    mut actors: Query<(&Vector2D, &mut Inventory, &mut Equipment<I>)>,
    items: Query<(Entity, &Vector2D, &I)>,
) {
    for e in pick_up_item_reader.read() {
        if let Ok((actor_pt, mut inventory, mut equipment)) = actors.get_mut(e.picker) {
            for (item_entity, _, item_type) in items.iter().filter(|(_, pt, _)| **pt == *actor_pt) {
                if equipment.add(item_entity, item_type) || inventory.add(item_entity) {
                    cmd.entity(item_entity)
                        .despawn_related::<Children>()
                        .remove::<(Vector2D, Transform, GlobalTransform, Visibility, ChildOf)>();
                }
            }
        }
    }
}

pub fn drop_item<I: ItemType>(
    mut cmd: Commands,
    mut drop_reader: MessageReader<ItemDropEvent>,
    mut actors: Query<(&Vector2D, &mut Inventory, &mut Equipment<I>)>,
    map_entities: Option<Res<MapEntities>>,
) {
    for e in drop_reader.read() {
        if let Ok((pt, mut inventory, mut equipment)) = actors.get_mut(e.droper)
            && (inventory.take(e.item) || equipment.take(e.item))
        {
            if let Some(map_entities) = map_entities.as_deref() {
                cmd.entity(e.item)
                    .insert((*pt, ChildOf(map_entities.items_id)));
            } else {
                cmd.entity(e.item).insert(*pt);
            }
        }
    }
}

/// Synchronizes the [`EquippedBy`] / [`EquippedItems`] relationship whenever an actor's
/// [`Equipment`] changes. Actor despawn automatically removes [`EquippedBy`] via Bevy's
/// relationship target hooks.
#[allow(clippy::type_complexity)]
pub fn sync_equipped_by<I: ItemType>(
    mut cmd: Commands,
    equipments: Query<(Entity, &Equipment<I>, Option<&EquippedItems>), Changed<Equipment<I>>>,
) {
    for (actor_entity, equipment, equipped_items) in equipments.iter() {
        for (_, item_entity) in equipment.iter_some() {
            if !equipped_items.is_some_and(|e| e.contains(item_entity)) {
                cmd.entity(item_entity)
                    .try_insert(EquippedBy(actor_entity));
            }
        }
        if let Some(equipped_items) = equipped_items {
            for &item_entity in equipped_items.iter() {
                if !equipment.iter_some().any(|(_, e)| e == item_entity) {
                    cmd.entity(item_entity).try_remove::<EquippedBy>();
                }
            }
        }
    }
}

#[allow(clippy::type_complexity)]
pub fn toggle_inventory_open_event_send<I: ItemType>(
    keys: Res<ButtonInput<KeyCode>>,
    bindings: Res<KeyBindings>,
    players: Query<
        Entity,
        (
            With<MovingPlayer>,
            With<EquipmentDisplay<I>>,
            With<Inventory>,
        ),
    >,
    mut inventory_toggle_writer: MessageWriter<InventoryDisplayToggleEvent>,
) {
    if !keys.just_pressed(bindings.toggle_inventory) {
        return;
    }
    if let Ok(player) = players.single() {
        inventory_toggle_writer.write(InventoryDisplayToggleEvent { actor: player });
    }
}
