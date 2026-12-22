use avian3d::prelude::*;
use bevy::prelude::*;

use crate::map::houses::spawn_houses;

pub struct MapPlugin;

mod houses;

impl Plugin for MapPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, spawn_houses);
    }
}