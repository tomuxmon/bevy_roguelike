use crate::{components::*, events::*, systems::*};
use bevy::prelude::*;
use std::marker::PhantomData;

#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub enum CombatSet {
    Prep,
    Action,
    PostAction,
}

pub struct RoguelikeCombatPlugin<S, K: DamageKind, A: AttributeType> {
    pub state_running: S,
    pub phantom_1: PhantomData<K>,
    pub phantom_2: PhantomData<A>,
}

impl<S: States, K: DamageKind, A: AttributeType> Plugin for RoguelikeCombatPlugin<S, K, A> {
    fn build(&self, app: &mut App) {
        let running = self.state_running.clone();
        app.configure_sets(
            Update,
            (CombatSet::Prep, CombatSet::Action, CombatSet::PostAction)
                .chain()
                .run_if(in_state(running)),
        )
        .add_systems(
            Update,
            (
                attributes_update_action_points::<K, A>,
                attributes_update_hit_points::<K, A>,
            )
                .in_set(CombatSet::Prep),
        )
        .add_systems(
            Update,
            (attack::<K, A>, spend_ap::<A>).in_set(CombatSet::Action),
        )
        .add_systems(
            Update,
            (
                damage_hit_points::<A>,
                idle_rest::<A>.after(damage_hit_points::<A>),
            )
                .in_set(CombatSet::PostAction),
        )
        .register_type::<Attributes<A>>()
        .register_type::<A>()
        .register_type::<ActionPoints<A>>()
        .register_type::<ActionPointsDirty>()
        .register_type::<HitPoints<A>>()
        .register_type::<HitPointsDirty>()
        .register_type::<Multiplier<A>>()
        .register_type::<LinearFormula<A>>()
        .register_type::<Rate<A>>()
        .register_type::<ActionCost<A>>()
        .register_type::<Damage<K, A>>()
        .register_type::<Protect<K, A>>()
        .register_type::<Resist<K>>()
        .register_type::<Protection<K, A>>()
        .register_type::<Resistance<K>>()
        .register_type::<Evasion<A>>()
        .register_type::<Block<K, A>>()
        .register_type::<StatsComputed<K, A>>()
        .register_type::<StatsComputedDirty>()
        .register_type::<K>()
        .add_message::<SpendAPEvent>()
        .add_message::<ActionCompletedEvent>()
        .add_message::<AttackEvent>()
        .add_message::<IdleEvent>()
        .add_message::<DeathEvent>()
        .add_message::<DamageHitPointsEvent>();
    }
}
