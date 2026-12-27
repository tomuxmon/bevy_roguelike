use bevy::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Asset, TypePath, Serialize, Deserialize)]
pub struct MapTheme {
    pub floor: Vec<String>,
    pub wall: Vec<String>,
}
