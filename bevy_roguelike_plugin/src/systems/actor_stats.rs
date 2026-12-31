use crate::components::*;
use bevy::prelude::*;
use bevy_inventory::{Equipment, ItemType};
use bevy_inventory_ui::UiTextInfo;
use bevy_roguelike_combat::*;
use bevy_roguelike_turns::ActionPoints;

/// Keeps actor [`UiTextInfo`] in sync with live stats without coupling tooltip data to [`FieldOfView`].
/// World hover visibility is enforced by `bevy_inventory_ui` via [`InheritedVisibility`].
#[allow(clippy::type_complexity)]
pub fn actors_fill_text_info(
    mut cmd: Commands,
    actors: Query<
        (
            Entity,
            &Name,
            &Team,
            &ActionPoints,
            &HitPoints<RogueAttributeType>,
            &StatsComputed<RogueDamageKind, RogueAttributeType>,
        ),
        Or<(
            Without<UiTextInfo>,
            Changed<ActionPoints>,
            Changed<HitPoints<RogueAttributeType>>,
            Changed<StatsComputed<RogueDamageKind, RogueAttributeType>>,
        )>,
    >,
) {
    for (actor_entity, name, team, ap, hp, stats) in actors.iter() {
        let titles_descriptions = vec![
            ("Team".to_string(), format!("{}", team.id())),
            ("Speed".to_string(), format!("{}", ap.increment())),
            ("Hit points".to_string(), hp.full().to_string()),
            ("Attributes".to_string(), format!("{}", stats.attributes)),
        ];
        cmd.entity(actor_entity).insert(UiTextInfo {
            name: name.as_str().to_string(),
            titles_descriptions,
        });
    }
}

#[allow(clippy::type_complexity)]
pub fn stats_recompute<I: ItemType>(
    mut actors: Query<
        (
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
    }
}
