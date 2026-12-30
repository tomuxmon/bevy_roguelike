use super::{AttributeType, Attributes, LinearFormula};
use bevy::prelude::*;
use serde::{Deserialize, Serialize};
use std::fmt::Debug;

/// applies to action being performed
#[derive(Debug, Default, Clone, PartialEq, Eq, Component, Reflect, Serialize, Deserialize)]
#[reflect(Component)]
pub struct ActionCost<A: AttributeType> {
    /// cost in action points, [`bevy_roguelike_turns::AP_TURN_READY_DEFAULT`] being one single turn
    pub cost: i16,
    /// formula to compute the multiplier.
    pub multiplier_inverted: LinearFormula<A>,
}
impl<A: AttributeType> ActionCost<A> {
    pub fn compute(&self, attributes: &Attributes<A>) -> i16 {
        let multiplier = self.multiplier_inverted.compute(attributes);
        if multiplier <= 0.0 {
            return self.cost;
        }
        (self.cost as f32 / multiplier).clamp(i16::MIN as f32, i16::MAX as f32) as i16
    }
}
