use crate::{components::*, events::*, resources::RogueMap, MapEntities};
use bevy::{platform::collections::HashMap, prelude::*};
use bevy_inventory::{Equipment, Inventory, ItemType};
use bevy_roguelike_combat::*;
use bevy_roguelike_turns::{AP_MOVE_COST_DEFAULT, IdleEvent, SpendAPEvent};
use map_generator::*;

pub fn act(
    actors: Query<(Entity, &Team, &Vector2D)>,
    mut act_reader: MessageReader<ActEvent>,
    mut attack_writer: MessageWriter<AttackEvent>,
    mut move_writer: MessageWriter<MoveEvent>,
    mut idle_writer: MessageWriter<IdleEvent>,
    map: Res<RogueMap>,
) {
    if act_reader.is_empty() {
        return;
    }
    let occupants: HashMap<IVec2, (Entity, Team)> =
        actors.iter().map(|(e, t, p)| (**p, (e, *t))).collect();
    for e in act_reader.read() {
        if e.delta == IVec2::ZERO {
            idle_writer.write(IdleEvent { id: e.id });
            continue;
        }
        if let Ok((_, team, pt)) = actors.get(e.id) {
            let dest = **pt + e.delta;
            if !map.is_in_bounds(dest) || map[dest] != Tile::Floor {
                idle_writer.write(IdleEvent { id: e.id });
                continue;
            }
            if let Some(&(other_entity, other_team)) = occupants.get(&dest) {
                if other_team == *team {
                    // NOTE: can not move into a tile occupied by a team mate
                    idle_writer.write(IdleEvent { id: e.id });
                } else {
                    attack_writer.write(AttackEvent {
                        attacker: e.id,
                        defender: other_entity,
                    });
                }
            } else {
                move_writer.write(MoveEvent {
                    actor: e.id,
                    team: *team,
                    from: **pt,
                    to: dest,
                });
            }
        }
    }
}

#[allow(clippy::type_complexity)]
pub fn death_read<I: ItemType>(
    mut cmd: Commands,
    mut death_reader: MessageReader<DeathEvent>,
    actors: Query<(
        &Vector2D,
        &Name,
        &HitPoints<RogueAttributeType>,
        &Inventory,
        &Equipment<I>,
    )>,
    map_entities: Option<Res<MapEntities>>,
) {
    for death in death_reader.read() {
        if let Ok((pt, name, _hp, inventory, equipment)) = actors.get(death.actor) {
            for item_entity in inventory
                .iter_some()
                .chain(equipment.iter_some().map(|(_, item)| item))
            {
                if let Some(map_entities) = map_entities.as_deref() {
                    cmd.entity(item_entity)
                        .insert((*pt, ChildOf(map_entities.items_id)));
                } else {
                    cmd.entity(item_entity).insert(*pt);
                }
            }
            // Any open inventory display linked via `ActiveInventoryDisplay` (`linked_spawn`)
            // is automatically despawned when the actor despawns.
            bevy::log::info!("death to {} (id: {:?}) at {}", name, death.actor, pt);
            cmd.entity(death.actor).despawn();
        } else {
            bevy::log::error!("Death to {:?}. But actor bedead not found.", death.actor);
        }
    }
}

pub fn try_move(
    mut actors: Query<(&mut Vector2D, &Team)>,
    mut move_reader: MessageReader<MoveEvent>,
    mut ap_spend_writer: MessageWriter<SpendAPEvent>,
) {
    if move_reader.is_empty() {
        return;
    }
    let mut team_pt: HashMap<_, _> = actors.iter().map(|(p, t)| (**p, *t)).collect();
    for e in move_reader.read() {
        if let Ok((mut pt, _tt)) = actors.get_mut(e.actor) {
            if team_pt.contains_key(&e.to) {
                bevy::log::trace!(
                    "trying to move from {} to {} by {:?}. location already occupied",
                    e.from,
                    e.to,
                    e.actor
                );
                continue;
            }
            ap_spend_writer.write(SpendAPEvent::new(e.actor, AP_MOVE_COST_DEFAULT));
            team_pt.remove(&e.from);
            team_pt.insert(e.to, e.team);
            *pt = Vector2D::from(e.to);
        }
    }
}
