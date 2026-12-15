//! Буферизованные сообщения (`Message`): читаются пачкой в системах.
//! Писать: `MessageWriter<T>`, читать: `MessageReader<T>`.

use bevy::prelude::*;

/// Запрос на нанесение урона. Пишут: бой, окружение, предметы. Читает: `combat`.
#[derive(Message, Debug, Clone, Copy)]
pub struct DamageMessage {
    pub target: Entity,
    pub amount: f32,
    pub source: Option<Entity>,
}

/// Актор хочет взаимодействовать с целью. Пишет: `player`/`ai`. Читает: `interaction`.
#[derive(Message, Debug, Clone, Copy)]
pub struct InteractRequest {
    pub actor: Entity,
    pub target: Entity,
}

/// Актор хочет использовать предмет из слота инвентаря. Пишет: `player`/`ai`. Читает: `items`.
#[derive(Message, Debug, Clone, Copy)]
pub struct UseItemRequest {
    pub actor: Entity,
    pub slot: usize,
}

/// Шум в точке мира. Пишут: движение, бой, предметы. Читает: `ai`.
#[derive(Message, Debug, Clone, Copy)]
pub struct NoiseMessage {
    pub pos: Vec2,
    pub loudness: f32,
    pub source: Option<Entity>,
}
