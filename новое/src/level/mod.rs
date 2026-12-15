//! Модуль `level` — процедурная генерация и спавн уровня.
//! Владелец: разработчик уровней.

use bevy::prelude::*;

use crate::common::prelude::*;

pub struct LevelPlugin;

impl Plugin for LevelPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            OnEnter(GameState::InGame),
            generate_level.in_set(EnterGameSet::Spawn),
        )
        .add_observer(on_level_generated);
    }
}

/// ЗАГЛУШКА. Наполняет: разработчик уровней.
/// Читает `GameSeed` и `LevelConfig`, спавнит сущности с `LevelEntity` (`DespawnOnExit` добавится сам),
/// в конце делает `commands.trigger(LevelGenerated { seed })`.
fn generate_level() {}

/// ЗАГЛУШКА наблюдателя. Наполняет: разработчик уровней (например, расстановка спавн-точек).
fn on_level_generated(_event: On<LevelGenerated>) {}
