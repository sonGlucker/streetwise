//! Модуль `player` — сборка игрока и логика, специфичная только для него.
//! Владелец: разработчик движения (спавн), разработчик взаимодействий (запросы).

use bevy::prelude::*;

use crate::common::prelude::*;

pub struct PlayerPlugin;

impl Plugin for PlayerPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            OnEnter(GameState::InGame),
            spawn_placeholder_player.in_set(EnterGameSet::Spawn),
        )
        .add_systems(Update, player_requests.in_set(GameSet::Intent));
    }
}

/// Плейсхолдер: цветной квадрат вместо настоящего игрока.
/// Удаляется при выходе из `InGame`. Наполняет: разработчик движения и физики
/// (добавит коллайдер/позицию спавна от уровня).
fn spawn_placeholder_player(mut commands: Commands) {
    commands.spawn((
        Name::new("Player"),
        Player,
        Faction::Player,
        Health::new(100.0),
        MoveIntent::default(),
        MoveSpeed(DEFAULT_MOVE_SPEED),
        Facing::default(),
        Inventory::default(),
        InteractionFocus::default(),
        DespawnOnExit(GameState::InGame),
        Sprite::from_color(Color::srgb(0.2, 0.6, 1.0), Vec2::splat(PLAYER_SIZE)),
        Transform::default(),
    ));
}

/// ЗАГЛУШКА. Наполняет: разработчик предметов и взаимодействий.
/// Из ввода игрока формирует `InteractRequest` и `UseItemRequest`.
fn player_requests() {}
