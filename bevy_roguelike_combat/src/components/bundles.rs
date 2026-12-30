use super::*;
use bevy::prelude::*;
use bevy_roguelike_turns::ActionPoints;

#[derive(Bundle)]
pub struct Combat<K: DamageKind, A: AttributeType> {
    attributes: Attributes<A>,
    ap: ActionPoints,
    ap_formula: ActionPointsFormula<A>,
    hp: HitPoints<A>,
    damage: DamageList<K, A>,
    protection: Protection<K, A>,
    evasion: Evasion<A>,
    resistance: Resistance<K>,
    stats: StatsComputed<K, A>,
    stats_dirty: StatsComputedDirty,
}

#[allow(clippy::too_many_arguments)]
impl<K: DamageKind, A: AttributeType> Combat<K, A> {
    pub fn new(
        attributes: &Attributes<A>,
        ap_increment_formula: LinearFormula<A>,
        hp_full_formula: LinearFormula<A>,
        hp_regen_increment_formula: LinearFormula<A>,
        damage: DamageList<K, A>,
        protection: Protection<K, A>,
        evasion: Evasion<A>,
        resistance: Resistance<K>,
    ) -> Self {
        let ap_formula = ActionPointsFormula::new(ap_increment_formula);
        let ap = ActionPoints::new(ap_formula.compute_increment(attributes));
        Self {
            attributes: attributes.clone(),
            ap,
            ap_formula,
            hp: HitPoints::new(hp_full_formula, hp_regen_increment_formula, attributes),
            damage,
            protection,
            evasion,
            resistance,
            stats: StatsComputed::default(),
            stats_dirty: StatsComputedDirty {},
        }
    }
}
