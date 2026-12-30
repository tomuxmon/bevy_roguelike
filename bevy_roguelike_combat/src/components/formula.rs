use super::{AttributeType, Attributes};
use bevy::prelude::*;
use serde::{Deserialize, Serialize};
use std::{
    fmt::{Debug, Display},
    hash::Hash,
};

#[derive(Debug, Default, Clone, PartialEq, Eq, Hash, Reflect, Serialize, Deserialize)]
pub struct Multiplier<A: AttributeType> {
    /// multiplier taking into account amount of governing attribute.
    /// multiplier = 100; attribute = 10; will result in multiplier equal to 1.
    pub multiplier: u8,
    /// attribute that is taken into account when calculating the multiplier
    pub attribute: A,
}
impl<A: AttributeType> Multiplier<A> {
    pub fn compute(&self, attributes: &Attributes<A>) -> f32 {
        attributes.get(&self.attribute) as f32 * self.multiplier as f32 / 1000.
    }
}

#[derive(Debug, Default, Clone, PartialEq, Eq, Hash, Reflect, Serialize, Deserialize)]
pub struct LinearFormula<A: AttributeType> {
    /// multiplier for the multipliers. 100 means it will be multiplied by 1.
    pub scale: u16,
    /// multipliers per attribute that will be summed up when computing.
    pub multipliers: Vec<Multiplier<A>>,
}
impl<A: AttributeType> LinearFormula<A> {
    pub fn new(scale: u16, multipls: impl IntoIterator<Item = Multiplier<A>>) -> Self {
        Self {
            scale,
            multipliers: Vec::from_iter(multipls),
        }
    }
    /// formula where compute result is 1.
    pub fn one() -> Self {
        Self {
            scale: 100,
            multipliers: Vec::new(),
        }
    }
    pub fn compute(&self, attributes: &Attributes<A>) -> f32 {
        (self.scale as f32 / 100.)
            * if self.multipliers.is_empty() {
                1.
            } else {
                self.multipliers
                    .iter()
                    .map(|m| m.compute(attributes))
                    .sum::<f32>()
            }
    }
}

impl<A: AttributeType> Display for LinearFormula<A> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for (i, m) in self.multipliers.iter().enumerate() {
            if i > 0 {
                f.write_str(" + ")?;
            }
            write!(f, "{}% {}", m.multiplier, m.attribute)?;
        }
        Ok(())
    }
}

/// Global combat formulas used to derive [`super::ActionPoints`] and [`super::HitPoints`]
/// from an entity's [`Attributes`] without cloning formulas onto every entity.
#[derive(Resource, Debug, Clone, PartialEq, Eq, Reflect)]
#[reflect(Resource)]
pub struct CombatFormulas<A: AttributeType> {
    pub ap_increment_formula: LinearFormula<A>,
    pub hp_full_formula: LinearFormula<A>,
    pub hp_regen_increment_formula: LinearFormula<A>,
}

impl<A: AttributeType> Default for CombatFormulas<A> {
    fn default() -> Self {
        Self {
            ap_increment_formula: LinearFormula::one(),
            hp_full_formula: LinearFormula::one(),
            hp_regen_increment_formula: LinearFormula::one(),
        }
    }
}
