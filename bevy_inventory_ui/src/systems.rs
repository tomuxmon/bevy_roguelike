use crate::{
    assets::InventoryUiAssets, draggable_ui::DragableUI, Equipable, EquipmentDisplay,
    EquipmentDisplayNode, EquipmentDisplaySlot, InventoryDisplayNode, InventoryDisplayOptions,
    InventoryDisplayOwner, InventoryDisplayPosition, InventoryDisplaySlot,
    InventoryDisplayToggleEvent, ItemTypeUiImage, UiHoverTip, UiRenderInfo, UiTextInfo,
    Unequipable, WorldHoverTip,
};
use bevy::{
    ecs::system::EntityCommands,
    picking::hover::HoverMap,
    prelude::*,
    window::PrimaryWindow,
};
use bevy_inventory::{Equipment, Inventory, ItemDropEvent, ItemType};

pub(crate) fn on_inventory_display_remove(
    remove: On<Remove<InventoryDisplayOwner>>,
    mut cmd: Commands,
    displays: Query<(&InventoryDisplayOwner, &Node)>,
) {
    if let Ok((owner, node)) = displays.get(remove.entity)
        && let (Val::Px(top), Val::Px(right)) = (node.top, node.right)
    {
        cmd.entity(owner.actor)
            .try_insert(InventoryDisplayPosition { top, right });
    }
}

pub(crate) fn toggle_inventory_open<I: ItemType>(
    mut cmd: Commands,
    mut inventory_toggle_reader: MessageReader<InventoryDisplayToggleEvent>,
    slot_asset: Res<InventoryUiAssets>,
    inventory_options: Res<InventoryDisplayOptions>,
    actors: Query<(
        &EquipmentDisplay<I>,
        &Inventory,
        Option<&InventoryDisplayPosition>,
    )>,
    inventory_displays: Query<(Entity, &InventoryDisplayOwner)>,
) {
    for e in inventory_toggle_reader.read() {
        let Ok((equipment_display, inventory, saved_position)) = actors.get(e.actor) else {
            bevy::log::error!(
                "InventoryDisplayToggleEvent with invalid actor_id (missing EquipmentDisplay, Inventory)"
            );
            continue;
        };

        if let Some((inventory_display_entity, _)) =
            inventory_displays.iter().find(|(_, o)| o.actor == e.actor)
        {
            cmd.entity(inventory_display_entity).despawn();
            continue;
        }

        let position = saved_position.copied().unwrap_or_default();

        cmd.spawn((
            Name::new("inventory display"),
            InventoryDisplayOwner { actor: e.actor },
            DragableUI,
            Node {
                flex_wrap: FlexWrap::WrapReverse,
                flex_direction: FlexDirection::Column,
                width: Val::Px(256.0),
                height: Val::Auto,
                position_type: PositionType::Absolute,
                top: Val::Px(position.top),
                right: Val::Px(position.right),
                ..default()
            },
        ))
        .with_children(|parent| {
            // NOTE: equipment with slots
            parent
                .spawn((
                    Name::new("equipment"),
                    EquipmentDisplayNode { actor: e.actor },
                    Node {
                        width: Val::Px(256.0),
                        height: Val::Px(128.0),
                        ..default()
                    },
                    // TODO: should be an image instead of a color
                    BackgroundColor(Color::srgba(0.015, 0.04, 0.025, 0.96)),
                ))
                .with_children(|cb| {
                    for (&index, position) in equipment_display.iter() {
                        cb.spawn((
                            Name::new(format!("Equipment display slot {:?}", index)),
                            EquipmentDisplaySlot {
                                index,
                                item: None,
                                is_dummy_rendered: false,
                            },
                            Node {
                                width: Val::Px(inventory_options.tile_size),
                                height: Val::Px(inventory_options.tile_size),
                                position_type: PositionType::Absolute,
                                left: Val::Px(position.x),
                                top: Val::Px(position.y),
                                ..default()
                            },
                            ImageNode::new(slot_asset.slot.clone()),
                        ));
                    }
                });
            // NOTE: inventory with slots
            parent
                .spawn((
                    Name::new("inventory"),
                    InventoryDisplayNode { id: e.actor },
                    Node {
                        flex_wrap: FlexWrap::Wrap,
                        flex_direction: FlexDirection::Row,
                        width: Val::Px(256.0),
                        height: Val::Auto,
                        ..default()
                    },
                ))
                .with_children(|cb| {
                    for index in 0..inventory.len() {
                        cb.spawn((
                            Name::new(format!("Inventory display slot {}", index)),
                            InventoryDisplaySlot { index, item: None },
                            Node {
                                width: Val::Px(inventory_options.tile_size),
                                height: Val::Px(inventory_options.tile_size),
                                ..default()
                            },
                            ImageNode::new(slot_asset.slot.clone()),
                        ));
                    }
                });
        });
    }
}

pub(crate) fn inventory_update<I: ItemType>(
    mut cmd: Commands,
    inventory_options: Res<InventoryDisplayOptions>,
    inventory_display_nodes: Query<(&InventoryDisplayNode, &Children)>,
    inventories: Query<&Inventory>,
    items: Query<&UiRenderInfo, With<I>>,
    mut inventory_slots: Query<&mut InventoryDisplaySlot>,
) {
    for (display_node, display_node_children) in inventory_display_nodes.iter() {
        let Ok(inventory) = inventories.get(display_node.id) else {
            bevy::log::error!("InventoryDisplayNode without associated Inventory");
            continue;
        };
        for slot_entity in display_node_children.iter() {
            let Ok(mut slot) = inventory_slots.get_mut(slot_entity) else {
                bevy::log::error!(
                    "InventoryDisplayNode's child is not a InventoryDisplaySlot. Should be."
                );
                continue;
            };
            let mut slot_cmd = cmd.entity(slot_entity);
            if let Some(item_entity) = inventory[slot.index] {
                let render = if let Some(slot_item) = slot.item {
                    if item_entity != slot_item {
                        slot.item = Some(item_entity);
                        slot_cmd.despawn_related::<Children>();
                        true
                    } else {
                        false
                    }
                } else {
                    slot.item = Some(item_entity);
                    true
                };
                if render {
                    if let Ok(info) = items.get(item_entity) {
                        slot_cmd.with_children(|cb| {
                            cb.spawn((
                                UiHoverTip::new(item_entity),
                                Equipable {
                                    actor: display_node.id,
                                    item: item_entity,
                                },
                                Node {
                                    width: Val::Px(inventory_options.tile_size),
                                    height: Val::Px(inventory_options.tile_size),
                                    ..default()
                                },
                                ImageNode::new(info.image.clone()),
                            ));
                        });
                    } else {
                        bevy::log::error!(
                            "item in inventory but not in the world. Or missing UiRenderInfo."
                        );
                    }
                }
            } else if slot.item.is_some() {
                slot.item = None;
                slot_cmd.despawn_related::<Children>();
            }
        }
    }
}

pub(crate) fn equipment_update<I: ItemType, T: ItemTypeUiImage<I>>(
    mut cmd: Commands,
    inventory_display_options: Res<InventoryDisplayOptions>,
    inventory_assets: Res<T>,
    equipment_display_nodes: Query<(&EquipmentDisplayNode, &Children)>,
    equipments: Query<&Equipment<I>>,
    items: Query<&UiRenderInfo, With<I>>,
    mut equipment_slots: Query<&mut EquipmentDisplaySlot<I>>,
) {
    for (display_node, display_node_children) in equipment_display_nodes.iter() {
        let Ok(equipment) = equipments.get(display_node.actor) else {
            bevy::log::error!("EquipmentDisplayNode without associated Equipment");
            continue;
        };
        for slot_entity in display_node_children.iter() {
            let Ok(mut slot) = equipment_slots.get_mut(slot_entity) else {
                bevy::log::error!(
                    "EquipmentDisplayNode's child is not a EquipmentDisplaySlot. Should be."
                );
                continue;
            };
            let mut slot_cmd = cmd.entity(slot_entity);
            let mut render_item = false;
            let mut render_dummy_item = false;
            let mut ui_image = None;
            if let Some(equiped_item_entity) = equipment[slot.index] {
                if slot.is_dummy_rendered {
                    slot_cmd.despawn_related::<Children>();
                    slot.is_dummy_rendered = false;
                }
                render_item = if let Some(slot_item_entity) = slot.item {
                    if equiped_item_entity != slot_item_entity {
                        slot_cmd.despawn_related::<Children>();
                        slot.item = Some(equiped_item_entity);
                        true
                    } else {
                        false
                    }
                } else {
                    slot.item = Some(equiped_item_entity);
                    true
                };
                if let Ok(info) = items.get(equiped_item_entity) {
                    ui_image = Some(info.image.clone());
                }
            } else {
                if slot.item.is_some() {
                    slot.item = None;
                    slot_cmd.despawn_related::<Children>();
                    render_dummy_item = true;
                    slot.is_dummy_rendered = true;
                }
                if !slot.is_dummy_rendered {
                    slot_cmd.despawn_related::<Children>();
                    render_dummy_item = true;
                    slot.is_dummy_rendered = true;
                }

                let (item_type, _) = slot.index;
                ui_image = Some(inventory_assets.get_image(item_type));
            }
            if render_dummy_item {
                if let Some(image) = ui_image {
                    slot_cmd.with_children(|cb| {
                        cb.spawn((
                            Node {
                                width: Val::Px(inventory_display_options.tile_size),
                                height: Val::Px(inventory_display_options.tile_size),
                                ..default()
                            },
                            ImageNode::new(image).with_color(Color::srgba(1., 1., 1., 0.5)),
                            Pickable::IGNORE,
                        ));
                    });
                } else {
                    bevy::log::error!("dummy item has no ui image.");
                }
            } else if render_item {
                if let Some(image) = ui_image {
                    let item = slot.item.unwrap();
                    slot_cmd.with_children(|cb| {
                        cb.spawn((
                            UiHoverTip::new(item),
                            Unequipable {
                                actor: display_node.actor,
                                item,
                            },
                            Node {
                                width: Val::Px(inventory_display_options.tile_size),
                                height: Val::Px(inventory_display_options.tile_size),
                                ..default()
                            },
                            ImageNode::new(image),
                        ));
                    });
                } else {
                    bevy::log::error!(
                        "item in Equipment but not in the world. Or missing UiRenderInfo."
                    );
                }
            }
        }
    }
}

pub(crate) fn on_ui_hover_over<I: ItemType>(
    over: On<PointerOver>,
    mut cmd: Commands,
    windows: Query<&Window, With<PrimaryWindow>>,
    inventory_display_options: Res<InventoryDisplayOptions>,
    inventory_ui_assets: Res<InventoryUiAssets>,
    mut hover_tips: Query<(&UiGlobalTransform, &mut UiHoverTip)>,
    items: Query<&UiTextInfo, With<I>>,
) {
    let entity = over.entity;
    let Ok((transform, mut hover_tip)) = hover_tips.get_mut(entity) else {
        return;
    };
    if hover_tip.hovered {
        return;
    }
    let Ok(window) = windows.single() else {
        bevy::log::error!("no primary window in on_ui_hover_over");
        return;
    };

    let translation = transform.translation;
    let x_first_half = translation.x < window.physical_width() as f32 / 2.0;
    let y_first_half = translation.y < window.physical_height() as f32 / 2.0;

    cmd.entity(entity).with_children(|cb| {
        cb.spawn((
            Node {
                width: Val::Px(inventory_display_options.tile_size),
                height: Val::Px(inventory_display_options.tile_size),
                ..default()
            },
            ImageNode::new(inventory_ui_assets.hover_cursor_image.clone()),
            Pickable::IGNORE,
        ));
        if let Ok(info) = items.get(hover_tip.tip_owner) {
            insert_tooltip(
                cb.spawn_empty(),
                info,
                &inventory_ui_assets.font,
                inventory_display_options.tile_size,
                x_first_half,
                y_first_half,
            );
        } else {
            bevy::log::error!(
                "Item entity must have UiTextInfo present in order to show a tooltip."
            );
        }
    });
    hover_tip.hovered = true;
}

pub(crate) fn on_ui_hover_out(
    out: On<PointerOut>,
    mut cmd: Commands,
    mut hover_tips: Query<&mut UiHoverTip>,
) {
    let entity = out.entity;
    let Ok(mut hover_tip) = hover_tips.get_mut(entity) else {
        return;
    };
    if hover_tip.hovered {
        cmd.entity(entity).despawn_related::<Children>();
        hover_tip.hovered = false;
    }
}

pub(crate) fn on_click_item_equip<I: ItemType>(
    click: On<PointerClick>,
    equipables: Query<&Equipable>,
    mut actors: Query<(&mut Inventory, &mut Equipment<I>)>,
    items: Query<&I>,
) {
    if click.button != PointerButton::Primary {
        return;
    }
    let Ok(equipable) = equipables.get(click.entity) else {
        return;
    };
    if let Ok((mut inventory, mut equipment)) = actors.get_mut(equipable.actor) {
        let Ok(item_type) = items.get(equipable.item) else {
            bevy::log::error!("item with no type");
            return;
        };
        if inventory.take(equipable.item) {
            match equipment.add_or_replace(equipable.item, item_type) {
                Ok(None) => {}
                Ok(Some(replaced_item)) => {
                    if !inventory.add(replaced_item) {
                        let _ = equipment.add_or_replace(replaced_item, item_type);
                        inventory.add(equipable.item);
                        bevy::log::info!("could not equip item placing back into inventory");
                    }
                }
                Err(item) => {
                    inventory.add(item);
                    bevy::log::info!("could not equip item placing back into inventory");
                }
            }
        } else {
            bevy::log::error!("Equipable Item not in inventory.");
        }
    }
}

pub(crate) fn on_click_item_unequip<I: ItemType>(
    click: On<PointerClick>,
    unequipables: Query<&Unequipable>,
    mut actors: Query<(&mut Inventory, &mut Equipment<I>)>,
    mut drop_writer: MessageWriter<ItemDropEvent>,
) {
    if click.button != PointerButton::Primary {
        return;
    }
    let Ok(unequipable) = unequipables.get(click.entity) else {
        return;
    };
    if let Ok((mut inventory, mut equipment)) = actors.get_mut(unequipable.actor) {
        if equipment.take(unequipable.item) {
            if !inventory.add(unequipable.item) {
                drop_writer.write(ItemDropEvent {
                    droper: unequipable.actor,
                    item: unequipable.item,
                });
                bevy::log::info!("could not place unequiped item into inventory. dropping it.");
            }
        } else {
            bevy::log::error!("Unequipable Item not in Equipment.");
        }
    }
}

#[allow(clippy::type_complexity)]
pub(crate) fn append_world_hovertip(
    mut cmd: Commands,
    no_ui_things: Query<Entity, (Without<Node>, Without<WorldHoverTip>, With<UiTextInfo>)>,
) {
    for entity in no_ui_things.iter() {
        cmd.entity(entity).insert(WorldHoverTip::default());
    }
}

pub(crate) fn on_world_hovertip_remove(
    remove: On<Remove<WorldHoverTip>>,
    mut cmd: Commands,
    hover_tips: Query<&WorldHoverTip>,
) {
    if let Ok(hover_tip) = hover_tips.get(remove.entity)
        && let Some(tip_entity) = hover_tip.tip_entity
    {
        cmd.entity(tip_entity).try_despawn();
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(crate) fn world_hovertip_interaction(
    mut cmd: Commands,
    windows: Query<&Window, With<PrimaryWindow>>,
    hover_map: Option<Res<HoverMap>>,
    ui_nodes: Query<(), With<Node>>,
    inventory_display_options: Res<InventoryDisplayOptions>,
    inventory_ui_assets: Res<InventoryUiAssets>,
    cameras_2d: Query<(&Camera, &GlobalTransform), With<Camera2d>>,
    mut no_ui_things: Query<
        (Option<&GlobalTransform>, Option<&UiTextInfo>, &mut WorldHoverTip),
        Without<Node>,
    >,
) {
    let Ok((cam2d, cam2d_transform)) = cameras_2d.single() else {
        return;
    };
    let Ok(window) = windows.single() else {
        return;
    };

    let hovering_ui = hover_map.is_some_and(|map| {
        map.values()
            .any(|hits| hits.keys().any(|&entity| ui_nodes.contains(entity)))
    });

    let cursor_world_pos = if hovering_ui {
        None
    } else {
        window
            .cursor_position()
            .and_then(|pos| cam2d.viewport_to_world_2d(cam2d_transform, pos).ok())
    };

    let tile_size = inventory_display_options.tile_size;
    let extents = tile_size / 2.0;

    // TODO: show a paged tooltip when more than one item at the same hover position
    for (transform, info, mut hover_tip) in no_ui_things.iter_mut() {
        let hovered_target = transform.zip(info).filter(|(transform, _)| {
            let thing_pos = transform.translation().truncate();
            cursor_world_pos.is_some_and(|cursor_pos| {
                let min = thing_pos - extents;
                let max = thing_pos + extents;
                (min.x..max.x).contains(&cursor_pos.x) && (min.y..max.y).contains(&cursor_pos.y)
            })
        });

        if let Some((transform, info)) = hovered_target {
            if !hover_tip.hovered {
                let Ok(viewport_pos) =
                    cam2d.world_to_viewport(cam2d_transform, transform.translation())
                else {
                    continue;
                };
                let ui_left = viewport_pos.x - extents;
                let ui_top = viewport_pos.y - extents;
                let x_first_half = viewport_pos.x < window.width() / 2.0;
                let y_first_half = viewport_pos.y < window.height() / 2.0;

                let id = cmd
                    .spawn((
                        Node {
                            width: Val::Px(tile_size),
                            height: Val::Px(tile_size),
                            position_type: PositionType::Absolute,
                            left: Val::Px(ui_left),
                            top: Val::Px(ui_top),
                            ..default()
                        },
                        ImageNode::new(inventory_ui_assets.hover_cursor_image.clone()),
                        GlobalZIndex(99),
                        Pickable::IGNORE,
                    ))
                    .with_children(|cb| {
                        insert_tooltip(
                            cb.spawn_empty(),
                            info,
                            &inventory_ui_assets.font,
                            tile_size,
                            x_first_half,
                            y_first_half,
                        );
                    })
                    .id();

                hover_tip.tip_entity = Some(id);
                hover_tip.hovered = true;
            }
        } else if hover_tip.hovered {
            if let Some(entity) = hover_tip.tip_entity.take() {
                cmd.entity(entity).try_despawn();
            }
            hover_tip.hovered = false;
        }
    }
}

fn insert_tooltip(
    mut ec: EntityCommands,
    info: &UiTextInfo,
    font: &Handle<Font>,
    tile_size: f32,
    x_first_half: bool,
    y_first_half: bool,
) {
    ec.insert((
        GlobalZIndex(100),
        Node {
            flex_wrap: FlexWrap::Wrap,
            flex_direction: FlexDirection::Row,
            min_width: Val::Px(128.0),
            max_width: Val::Px(256.0),
            position_type: PositionType::Absolute,
            top: if y_first_half {
                Val::Px(tile_size)
            } else {
                Val::Auto
            },
            bottom: if !y_first_half {
                Val::Px(tile_size)
            } else {
                Val::Auto
            },
            right: if !x_first_half {
                Val::Px(tile_size)
            } else {
                Val::Auto
            },
            left: if x_first_half {
                Val::Px(tile_size)
            } else {
                Val::Auto
            },
            ..default()
        },
        BackgroundColor(Color::srgba(0.015, 0.04, 0.025, 0.96)),
        Pickable::IGNORE,
    ))
    .with_children(|cb| {
        cb.spawn((
            Node {
                margin: UiRect::all(Val::Px(4.0)),
                ..default()
            },
            Text::new(info.name.as_str()),
            TextFont {
                font: font.clone().into(),
                font_size: FontSize::Px(9.0),
                ..default()
            },
            TextColor(Color::WHITE),
            Pickable::IGNORE,
        ));
        for (title, description) in info.titles_descriptions.iter() {
            cb.spawn((
                Node {
                    margin: UiRect::all(Val::Px(2.0)),
                    ..default()
                },
                Text::new(format!("{}: {}", title, description)),
                TextFont {
                    font: font.clone().into(),
                    font_size: FontSize::Px(6.5),
                    ..default()
                },
                TextColor(Color::WHITE),
                Pickable::IGNORE,
            ));
        }
    });
}
