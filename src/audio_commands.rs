use bevy::prelude::*;
use crate::components::{Player, TargetPosition, Grounded};
use crate::resources::{
    CommandTimer, GameScore, AudioAssets, Direction, AppState
};

pub struct AudioCommandPlugin;

impl Plugin for AudioCommandPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, (
            generate_command_system,
            play_audio_command_system,
            check_player_input_system,
        ).chain().run_if(in_state(AppState::Playing)));
    }
}

fn generate_command_system(
    mut commands: Commands,
    mut timer: ResMut<CommandTimer>,
    mut score: ResMut<GameScore>,
    time: Res<Time>,
    audio_assets: Option<Res<AudioAssets>>,
) {
    timer.timer.tick(time.delta());

    if timer.timer.just_finished() && timer.waiting_response {
        score.points -= 10;
        println!("⏱️ ¡TIEMPO AGOTADO! -10 puntos. Total: {}", score.points);

        if let Some(assets) = audio_assets.as_ref() {
            commands.spawn(AudioPlayer::new(assets.error.clone()));
            println!(" Reproduciendo sonido de error por timeout");
        }

        timer.waiting_response = false;
        timer.current_command = None;
    }

    if timer.timer.just_finished() && !timer.waiting_response {
        let command = Direction::random();
        timer.current_command = Some(command);
        timer.waiting_response = true;
        println!("Nuevo comando: {:?}", command);
    }
}

fn play_audio_command_system(
    mut commands: Commands,
    timer: Res<CommandTimer>,
    audio_assets: Option<Res<AudioAssets>>,
) {
    if timer.timer.just_finished() && timer.waiting_response {
        if let Some(command) = timer.current_command {
            if let Some(assets) = audio_assets {
                let audio_handle = command.audio_handle(&assets);
                commands.spawn(AudioPlayer::new(audio_handle.clone()));
                println!(" Reproduciendo audio para: {:?}", command);
            } else {
                println!(" AUDIO SIMULADO: {}", command.to_string());
            }
        }
    }
}

fn check_player_input_system(
    mut commands: Commands,
    keyboard: Res<ButtonInput<KeyCode>>,
    mut timer: ResMut<CommandTimer>,
    mut score: ResMut<GameScore>,
    mut query: Query<(&Transform, &mut TargetPosition, &Grounded), With<Player>>,
    audio_assets: Option<Res<AudioAssets>>,
    _time: Res<Time>,
) {
    if !timer.waiting_response {
        return;
    }

    if let Some(command) = timer.current_command {
        let pressed_left = keyboard.just_pressed(KeyCode::KeyA) || keyboard.just_pressed(KeyCode::ArrowLeft);
        let pressed_right = keyboard.just_pressed(KeyCode::KeyD) || keyboard.just_pressed(KeyCode::ArrowRight);
        let pressed_jump = keyboard.just_pressed(KeyCode::KeyW) || keyboard.just_pressed(KeyCode::ArrowUp);

        if pressed_left || pressed_right || pressed_jump {
            let correct = match command {
                Direction::Left => pressed_left,
                Direction::Right => pressed_right,
                Direction::Jump => pressed_jump,
            };

            if correct {
                handle_correct_input(&mut commands, &mut score, &mut query, &audio_assets, command);
            } else {
                handle_incorrect_input(&mut commands, &mut score, &mut query, &audio_assets, pressed_left, pressed_right, pressed_jump);
            }

            timer.waiting_response = false;
            timer.current_command = None;
            timer.timer.reset();
        }
    }
}

fn handle_correct_input(
    commands: &mut Commands,
    score: &mut ResMut<GameScore>,
    query: &mut Query<(&Transform, &mut TargetPosition, &Grounded), With<Player>>,
    audio_assets: &Option<Res<AudioAssets>>,
    command: Direction,
) {
    score.points += 10;
    println!("\n✓ ¡Correcto! +10 puntos. Total: {}", score.points);

    if let Some(assets) = audio_assets {
        commands.spawn(AudioPlayer::new(assets.win.clone()));
        println!("🔊 Reproduciendo sonido de victoria");
    }

    for (_transform, mut target, grounded) in query.iter_mut() {
        match command {
            Direction::Left => {
                target.x -= 100.0;
                println!("→ Movimiento a la izquierda hacia X: {}", target.x);
            },
            Direction::Right => {
                target.x += 100.0;
                println!("→ Movimiento a la derecha hacia X: {}", target.x);
            },
            Direction::Jump => {
                if grounded.0 {
                    target.y += 150.0;
                    println!("→ ¡SALTANDO hacia Y: {}!", target.y);
                } else {
                    println!("→ NO puede saltar, está en el aire");
                }
            }
        }
        target.x = target.x.clamp(-350.0, 350.0);
    }
}

fn handle_incorrect_input(
    commands: &mut Commands,
    score: &mut ResMut<GameScore>,
    query: &mut Query<(&Transform, &mut TargetPosition, &Grounded), With<Player>>,
    audio_assets: &Option<Res<AudioAssets>>,
    pressed_left: bool,
    pressed_right: bool,
    pressed_jump: bool,
) {
    score.points -= 5;
    println!("✗ ¡Incorrecto! -5 puntos. Total: {}", score.points);

    if let Some(assets) = audio_assets {
        commands.spawn(AudioPlayer::new(assets.error.clone()));
        println!("🔊 Reproduciendo sonido de error");
    }

    for (_transform, mut target, grounded) in query.iter_mut() {
        if pressed_left {
            target.x -= 100.0;
            println!("→ Movimiento INCORRECTO a la izquierda hacia X: {}", target.x);
        } else if pressed_right {
            target.x += 100.0;
            println!("→ Movimiento INCORRECTO a la derecha hacia X: {}", target.x);
        } else if pressed_jump {
            if grounded.0 {
                target.y += 150.0;
                println!("→ Salto INCORRECTO hacia Y: {}!", target.y);
            }
        }
        target.x = target.x.clamp(-350.0, 350.0);
    }
}
