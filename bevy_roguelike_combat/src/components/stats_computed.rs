use super::*;
use bevy::prelude::*;
use bevy_roguelike_turns::ActionPoints;
use std::fmt::Debug;

#[derive(Component, Debug, Default, Clone, Reflect)]
#[reflect(Component)]
#[require(
    ActionPoints,
    ActionPointsFormula<A>,
    HitPoints<A>,
    Attributes<A>,
    DamageList<K, A>,
    Protection<K, A>,
    Evasion<A>,
    Resistance<K>,
)]
pub struct StatsComputed<K: DamageKind, A: AttributeType> {
    pub attributes: Attributes<A>,
    pub protection: Protection<K, A>,
    pub resistance: Resistance<K>,
    pub evasion: Evasion<A>,
    pub block: Vec<Block<K, A>>,
    pub damage: Vec<Damage<K, A>>,
}
