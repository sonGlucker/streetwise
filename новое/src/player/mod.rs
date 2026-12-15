//! Модуль `player` — сборка игрока и логика, специфичная только для него.
//! Владелец: разработчик движения (спавн), разработчик взаимодействий (запросы).

use bevy::prelude::*;

use crate::common::prelude::*;

pub struct PlayerPlugin;

impl Plugin for PlayerPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            OnEnter(GameState::InGame),
            spawn_player.in_set(EnterGameSet::Spawn),
        )
        .add_systems(Update, player_requests.in_set(GameSet::Intent))
        .add_observer(teleport_player_to_spawn);
    }
}

/// Игрок с физическим телом (AABB-коллайдер, ADR 0003). Спавнится в текущей
/// `PlayerSpawnPoint` (до появления уровня — начало координат). Удаляется при выходе из
/// `InGame`; `LevelEntity` не получает.
fn spawn_player(mut commands: Commands, spawn: Res<PlayerSpawnPoint>) {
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
        Collider::from_size(Vec2::splat(PLAYER_SIZE)),
        // z = 2: поверх стен (0) и дверей (1).
        Transform::from_translation(spawn.0.extend(2.0)),
    ));
}

/// Уровень записал `PlayerSpawnPoint` и сообщил `LevelGenerated`: ставим игрока в точку
/// спавна. Камера снапнется сама (подписана на то же событие).
fn teleport_player_to_spawn(
    _generated: On<LevelGenerated>,
    spawn: Res<PlayerSpawnPoint>,
    mut players: Query<&mut Transform, With<Player>>,
) {
    for mut transform in &mut players {
        transform.translation.x = spawn.0.x;
        transform.translation.y = spawn.0.y;
    }
}

/// ЗАГЛУШКА. Наполняет: разработчик предметов и взаимодействий.
/// Из ввода игрока формирует `InteractRequest` и `UseItemRequest`.
fn player_requests() {}
