use super::*;
use crate::resources::{ActorTemplate, CombatSettings};
use bevy::{platform::collections::HashMap, prelude::*};
use bevy_inventory::{Equipment, Inventory, ItemType};
use bevy_inventory_ui::EquipmentDisplay;
use bevy_roguelike_combat::*;
use serde::{Deserialize, Serialize};
use std::fmt::Display;
use strum_macros::EnumIter;

#[derive(
    Debug,
    Default,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Hash,
    Component,
    Reflect,
    Serialize,
    Deserialize,
    EnumIter,
)]
#[reflect(Component)]
// #[reflect_value(PartialEq, Serialize, Deserialize)]
pub enum RogueAttributeType {
    #[default]
    Strength,
    Dexterity,
    Inteligence,
    Toughness,
    Perception,
    Willpower,
}
impl Display for RogueAttributeType {
    fn fmt<'a>(&self, f: &mut std::fmt::Formatter<'a>) -> std::fmt::Result {
        write!(
            f,
            "{}",
            match self {
                RogueAttributeType::Strength => "str",
                RogueAttributeType::Dexterity => "dex",
                RogueAttributeType::Inteligence => "int",
                RogueAttributeType::Toughness => "tou",
                RogueAttributeType::Perception => "per",
                RogueAttributeType::Willpower => "wil",
            }
        )
    }
}
impl AttributeType for RogueAttributeType {}

fn from_display<I: ItemType>(display: &EquipmentDisplay<I>) -> Equipment<I> {
    let mut items = HashMap::default();
    for (t, _) in display.items.iter() {
        items.insert(*t, None);
    }
    Equipment { items }
}

#[derive(Bundle)]
pub struct Actor {
    name: Name,
    team: Team,
    state: TurnState,
    combat: Combat<RogueDamageKind, RogueAttributeType>,
    fov: FieldOfView,
    position: Vector2D,
    render_info: RenderInfo,
    equipment_display: EquipmentDisplay<RogueItemType>,
    equipment: Equipment<RogueItemType>,
    inventory: Inventory,
}
impl Actor {
    /// Creates a new [`Actor`] using specified [`ActorTemplate`].
    pub fn new(
        asset_server: &AssetServer,
        template: &ActorTemplate,
        combat_settings: &CombatSettings,
        team: u32,
        position: IVec2,
    ) -> Self {
        Self {
            name: Name::new(template.render.name.clone()),
            team: Team::new(team),
            state: TurnState::default(),
            combat: Combat::new(
                &template.attributes,
                combat_settings.ap_increment_formula.clone(),
                combat_settings.hp_full_formula.clone(),
                combat_settings.hp_regen_increment_formula.clone(),
                template.damage.clone(),
                template.protection.clone(),
                template.evasion.clone(),
                template.resistance.clone(),
            ),
            fov: FieldOfView::new(
                combat_settings.fov_radius_formula.clone(),
                &template.attributes,
            ),
            inventory: Inventory::with_capacity(template.inventory_capacity),
            equipment_display: template.equipment_display.clone(),
            equipment: from_display(&template.equipment_display),
            position: Vector2D::from(position),
            render_info: RenderInfo {
                texture: asset_server.load(template.render.texture_path.clone()),
                cosmetic_textures: template
                    .render
                    .texture_path_cosmetics
                    .iter()
                    .map(|p| asset_server.load(p.clone()))
                    .collect(),
                z: 2.,
            },
        }
    }
}

#[derive(Debug, Default, Copy, Clone, Ord, PartialOrd, Eq, PartialEq, Hash, Component, Reflect)]
#[reflect(Component)]
pub enum TurnState {
    #[default]
    Collect,
    Act,
    End,
}

#[derive(Default, Debug, Copy, Clone, Ord, PartialOrd, Eq, PartialEq, Hash, Component, Reflect)]
#[reflect(Component)]
pub struct MovingPlayer;

#[derive(Debug, Default, Copy, Clone, Ord, PartialOrd, Eq, PartialEq, Hash, Component, Reflect)]
#[reflect(Component)]
pub struct MovingRandom;

#[derive(Debug, Default, Copy, Clone, Ord, PartialOrd, Eq, PartialEq, Hash, Component, Reflect)]
#[reflect(Component)]
pub struct MovingFovRandom;

#[derive(Default, Debug, Copy, Clone, Ord, PartialOrd, Eq, PartialEq, Hash, Component, Reflect)]
#[reflect(Component)]
pub struct Team {
    id: u32,
}

impl Team {
    pub fn new(id: u32) -> Self {
        Self { id }
    }
    pub fn id(&self) -> u32 {
        self.id
    }
}

/// Marker on an actor indicating its overhead health bar child has been spawned.
#[derive(Default, Debug, Clone, Eq, PartialEq, Component, Reflect)]
#[reflect(Component)]
pub struct HasHealthBar;

/// Marker on the child sprite entity rendering an actor's health bar.
#[derive(Default, Debug, Clone, Eq, PartialEq, Component, Reflect)]
#[reflect(Component)]
pub struct HealthBar;
