use super::RogueAttributeType;
use bevy::{platform::collections::HashSet, prelude::*};
use bevy_roguelike_combat::{Attributes, LinearFormula};

#[derive(Default, Component, Reflect)]
#[reflect(Component)]
pub struct FieldOfViewDirty;

#[derive(Default, Debug, Clone, Eq, PartialEq, Component, Reflect)]
#[reflect(Component)]
pub struct FieldOfView {
    pub radius: i32,
    pub tiles_visible: HashSet<IVec2>,
    pub tiles_revealed: HashSet<IVec2>,
    pub is_dirty: bool,
    pub radius_formula: LinearFormula<RogueAttributeType>,
}

impl FieldOfView {
    pub const MIN_RADIUS: i32 = 2;

    pub fn new(
        radius_formula: LinearFormula<RogueAttributeType>,
        atr: &Attributes<RogueAttributeType>,
    ) -> Self {
        let radius = Self::MIN_RADIUS + radius_formula.compute(atr).max(0.0) as i32;
        Self {
            radius,
            tiles_visible: HashSet::default(),
            tiles_revealed: HashSet::default(),
            is_dirty: true,
            radius_formula,
        }
    }

    pub fn update(&mut self, atr: &Attributes<RogueAttributeType>) {
        self.radius = Self::MIN_RADIUS + self.radius_formula.compute(atr).max(0.0) as i32;
        self.is_dirty = true;
    }
}
