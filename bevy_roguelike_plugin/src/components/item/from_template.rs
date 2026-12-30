use super::MutableQuality;
use super::Quality;
use crate::components::*;
use crate::resources::Ring;
use crate::resources::*;
use bevy::ecs::system::EntityCommands;
use bevy::prelude::*;
use bevy_inventory_ui::UiRenderInfo;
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
            ecmd.insert((
                quality.clone(),
                RogueItemType::MainHand,
                damage.mutate(quality, rng),
            ));
            insert_render(ecmd, asset_server, render);
        }
        ItemTemplate::Shield(Shield {
            render,
            protection,
            block,
        }) => {
            ecmd.insert((
                quality.clone(),
                RogueItemType::OffHand,
                protection.mutate(quality, rng),
                block.mutate(quality, rng),
            ));
            insert_render(ecmd, asset_server, render);
        }
        ItemTemplate::Helm(Helm {
            render,
            defense,
            enchantment,
        }) => {
            ecmd.insert((quality.clone(), RogueItemType::Head));
            insert_render(ecmd, asset_server, render);
            insert_defense(ecmd, defense, quality, rng);
            insert_enchantment(ecmd, enchantment, quality, rng);
        }
        ItemTemplate::Armor(Armor {
            render,
            defense,
            enchantment,
        }) => {
            ecmd.insert((quality.clone(), RogueItemType::Body));
            insert_render(ecmd, asset_server, render);
            insert_defense(ecmd, defense, quality, rng);
            insert_enchantment(ecmd, enchantment, quality, rng);
        }
        ItemTemplate::Boots(Boots {
            render,
            defense,
            enchantment,
        }) => {
            ecmd.insert((quality.clone(), RogueItemType::Feet));
            insert_render(ecmd, asset_server, render);
            insert_defense(ecmd, defense, quality, rng);
            insert_enchantment(ecmd, enchantment, quality, rng);
        }
        ItemTemplate::Amulet(Amulet {
            render,
            defense,
            enchantment,
        }) => {
            ecmd.insert((quality.clone(), RogueItemType::Neck));
            insert_render(ecmd, asset_server, render);
            insert_defense(ecmd, defense, quality, rng);
            insert_enchantment(ecmd, enchantment, quality, rng);
        }
        ItemTemplate::Ring(Ring {
            render,
            defense,
            enchantment,
        }) => {
            ecmd.insert((quality.clone(), RogueItemType::Finger));
            insert_render(ecmd, asset_server, render);
            insert_defense(ecmd, defense, quality, rng);
            insert_enchantment(ecmd, enchantment, quality, rng);
        }
    }
}

fn insert_defense(
    ecmd: &mut EntityCommands,
    defense: &ItemDefense,
    quality: &Quality,
    rng: &mut StdRng,
) {
    if let Some(prot) = defense.protection.as_ref() {
        ecmd.insert(prot.mutate(quality, rng));
    }
    if let Some(res) = defense.resistance.as_ref() {
        ecmd.insert(res.mutate(quality, rng));
    }
}
fn insert_enchantment(
    ecmd: &mut EntityCommands,
    enchantment: &ItemEnchantment,
    quality: &Quality,
    rng: &mut StdRng,
) {
    if let Some(attributes) = enchantment.attributes.as_ref() {
        ecmd.insert(attributes.mutate(quality, rng));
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
