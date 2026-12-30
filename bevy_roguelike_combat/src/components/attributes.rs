use bevy::{
    platform::collections::HashMap,
    prelude::*,
    reflect::{FromReflect, GetTypeRegistration, TypePath, Typed},
};
use serde::{Deserialize, Serialize};
use std::{fmt::Debug, fmt::Display, hash::Hash, iter::Sum, ops::Add};
use strum::IntoEnumIterator;

pub trait AttributeType:
    Component
    + Clone
    + Eq
    + Hash
    + Display
    + Default
    + Reflect
    + FromReflect
    + Typed
    + TypePath
    + GetTypeRegistration
    + IntoEnumIterator
{
}

#[derive(Debug, Clone, Eq, PartialEq, Component, Reflect, Serialize, Deserialize)]
#[reflect(Component)]
pub struct Attributes<A: AttributeType> {
    pub list: HashMap<A, u8>,
}
impl<A: AttributeType> Attributes<A> {
    pub fn get(&self, attribute_type: &A) -> u8 {
        *self.list.get(attribute_type).unwrap_or(&0)
    }
    pub fn with_all(value: u8) -> Self {
        Self {
            list: HashMap::from_iter(A::iter().map(|a| (a, value))),
        }
    }
}
impl<A: AttributeType> Default for Attributes<A> {
    fn default() -> Self {
        Self::with_all(0)
    }
}

impl<A: AttributeType> Add for Attributes<A> {
    type Output = Attributes<A>;

    fn add(mut self, rhs: Self) -> Self::Output {
        for (attr, val) in rhs.list {
            self.list
                .entry(attr)
                .and_modify(|v| *v = v.saturating_add(val))
                .or_insert(val);
        }
        self
    }
}
impl<A: AttributeType> Sum for Attributes<A> {
    fn sum<I: Iterator<Item = Self>>(iter: I) -> Self {
        iter.fold(Attributes::default(), |acc, a| acc + a)
    }
}
impl<A: AttributeType> Display for Attributes<A> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut first = true;
        for attr in A::iter() {
            if let Some(&amount) = self.list.get(&attr) {
                if !first {
                    f.write_str(", ")?;
                }
                first = false;
                write!(f, "{} +{}", attr, amount)?;
            }
        }
        Ok(())
    }
}
