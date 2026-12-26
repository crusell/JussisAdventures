//! Shared foundations: game states, configuration files and small maths tools.

pub mod config;
pub mod math;

use bevy::prelude::*;

/// Where we are in the game.
#[derive(States, Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum GameState {
    #[default]
    Playing,
    Paused,
    Victory,
}

/// Sent when the player wants to begin the world again.
#[derive(Message)]
pub struct RestartWorld;

pub struct CorePlugin;

impl Plugin for CorePlugin {
    fn build(&self, app: &mut App) {
        app.init_state::<GameState>()
            .add_message::<RestartWorld>()
            .add_systems(Update, restart_resumes_play);
    }
}

fn restart_resumes_play(
    mut restarts: MessageReader<RestartWorld>,
    mut next: ResMut<NextState<GameState>>,
) {
    if restarts.read().count() > 0 {
        next.set(GameState::Playing);
    }
}
