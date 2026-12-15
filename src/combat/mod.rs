//! Модуль `combat` — урон, смерть. Владелец: разработчик боя.

use bevy::prelude::*;

use crate::common::prelude::*;

pub struct CombatPlugin;

impl Plugin for CombatPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, apply_damage.in_set(GameSet::Combat))
            .add_systems(Update, detect_death.in_set(GameSet::Death))
            .add_systems(Update, despawn_dead.in_set(GameSet::Cleanup))
            .add_observer(on_died);
    }
}

/// ЗАГЛУШКА. Наполняет: разработчик боя. Читает `DamageMessage`, уменьшает `Health`
/// (цели с `Dead` игнорировать).
fn apply_damage(_damage: MessageReader<DamageMessage>) {}

/// ЗАГЛУШКА. Наполняет: разработчик боя. Запрос `(Entity, &Health), Without<Dead>`;
/// для `Health <= 0` вставляет `Dead` и триггерит `Died` РОВНО ОДИН раз.
fn detect_death() {}

/// ЗАГЛУШКА. Наполняет: разработчик боя. Удаляет сущности с `Dead`, кроме `Player`.
fn despawn_dead() {}

/// ЗАГЛУШКА наблюдателя. Наполняет: разработчик боя (RunStats, `RunOutcome::Defeat`, дроп).
fn on_died(_event: On<Died>) {}
