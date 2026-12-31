use bevy::prelude::*;
use bevy_inventory::ItemType;
pub use from_template::spawn_item;
pub use quality::MutableQuality;
pub use quality::Quality;
use serde::Deserialize;
use serde::Serialize;

mod from_template;
mod quality;

#[derive(
    Debug, Default, Copy, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, Component, Reflect,
)]
#[reflect(Component)]
pub enum RogueItemType {
    #[default]
    MainHand,
    OffHand,
    Head,
    Neck,
    Body,
    Feet,
    Finger,
}
impl ItemType for RogueItemType {}

/// Relationship on an equipped item pointing to the actor equipping it.
#[derive(Debug, PartialEq, Eq, Clone, Copy, Component, Reflect)]
#[reflect(Component)]
#[relationship(relationship_target = EquippedItems)]
pub struct EquippedBy(pub Entity);

/// Automatically maintained collection of items currently equipped by an actor.
#[derive(Debug, Default, Component, Reflect)]
#[reflect(Component)]
#[relationship_target(relationship = EquippedBy)]
pub struct EquippedItems(Vec<Entity>);

impl EquippedItems {
    pub fn iter(&self) -> std::slice::Iter<'_, Entity> {
        self.0.iter()
    }

    pub fn contains(&self, item: Entity) -> bool {
        self.0.contains(&item)
    }
}

/// Relationship on a spawned equipped-item sprite pointing back to its item entity.
#[derive(Debug, PartialEq, Eq, Clone, Copy, Component, Reflect)]
#[reflect(Component)]
#[relationship(relationship_target = EquippedVisual)]
pub struct EquippedVisualOf(pub Entity);

/// Automatically maintained link on an equipped item pointing to its rendered sprite entity.
/// `linked_spawn` ensures despawning the item automatically despawns its visual sprite.
#[derive(Debug, Component, Reflect)]
#[reflect(Component)]
#[relationship_target(relationship = EquippedVisualOf, linked_spawn)]
pub struct EquippedVisual(Entity);

impl EquippedVisual {
    pub fn entity(&self) -> Entity {
        self.0
    }
}
