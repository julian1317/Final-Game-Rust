use bevy::prelude::*;
use crate::components::{Player, TargetPosition, Grounded};
use crate::resources::{GameConstants, AppState};

pub struct PlayerPlugin;

impl Plugin for PlayerPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, (
            apply_horizontal_movement,
            apply_vertical_movement,
            return_to_ground,
        ).chain().run_if(in_state(AppState::Playing)));
    }
}

fn apply_horizontal_movement(
    mut query: Query<(&mut Transform, &TargetPosition), With<Player>>,
    time: Res<Time>,
) {
    let speed = 400.0;

    for (mut transform, target) in query.iter_mut() {
        let diff = target.x - transform.translation.x;

        if diff.abs() > 1.0 {
            let movement = diff.signum() * speed * time.delta_secs();

            if movement.abs() > diff.abs() {
                transform.translation.x = target.x;
            } else {
                transform.translation.x += movement;
            }
        } else {
            transform.translation.x = target.x;
        }

        transform.translation.x = transform.translation.x.clamp(-350.0, 350.0);
    }
}

fn apply_vertical_movement(
    mut query: Query<(&mut Transform, &TargetPosition, &mut Grounded), With<Player>>,
    time: Res<Time>,
    constants: Res<GameConstants>,
) {
    let speed = 400.0;
    let ground_level = constants.ground_level;

    for (mut transform, target, mut grounded) in query.iter_mut() {
        let diff = target.y - transform.translation.y;

        if diff.abs() > 1.0 {
            let movement = diff.signum() * speed * time.delta_secs();

            if movement.abs() > diff.abs() {
                transform.translation.y = target.y;
            } else {
                transform.translation.y += movement;
            }

            grounded.0 = false;
        } else {
            transform.translation.y = target.y;

            if (transform.translation.y - ground_level).abs() < 5.0 {
                grounded.0 = true;
            }
        }
    }
}

fn return_to_ground(
    mut query: Query<(&Transform, &mut TargetPosition, &Grounded), With<Player>>,
    constants: Res<GameConstants>,
) {
    let ground_level = constants.ground_level;

    for (transform, mut target, grounded) in query.iter_mut() {
        if !grounded.0 && (transform.translation.y - target.y).abs() < 5.0 && target.y > ground_level {
            target.y = ground_level;
        }
    }
}

pub fn spawn_player(
    commands: &mut Commands,
    asset_server: &Res<AssetServer>,
    constants: &Res<GameConstants>,
) {
    commands.spawn((
        Sprite {
            image: asset_server.load("sprites/player1.png"),
            custom_size: Some(Vec2::new(200.0, constants.player_height)),
            ..default()
        },
        Transform::from_xyz(0.0, constants.ground_level, 0.0),
        Player,
        TargetPosition { x: 0.0, y: constants.ground_level },
        Grounded(true),
    ));
}
