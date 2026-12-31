use bevy::{
    platform::collections::HashMap,
    prelude::*,
    reflect::{FromReflect, GetTypeRegistration, TypePath, Typed},
};
use std::{
    fmt::Debug,
    hash::Hash,
    ops::{Index, IndexMut},
};

pub use events::*;

mod events;

pub trait ItemType:
    Component
    + Copy
    + Clone
    + Eq
    + Hash
    + Debug
    + Default
    + Reflect
    + FromReflect
    + Typed
    + TypePath
    + GetTypeRegistration
{
}

#[derive(Debug, Default, Clone, Component, Reflect)]
#[reflect(Component)]
pub struct Equipment<I: ItemType> {
    pub items: HashMap<(I, u8), Option<Entity>>,
}

impl<I: ItemType> Equipment<I> {
    pub fn list<T, V>(&self, t_items: &Query<&T, (With<I>, Without<V>)>) -> Vec<T>
    where
        T: Component + Clone,
        V: Component,
    {
        self.iter_some()
            .filter_map(|(_, e)| {
                if let Ok(t) = t_items.get(e) {
                    Some(t.clone())
                } else {
                    None
                }
            })
            .collect()
    }
    pub fn add(&mut self, item: Entity, item_type: &I) -> bool {
        if let Some((_, item_slot)) = self
            .items
            .iter_mut()
            .find(|((t, _), b)| t == item_type && b.is_none())
        {
            *item_slot = Some(item);
            true
        } else {
            false
        }
    }
    /// Adds `item` to an empty slot of `item_type`, or replaces an existing item in a matching slot.
    ///
    /// Returns `Ok(None)` if placed into an empty slot, `Ok(Some(replaced))` if an existing item
    /// was replaced, or `Err(item)` if no slot of `item_type` exists.
    pub fn add_or_replace(&mut self, item: Entity, item_type: &I) -> Result<Option<Entity>, Entity> {
        if self.add(item, item_type) {
            return Ok(None);
        }
        if let Some((_, item_slot)) = self.items.iter_mut().find(|((t, _), _)| t == item_type) {
            Ok(item_slot.replace(item))
        } else {
            Err(item)
        }
    }

    pub fn take(&mut self, item: Entity) -> bool {
        if let Some((_, e)) = self.items.iter_mut().find(|(_, b)| **b == Some(item)) {
            *e = None;
            true
        } else {
            false
        }
    }

    pub fn iter_some(&self) -> impl Iterator<Item = ((I, u8), Entity)> + '_ {
        self.items.iter().filter_map(|(a, i)| i.map(|e| (*a, e)))
    }
}

impl<I: ItemType> Index<(I, u8)> for Equipment<I> {
    type Output = Option<Entity>;

    fn index(&self, index: (I, u8)) -> &Self::Output {
        if let Some(item) = self.items.get(&index) {
            return item;
        }
        &None
    }
}

impl<I: ItemType> IndexMut<(I, u8)> for Equipment<I> {
    fn index_mut(&mut self, index: (I, u8)) -> &mut Self::Output {
        if let Some(ee) = self.items.get_mut(&index) {
            return ee;
        }
        panic!("No item with index {:?}", index);
    }
}

#[derive(Debug, Clone, Component, Reflect)]
#[reflect(Component)]
pub struct Inventory {
    items: Vec<Option<Entity>>,
}

impl Default for Inventory {
    fn default() -> Self {
        Self::with_capacity(Inventory::DEFAULT_CAPACITY)
    }
}

impl Inventory {
    pub const DEFAULT_CAPACITY: usize = 32;

    pub fn with_capacity(cap: usize) -> Self {
        Self {
            items: vec![None; cap],
        }
    }

    pub fn add(&mut self, item: Entity) -> bool {
        if let Some((_, e)) = self.items.iter_mut().enumerate().find(|(_, b)| b.is_none()) {
            *e = Some(item);
            true
        } else {
            false
        }
    }

    pub fn take(&mut self, item: Entity) -> bool {
        if let Some(e) = self.items.iter_mut().find(|b| **b == Some(item)) {
            *e = None;
            true
        } else {
            false
        }
    }
    pub fn iter_some(&self) -> impl Iterator<Item = Entity> + '_ {
        self.items.iter().filter_map(|i| *i)
    }

    pub fn is_full(&self) -> bool {
        self.items.iter().all(Option::is_some)
    }

    pub fn len(&self) -> usize {
        self.items.len()
    }

    pub fn is_empty(&self) -> bool {
        self.items.iter().all(Option::is_none)
    }
}

impl Index<usize> for Inventory {
    type Output = Option<Entity>;

    fn index(&self, index: usize) -> &Self::Output {
        &self.items[index]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Debug, Default, Copy, Clone, PartialEq, Eq, Hash, Component, Reflect)]
    #[reflect(Component)]
    enum Slot {
        #[default]
        MainHand,
        Head,
    }
    impl ItemType for Slot {}

    #[test]
    fn inventory_add_take_and_empty_checks() {
        let e1 = Entity::from_raw_u32(1).unwrap();
        let e2 = Entity::from_raw_u32(2).unwrap();
        let e3 = Entity::from_raw_u32(3).unwrap();

        let mut inv = Inventory::with_capacity(2);
        assert!(inv.is_empty());
        assert!(!inv.is_full());
        assert_eq!(inv.len(), 2);

        assert!(inv.add(e1));
        assert!(!inv.is_empty());
        assert!(!inv.is_full());

        assert!(inv.add(e2));
        assert!(inv.is_full());
        assert!(!inv.add(e3));

        assert!(inv.take(e1));
        assert!(!inv.take(e1));
        assert!(!inv.is_empty());
        assert!(!inv.is_full());
        assert_eq!(inv.iter_some().collect::<Vec<_>>(), vec![e2]);

        assert!(inv.take(e2));
        assert!(inv.is_empty());
    }

    #[test]
    fn equipment_add_or_replace_and_iter_some() {
        let e1 = Entity::from_raw_u32(10).unwrap();
        let e2 = Entity::from_raw_u32(20).unwrap();
        let e3 = Entity::from_raw_u32(30).unwrap();

        let mut eq = Equipment::<Slot>::default();
        eq.items.insert((Slot::MainHand, 0), None);

        assert_eq!(eq.add_or_replace(e1, &Slot::MainHand), Ok(None));
        assert_eq!(eq[(Slot::MainHand, 0)], Some(e1));

        assert_eq!(eq.add_or_replace(e2, &Slot::MainHand), Ok(Some(e1)));
        assert_eq!(eq[(Slot::MainHand, 0)], Some(e2));

        assert_eq!(eq.add_or_replace(e3, &Slot::Head), Err(e3));
        assert_eq!(
            eq.iter_some().collect::<Vec<_>>(),
            vec![((Slot::MainHand, 0), e2)]
        );

        assert!(eq.take(e2));
        assert!(!eq.take(e2));
        assert_eq!(eq.iter_some().count(), 0);
    }
}
