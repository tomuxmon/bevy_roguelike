use super::*;
use crate::resources::{ActorTemplate, CombatSettings};
use bevy::{platform::collections::HashMap, prelude::*};
use bevy_inventory::{Equipment, Inventory, ItemType};
use bevy_inventory_ui::EquipmentDisplay;
use bevy_roguelike_combat::*;
use bevy_roguelike_turns::TurnState;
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

#[derive(Default, Debug, Clone, Copy, PartialEq, Eq, Component, Reflect)]
#[reflect(Component)]
#[require(
    Team,
    TurnState,
    FieldOfView,
    Inventory,
    Equipment<RogueItemType>,
    EquipmentDisplay<RogueItemType>,
    Vector2D,
)]
pub struct Actor;

impl Actor {
    /// Creates the component bundle for spawning an actor from an [`ActorTemplate`].
    pub fn from_template(
        asset_server: &AssetServer,
        template: &ActorTemplate,
        combat_settings: &CombatSettings,
        team: u32,
        position: IVec2,
    ) -> impl Bundle {
        (
            Actor,
            Name::new(template.render.name.clone()),
            Team::new(team),
            TurnState::default(),
            combat_components(
                &template.attributes,
                combat_settings.ap_increment_formula.clone(),
                combat_settings.hp_full_formula.clone(),
                combat_settings.hp_regen_increment_formula.clone(),
                template.damage.clone(),
                template.protection.clone(),
                template.evasion.clone(),
                template.resistance.clone(),
            ),
            FieldOfView::new(
                &combat_settings.fov_radius_formula,
                &template.attributes,
            ),
            Inventory::with_capacity(template.inventory_capacity),
            template.equipment_display.clone(),
            from_display(&template.equipment_display),
            Vector2D::from(position),
            RenderInfo {
                texture: asset_server.load(template.render.texture_path.clone()),
                cosmetic_textures: template
                    .render
                    .texture_path_cosmetics
                    .iter()
                    .map(|p| asset_server.load(p.clone()))
                    .collect(),
                z: 2.,
            },
        )
    }
}

#[derive(Default, Debug, Copy, Clone, Ord, PartialOrd, Eq, PartialEq, Hash, Component, Reflect)]
#[reflect(Component)]
pub struct MovingPlayer;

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

/// Relationship on a health bar sprite entity pointing to the actor it tracks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Component, Reflect)]
#[reflect(Component)]
#[relationship(relationship_target = HasHealthBar)]
pub struct HealthBarOf(pub Entity);

/// Automatically maintained link on an actor pointing to its overhead health bar sprite.
/// `linked_spawn` ensures despawning the actor automatically despawns its health bar.
#[derive(Debug, Component, Reflect)]
#[reflect(Component)]
#[relationship_target(relationship = HealthBarOf, linked_spawn)]
pub struct HasHealthBar(Entity);

impl HasHealthBar {
    pub fn entity(&self) -> Entity {
        self.0
    }
}

/// Marker on the child sprite entity rendering an actor's health bar.
#[derive(Default, Debug, Clone, Eq, PartialEq, Component, Reflect)]
#[reflect(Component)]
pub struct HealthBar;
