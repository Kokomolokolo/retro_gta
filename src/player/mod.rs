use std::default;

use avian3d::{collision::collider::{Collider, ColliderDisabled}, dynamics::rigid_body::{LockedAxes, RigidBody, RigidBodyDisabled}};
use bevy::prelude::*;

use crate::{car::{Car, Wreck}, explosion::Explosion, player::movement::walk};

pub struct PlayerPlugin;

mod movement;

impl Plugin for PlayerPlugin {
    fn build(&self, app: &mut App) {
        app.init_state::<PlayerState>();
        app.add_systems(Startup, spawn_player);
        app.add_systems(Update, (walk, enter_car, explode_around_player).run_if(in_state(PlayerState::OnFoot)));
        app.add_systems(Update, exit_car.run_if(in_state(PlayerState::Driving)));
    }
}
#[derive(Component)]
pub struct Player;

#[derive(States, Default, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PlayerState {
    #[default]
    OnFoot,
    Driving,
}

// Als Marker für das Auto, das gerade gefahren wird
#[derive(Component)]
pub struct Driving;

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
    ));
}

pub fn enter_car(
    keys: Res<ButtonInput<KeyCode>>,
    player: Single<(Entity, &Transform), With<Player>>,
    cars: Query<(Entity, &Transform), With<Car>>,
    mut next: ResMut<NextState<PlayerState>>,
    mut commands: Commands,
) {
    // Vielleicht hier nur weiter wenn f gedrückt wird, aber so kann dann später ein HUD mit das man ins Auto gehen kann geben
    let (player, player_t) = *player;

    for (car, car_t) in cars {
        let dist = player_t.translation.distance(car_t.translation);
        if dist < 2.0 {
            if keys.just_pressed(KeyCode::KeyF) {
                commands.entity(player).insert((Visibility::Hidden, RigidBodyDisabled, ColliderDisabled));
                commands.entity(car).insert(Driving);
                next.set(PlayerState::Driving);
            }
        }
    }
}


pub fn exit_car(
    keys: Res<ButtonInput<KeyCode>>,
    player: Single<(Entity, &mut Transform), With<Player>>,
    car: Single<(Entity, &Transform, Has<Wreck>),(With<Driving>, With<Car>, Without<Player>)>,
    mut next: ResMut<NextState<PlayerState>>,
    mut commands: Commands,
) {
    let (car, car_t, is_wrecked) = *car;
    
    if !keys.just_pressed(KeyCode::KeyF) && !is_wrecked { return; }
    
    let (player, mut player_t) = player.into_inner();

    player_t.translation =
        car_t.translation + Vec3::new(-2.0, 0.0, 0.5);

    commands.entity(player)
        .insert(Visibility::Inherited)
        .remove::<(RigidBodyDisabled, ColliderDisabled)>();

    commands.entity(car).remove::<Driving>();
    next.set(PlayerState::OnFoot);
}

fn explode_around_player(
    keys: Res<ButtonInput<KeyCode>>,
    mut explode: MessageWriter<Explosion>,
    player: Single<(&mut Transform, Entity), With<Player>>,
) {
    if keys.just_pressed(KeyCode::KeyE) {
        explode.write(Explosion { center: player.0.translation, strength: 15.0, impulse: 100.0, damage: 10.0, source: Some(player.1) });
    }
}