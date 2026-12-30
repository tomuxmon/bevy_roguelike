use super::MutableQuality;
use super::Quality;
use crate::components::*;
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
        ItemTemplate::Helm(wearable) => {
            insert_wearable(ecmd, asset_server, RogueItemType::Head, wearable, quality, rng);
        }
        ItemTemplate::Armor(wearable) => {
            insert_wearable(ecmd, asset_server, RogueItemType::Body, wearable, quality, rng);
        }
        ItemTemplate::Boots(wearable) => {
            insert_wearable(ecmd, asset_server, RogueItemType::Feet, wearable, quality, rng);
        }
        ItemTemplate::Amulet(wearable) => {
            insert_wearable(ecmd, asset_server, RogueItemType::Neck, wearable, quality, rng);
        }
        ItemTemplate::Ring(wearable) => {
            insert_wearable(
                ecmd,
                asset_server,
                RogueItemType::Finger,
                wearable,
                quality,
                rng,
            );
        }
    }
}

fn insert_wearable(
    ecmd: &mut EntityCommands,
    asset_server: &AssetServer,
    slot: RogueItemType,
    wearable: &Wearable,
    quality: &Quality,
    rng: &mut StdRng,
) {
    ecmd.insert((quality.clone(), slot));
    insert_render(ecmd, asset_server, &wearable.render);
    insert_defense(ecmd, &wearable.defense, quality, rng);
    insert_enchantment(ecmd, &wearable.enchantment, quality, rng);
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
