use crate::components::*;
use bevy::prelude::*;
use bevy_inventory::{Equipment, ItemType};
use bevy_inventory_ui::UiTextInfo;
use bevy_roguelike_combat::*;

#[allow(clippy::type_complexity)]
pub fn actors_fill_text_info(
    mut cmd: Commands,
    players: Query<&FieldOfView, With<MovingPlayer>>,
    actors: Query<(
        Entity,
        &Name,
        &Team,
        &ActionPoints<RogueAttributeType>,
        &HitPoints<RogueAttributeType>,
        &StatsComputed<RogueDamageKind, RogueAttributeType>,
        &Vector2D,
        Option<&UiTextInfo>,
    )>,
) {
    for player_fov in players.iter() {
        for (actor_entity, name, team, ap, hp, stats, pt, info) in actors.iter() {
            if player_fov.tiles_visible.iter().any(|t| *t == **pt) {
                let mut titles_descriptions = vec![];
                titles_descriptions.push(("Team".to_string(), format!("{}", team.id())));
                titles_descriptions.push(("Speed".to_string(), format!("{}", ap.increment())));
                titles_descriptions.push(("Hit points".to_string(), hp.full().to_string()));
                titles_descriptions
                    .push(("Attributes".to_string(), format!("{}", stats.attributes)));
                cmd.entity(actor_entity).insert(UiTextInfo {
                    name: name.as_str().to_string(),
                    titles_descriptions,
                });
            } else if info.is_some() {
                cmd.entity(actor_entity).remove::<UiTextInfo>();
            }
        }
    }
}

#[allow(clippy::type_complexity)]
pub fn attributes_update_field_of_view(
    mut cmd: Commands,
    mut actors: Query<
        (
            Entity,
            &StatsComputed<RogueDamageKind, RogueAttributeType>,
            &mut FieldOfView,
        ),
        With<FieldOfViewDirty>,
    >,
) {
    for (id, stats, mut fov) in actors.iter_mut() {
        fov.update(&stats.attributes);
        cmd.entity(id).remove::<FieldOfViewDirty>();
    }
}

#[allow(clippy::type_complexity)]
pub fn stats_recompute<I: ItemType>(
    mut cmd: Commands,
    mut actors: Query<
        (
            Entity,
            &mut StatsComputed<RogueDamageKind, RogueAttributeType>,
            &Attributes<RogueAttributeType>,
            &Protection<RogueDamageKind, RogueAttributeType>,
            &Resistance<RogueDamageKind>,
            &Evasion<RogueAttributeType>,
            &DamageList<RogueDamageKind, RogueAttributeType>,
            &Equipment<I>,
        ),
        Or<(
            Added<StatsComputed<RogueDamageKind, RogueAttributeType>>,
            Changed<Attributes<RogueAttributeType>>,
            Changed<Protection<RogueDamageKind, RogueAttributeType>>,
            Changed<Resistance<RogueDamageKind>>,
            Changed<Evasion<RogueAttributeType>>,
            Changed<DamageList<RogueDamageKind, RogueAttributeType>>,
            Changed<Equipment<I>>,
        )>,
    >,
    items_atr: Query<&Attributes<RogueAttributeType>, (With<I>, Without<Vector2D>)>,
    items_prt: Query<
        &Protection<RogueDamageKind, RogueAttributeType>,
        (With<I>, Without<Vector2D>),
    >,
    items_res: Query<&Resistance<RogueDamageKind>, (With<I>, Without<Vector2D>)>,
    items_blk: Query<&Block<RogueDamageKind, RogueAttributeType>, (With<I>, Without<Vector2D>)>,
    items_dmg: Query<&Damage<RogueDamageKind, RogueAttributeType>, (With<I>, Without<Vector2D>)>,
) {
    for (
        id,
        mut stats,
        innate_attributes,
        innate_protection,
        innate_resistance,
        evasion,
        unarmed_damage,
        equipment,
    ) in actors.iter_mut()
    {
        // NOTE: a lot of cloning, but hopefully not a common action to equip / unequip stuff
        stats.attributes = innate_attributes.clone()
            + equipment
                .list(&items_atr)
                .into_iter()
                .sum::<Attributes<RogueAttributeType>>();

        stats.protection = equipment
            .list(&items_prt)
            .iter()
            .fold(&mut Protection::default(), |acc, p| acc.extend(p))
            .extend(innate_protection)
            .clone();

        stats.resistance = equipment
            .list(&items_res)
            .iter()
            .fold(&mut Resistance::default(), |acc, p| acc.ingest(p))
            .ingest(innate_resistance)
            .clone();

        stats.evasion = evasion.clone();
        stats.block = equipment.list(&items_blk);

        let mut damage = equipment.list(&items_dmg);
        if damage.is_empty() {
            damage.extend(unarmed_damage.list.clone());
        }
        stats.damage = damage;

        cmd.entity(id).insert(FieldOfViewDirty {});
    }
}
