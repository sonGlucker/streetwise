//! Жизненный цикл забега: сброс при входе в `GameState::InGame`.

use std::time::{SystemTime, UNIX_EPOCH};

use bevy::prelude::*;

use super::resources::{GameSeed, RunStats};
use super::states::RunOutcome;

/// Если `Some(seed)` — каждый забег использует этот сид (тесты, отладка, повтор забега).
/// Если `None` (по умолчанию) — сид выбирается заново при каждом входе в `InGame`.
#[derive(Resource, Reflect, Debug, Clone, Copy, Default, PartialEq, Eq)]
#[reflect(Resource, Default)]
pub struct SeedOverride(pub Option<u64>);

/// Вызывается в `OnEnter(GameState::InGame)` в `EnterGameSet::Reset`, до спавна.
/// Обнуляет `RunStats`, убирает `RunOutcome` и задаёт `GameSeed`.
pub(super) fn reset_run(
    mut commands: Commands,
    mut stats: ResMut<RunStats>,
    mut seed: ResMut<GameSeed>,
    seed_override: Res<SeedOverride>,
) {
    *stats = RunStats::default();
    commands.remove_resource::<RunOutcome>();
    seed.0 = seed_override.0.unwrap_or_else(fresh_seed);
}

/// Сид из системного времени. На wasm `SystemTime` недоступен — задавайте `SeedOverride`.
fn fresh_seed() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos() as u64)
}
