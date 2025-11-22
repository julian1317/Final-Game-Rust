use bevy::prelude::*;
use crate::components::{Background, Floor, GameCamera, GameUI};
use crate::resources::GameConstants;

pub fn spawn_camera(commands: &mut Commands) {
    commands.spawn((Camera2d, GameCamera));
}

pub fn spawn_background(
    commands: &mut Commands,
    asset_server: &Res<AssetServer>,
) {
    commands.spawn((
        Sprite {
            image: asset_server.load("sprites/background.png"),
            custom_size: Some(Vec2::new(1920.0, 1080.0)),
            ..default()
        },
        Transform::from_xyz(0.0, 0.0, -10.0),
        Background,
        GameUI,
    ));
}

pub fn spawn_floor(
    commands: &mut Commands,
    constants: &Res<GameConstants>,
) {
    commands.spawn((
        Sprite {
            color: Color::BLACK,
            custom_size: Some(Vec2::new(1920.0, constants.floor_height)),
            ..default()
        },
        Transform::from_xyz(0.0, constants.floor_y_position, -5.0),
        Floor,
        GameUI,
    ));
}
