use crate::components::RogueAttributeType;
use bevy::prelude::*;
use bevy_roguelike_combat::LinearFormula;
use serde::{Deserialize, Serialize};

#[derive(Asset, TypePath, Serialize, Deserialize)]
pub struct CombatSettings {
    pub ap_increment_formula: LinearFormula<RogueAttributeType>,
    pub hp_full_formula: LinearFormula<RogueAttributeType>,
    pub hp_regen_increment_formula: LinearFormula<RogueAttributeType>,
    pub fov_radius_formula: LinearFormula<RogueAttributeType>,
}
