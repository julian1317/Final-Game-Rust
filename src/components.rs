use bevy::prelude::*;

#[derive(Component)]
pub struct Player;

#[derive(Component)]
pub struct TargetPosition {
    pub x: f32,
    pub y: f32,
}

#[derive(Component)]
pub struct Grounded(pub bool);

#[derive(Component)]
pub struct MenuUI;

#[derive(Component)]
pub struct GameUI;

#[derive(Component)]
pub struct PauseUI;

#[derive(Component)]
pub struct ScoreText;

#[derive(Component)]
pub struct CommandText;

#[derive(Component)]
pub struct Background;

#[derive(Component)]
pub struct Floor;

#[derive(Component)]
pub struct GameCamera;
