use crate::{
    components::*,
    events::*,
    resources::{KeyBindings, RogueMap},
};
use bevy::{
    platform::collections::{HashMap, HashSet},
    prelude::*,
};
use bevy_inventory::{Equipment, Inventory, ItemDropEvent, ItemPickUpEvent, ItemType};
use bevy_roguelike_combat::RogueRng;
use line_drawing::WalkGrid;
use map_generator::*;
use rand::prelude::*;

pub fn input_player<I: ItemType>(
    keys: Res<ButtonInput<KeyCode>>,
    bindings: Res<KeyBindings>,
    players: Query<(Entity, &TurnState, &Inventory, &Equipment<I>), With<MovingPlayer>>,
    mut act_writer: MessageWriter<ActEvent>,
    mut pick_up_writer: MessageWriter<ItemPickUpEvent>,
    mut drop_writer: MessageWriter<ItemDropEvent>,
) {
    for (id, _, inv, eqv) in players
        .iter()
        .filter(|(_, ts, _, _)| **ts == TurnState::Act)
    {
        let delta = if keys.just_pressed(bindings.move_up) {
            IVec2::new(0, 1)
        } else if keys.just_pressed(bindings.move_down) {
            IVec2::new(0, -1)
        } else if keys.just_pressed(bindings.move_left) {
            IVec2::new(-1, 0)
        } else if keys.just_pressed(bindings.move_right) {
            IVec2::new(1, 0)
        } else if keys.just_pressed(bindings.wait) || keys.pressed(bindings.rest_hold) {
            IVec2::new(0, 0) // stay put - skip turn
        } else if keys.just_pressed(bindings.pick_up) {
            pick_up_writer.write(ItemPickUpEvent { picker: id });
            IVec2::new(0, 0) // still stay put - skip turn
        } else if keys.just_pressed(bindings.drop_item) {
            if let Some(ee) = inv.iter_some().last() {
                drop_writer.write(ItemDropEvent {
                    droper: id,
                    item: ee,
                });
            } else if let Some((_, ee)) = eqv.iter_some().last() {
                drop_writer.write(ItemDropEvent {
                    droper: id,
                    item: ee,
                });
            }
            continue;
        } else {
            continue;
        };
        act_writer.write(ActEvent { id, delta });
    }
}

#[allow(clippy::type_complexity)]
pub fn input_fov_rand(
    mut rng: ResMut<RogueRng>,
    actors: Query<
        (
            Entity,
            &Vector2D,
            &Team,
            &TurnState,
            &FieldOfView,
            &Inventory,
        ),
        With<MovingFovRandom>,
    >,
    items: Query<&Vector2D, With<RogueItemType>>,
    actors_all: Query<(&Vector2D, &Team)>,
    mut act_writer: MessageWriter<ActEvent>,
    mut pick_up_writer: MessageWriter<ItemPickUpEvent>,
    map: Res<RogueMap>,
) {
    if !actors.iter().any(|(_, _, _, ts, _, _)| *ts == TurnState::Act) {
        return;
    }
    let team_pt: HashMap<_, _> = actors_all.iter().map(|(p, t)| (**p, *t)).collect();
    let item_pt: HashSet<_> = items.iter().map(|p| **p).collect();
    for (id, pt, team, _, fov, inv) in actors
        .iter()
        .filter(|(_, _, _, ts, _, _)| **ts == TurnState::Act)
    {
        let deltas = [
            IVec2::new(0, 1),
            IVec2::new(0, -1),
            IVec2::new(-1, 0),
            IVec2::new(1, 0),
            IVec2::new(0, 0), // stay put - skip turn
            IVec2::new(0, 0), // stay put - skip turn
            IVec2::new(0, 0), // stay put - skip turn
            IVec2::new(0, 0), // stay put - skip turn
            IVec2::new(0, 0),
        ];

        // NOTE: closest oposing team member search
        let mut distance_last = ((fov.radius + 1) * (fov.radius + 1)) as f32;
        let mut pt_move_target = None;
        for pt_visible in fov.tiles_visible.iter() {
            if let Some(other_team) = team_pt.get(pt_visible)
                && *other_team != *team
            {
                let distance = pt_visible.as_vec2().distance_squared(pt.as_vec2());
                if distance < distance_last {
                    pt_move_target = Some(*pt_visible);
                    distance_last = distance;
                }
            }
        }
        // NOTE: moving towards an item
        let mut item_dest = false;
        if pt_move_target.is_none() && !inv.is_full() {
            distance_last = ((fov.radius + 1) * (fov.radius + 1)) as f32;
            for pt_visible in fov.tiles_visible.iter() {
                if item_pt.contains(pt_visible) {
                    let distance = pt_visible.as_vec2().distance_squared(pt.as_vec2());
                    if distance < distance_last {
                        item_dest = true;
                        pt_move_target = Some(*pt_visible);
                        distance_last = distance;
                    }
                }
            }
        }

        let mut delta = IVec2::new(0, 0);
        if let Some(tgt) = pt_move_target {
            if item_dest && distance_last < 1.1 {
                pick_up_writer.write(ItemPickUpEvent { picker: id });
            }
            if let Some((x, y)) = WalkGrid::new((pt.x, pt.y), (tgt.x, tgt.y)).take(2).last() {
                let dest = IVec2::new(x, y);
                if map[dest] == Tile::Floor
                    && !(team_pt.get(&dest).is_some() && *team_pt.get(&dest).unwrap() == *team)
                {
                    delta = IVec2::new(x - pt.x, y - pt.y);
                }
            }
        } else {
            delta = deltas[rng.random_range(0..deltas.len())];
        }
        act_writer.write(ActEvent { id, delta });
    }
}
