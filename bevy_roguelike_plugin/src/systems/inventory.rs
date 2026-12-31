use crate::{components::*, resources::KeyBindings, MapEntities};
use bevy::prelude::*;
use bevy_inventory::{Equipment, Inventory, ItemDropEvent, ItemPickUpEvent, ItemType};
use bevy_inventory_ui::{EquipmentDisplay, InventoryDisplayToggleEvent, UiTextInfo};
use bevy_roguelike_combat::*;

#[allow(clippy::type_complexity)]
pub fn item_fill_text_info<I: ItemType>(
    mut cmd: Commands,
    players: Query<Ref<FieldOfView>, With<MovingPlayer>>,
    items: Query<
        (
            Entity,
            &Name,
            &Quality,
            Option<&Attributes<RogueAttributeType>>,
            Option<&Protection<RogueDamageKind, RogueAttributeType>>,
            Option<&Resistance<RogueDamageKind>>,
            Option<&Damage<RogueDamageKind, RogueAttributeType>>,
            Option<&Block<RogueDamageKind, RogueAttributeType>>,
            Ref<Vector2D>,
            Option<&UiTextInfo>,
        ),
        With<I>,
    >,
) {
    for player_fov in players.iter() {
        let fov_changed = player_fov.is_changed();
        for (entity, name, quality, attributes, protection, resistance, damage, block, pt, info) in
            items.iter()
        {
            if !fov_changed && !pt.is_changed() {
                continue;
            }
            if player_fov.tiles_visible.contains(&**pt) {
                if info.is_none() {
                    let name = name.as_str().to_string()
                        + match quality {
                            Quality::Broken => " (broken)",
                            Quality::Damaged => " (damaged)",
                            Quality::Normal => "",
                            Quality::Masterwork => " (masterwork)",
                            Quality::Artifact => " (artifact)",
                        };

                    let mut titles_descriptions = vec![];
                    if let Some(attributes) = attributes {
                        titles_descriptions
                            .push(("Attributes".to_string(), format!("{}", attributes)));
                    }
                    if let Some(protection) = protection {
                        titles_descriptions
                            .push(("Protection".to_string(), format!("{}", protection)));
                    }
                    if let Some(resistance) = resistance {
                        titles_descriptions
                            .push(("Resistance".to_string(), format!("{}", resistance)));
                    }
                    if let Some(damage) = damage {
                        titles_descriptions.push((
                            "Damage".to_string(),
                            format!("{:?} ({})", damage.amount, damage.kind),
                        ));
                        titles_descriptions
                            .push(("Hit rate".to_string(), damage.hit_chance.amount.to_string()));
                        titles_descriptions
                            .push(("Hit cost".to_string(), damage.hit_cost.cost.to_string()));
                    }
                    if let Some(block) = block {
                        titles_descriptions.push((
                            "Block type".to_string(),
                            block
                                .block_type
                                .iter()
                                .map(|p| format!("{}", p))
                                .collect::<Vec<_>>()
                                .join(", "),
                        ));

                        titles_descriptions
                            .push(("Block rate".to_string(), block.chance.amount.to_string()));
                    }

                    cmd.entity(entity).insert(UiTextInfo {
                        name,
                        titles_descriptions,
                    });
                }
            } else if info.is_some() {
                cmd.entity(entity).remove::<UiTextInfo>();
            }
        }
    }
}

#[allow(clippy::type_complexity)]
pub fn pick_up_items<I: ItemType>(
    mut cmd: Commands,
    mut pick_up_item_reader: MessageReader<ItemPickUpEvent>,
    mut actors: Query<(&Vector2D, &mut Inventory, &mut Equipment<I>)>,
    items: Query<
        (Entity, &Vector2D, &I, &Children),
        (
            With<Transform>,
            With<GlobalTransform>,
            With<Visibility>,
        ),
    >,
) {
    for e in pick_up_item_reader.read() {
        if let Ok((actor_pt, mut inventory, mut equipment)) = actors.get_mut(e.picker) {
            for (item_entity, _, item_type, children) in
                items.iter().filter(|(_, pt, _, _)| **pt == *actor_pt)
            {
                if equipment.add(item_entity, item_type) || inventory.add(item_entity) {
                    for c in children.iter() {
                        cmd.entity(c).despawn();
                    }
                    cmd.entity(item_entity)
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
