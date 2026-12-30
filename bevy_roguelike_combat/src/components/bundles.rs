use super::*;
use bevy::prelude::*;

/// Constructs the combat component tuple for spawning an actor.
///
/// [`StatsComputed`] uses `#[require(...)]` to guarantee all combat components exist on any
/// entity with computed stats; this helper initializes them with custom starting values.
#[allow(clippy::too_many_arguments)]
pub fn combat_components<K: DamageKind, A: AttributeType>(
    attributes: &Attributes<A>,
    formulas: &CombatFormulas<A>,
    damage: DamageList<K, A>,
    protection: Protection<K, A>,
    evasion: Evasion<A>,
    resistance: Resistance<K>,
) -> impl Bundle {
    (
        attributes.clone(),
        ActionPoints::new(&formulas.ap_increment_formula, attributes),
        HitPoints::new(
            &formulas.hp_full_formula,
            &formulas.hp_regen_increment_formula,
            attributes,
        ),
        damage,
        protection,
        evasion,
        resistance,
        StatsComputed::<K, A>::default(),
    )
}
