//! Модуль `movement` — применение `MoveIntent` к миру.
//! Владелец: разработчик движения и физики. Решение о физике — через ADR (см. adr/0001).

use bevy::prelude::*;

use crate::common::prelude::*;

pub struct MovementPlugin;

impl Plugin for MovementPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, apply_move_intent.in_set(GameSet::Movement));
    }
}

/// ЗАГЛУШКА. Наполняет: разработчик движения и физики.
/// Читает `MoveIntent` + `MoveSpeed` (сущности с `Dead` не двигать: `Without<Dead>`), двигает сущности, обновляет `Facing`,
/// при необходимости пишет `NoiseMessage` (шаги).
fn apply_move_intent() {}
