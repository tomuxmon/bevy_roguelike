use crate::components::{RogueAttributeType, RogueDamageKind};
use bevy::prelude::*;
use bevy_roguelike_combat::*;
use serde::{Deserialize, Serialize};

// TODO: each item should define possible artifact bonuses
#[derive(Asset, TypePath, Serialize, Deserialize)]
pub enum ItemTemplate {
    Weapon(Weapon),
    Shield(Shield),
    Helm(Wearable),
    Armor(Wearable),
    Boots(Wearable),
    Amulet(Wearable),
    Ring(Wearable),
}
#[derive(Serialize, Deserialize)]
pub struct ItemRenderInfo {
    pub name: String,
    pub texture_path: String,
    pub texture_equiped_path: Option<String>,
}
#[derive(Serialize, Deserialize)]
pub struct ItemDefense {
    pub protection: Option<Protection<RogueDamageKind, RogueAttributeType>>,
    pub resistance: Option<Resistance<RogueDamageKind>>,
}
#[derive(Serialize, Deserialize)]
pub struct ItemEnchantment {
    pub attributes: Option<Attributes<RogueAttributeType>>,
    // TODO: add various enchantment options.
    // evasion boost
    // speed bost
    // ...
}
#[derive(Serialize, Deserialize)]
pub struct Weapon {
    pub render: ItemRenderInfo,
    pub damage: Damage<RogueDamageKind, RogueAttributeType>,
}
#[derive(Serialize, Deserialize)]
pub struct Shield {
    pub render: ItemRenderInfo,
    pub protection: Protection<RogueDamageKind, RogueAttributeType>,
    pub block: Block<RogueDamageKind, RogueAttributeType>,
}
#[derive(Serialize, Deserialize)]
pub struct Wearable {
    pub render: ItemRenderInfo,
    pub defense: ItemDefense,
    pub enchantment: ItemEnchantment,
}
