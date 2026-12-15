//! События-наблюдатели (`Event`): реагируют сразу через `commands.trigger(..)` и `add_observer`.

use bevy::prelude::*;

use super::components::ItemId;

/// Сущность умерла. Триггерит: `combat` (в `GameSet::Death`). Цель — `entity`.
#[derive(EntityEvent, Debug, Clone, Copy)]
pub struct Died {
    pub entity: Entity,
    pub killer: Option<Entity>,
}

/// Актор подобрал предмет. Триггерит: `items`/`interaction`.
#[derive(Event, Debug, Clone, Copy)]
pub struct ItemPickedUp {
    pub actor: Entity,
    pub item: ItemId,
    pub count: u32,
}

/// Поднята тревога. Триггерит: `ai`/`interaction`. Слушают: `ai`, `ui`.
#[derive(Event, Debug, Clone, Copy)]
pub struct AlarmRaised {
    pub pos: Vec2,
    pub source: Option<Entity>,
}

/// Уровень сгенерирован. Триггерит: `level`. Слушают: `ai`, `items`, `camera`.
#[derive(Event, Debug, Clone, Copy)]
pub struct LevelGenerated {
    pub seed: u64,
}
