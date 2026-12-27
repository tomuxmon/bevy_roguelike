use std::marker::PhantomData;

use crate::{
    draggable_ui::on_ui_drag,
    systems::{
        append_world_hovertip, equipment_update, inventory_update, on_click_item_equip,
        on_click_item_unequip, on_ui_hover_out, on_ui_hover_over, toggle_inventory_open,
        world_hovertip_interaction,
    },
    InventoryDisplayToggleEvent, ItemTypeUiImage,
};
use bevy::prelude::*;
use bevy_inventory::{ItemDropEvent, ItemPickUpEvent, ItemType};

#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub struct InventoryUiSet;

pub struct InventoryUiPlugin<S, I: ItemType, T: ItemTypeUiImage<I>> {
    pub state_running: S,
    pub phantom_1: PhantomData<I>,
    pub phantom_2: PhantomData<T>,
}

impl<S: States, I: ItemType, T: ItemTypeUiImage<I>> Plugin for InventoryUiPlugin<S, I, T> {
    fn build(&self, app: &mut App) {
        app.configure_sets(
            Update,
            InventoryUiSet.run_if(in_state(self.state_running.clone())),
        )
        .add_systems(
            Update,
            (
                append_world_hovertip,
                toggle_inventory_open::<I>,
                equipment_update::<I, T>,
                inventory_update::<I>,
                world_hovertip_interaction,
            )
                .in_set(InventoryUiSet),
        )
        .add_observer(on_ui_drag)
        .add_observer(on_click_item_equip::<I>)
        .add_observer(on_click_item_unequip::<I>)
        .add_observer(on_ui_hover_over::<I>)
        .add_observer(on_ui_hover_out)
        .add_message::<InventoryDisplayToggleEvent>()
        .add_message::<ItemPickUpEvent>()
        .add_message::<ItemDropEvent>();

        bevy::log::info!("Loaded InventoryUiPlugin Plugin");
    }
}
