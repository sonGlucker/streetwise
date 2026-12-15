//! Модуль `interaction` — фокус и обработка взаимодействий с миром.
//! Владелец: разработчик предметов и взаимодействий.

use bevy::prelude::*;

use crate::common::prelude::*;

pub struct InteractionPlugin;

impl Plugin for InteractionPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (update_interaction_focus, handle_interact_requests)
                .chain()
                .in_set(GameSet::Interaction),
        );
    }
}

/// ЗАГЛУШКА. Наполняет: разработчик предметов и взаимодействий.
/// Выбирает ближайший `Interactable` в радиусе и пишет `InteractionFocus` игрока.
fn update_interaction_focus() {}

/// ЗАГЛУШКА. Наполняет: разработчик предметов и взаимодействий.
/// Читает `InteractRequest`; по `InteractionKind` открывает дверь, подбирает предмет
/// (триггерит `ItemPickedUp`), открывает контейнер.
fn handle_interact_requests(_requests: MessageReader<InteractRequest>) {}
