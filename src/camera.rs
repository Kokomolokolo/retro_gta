use bevy::{input::mouse::AccumulatedMouseScroll, prelude::*};

use crate::{player::{Driving, Player, PlayerState}, psx::GameCamera};

pub struct CameraPlugin;

pub const CAM_OFFSET: Vec3 = Vec3::new(-0.0, 15.0, 17.0);
//pub const CAM_OFFSET: Vec3 = Vec3::new(-0.0, 0.0, 17.0);

#[derive(Resource)]
pub struct CamZoom(f32);

impl Default for CamZoom {
    fn default() -> Self {
        Self(1.0)
    }
}

impl Plugin for CameraPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<CamZoom>();
        app.add_systems(Update, (camera_follow_player, camera_zoom));
    }
}

fn camera_follow_player(
    player: Single<&Transform, (With<Player>, Without<GameCamera>)>,
    mut camera: Single<&mut Transform, With<GameCamera>>,
    time: Res<Time>,
    car: Option<Single<&Transform, (With<Driving>, Without<GameCamera>)>>,
    zoom: Res<CamZoom>,
    
) {
    let target_pos = match car {
        Some(car) => car.translation,
        None => player.translation,
    };
    let target = target_pos + CAM_OFFSET * zoom.0;
    let t = 1.0 - (-5.0 * time.delta_secs()).exp();
    camera.translation = camera.translation.lerp(target, t);
    
    //camera.look_at(player.translation, Vec3::Y);
}

fn camera_zoom(
    mut zoom: ResMut<CamZoom>,
    scroll: Res<AccumulatedMouseScroll>,
) {
    let y = scroll.delta.y;
    if y != 0.0 {
        println!("Zooming1");
        zoom.0 = (zoom.0 - y).max(1.0);
    }
}