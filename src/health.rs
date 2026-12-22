use bevy::prelude::*;

pub struct HealthPlugin;

impl Plugin for HealthPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<Damage>();
        app.add_systems(Update, apply_damage);
    }
}

#[derive(Component)]
pub struct Health(pub f32);

#[derive(Message)]
pub struct Damage {
    pub target: Entity,
    pub amount: f32,
}

pub fn apply_damage(
    // mut commands: Commands, 
    mut damage_message: MessageReader<Damage>, 
    mut health_q: Query<(Entity, &mut Health)>
) {
    for d in damage_message.read() {
        if let Ok((_entity, mut health)) = health_q.get_mut(d.target) {
            health.0 -= d.amount;
        }
    }
}