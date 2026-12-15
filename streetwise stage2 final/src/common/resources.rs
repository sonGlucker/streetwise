//! Общие ресурсы.

use bevy::prelude::*;

/// Сид текущего забега. Единственный источник случайности для генерации уровня.
#[derive(Resource, Reflect, Debug, Clone, Copy, Default, PartialEq, Eq)]
#[reflect(Resource, Default)]
pub struct GameSeed(pub u64);

/// Параметры генерации уровня (в тайлах).
#[derive(Resource, Reflect, Debug, Clone)]
#[reflect(Resource, Default)]
pub struct LevelConfig {
    pub width: u32,
    pub height: u32,
}

impl Default for LevelConfig {
    fn default() -> Self {
        Self {
            width: 64,
            height: 48,
        }
    }
}

/// Статистика текущего забега.
#[derive(Resource, Reflect, Debug, Clone, Default)]
#[reflect(Resource, Default)]
pub struct RunStats {
    pub kills: u32,
    pub items_picked_up: u32,
    pub alarms_raised: u32,
    pub elapsed_secs: f32,
}

/// Куда ставить игрока. Пишет `level` (через `ResMut`) ДО триггера `LevelGenerated`,
/// читает `player` (спавн и телепорт на `LevelGenerated`). По умолчанию — начало координат.
#[derive(Resource, Reflect, Debug, Clone, Copy, Default, PartialEq)]
#[reflect(Resource, Default)]
pub struct PlayerSpawnPoint(pub Vec2);
