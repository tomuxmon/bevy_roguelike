use super::{AttributeType, Attributes, LinearFormula};
use bevy::prelude::*;
use bevy_roguelike_turns::AP_INCREMENT_MIN;

#[derive(Default, Component, Reflect)]
#[reflect(Component)]
pub struct ActionPointsDirty;

/// Formula used to derive an entity's [`bevy_roguelike_turns::ActionPoints`] increment from its [`Attributes`].
#[derive(Default, Debug, Clone, Eq, PartialEq, Hash, Component, Reflect)]
#[reflect(Component)]
pub struct ActionPointsFormula<A: AttributeType> {
    pub increment_formula: LinearFormula<A>,
}

impl<A: AttributeType> ActionPointsFormula<A> {
    pub fn new(increment_formula: LinearFormula<A>) -> Self {
        Self { increment_formula }
    }

    pub fn compute_increment(&self, atr: &Attributes<A>) -> i16 {
        AP_INCREMENT_MIN + self.increment_formula.compute(atr) as i16
    }
}
