//! Модуль `items` — данные предметов, инвентарь, использование.
//! Владелец: разработчик предметов и взаимодействий.

use bevy::prelude::*;

use crate::common::prelude::*;

pub struct ItemsPlugin;

impl Plugin for ItemsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            handle_use_item_requests.in_set(GameSet::Interaction),
        )
        .add_observer(on_item_picked_up);
    }
}

/// ЗАГЛУШКА. Наполняет: разработчик предметов и взаимодействий.
/// Читает `UseItemRequest`, меняет `Inventory`, пишет `DamageMessage`/`NoiseMessage` и т. п.
fn handle_use_item_requests(_requests: MessageReader<UseItemRequest>) {}

/// ЗАГЛУШКА наблюдателя. Наполняет: разработчик предметов (обновление `RunStats`, звуки).
fn on_item_picked_up(_event: On<ItemPickedUp>) {}
