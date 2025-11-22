use bevy::prelude::*;
use rand::Rng;

#[derive(Debug, Clone, Copy, Default, Eq, PartialEq, Hash, States)]
pub enum AppState {
    #[default]
    MainMenu,
    Playing,
    Paused,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Direction {
    Left,
    Right,
    Jump,
}

impl Direction {
    pub fn random() -> Self {
        match rand::thread_rng().gen_range(0..3) {
            0 => Direction::Left,
            1 => Direction::Right,
            _ => Direction::Jump,
        }
    }

    pub fn to_string(&self) -> &str {
        match self {
            Direction::Left => "IZQUIERDA (A)",
            Direction::Right => "DERECHA (D)",
            Direction::Jump => "SALTAR (W)",
        }
    }

    pub fn audio_handle<'a>(&self, assets: &'a AudioAssets) -> &'a Handle<AudioSource> {
        match self {
            Direction::Left => &assets.left,
            Direction::Right => &assets.right,
            Direction::Jump => &assets.jump,
        }
    }
}

#[derive(Resource)]
pub struct GameConstants {
    pub floor_height: f32,
    pub floor_y_position: f32,
    pub player_height: f32,
    pub ground_level: f32,
}

impl Default for GameConstants {
    fn default() -> Self {
        let floor_height = 120.0;
        let floor_y_position = -540.0 + (floor_height / 2.0);
        let player_height = 200.0;
        let ground_level = floor_y_position + (floor_height / 2.0) + (player_height / 2.0) - 30.0;

        Self {
            floor_height,
            floor_y_position,
            player_height,
            ground_level,
        }
    }
}

#[derive(Resource, Default)]
pub struct GameScore {
    pub points: i32,
}

#[derive(Resource)]
pub struct CommandTimer {
    pub timer: Timer,
    pub current_command: Option<Direction>,
    pub waiting_response: bool,
}

impl Default for CommandTimer {
    fn default() -> Self {
        Self {
            timer: Timer::from_seconds(2.0, TimerMode::Repeating),
            current_command: None,
            waiting_response: false,
        }
    }
}

#[derive(Resource)]
pub struct AudioAssets {
    pub left: Handle<AudioSource>,
    pub right: Handle<AudioSource>,
    pub jump: Handle<AudioSource>,
    pub error: Handle<AudioSource>,
    pub win: Handle<AudioSource>,
}
