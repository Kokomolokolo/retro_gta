use avian3d::{collision::collider::Collider, dynamics::rigid_body::RigidBody};
use bevy::prelude::*;

pub fn spawn_houses(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    markers: Query<(&Name, &GlobalTransform), Added<Name>>,
) {
    for (name, transform) in markers {
        if !name.starts_with("house") {
            continue;
        }

        commands.spawn((
            RigidBody::Static,
            Collider::cuboid(5.0, 5.0, 5.0),
            Mesh3d(meshes.add(Cuboid::new(5.0, 5.0, 5.0))),
            MeshMaterial3d(materials.add(Color::srgb(0.5, 0.5, 0.5))),
            // transform.compute_transform()
            transform.compute_transform()
        ));
    }
}