use crate::components::*;
use bevy::prelude::*;
use bevy_inventory_ui::EquipmentDisplay;
use bevy_roguelike_combat::*;
use serde::{Deserialize, Serialize};

#[derive(Asset, TypePath, Serialize, Deserialize)]
pub struct ActorTemplate {
    pub render: ActorRenderInfo,
    pub attributes: Attributes<RogueAttributeType>,
    pub protection: Protection<RogueDamageKind, RogueAttributeType>,
    pub resistance: Resistance<RogueDamageKind>,
    pub evasion: Evasion<RogueAttributeType>,
    pub damage: DamageList<RogueDamageKind, RogueAttributeType>,
    pub equipment_display: EquipmentDisplay<RogueItemType>,
    pub inventory_capacity: usize,
    // TODO: initial equipment
    // TODO: initial inventory
}

#[derive(Serialize, Deserialize)]
pub struct ActorRenderInfo {
    pub name: String,
    pub texture_path: String,
    pub texture_path_cosmetics: Vec<String>,
}
