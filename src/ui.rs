use bevy::prelude::*;
use crate::components::{MenuUI, GameUI, PauseUI, ScoreText, CommandText};
use crate::resources::{GameScore, CommandTimer, AppState};

pub struct UIPlugin;

impl Plugin for UIPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, (
            update_score_display,
            update_command_display,
        ).run_if(in_state(AppState::Playing)));
    }
}

fn update_score_display(
    score: Res<GameScore>,
    mut query: Query<&mut Text, With<ScoreText>>,
) {
    for mut text in query.iter_mut() {
        **text = format!("Puntos: {}", score.points);
    }
}

fn update_command_display(
    timer: Res<CommandTimer>,
    mut query: Query<&mut Text, With<CommandText>>,
) {
    for mut text in query.iter_mut() {
        if let Some(command) = timer.current_command {
            **text = format!("COMANDO: {}", command.to_string());
        } else {
            **text = "Generando...".to_string();
        }
    }
}

pub fn spawn_menu_ui(commands: &mut Commands) {
    commands.spawn((
        Text::new("JUEGO DE COMANDOS DE AUDIO\n\n\
                   INSTRUCCIONES:\n\
                   - Aparecerá un comando en pantalla\n\
                   - Presiona la tecla correcta:\n\
                   - A = Izquierda\n\
                   - D = Derecha\n\
                   - W = Saltar\n\n\
                   Presiona ESPACIO para comenzar"),
        TextFont {
            font_size: 30.0,
            ..default()
        },
        TextColor(Color::WHITE),
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(50.0),
            top: Val::Px(100.0),
            ..default()
        },
        MenuUI,
    ));
}

pub fn spawn_pause_ui(commands: &mut Commands) {
    commands.spawn((
        Text::new("PAUSA\n\n\
                   Presiona R para continuar\n\
                   Presiona Q para salir al menú"),
        TextFont {
            font_size: 40.0,
            ..default()
        },
        TextColor(Color::WHITE),
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(200.0),
            top: Val::Px(200.0),
            ..default()
        },
        PauseUI,
    ));
}

pub fn spawn_game_ui(commands: &mut Commands) {
    commands.spawn((
        Text::new("Puntos: 0"),
        TextFont {
            font_size: 40.0,
            ..default()
        },
        TextColor(Color::WHITE),
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(20.0),
            top: Val::Px(20.0),
            ..default()
        },
        ScoreText,
        GameUI,
    ));

    commands.spawn((
        Text::new("Preparate..."),
        TextFont {
            font_size: 50.0,
            ..default()
        },
        TextColor(Color::srgb(1.0, 1.0, 0.0)),
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(20.0),
            top: Val::Px(80.0),
            ..default()
        },
        CommandText,
        GameUI,
    ));

    commands.spawn((
        Text::new("Presiona ESC para pausar"),
        TextFont {
            font_size: 20.0,
            ..default()
        },
        TextColor(Color::srgb(0.7, 0.7, 0.7)),
        Node {
            position_type: PositionType::Absolute,
            right: Val::Px(20.0),
            top: Val::Px(20.0),
            ..default()
        },
        GameUI,
    ));
}
