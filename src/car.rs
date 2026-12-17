use bevy::prelude::*;
use avian3d::prelude::*;

use crate::player::Driving;

pub struct CarPlugin;

impl Plugin for CarPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_car);
        app.add_systems(FixedUpdate, drive);
        app.add_systems(Update,debug_place_car);
    }
}
#[derive(Component)]
pub struct Car;

// Das hier könnte später auch in das Car enum, vielleicht als CarType?
const MASS: f32 = 1000.0;
const SUSPENSION: f32 = 0.4;
const WHEEL_RADIUS: f32 = 0.3;
const STIFFNESS: f32 = 16000.0;

const MAX_SPEED: f32 = 25.0; // m/s, also 90 km/h
const RAY_LENGTH: f32 = 0.9;

const WHEELS: [Vec3; 4] = [
    Vec3::new(-0.7, -0.1, -1.0), // vorne links
    Vec3::new( 0.7, -0.1, -1.0), // vorne rechts
    Vec3::new(-0.7, -0.1,  1.0), // hinten links
    Vec3::new( 0.7, -0.1,  1.0), // hinten rechts
];

fn debug_place_car(
    keys: Res<ButtonInput<KeyCode>>,
    mut commands: Commands,
    assets_server: Res<AssetServer>,
) {
    if keys.just_pressed(KeyCode::KeyC){
        spawn_car(commands, assets_server);
    }
}

pub fn spawn_car(
    mut commands: Commands, assets_server: Res<AssetServer>,
) {
    commands.spawn((
        Car,
        RigidBody::Dynamic,
        Collider::cuboid(2.0, 1.0, 3.0),
        Mass(MASS),
        CenterOfMass(Vec3::new(0.0, -0.3, 0.0)),
        NoAutoCenterOfMass,
        Transform::from_xyz(3.0, 2.0, 0.0),
    )).with_child((
        WorldAssetRoot(assets_server.load(
            GltfAssetLabel::Scene(0).from_asset("cars/sedan.glb")
        )),
        Transform::from_xyz(0.0, -0.85, 0.0)
            .with_rotation(Quat::from_rotation_y(std::f32::consts::PI))
            .with_scale(Vec3::splat(1.6)),
    ));
}

pub fn drive(
    keys: Res<ButtonInput<KeyCode>>,
    spatial: SpatialQuery,
    mut cars: Query<(Entity, Forces, Has<Driving>), With<Car>>
) {
    let axis = |pos, neg| keys.pressed(pos) as i32 as f32 - keys.pressed(neg) as i32 as f32;
    let throttle = axis(KeyCode::KeyW, KeyCode::KeyS);
    let steer = axis(KeyCode::KeyA, KeyCode::KeyD) * 0.5;
    
    for (entity, mut forces, is_driven_by_player) in &mut cars {
        // Den Input ignorieren, wenn nicht bei einem Spieler gefahren. Ich sollte dazu etwas eigenens machen
        // Wenn npcs das Auto steuern sollte das ebenfalls möglich sein...
        // Ein Car controll struct, welchers entweder von einem NPC oder vom Spieler gesteuert wird oder leer ist wenn das Auto steht
        let (throttle, mut steer) = if is_driven_by_player { (throttle, steer) } else { (0.0, 0.0) };

        steer /= 1.0 + forces.linear_velocity().length() / 12.0;
        
        let position = forces.position();
        let rotation = forces.rotation();

        let up = rotation * Vec3::Y;
        let Ok(down) = Dir3::new(-up) else { continue; };

        let filter = SpatialQueryFilter::from_excluded_entities([entity]);

        for (i, offset) in WHEELS.iter().enumerate() {
            let anchor = position + rotation * offset;
            let Some(hit) = spatial.cast_ray(anchor, down, RAY_LENGTH, true, &filter) else {
                continue;
            };

            let velocity = forces.velocity_at_point(anchor);

            let compression = RAY_LENGTH - hit.distance;

            let spring = (compression * 16000.0 - velocity.dot(up) * 3000.0).max(0.0);

            
            let angle = if i < 2 { steer } else { 0.0 }; // nur vorne lenken
            let wheel = rotation * Quat::from_rotation_y(angle);
            let right = wheel * Vec3::X;
            let forward = wheel * Vec3::NEG_Z;
            
            // Hinten mehr grip als vorne
            let grip = if i < 2 { 2.0 } else { 3.0 }; 
            let side = (-velocity.dot(right) * 12.0 * 250.0).clamp(-spring * grip, spring * grip);
            
            let motor = if throttle == 0.0 {
                -velocity.dot(forward) * 0.5 * 250.0
            } else if velocity.dot(forward) * throttle < MAX_SPEED {
                throttle * 2250.0
            } else {
                0.0
            };

            forces.apply_force_at_point(up * spring + right * side + forward * motor, anchor);
        }
        
    }
}



