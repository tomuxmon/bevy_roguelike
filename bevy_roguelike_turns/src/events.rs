use bevy::prelude::*;

#[derive(Debug, Copy, Clone, Eq, PartialEq, Hash, Message)]
pub struct SpendAPEvent {
    pub id: Entity,
    pub amount: i16,
}

impl SpendAPEvent {
    pub fn new(id: Entity, amount: i16) -> Self {
        Self { id, amount }
    }
}

#[derive(Debug, Copy, Clone, Eq, PartialEq, Hash, Message)]
pub struct ActionCompletedEvent {
    pub id: Entity,
}

#[derive(Debug, Copy, Clone, Eq, PartialEq, Hash, Message)]
pub struct IdleEvent {
    pub id: Entity,
}
