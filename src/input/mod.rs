//! Модуль `input` — чтение устройств ввода.
//! Владелец: разработчик движения и физики (клавиатура/геймпад → `MoveIntent`, `Facing`).

use bevy::prelude::*;

use crate::common::prelude::*;

pub struct GameInputPlugin;

impl Plugin for GameInputPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, read_player_input.in_set(GameSet::Input));
    }
}

/// ЗАГЛУШКА. Наполняет: разработчик движения и физики.
/// Должна писать `MoveIntent` и `Facing` сущности с `Player`. Ничего не знает о физике.
fn read_player_input() {}
