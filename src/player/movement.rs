use avian3d::dynamics::rigid_body::LinearVelocity;
use bevy::prelude::*;

use crate::player::Player;

const WALK_SPEED: f32 = 4.5;
const RUN_SPEED: f32 = 9.0;
const JUMP_SPEED: f32 = 5.0;
const GRAVITY: f32 = 15.0;
const BODY_RADIUS: f32 = 0.35;

pub fn walk(
    keys: Res<ButtonInput<KeyCode>>,
    mut player: Query<(&mut LinearVelocity, &Transform), With<Player>>
) {
    for (mut velocity, transform) in &mut player {
        let forward = transform.forward();
        let right = transform.right();
        let mut dir = Vec3::ZERO;
        if keys.pressed(KeyCode::KeyW) {dir += *forward}
        if keys.pressed(KeyCode::KeyS) {dir -= *forward}
        if keys.pressed(KeyCode::KeyA) {dir -= *right}
        if keys.pressed(KeyCode::KeyD) {dir += *right}

        let speed = if keys.pressed(KeyCode::ShiftLeft) {
            RUN_SPEED
        } else {
            WALK_SPEED
        };


        if dir != Vec3::ZERO {
            dir = dir.normalize();
        }
        
        velocity.x = dir.x * speed;
        velocity.z = dir.z * speed;
    }
}