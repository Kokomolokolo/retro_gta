// Die explosion 
// ich strenge mich mal an die schön zu machen
use bevy::prelude::*;
use rand::RngExt;
use avian3d::{collision::collider::Collider, dynamics::rigid_body::forces::{Forces, WriteRigidBodyForces}, spatial_query::{SpatialQuery, SpatialQueryFilter}};

use crate::health::Damage;

pub struct ExplosionPlugin;

impl Plugin for ExplosionPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<Explosion>();
        app.add_systems(FixedUpdate, (handle_explosions, handle_explosion_animation));
        app.add_systems(Update, update_particles);
    }
}

#[derive(Message)]
pub struct Explosion {
    pub center: Vec3,
    pub strength: f32, 
    pub impulse: f32,
    pub damage: f32, // Werte bei dem Ursprung der Explosion
    pub source: Option<Entity>
}



pub fn handle_explosions(
    mut explosions: MessageReader<Explosion>,
    spatial: SpatialQuery,
    transforms: Query<&GlobalTransform>,
    mut bodies: Query<Forces>,
    mut damage: MessageWriter<Damage>,
) {
    for e in explosions.read() {
        let filter = SpatialQueryFilter::from_excluded_entities(e.source);

        let hits = spatial.shape_intersections(
            &Collider::sphere(e.strength), e.center, Quat::IDENTITY, &filter
        );

        for entity in hits {
            let Ok(transform) = transforms.get(entity) else { continue; };

            let offset = transform.translation() - e.center;
            let dist = offset.length();
            let falloff = 1.0 - (dist / e.strength).clamp(0.0, 1.0);

            // Hier auch schaden schreiben
            damage.write(Damage { target: entity, amount: e.damage * falloff });
            if let Ok(mut forces) = bodies.get_mut(entity) {
                let dir = (offset / dist);
                forces.apply_linear_impulse(dir * e.impulse * falloff);
            }
        }
    }
}

// TODO: Hier noch ein Point Light spawnen
pub fn handle_explosion_animation(
    mut explosions: MessageReader<Explosion>,
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut material: ResMut<Assets<StandardMaterial>>,
) {
    let mut rng = rand::rng();
    
    for e in explosions.read() {
        let particle_mesh = meshes.add(Sphere::new(1.0));
        let smoke_material = material.add(StandardMaterial {
            base_color: Color::srgba(0.15, 0.15, 0.15, 0.2),
            unlit: true,
            alpha_mode: AlphaMode::Blend,
            ..default()
        });
        let fire_material = material.add(StandardMaterial {
            base_color: Color::srgba(1.0, 0.45, 0.004, 0.8),
            unlit: true,
            alpha_mode: AlphaMode::Opaque,
            emissive: LinearRgba::new(1.0, 0.45, 0.004, 0.8),
            ..default()
        });
        // Ein Feuerball in der Mitte ..?
        // Funken in verschiedene Richtungen
        for _ in 0..(e.strength * 4.5) as i32 {
            let dir = Vec3::new(
                rng.random_range(-1.0..1.0),
                rng.random_range(0.3..1.2),   // eher nach oben
                rng.random_range(-1.0..1.0),
            ).normalize_or_zero();

            commands.spawn((
                Particle {
                    vel: dir * rng.random_range(5.0..15.0),
                    gravity: 9.0,
                    age: 0.0,
                    life: rng.random_range(0.9..2.0),
                    start_scale: 0.15,
                    end_scale: 0.0,
                },
                Mesh3d(particle_mesh.clone()),
                MeshMaterial3d(fire_material.clone()),
                Transform::from_translation(e.center),
            ));
        }
        // Wenger oft größerer Rauch
        for _ in 0..(e.strength * 0.3) as i32 {
            let dir = Vec3::new(
                rng.random_range(-1.0..1.0),
                rng.random_range(0.3..1.2),   // eher nach oben
                rng.random_range(-1.0..1.0),
            ).normalize_or_zero();

            commands.spawn((
                Particle {
                    vel: dir * 2.0,//  rng.random_range(5.0..15.0),
                    gravity: 0.0,
                    age: 0.0,
                    life: rng.random_range(1.0..2.5),
                    start_scale: 1.15,
                    end_scale: 3.0,
                },
                Mesh3d(particle_mesh.clone()),
                MeshMaterial3d(smoke_material.clone()),
                Transform::from_translation(e.center),
            ));
        }
    }
}

#[derive(Component)]
pub struct Particle {
    pub vel: Vec3,
    pub gravity: f32, // anders bei Rauch als bei Funken
    pub age: f32,
    pub life: f32,
    pub start_scale: f32,
    pub end_scale: f32,
}

pub fn update_particles(
    particle: Query<(&mut Transform, &mut Particle, Entity)>,
    mut commands: Commands,
    time: Res<Time>,
) {
    let dt = time.delta_secs();
    for (mut t, mut p, entity) in particle {
        p.age += dt;

        if p.age > p.life {
            commands.entity(entity).despawn();
            continue;
        }

        p.vel.y -= p.gravity * dt;
        t.translation += p.vel * dt;

        let k = p.age / p.life;
        t.scale = Vec3::splat(p.start_scale.lerp(p.end_scale, k));
    }
}