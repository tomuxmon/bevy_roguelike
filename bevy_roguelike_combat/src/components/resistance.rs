use super::DamageKind;
use bevy::prelude::*;
use serde::{Deserialize, Serialize};
use std::{fmt::Debug, fmt::Display, hash::Hash};

#[derive(
    Debug, Default, Clone, PartialEq, Eq, Hash, Component, Reflect, Serialize, Deserialize,
)]
#[reflect(Component)]
pub struct Resist<K: DamageKind> {
    pub kind: K,
    /// Resistance amount in percents. 100 means fully resists specified [`DamageKind`].
    pub percent: u8,
}
impl<K: DamageKind> Display for Resist<K> {
    fn fmt<'a>(&self, f: &mut std::fmt::Formatter<'a>) -> std::fmt::Result {
        write!(f, "{} +{}", self.kind, self.percent)
    }
}

#[derive(Debug, Default, Clone, PartialEq, Eq, Component, Reflect, Serialize, Deserialize)]
#[reflect(Component)]
pub struct Resistance<K: DamageKind> {
    /// defines resistance in percents per damage kind.
    pub amounts: Vec<Resist<K>>,
}
impl<K: DamageKind> Resistance<K> {
    pub fn new(resistances: impl IntoIterator<Item = Resist<K>>) -> Self {
        Self {
            amounts: Vec::from_iter(resistances),
        }
    }
    pub fn ingest(&mut self, other: &Resistance<K>) -> &mut Resistance<K> {
        for resist in &other.amounts {
            if let Some(existing) = self.amounts.iter_mut().find(|r| r.kind == resist.kind) {
                existing.percent = existing.percent.saturating_add(resist.percent).min(100);
            } else {
                self.amounts.push(Resist {
                    kind: resist.kind.clone(),
                    percent: resist.percent.min(100),
                });
            }
        }
        self
    }
}
impl<K: DamageKind> Display for Resistance<K> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for (i, r) in self.amounts.iter().enumerate() {
            if i > 0 {
                f.write_str(", ")?;
            }
            write!(f, "{}", r)?;
        }
        Ok(())
    }
}
