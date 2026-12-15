use bevy::prelude::*;

use crate::{player::Player, psx::GameCamera};

pub struct CameraPlugin;

pub const CAM_OFFSET: Vec3 = Vec3::new(-0.5, 14.0, 10.0);

impl Plugin for CameraPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, camera_follow_player);
    }
}

fn camera_follow_player(
    player: Single<&Transform, (With<Player>, Without<GameCamera>)>,
    mut camera: Single<&mut Transform, With<GameCamera>>,
    time: Res<Time>
) {
    //camera.look_at(player.translation, Vec3::Y);
    let target = player.translation + CAM_OFFSET;
    let t = 1.0 - (-5.0 * time.delta_secs()).exp();
    camera.translation = camera.translation.lerp(target, t);
}