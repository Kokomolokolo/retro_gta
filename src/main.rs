//
// GTA 6 in RETROOO YAYYY
// 
// Aufbau
// Das Bild wird in einer geringeren Auflösung gerendert und dann hochgescalt
// Die Assets sollen teilweise selbst gebaut werden oder auch importiert werden
// Ein paar car assets hätte ich für später hier
// https://sketchfab.com/3d-models/low-poly-cars-pack-1d942e1a2f564690a5d703fdc08657b3
// 
// 

use avian3d::prelude::*;
use bevy::prelude::*;

mod player;
mod psx;
mod camera;
mod car;
mod hud;
mod health;
mod explosion;
mod map;

use player::PlayerPlugin;
use psx::PixelPlugin;
use crate::{camera::CameraPlugin, car::{Car, CarPlugin}, explosion::{Explosion, ExplosionPlugin}, health::{Health, HealthPlugin}, map::MapPlugin};

fn main() {
    App::new()
        // Enable physics
        .add_plugins(
            DefaultPlugins
                .set(ImagePlugin::default_nearest())
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        title: "GTA VI - RETRO".into(),
                        fit_canvas_to_parent: true,
                        ..default()
                    }),
                    ..default()
                })
        )
        .add_plugins(PhysicsPlugins::default().set(PhysicsInterpolationPlugin::extrapolate_all()))
        .add_plugins((
            PlayerPlugin,
            PixelPlugin,
            CameraPlugin,
            CarPlugin,
            ExplosionPlugin,
            HealthPlugin,
            MapPlugin,
            // PhysicsDebugPlugin::default(),
        ))
        .add_systems(Startup, setup)
        .add_systems(Update, (spawn_a_ton_of_cubes, die_with_explosion))
        .run();
}

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    assets_server: Res<AssetServer>,
) {
    // Die Map
    commands.spawn((
        RigidBody::Static,
        // Mesh3d(meshes.add(Cylinder::new(80.0, 0.1))),
        WorldAssetRoot(assets_server.load(
            GltfAssetLabel::Scene(0).from_asset("map.glb")
        )),
        ColliderConstructorHierarchy::new(ColliderConstructor::TrimeshFromMeshWithConfig(
            TrimeshFlags::FIX_INTERNAL_EDGES,
        )),
    ));
    // Wasser
    commands.spawn((
        Mesh3d(meshes.add(Plane3d::default().mesh().size(1500.0, 1000.0))),
        MeshMaterial3d(materials.add(StandardMaterial{
            base_color: Color::srgba(0.2, 0.2, 0.8, 0.6),
            alpha_mode: AlphaMode::Blend,
            perceptual_roughness: 0.2,
            ..default()
        })),
        Transform::from_xyz(0.0, -0.5, 0.0),
    ));
    
    // Weiter Map Sachen
    let house_1 = Vec3::new(5.0, 5.0, 5.0);
    let house_2 = Vec3::new(7.0, 2.5, 4.0);
    commands.spawn((
        RigidBody::Static,
        Collider::cuboid(house_1.x, house_1.y, house_1.z),
        Mesh3d(meshes.add(Cuboid::new(house_1.x, house_1.y, house_1.z))),
        MeshMaterial3d(materials.add(Color::srgb(0.5, 0.5, 0.5))),
        Transform::from_xyz(10.0, 0.0, -5.0),
    ));
    commands.spawn((
        RigidBody::Static,
        Collider::cuboid(house_2.x, house_2.y, house_2.z),
        Mesh3d(meshes.add(Cuboid::new(house_2.x, house_2.y, house_2.z))),
        MeshMaterial3d(materials.add(Color::srgb(0.5, 0.5, 0.5))),
        Transform::from_xyz(-5.0, 0.0, 10.0),
    ));
    let size = Vec3::new(6.0, 0.2, 8.0);
    commands.spawn((
        RigidBody::Static,
        Collider::cuboid(size.x, size.y, size.z),
        Mesh3d(meshes.add(Cuboid::from_size(size))),
        MeshMaterial3d(materials.add(Color::srgb(0.5, 0.5, 0.5))),
        Transform::from_xyz(3.0, 1.0, -15.0)
            .with_rotation(Quat::from_rotation_x(15_f32.to_radians())),
    ));

    // Light
    commands.spawn((
        DirectionalLight {
            color: Color::srgb(1.0, 0.88, 0.7),
            illuminance: 7000.0,
            shadow_maps_enabled: true,
            ..default()
        },
        Transform::from_xyz(10.0, 5.0, 3.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));

    commands.spawn((
        RigidBody::Dynamic,
        Collider::cuboid(1.0, 1.0, 1.0),
        AngularVelocity(Vec3::new(2.5, 3.5, 1.5)),
        Mesh3d(meshes.add(Cuboid::from_length(1.0))),
        MeshMaterial3d(materials.add(Color::srgb_u8(124, 144, 255))),
        Transform::from_xyz(0.0, 4.0, 0.0),
    ));

    commands.insert_resource(ClearColor(Color::srgb(0.2, 0.2, 0.8)));
}

fn spawn_a_ton_of_cubes(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    keys: Res<ButtonInput<KeyCode>>,
) {
    if !keys.just_pressed(KeyCode::KeyG) { return; }
    for i in -15..15 {
        for j in -15..15 {
            commands.spawn((
                Health(10.0),
                RigidBody::Dynamic,
                Collider::cuboid(1.0, 1.0, 1.0),
                AngularVelocity(Vec3::new(2.5, 3.5, 1.5)),
                Mesh3d(meshes.add(Cuboid::from_length(1.0))),
                MeshMaterial3d(materials.add(Color::srgb_u8(124, 144, 255))),
                Transform::from_xyz(0.0 + j as f32 / 0.5, 10.0, 0.0 - i as f32 / 0.5),
            ));
        }
    }
}

// temp only
fn die_with_explosion(
    thing: Query<(&Health, &Transform, Entity), Without<Car>>,
    mut explosion: MessageWriter<Explosion>,
    mut commands: Commands,
) {
    for a in thing {
        if a.0.0 < 0.0 {
            explosion.write(Explosion { center: a.1.translation, strength: 5.0, impulse: 100.0, damage: 20.0, source: Some(a.2)});
            commands.entity(a.2).despawn();
        }
    }
}