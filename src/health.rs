use bevy::prelude::*;

pub struct HealthPlugin;

impl Plugin for HealthPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<Damage>();
    }
}

#[derive(Component)]
pub struct Health(pub f32);

#[derive(Message)]
pub struct Damage {
    pub target: Entity,
    pub amount: f32,
}