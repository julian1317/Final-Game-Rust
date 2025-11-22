use bevy::prelude::*;

mod components;
mod resources;
mod player;
mod world;
mod ui;
mod audio_commands;
mod game_states;

use resources::{AppState, GameConstants, GameScore, CommandTimer};
use player::PlayerPlugin;
use audio_commands::AudioCommandPlugin;
use ui::UIPlugin;
use game_states::GameStatePlugin;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(ImagePlugin::default_nearest()))
        .init_state::<AppState>()
        .init_resource::<GameConstants>()
        .init_resource::<GameScore>()
        .init_resource::<CommandTimer>()
        .add_plugins((
            GameStatePlugin,
            PlayerPlugin,
            AudioCommandPlugin,
            UIPlugin,
        ))
        .run();
}
