//! Состояния приложения.

use bevy::prelude::*;

/// Глобальное состояние. Переходы: Boot → Loading → MainMenu → InGame → GameOver.
#[derive(States, Default, Clone, Copy, Eq, PartialEq, Hash, Debug)]
pub enum GameState {
    #[default]
    Boot,
    Loading,
    MainMenu,
    InGame,
    GameOver,
}

/// Подсостояние, существует только при `GameState::InGame`.
#[derive(SubStates, Default, Clone, Copy, Eq, PartialEq, Hash, Debug)]
#[source(GameState = GameState::InGame)]
pub enum PlayState {
    #[default]
    Running,
    Paused,
    InventoryOpen,
}

/// Исход забега для экрана `GameOver`. Вставляется ресурсом перед переходом в `GameOver`.
#[derive(Resource, Reflect, Debug, Clone, Copy, PartialEq, Eq)]
#[reflect(Resource)]
pub enum RunOutcome {
    Victory,
    Defeat,
}
