use bevy::prelude::*;
use crate::components::{Player, MenuUI, GameUI, PauseUI, GameCamera};
use crate::resources::{GameScore, CommandTimer, AudioAssets, AppState};
use crate::player::spawn_player;
use crate::world::{spawn_camera, spawn_background, spawn_floor};
use crate::ui::{spawn_menu_ui, spawn_pause_ui, spawn_game_ui};

pub struct GameStatePlugin;

impl Plugin for GameStatePlugin {
    fn build(&self, app: &mut App) {
        app
            .add_systems(OnEnter(AppState::MainMenu), (setup_menu, cleanup_game))
            .add_systems(Update, menu_input.run_if(in_state(AppState::MainMenu)))
            .add_systems(OnExit(AppState::MainMenu), cleanup_menu)
            .add_systems(OnEnter(AppState::Playing), setup_game_if_needed)
            .add_systems(Update, pause_input.run_if(in_state(AppState::Playing)))
            .add_systems(OnEnter(AppState::Paused), setup_pause)
            .add_systems(Update, pause_menu_input.run_if(in_state(AppState::Paused)))
            .add_systems(OnExit(AppState::Paused), cleanup_pause);
    }
}

fn setup_menu(mut commands: Commands) {
    spawn_camera(&mut commands);
    spawn_menu_ui(&mut commands);
}

fn menu_input(
    keyboard: Res<ButtonInput<KeyCode>>,
    mut next_state: ResMut<NextState<AppState>>,
) {
    if keyboard.just_pressed(KeyCode::Space) {
        next_state.set(AppState::Playing);
    }
}

fn cleanup_menu(
    mut commands: Commands,
    menu_query: Query<Entity, With<MenuUI>>,
    camera_query: Query<Entity, With<GameCamera>>,
) {
    for entity in menu_query.iter() {
        commands.entity(entity).despawn();
    }
    for entity in camera_query.iter() {
        commands.entity(entity).despawn();
    }
}

fn setup_game_if_needed(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut score: ResMut<GameScore>,
    mut timer: ResMut<CommandTimer>,
    constants: Res<crate::resources::GameConstants>,
    player_query: Query<Entity, With<Player>>,
) {
    if player_query.is_empty() {
        score.points = 0;
        timer.current_command = None;
        timer.waiting_response = false;
        timer.timer.reset();

        commands.insert_resource(AudioAssets {
            left: asset_server.load("sounds/left.mp3"),
            right: asset_server.load("sounds/right.mp3"),
            jump: asset_server.load("sounds/jump.mp3"),
            error: asset_server.load("sounds/error.mp3"),
            win: asset_server.load("sounds/win.mp3"),
        });

        spawn_camera(&mut commands);
        spawn_background(&mut commands, &asset_server);
        spawn_floor(&mut commands, &constants);
        spawn_player(&mut commands, &asset_server, &constants);
        spawn_game_ui(&mut commands);
    }
}

fn pause_input(
    keyboard: Res<ButtonInput<KeyCode>>,
    mut next_state: ResMut<NextState<AppState>>,
) {
    if keyboard.just_pressed(KeyCode::Escape) {
        next_state.set(AppState::Paused);
    }
}

fn cleanup_game(
    mut commands: Commands,
    player_query: Query<Entity, With<Player>>,
    ui_query: Query<Entity, With<GameUI>>,
    camera_query: Query<Entity, With<GameCamera>>,
) {
    for entity in player_query.iter() {
        commands.entity(entity).despawn();
    }
    for entity in ui_query.iter() {
        commands.entity(entity).despawn();
    }
    for entity in camera_query.iter() {
        commands.entity(entity).despawn();
    }
}

fn setup_pause(mut commands: Commands) {
    spawn_pause_ui(&mut commands);
}

fn pause_menu_input(
    keyboard: Res<ButtonInput<KeyCode>>,
    mut next_state: ResMut<NextState<AppState>>,
) {
    if keyboard.just_pressed(KeyCode::KeyR) {
        next_state.set(AppState::Playing);
    } else if keyboard.just_pressed(KeyCode::KeyQ) {
        next_state.set(AppState::MainMenu);
    }
}

fn cleanup_pause(mut commands: Commands, query: Query<Entity, With<PauseUI>>) {
    for entity in query.iter() {
        commands.entity(entity).despawn();
    }
}
