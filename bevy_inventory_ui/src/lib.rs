use bevy::{
    platform::collections::{hash_map::Iter, HashMap},
    prelude::*,
};
use bevy_inventory::ItemType;
use serde::{Deserialize, Serialize};

pub use assets::InventoryUiAssets;
pub use draggable_ui::{on_ui_drag, on_ui_press, DraggableUi};
pub use plugin::{InventoryUiPlugin, InventoryUiSet};

mod assets;
mod draggable_ui;
mod plugin;
mod systems;

/// Inventory display options. Must be used as a resource
#[derive(Resource, Debug, Clone, Reflect, Serialize, Deserialize)]
#[reflect(Resource)]
pub struct InventoryDisplayOptions {
    /// size of item
    pub tile_size: f32,
}

/// Shared visual styling for UI panels (border and corner radius) used across all game UI.
#[derive(Resource, Debug, Clone, PartialEq, Reflect, Serialize, Deserialize)]
#[reflect(Resource)]
pub struct UiPanelStyle {
    pub border_width: f32,
    pub border_color: Color,
    pub border_radius: f32,
}

impl Default for UiPanelStyle {
    fn default() -> Self {
        Self {
            border_width: 1.0,
            border_color: Color::srgba(0.55, 0.75, 0.6, 0.32),
            border_radius: 3.0,
        }
    }
}

impl UiPanelStyle {
    pub fn border_rect(&self) -> UiRect {
        UiRect::all(Val::Px(self.border_width))
    }

    pub fn border_color(&self) -> BorderColor {
        BorderColor::all(self.border_color)
    }

    pub fn border_radius(&self) -> BorderRadius {
        BorderRadius::all(Val::Px(self.border_radius))
    }
}

/// Marker placed on UI panels styled by [`UiPanelStyle`] so runtime style updates propagate to them.
#[derive(Default, Debug, Clone, Copy, Component, Reflect)]
#[reflect(Component)]
pub struct UiStyledPanel;

/// equipment display locations in 128 height x 256 width canvas
#[derive(Debug, Clone, Component, Reflect, Serialize, Deserialize)]
#[reflect(Component)]
pub struct EquipmentDisplay<I: ItemType> {
    pub items: HashMap<(I, u8), Vec2>,
}
impl<I: ItemType> EquipmentDisplay<I> {
    pub fn new(list: Vec<(I, u8, Vec2)>) -> Self {
        let mut items = HashMap::default();
        for (t, i, r) in list {
            items.insert((t, i), r);
        }
        Self { items }
    }
    pub fn iter<'a>(&'a self) -> Iter<'a, (I, u8), Vec2> {
        self.items.iter()
    }
}
impl<I: ItemType> Default for EquipmentDisplay<I> {
    fn default() -> Self {
        EquipmentDisplay::new(vec![(I::default(), 0, Vec2::new(72., 58.))])
    }
}

/// Relationship on a spawned inventory UI root pointing to the actor that owns it.
#[derive(Debug, Clone, Copy, Component, Reflect)]
#[reflect(Component)]
#[relationship(relationship_target = ActiveInventoryDisplay)]
pub struct InventoryDisplayOwner {
    pub actor: Entity,
}

/// Automatically maintained link on an actor pointing to its currently open inventory display.
/// `linked_spawn` ensures despawning the actor automatically despawns its inventory window.
#[derive(Debug, Component, Reflect)]
#[reflect(Component)]
#[relationship_target(relationship = InventoryDisplayOwner, linked_spawn)]
pub struct ActiveInventoryDisplay(Entity);

impl ActiveInventoryDisplay {
    pub fn display(&self) -> Entity {
        self.0
    }
}

/// Remembers the on-screen pixel offset (`top`, `right`) of an actor's inventory window.
#[derive(Debug, Clone, Copy, PartialEq, Component, Reflect, Serialize, Deserialize)]
#[reflect(Component)]
pub struct InventoryDisplayPosition {
    pub top: f32,
    pub right: f32,
}

impl Default for InventoryDisplayPosition {
    fn default() -> Self {
        Self {
            top: 10.0,
            right: 10.0,
        }
    }
}

/// Specifies the node containing children of InventoryDisplaySlot
#[derive(Debug, Clone, Component, Reflect)]
#[reflect(Component)]
pub struct InventoryDisplayNode {
    /// Entity id of the actor having this inventory
    pub id: Entity,
}
/// Specifies the node containing children of EquipmentDisplaySlot
#[derive(Debug, Clone, Component, Reflect)]
#[reflect(Component)]
pub struct EquipmentDisplayNode {
    /// Entity id of the actor having this Equipment
    pub actor: Entity,
}

#[derive(Default, Debug, Clone, PartialEq, Eq, Component, Reflect)]
#[reflect(Component)]
pub struct InventoryDisplaySlot {
    pub index: usize,
    pub item: Option<Entity>,
}

/// Tracks what is currently rendered inside an [`EquipmentDisplaySlot`].
#[derive(Default, Debug, Clone, Copy, PartialEq, Eq, Reflect)]
pub enum EquipmentSlotContent {
    #[default]
    Uninitialized,
    Dummy,
    Item(Entity),
}

#[derive(Default, Debug, Clone, Component, Reflect)]
#[reflect(Component)]
pub struct EquipmentDisplaySlot<I: ItemType> {
    pub index: (I, u8),
    pub rendered: EquipmentSlotContent,
}

/// specifies how to render stuff if it is placed in the inventory display or equipment display
#[derive(Default, Debug, Clone, Component, Reflect)]
#[reflect(Component)]
pub struct UiRenderInfo {
    pub image: Handle<Image>,
}

#[derive(Debug, Copy, Clone, Message)]
pub struct InventoryDisplayToggleEvent {
    /// Entity ID of the actor wanting to toggle inventory display
    pub actor: Entity,
}

#[derive(Debug, Clone, Component)]
pub(crate) struct UiHoverTip {
    pub(crate) hovered: bool,
    /// could be any entity having UiTextInfo
    tip_owner: Entity,
}
impl UiHoverTip {
    pub fn new(tip_owner: Entity) -> Self {
        Self {
            hovered: false,
            tip_owner,
        }
    }
}

/// Relationship placed on a spawned world tooltip UI root pointing back to its world target.
#[derive(Debug, Clone, Copy, Component, Reflect)]
#[reflect(Component)]
#[relationship(relationship_target = ActiveWorldHoverTip)]
pub(crate) struct WorldHoverTipOf(pub Entity);

/// Relationship target automatically maintained on a hovered world entity.
/// `linked_spawn` ensures despawning the world entity automatically despawns its tooltip.
#[derive(Debug, Component, Reflect)]
#[reflect(Component)]
#[relationship_target(relationship = WorldHoverTipOf, linked_spawn)]
pub(crate) struct ActiveWorldHoverTip(Entity);

impl ActiveWorldHoverTip {
    pub(crate) fn tip(&self) -> Entity {
        self.0
    }
}

#[derive(Debug, Clone, Component, Reflect)]
#[reflect(Component)]
pub struct UiTextInfo {
    pub name: String,
    pub titles_descriptions: Vec<(String, String)>,
}

/// UI click-target marker for equipping an item from an inventory slot.
#[derive(Debug, Clone, Component, Reflect)]
#[reflect(Component)]
pub struct Equipable {
    actor: Entity,
    item: Entity,
}

/// UI click-target marker for unequipping an item from an equipment slot.
#[derive(Debug, Clone, Component, Reflect)]
#[reflect(Component)]
pub struct Unequipable {
    actor: Entity,
    item: Entity,
}

pub trait ItemTypeUiImage<I: ItemType>: Resource {
    fn get_image(&self, item_type: I) -> Handle<Image>;
}
