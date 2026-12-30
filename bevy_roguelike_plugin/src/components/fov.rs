use super::RogueAttributeType;
use bevy::{platform::collections::HashSet, prelude::*};
use bevy_roguelike_combat::{Attributes, LinearFormula};

/// Global FOV radius formula shared across all actors instead of cloning onto each entity.
#[derive(Resource, Debug, Clone, PartialEq, Eq, Reflect)]
#[reflect(Resource)]
pub struct FovSettings {
    pub radius_formula: LinearFormula<RogueAttributeType>,
}

impl Default for FovSettings {
    fn default() -> Self {
        Self {
            radius_formula: LinearFormula::one(),
        }
    }
}

#[derive(Default, Debug, Clone, Eq, PartialEq, Component, Reflect)]
#[reflect(Component)]
pub struct FieldOfView {
    pub radius: i32,
    pub tiles_visible: HashSet<IVec2>,
    pub tiles_revealed: HashSet<IVec2>,
}

impl FieldOfView {
    pub const MIN_RADIUS: i32 = 2;

    pub fn compute_radius(
        radius_formula: &LinearFormula<RogueAttributeType>,
        atr: &Attributes<RogueAttributeType>,
    ) -> i32 {
        Self::MIN_RADIUS + radius_formula.compute(atr).max(0.0) as i32
    }

    pub fn new(
        radius_formula: &LinearFormula<RogueAttributeType>,
        atr: &Attributes<RogueAttributeType>,
    ) -> Self {
        Self {
            radius: Self::compute_radius(radius_formula, atr),
            tiles_visible: HashSet::default(),
            tiles_revealed: HashSet::default(),
        }
    }

    pub fn update(
        &mut self,
        radius_formula: &LinearFormula<RogueAttributeType>,
        atr: &Attributes<RogueAttributeType>,
    ) {
        self.radius = Self::compute_radius(radius_formula, atr);
    }
}
