use bevy::{camera::{RenderTarget, visibility::RenderLayers}, prelude::*, render::render_resource::{Extent3d, TextureFormat}, window::{PrimaryWindow, WindowResized}};

use crate::camera::CAM_OFFSET;

const RES_HEIGHT: u32 = 520;
const RES_WIDTH: u32 = RES_HEIGHT * 16 / 9;

const PIXEL_LAYER: RenderLayers = RenderLayers::layer(0); // Spielwelt (low-res)
const HIGH_RES_LAYER: RenderLayers = RenderLayers::layer(1); // Canvas + HUD in voller Auflösung
// Marker
#[derive(Component)]
pub struct GameCamera;
#[derive(Component)]
pub struct OuterCamera;

#[derive(Resource)]
struct Screen(Handle<Image>);


pub struct PixelPlugin;

impl Plugin for PixelPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, setup_camera).add_systems(Update, resize);
    }
}

fn setup_camera(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    let handle = images.add(Image::new_target_texture(
        RES_HEIGHT * 16 / 9, RES_HEIGHT,
        TextureFormat::Rgba8Unorm,
        None
    ));
    commands.insert_resource(Screen(handle.clone()));

    commands.spawn((
        GameCamera,
        Camera3d::default(),
        Camera {
            order: -1,
            ..default()
        },
        RenderTarget::Image(handle.clone().into()),
        Msaa::Off,
        PIXEL_LAYER,
        Transform::from_translation(CAM_OFFSET).looking_at(Vec3::ZERO, Dir3::Y),
        AmbientLight {
            color: Color::srgb(0.75, 0.88, 1.0),
            brightness: 600.0,
            ..default()
        },
    ));

    // Die Kamera, die Bildschirmfüllend ist
    commands.spawn(Camera2d);
    commands.spawn((
        ImageNode::new(handle),
        Node {
            width: percent(100.0),
            height: Val::Percent(100.0),
            position_type: PositionType::Absolute,
            ..default()
        },
        GlobalZIndex(-1),
        HIGH_RES_LAYER,
        OuterCamera,
    ));
}

fn resize(
    window: Single<&Window, With<PrimaryWindow>>,
    screen: Res<Screen>,
    mut images: ResMut<Assets<Image>>,
) {
    if window.height() < 1.0 {
        return;
    }
    
    let width = (RES_HEIGHT as f32 * window.width() / window.height()).round() as u32;
    let size = Extent3d {
        width: width.max(1),
        height: RES_HEIGHT,
        depth_or_array_layers: 1,
    };
    if images
        .get(&screen.0)
        .is_some_and(|image| image.texture_descriptor.size != size)
        && let Some(mut image) = images.get_mut(&screen.0)
    {
        image.resize(size);
    }
}
