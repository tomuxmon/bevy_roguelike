use crate::components::Team;
use bevy::prelude::*;

#[derive(Debug, Copy, Clone, Message)]
pub struct ActEvent {
    pub id: Entity,
    pub delta: IVec2,
}

#[derive(Debug, Copy, Clone, Message)]
pub struct MoveEvent {
    pub actor: Entity,
    pub team: Team,
    pub from: IVec2,
    pub to: IVec2,
}
