use crate::components::DamageKind;
use bevy::prelude::*;

#[derive(Debug, Copy, Clone, Message)]
pub struct AttackEvent {
    pub attacker: Entity,
    pub defender: Entity,
}

#[derive(Debug, Copy, Clone, Eq, PartialEq, Hash)]
pub enum AttackOutcome {
    /// Attack connected and dealt positive damage after protection and resistance.
    Hit { damage: u16 },
    /// Defender evaded the attack.
    Evaded,
    /// Defender blocked the attack.
    Blocked,
    /// Attack connected but was completely negated by protection or resistance.
    Negated,
}

/// Emitted after every resolved attack with the damage kind and outcome,
/// enabling downstream animations, audio, and combat logs.
#[derive(Debug, Clone, Eq, PartialEq, Hash, Message)]
pub struct AttackOutcomeEvent<K: DamageKind> {
    pub attacker: Entity,
    pub defender: Entity,
    pub damage_kind: K,
    pub outcome: AttackOutcome,
}

#[derive(Debug, Copy, Clone, Message)]
pub struct SpendAPEvent {
    pub id: Entity,
    pub amount: i16,
}

#[derive(Debug, Copy, Clone, Message)]
pub struct ActionCompletedEvent {
    pub id: Entity,
}

impl SpendAPEvent {
    pub fn new(id: Entity, amount: i16) -> Self {
        Self { id, amount }
    }
}

#[derive(Debug, Copy, Clone, Message)]
pub struct IdleEvent {
    pub id: Entity,
}

#[derive(Debug, Copy, Clone, Eq, PartialEq, Hash, Message)]
pub struct DamageHitPointsEvent {
    pub defender: Entity,
    pub amount: u16,
}

#[derive(Debug, Copy, Clone, Message)]
pub struct DeathEvent {
    pub actor: Entity,
}

/// Emitted when an already-dead entity receives additional hit-point damage.
#[derive(Debug, Copy, Clone, Eq, PartialEq, Hash, Message)]
pub struct OverkillEvent {
    pub defender: Entity,
    pub amount: u16,
}
