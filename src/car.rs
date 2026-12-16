use bevy::prelude::*;
use avian3d::prelude::*;

pub struct CarPlugin;

impl Plugin for CarPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_car);
    }
}
#[derive(Component)]
pub struct Car;


pub fn spawn_car(mut commands: Commands, assets_server: Res<AssetServer>) {
    commands.spawn((
        Car,
        RigidBody::Dynamic,
        Collider::cuboid(1.5, 0.6, 2.5),
        Mass(1.0),
        CenterOfMass(Vec3::new(0.0, -0.3, 0.0)),
        NoAutoCenterOfMass,
        Transform::from_xyz(3.0, 2.0, 0.0),
    )).with_child((
        WorldAssetRoot(assets_server.load(
            GltfAssetLabel::Scene(0).from_asset("cars/sedan.glb")
        )),
    ));
}