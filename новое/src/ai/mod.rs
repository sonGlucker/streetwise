//! Модуль `ai` — поведение охраны. Владелец: разработчик ИИ.

use bevy::prelude::*;

use crate::common::prelude::*;

pub struct AiPlugin;

impl Plugin for AiPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, ai_decide.in_set(GameSet::Ai))
            .add_observer(on_alarm_raised);
    }
}

/// ЗАГЛУШКА. Наполняет: разработчик ИИ. Работает только с `Without<Dead>`;
/// «кто враг» определяет `Faction::is_hostile_to`.
/// Читает `NoiseMessage`, `Perception`, `PatrolRoute`; пишет `AiState`, `MoveIntent`,
/// `Facing`, `InteractRequest`/`DamageMessage` при атаке.
fn ai_decide(_noise: MessageReader<NoiseMessage>) {}

/// ЗАГЛУШКА наблюдателя. Наполняет: разработчик ИИ (переход охраны в `Investigate`/`Chase`).
fn on_alarm_raised(_event: On<AlarmRaised>) {}
