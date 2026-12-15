//! Порядок выполнения систем в `Update`. Настраивается в одном месте — `GamePlugin`.
//! Специалисты вешают системы ТОЛЬКО через `.in_set(GameSet::X)`.

use bevy::prelude::*;

#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub enum GameSet {
    /// Чтение устройств ввода. Пишет `MoveIntent`/`Facing` игрока.
    Input,
    /// Превращение ввода и контекста в запросы: `InteractRequest`, `UseItemRequest`.
    Intent,
    /// Решения ИИ: читает `NoiseMessage`, зрение; пишет `AiState`, `MoveIntent`.
    Ai,
    /// Применение `MoveIntent` к миру (скорость, коллизии, `Transform`).
    Movement,
    /// Фокус взаимодействия, обработка `InteractRequest` и `UseItemRequest`, подбор предметов.
    Interaction,
    /// Обработка `DamageMessage`, атаки, изменение `Health`.
    Combat,
    /// Обнаружение смерти (`Health <= 0`), триггер `Died`.
    Death,
    /// Удаление помеченных сущностей, финализация кадра.
    Cleanup,
    /// Презентация: HUD, меню паузы, инвентарь, следование камеры.
    /// В отличие от остальных наборов работает при `GameState::InGame` в ЛЮБОМ `PlayState`
    /// (в том числе `Paused` и `InventoryOpen`). Выполняется после `Cleanup`.
    Ui,
}

/// Порядок систем `OnEnter(GameState::InGame)`: сначала сброс забега, затем спавн.
/// Системы спавна (игрок, уровень) вешаются в `EnterGameSet::Spawn`.
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub enum EnterGameSet {
    /// Сброс статистики, исхода и сида (`common::run::reset_run`).
    Reset,
    /// Спавн игрока и генерация уровня (читают уже обновлённый `GameSeed`).
    Spawn,
}
