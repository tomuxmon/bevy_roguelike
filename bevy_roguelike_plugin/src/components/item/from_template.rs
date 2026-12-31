use super::MutableQuality;
use super::Quality;
use crate::components::*;
use crate::resources::Ring;
use crate::resources::*;
use bevy::ecs::system::EntityCommands;
use bevy::prelude::*;
use bevy_inventory_ui::{UiRenderInfo, UiTextInfo};
use bevy_roguelike_combat::*;
use rand::prelude::*;

pub fn spawn_item(
    ecmd: &mut EntityCommands,
    asset_server: &AssetServer,
    template: &ItemTemplate,
    quality: &Quality,
    rng: &mut StdRng,
) {
    match template {
        ItemTemplate::Weapon(Weapon { render, damage }) => {
            let damage = damage.mutate(quality, rng);
            let text_info = build_item_text_info(
                &render.name,
                quality,
                None,
                None,
                None,
                Some(&damage),
                None,
            );
            ecmd.insert((quality.clone(), RogueItemType::MainHand, damage, text_info));
            insert_render(ecmd, asset_server, render);
        }
        ItemTemplate::Shield(Shield {
            render,
            protection,
            block,
        }) => {
            let protection = protection.mutate(quality, rng);
            let block = block.mutate(quality, rng);
            let text_info = build_item_text_info(
                &render.name,
                quality,
                None,
                Some(&protection),
                None,
                None,
                Some(&block),
            );
            ecmd.insert((
                quality.clone(),
                RogueItemType::OffHand,
                protection,
                block,
                text_info,
            ));
            insert_render(ecmd, asset_server, render);
        }
        ItemTemplate::Helm(Helm {
            render,
            defense,
            enchantment,
        }) => {
            spawn_wearable(
                ecmd,
                asset_server,
                RogueItemType::Head,
                render,
                defense,
                enchantment,
                quality,
                rng,
            );
        }
        ItemTemplate::Armor(Armor {
            render,
            defense,
            enchantment,
        }) => {
            spawn_wearable(
                ecmd,
                asset_server,
                RogueItemType::Body,
                render,
                defense,
                enchantment,
                quality,
                rng,
            );
        }
        ItemTemplate::Boots(Boots {
            render,
            defense,
            enchantment,
        }) => {
            spawn_wearable(
                ecmd,
                asset_server,
                RogueItemType::Feet,
                render,
                defense,
                enchantment,
                quality,
                rng,
            );
        }
        ItemTemplate::Amulet(Amulet {
            render,
            defense,
            enchantment,
        }) => {
            spawn_wearable(
                ecmd,
                asset_server,
                RogueItemType::Neck,
                render,
                defense,
                enchantment,
                quality,
                rng,
            );
        }
        ItemTemplate::Ring(Ring {
            render,
            defense,
            enchantment,
        }) => {
            spawn_wearable(
                ecmd,
                asset_server,
                RogueItemType::Finger,
                render,
                defense,
                enchantment,
                quality,
                rng,
            );
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn spawn_wearable(
    ecmd: &mut EntityCommands,
    asset_server: &AssetServer,
    item_type: RogueItemType,
    render: &ItemRenderInfo,
    defense: &ItemDefense,
    enchantment: &ItemEnchantment,
    quality: &Quality,
    rng: &mut StdRng,
) {
    let protection = defense
        .protection
        .as_ref()
        .map(|p| p.mutate(quality, rng));
    let resistance = defense
        .resistance
        .as_ref()
        .map(|r| r.mutate(quality, rng));
    let attributes = enchantment
        .attributes
        .as_ref()
        .map(|a| a.mutate(quality, rng));

    let text_info = build_item_text_info(
        &render.name,
        quality,
        attributes.as_ref(),
        protection.as_ref(),
        resistance.as_ref(),
        None,
        None,
    );

    ecmd.insert((quality.clone(), item_type, text_info));
    insert_render(ecmd, asset_server, render);
    if let Some(prot) = protection {
        ecmd.insert(prot);
    }
    if let Some(res) = resistance {
        ecmd.insert(res);
    }
    if let Some(attrs) = attributes {
        ecmd.insert(attrs);
    }
}

fn build_item_text_info(
    base_name: &str,
    quality: &Quality,
    attributes: Option<&Attributes<RogueAttributeType>>,
    protection: Option<&Protection<RogueDamageKind, RogueAttributeType>>,
    resistance: Option<&Resistance<RogueDamageKind>>,
    damage: Option<&Damage<RogueDamageKind, RogueAttributeType>>,
    block: Option<&Block<RogueDamageKind, RogueAttributeType>>,
) -> UiTextInfo {
    let name = base_name.to_string()
        + match quality {
            Quality::Broken => " (broken)",
            Quality::Damaged => " (damaged)",
            Quality::Normal => "",
            Quality::Masterwork => " (masterwork)",
            Quality::Artifact => " (artifact)",
        };

    let mut titles_descriptions = vec![];
    if let Some(attributes) = attributes {
        titles_descriptions.push(("Attributes".to_string(), format!("{}", attributes)));
    }
    if let Some(protection) = protection {
        titles_descriptions.push(("Protection".to_string(), format!("{}", protection)));
    }
    if let Some(resistance) = resistance {
        titles_descriptions.push(("Resistance".to_string(), format!("{}", resistance)));
    }
    if let Some(damage) = damage {
        titles_descriptions.push((
            "Damage".to_string(),
            format!("{:?} ({})", damage.amount, damage.kind),
        ));
        titles_descriptions.push(("Hit rate".to_string(), damage.hit_chance.amount.to_string()));
        titles_descriptions.push(("Hit cost".to_string(), damage.hit_cost.cost.to_string()));
    }
    if let Some(block) = block {
        titles_descriptions.push((
            "Block type".to_string(),
            block
                .block_type
                .iter()
                .map(|p| format!("{}", p))
                .collect::<Vec<_>>()
                .join(", "),
        ));
        titles_descriptions.push(("Block rate".to_string(), block.chance.amount.to_string()));
    }

    UiTextInfo {
        name,
        titles_descriptions,
    }
}

fn insert_render(ecmd: &mut EntityCommands, asset_server: &AssetServer, render: &ItemRenderInfo) {
    let texture = asset_server.load(render.texture_path.clone());
    ecmd.insert((
        Name::new(render.name.clone()),
        UiRenderInfo {
            image: texture.clone(),
        },
        RenderInfo {
            texture,
            cosmetic_textures: vec![],
            z: 1.,
        },
    ));
    if let Some(path_equiped) = render.texture_equiped_path.as_ref() {
        ecmd.insert(RenderInfoEquiped {
            texture: asset_server.load(path_equiped.clone()),
            z: 4.,
        });
    }
}
