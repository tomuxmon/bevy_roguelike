use super::*;
use bevy::prelude::*;

/// Constructs the combat component tuple for spawning an actor.
///
/// [`StatsComputed`] uses `#[require(...)]` to guarantee all combat components exist on any
/// entity with computed stats; this helper initializes them with custom starting values.
#[allow(clippy::too_many_arguments)]
pub fn combat_components<K: DamageKind, A: AttributeType>(
    attributes: &Attributes<A>,
    ap_increment_formula: LinearFormula<A>,
    hp_full_formula: LinearFormula<A>,
    hp_regen_increment_formula: LinearFormula<A>,
    damage: DamageList<K, A>,
    protection: Protection<K, A>,
    evasion: Evasion<A>,
    resistance: Resistance<K>,
) -> impl Bundle {
    (
        attributes.clone(),
        ActionPoints::new(ap_increment_formula, attributes),
        HitPoints::new(hp_full_formula, hp_regen_increment_formula, attributes),
        damage,
        protection,
        evasion,
        resistance,
        StatsComputed::<K, A>::default(),
    )
}
