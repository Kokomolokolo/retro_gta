use avian3d::{collision::collider::Collider, dynamics::rigid_body::{LockedAxes, RigidBody}};
use bevy::prelude::*;

use crate::player::movement::walk;

pub struct PlayerPlugin;

mod movement;

impl Plugin for PlayerPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_player);
        app.add_systems(Update, walk);
    }
}
#[derive(Component)]
pub struct Player;

fn spawn_player(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>, mut material: ResMut<Assets<StandardMaterial>>) {
    // Spieler ist erstmal nur ein cylinder
    commands.spawn((
        // Mesh
        Mesh3d(meshes.add(Capsule3d::new(0.5, 2.0))),
        MeshMaterial3d(material.add(StandardMaterial {
            base_color: Color::srgb(0.2, 0.8, 0.2),
            ..default()
        })),
        // Marker oder Componets
        Player,
        // Physics
        RigidBody::Dynamic,
        Collider::capsule(0.5, 2.0),
        Transform::from_xyz(0.0, 10.0, 0.0),
        LockedAxes::ROTATION_LOCKED,
    ))
    .with_children(|p| {
        p.spawn((
            //Camera3d::default(),
            Transform::from_xyz(-0.5, 10.0, 15.0).looking_at(Vec3::ZERO, Dir3::Y),
        ));
    });
}