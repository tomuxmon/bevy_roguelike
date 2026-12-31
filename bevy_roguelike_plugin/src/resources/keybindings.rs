use bevy::prelude::*;
use serde::{Deserialize, Serialize};

/// Single source of truth for player keyboard controls.
#[derive(Resource, Debug, Clone, PartialEq, Eq, Reflect)]
#[reflect(Resource)]
pub struct KeyBindings {
    pub move_up: KeyCode,
    pub move_down: KeyCode,
    pub move_left: KeyCode,
    pub move_right: KeyCode,
    pub wait: KeyCode,
    pub rest_hold: KeyCode,
    pub pick_up: KeyCode,
    pub drop_item: KeyCode,
    pub toggle_inventory: KeyCode,
    pub toggle_help: KeyCode,
}

impl Default for KeyBindings {
    fn default() -> Self {
        Self {
            move_up: KeyCode::ArrowUp,
            move_down: KeyCode::ArrowDown,
            move_left: KeyCode::ArrowLeft,
            move_right: KeyCode::ArrowRight,
            wait: KeyCode::Space,
            rest_hold: KeyCode::KeyZ,
            pick_up: KeyCode::Comma,
            drop_item: KeyCode::KeyD,
            toggle_inventory: KeyCode::KeyI,
            toggle_help: KeyCode::KeyH,
        }
    }
}

impl KeyBindings {
    pub fn move_label(&self) -> String {
        if self.move_up == KeyCode::ArrowUp
            && self.move_down == KeyCode::ArrowDown
            && self.move_left == KeyCode::ArrowLeft
            && self.move_right == KeyCode::ArrowRight
        {
            "Arrows".to_string()
        } else {
            format!(
                "{}/{}/{}/{}",
                key_label(self.move_up),
                key_label(self.move_left),
                key_label(self.move_down),
                key_label(self.move_right),
            )
        }
    }

    /// First (always-visible) row showing the panel toggle keybinding.
    pub fn toggle_row(&self) -> (String, &'static str) {
        (key_label(self.toggle_help), "Toggle help")
    }

    /// Collapsible detail rows shown below the toggle row when expanded.
    pub fn detail_rows(&self) -> Vec<(String, &'static str)> {
        vec![
            (self.move_label(), "Move / Attack"),
            (key_label(self.wait), "Skip turn"),
            (format!("{} (hold)", key_label(self.rest_hold)), "Rest / heal"),
            (key_label(self.pick_up), "Pick up item"),
            (key_label(self.drop_item), "Drop item"),
            (key_label(self.toggle_inventory), "Inventory"),
            ("Click".to_string(), "Equip / Unequip"),
            ("Hover".to_string(), "Inspect"),
        ]
    }
}

/// Controls whether the keybindings overlay starts/is currently expanded.
#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq, Reflect, Serialize, Deserialize)]
#[reflect(Resource)]
pub struct KeybindingsOverlayState {
    pub expanded: bool,
}

impl Default for KeybindingsOverlayState {
    fn default() -> Self {
        Self { expanded: true }
    }
}

pub fn key_label(key: KeyCode) -> String {
    match key {
        KeyCode::ArrowUp => "Up".to_string(),
        KeyCode::ArrowDown => "Down".to_string(),
        KeyCode::ArrowLeft => "Left".to_string(),
        KeyCode::ArrowRight => "Right".to_string(),
        KeyCode::Space => "Space".to_string(),
        KeyCode::Comma => ",".to_string(),
        KeyCode::Period => ".".to_string(),
        KeyCode::Slash => "/".to_string(),
        KeyCode::Escape => "Esc".to_string(),
        KeyCode::Tab => "Tab".to_string(),
        KeyCode::Enter => "Enter".to_string(),
        other => {
            let debug = format!("{other:?}");
            debug
                .strip_prefix("Key")
                .or_else(|| debug.strip_prefix("Digit"))
                .unwrap_or(&debug)
                .to_string()
        }
    }
}
