use bevy::{camera::visibility::RenderLayers, prelude::*};

const RES_WIDTH: i32 = 320;
const RES_HEIGHT: i32 = 180;

const PIXEL_LAYER: RenderLayers = RenderLayers::layer(0); // Spielwelt (low-res)
const HIGH_RES_LAYER: RenderLayers = RenderLayers::layer(1); // Canvas + HUD in voller Auflösung

fn setup_camera()