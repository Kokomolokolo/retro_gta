use std::time::Duration;

use bevy::prelude::*;
use avian3d::prelude::*;

use crate::{explosion::Explosion, health::Health, player::Driving};

pub struct CarPlugin;

impl Plugin for CarPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_car);
        app.add_systems(FixedUpdate, (drive, flip_car, crash_damage));
        app.add_systems(Update, (debug_place_car, smoke, update_smoke, check_for_kaputt_car, destroy_car, check_for_explosion_timer));
    }
}
#[derive(Component)]
pub struct Car;

// Marker für kaputtes Auto
#[derive(Component)]
pub struct Wreck;

// Die Geschwindigkeit aus dem letzen Physics frame, um zu checken ob es sich rasant verlangsamt hat, also ein crash
#[derive(Component, Default)]
pub struct LastVelocity(Vec3);

// Das hier könnte später auch in das Car enum, vielleicht als CarType?
const MASS: f32 = 1000.0;
const SUSPENSION: f32 = 0.4;
const WHEEL_RADIUS: f32 = 0.3;
const STIFFNESS: f32 = 16000.0;

const MAX_SPEED: f32 = 25.0; // m/s, also 90 km/h
const RAY_LENGTH: f32 = 0.9;

// Crashes
const CRASH_THRESHOLD: f32 = 6.0; // in m/s

#[derive(Component)]
pub struct SmokeTimer(Timer);

#[derive(Component)]
pub struct DeathTimer(Timer);

#[derive(Component)]
pub struct Smoke{pub age: f32}

const SMOKE_LIFETIME: f32 = 1.5;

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
        // Components und marker
        Car,
        Health(100.0),
        LastVelocity(Vec3::ZERO),
        SmokeTimer(Timer::from_seconds(0.1, TimerMode::Repeating)),
        // Physics
        RigidBody::Dynamic,
        Collider::cuboid(2.0, 1.0, 3.0),
        Mass(MASS),
        CenterOfMass(Vec3::new(0.0, -0.3, 0.0)),
        NoAutoCenterOfMass,
        Transform::from_xyz(3.0, 2.0, 0.0),
    )).with_child((
        // Model
        WorldAssetRoot(assets_server.load(
            GltfAssetLabel::Scene(0).from_asset("cars/race.glb")
        )),
        Transform::from_xyz(0.0, -0.85, 0.0)
            .with_rotation(Quat::from_rotation_y(std::f32::consts::PI))
            .with_scale(Vec3::splat(1.6)),
    ));
}

pub fn drive(
    keys: Res<ButtonInput<KeyCode>>,
    spatial: SpatialQuery,
    mut cars: Query<(Entity, Forces, Has<Driving>), (With<Car>, Without<Wreck>)>
) {
    let axis = |pos, neg| keys.pressed(pos) as i32 as f32 - keys.pressed(neg) as i32 as f32;
    let throttle = axis(KeyCode::KeyW, KeyCode::KeyS);
    let steer = axis(KeyCode::KeyA, KeyCode::KeyD) * 0.67;
    
    for (entity, mut forces, is_driven_by_player) in &mut cars {
        // Den Input ignorieren, wenn nicht bei einem Spieler gefahren. Ich sollte dazu etwas eigenens machen
        // Wenn npcs das Auto steuern sollte das ebenfalls möglich sein...
        // Ein Car controll struct, welchers entweder von einem NPC oder vom Spieler gesteuert wird oder leer ist wenn das Auto steht
        let (throttle, mut steer) = if is_driven_by_player { (throttle, steer) } else { (0.0, 0.0) };

        steer /= 1.0 + forces.linear_velocity().length() / 15.0;
        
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

            let spring = (compression * 26000.0 - velocity.dot(up) * 3000.0).max(0.0);

            
            let angle = if i < 2 { steer } else { 0.0 }; // nur vorne lenken
            let wheel = rotation * Quat::from_rotation_y(angle);
            let right = wheel * Vec3::X;
            let forward = wheel * Vec3::NEG_Z;
            
            // Hinten mehr grip als vorne
            let grip = if i < 2 { 2.2 } else { 3.3 }; 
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

pub fn flip_car(
    mut car: Single<&mut Transform, (With<Driving>, With<Car>)>,
    keys: Res<ButtonInput<KeyCode>>,
) {
    if !keys.just_pressed(KeyCode::KeyR) { return; }
    // Check ob der Auto geturtelt ist
    if car.up().y < 0.0 {
        println!("Flip the car back with R");
        car.translation.y += 4.0;
        car.rotate_local_x(180.0);
    }
}

// Apply damage to a crashed car
fn crash_damage(
    cars: Query<(&LinearVelocity, &mut LastVelocity, &mut Health), With<Car>>,
) {
    for (vel, mut last_vel, mut health) in cars {
        let dv = (vel.0 - last_vel.0).length();
        last_vel.0 = vel.0;

        if dv > CRASH_THRESHOLD {
            println!("Crashed");
            health.0 -= (dv - CRASH_THRESHOLD) * 5.0; // Crash stärke hier ändern TODO
            println!("{}", health.0)
        }
    }
}


fn smoke(
    time: Res<Time>,
    cars: Query<(&Transform, &Health, &mut SmokeTimer), (With<Car>, Without<Wreck>)>,
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut material: ResMut<Assets<StandardMaterial>>,
) {
    for (transform, health, mut timer) in cars {
        if health.0 > 61.0 { continue; }
        let interval = (health.0 / 100.0).clamp(0.0, 1.0);
        timer.0.set_duration(Duration::from_secs_f32(interval));

        // Sorry aber ich mache das jetzt so
        timer.0.tick(time.delta());
        if !timer.0.just_finished() { continue; }

        let pos = transform.transform_point(Vec3::new(0.0, 0.3, -1.3));
        commands.spawn((
            Smoke{ age: 0.0 },
            Transform::from_translation(pos),
            Mesh3d(meshes.add(Sphere::new(0.1))),
            MeshMaterial3d(material.add(StandardMaterial{
                base_color: Color::srgba(0.15, 0.15, 0.15, 0.6),
                unlit: true,
                alpha_mode: AlphaMode::Blend,
                ..default()
            }))
        ));
    }
}

fn update_smoke(
    smoke: Query<(&mut Transform, &mut Smoke, Entity)>,
    mut commands: Commands,
    time: Res<Time>
) {
    let dt = time.delta_secs();
    for (mut transform, mut smoke, entity) in smoke {
        smoke.age += dt;
        // Check ob alt und despawnen
        if smoke.age > SMOKE_LIFETIME {
            commands.entity(entity).despawn();
            continue;
        }
        transform.translation.y += 1.5 * dt;
        transform.scale = Vec3::splat(1.0 + smoke.age) * (smoke.age / SMOKE_LIFETIME);
    }
}

// Eigentlich könnte man hier gut traits anwenden, alle sachen mit health sollten eine tot methode haben
fn check_for_kaputt_car(
    cars: Query<(&Car, &Health, Entity, Has<Driving>), (Without<Wreck>, Without<DeathTimer>)>,
    mut commands: Commands,
) {
    for (_car, health, entity, _is_driven) in cars {
        if health.0 < 0.0 {
            // Einen Timer, nachdem das Ding erst richtig explodiert
            commands.entity(entity).insert(DeathTimer(Timer::from_seconds(0.7, TimerMode::Once)));
            //commands.entity(entity).insert(Wreck);
        }
    }
}

fn check_for_explosion_timer(
    cars: Query<(&Health, Entity, &mut DeathTimer), Without<Wreck>>,
    mut commands: Commands,
    time: Res<Time>,
) {
    let dt = time.delta();
    for (_health, entity, mut timer) in cars {
        timer.0.tick(dt);
        if timer.0.just_finished() {
            println!("1");
            commands.entity(entity).insert(Wreck);
        }
    }
}

fn destroy_car(
    cars: Query<(Entity, &Transform), (With<Car>, With<Wreck>, Added<Wreck>)>,
    mut mesh_mats: Query<&mut MeshMaterial3d<StandardMaterial>>,
    children: Query<&Children>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut explosion: MessageWriter<Explosion>,
) {
    for (car, transform) in &cars {
        explosion.write(Explosion { center: transform.translation, strength: 8.0, impulse: 1200.0, damage: 100.0, source: Some(car) });
        for child in children.iter_descendants(car) {
            let Ok(mut handle) = mesh_mats.get_mut(child) else { continue; };
            let Some(original) = materials.get(&handle.0) else { continue; };

            let mut burnt = original.clone();
            burnt.base_color = Color::srgb(0.2, 0.05, 0.05);
            burnt.emissive = LinearRgba::BLACK;
            handle.0 = materials.add(burnt);
            // Hier noch irgendwie eine Explosion hinzufügen
        }
    }
}