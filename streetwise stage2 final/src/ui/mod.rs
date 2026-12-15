//! Модуль `ui` — HUD, меню, экран GameOver. Владелец: разработчик UI.
//! Примечание: для кнопок не использовать `Interaction::Pressed`; см. docs/BEVY_020_NOTES.md.

use bevy::prelude::*;

use crate::common::prelude::*;

pub struct GameUiPlugin;

impl Plugin for GameUiPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, update_hud.in_set(GameSet::Ui));
    }
}

/// ЗАГЛУШКА. Наполняет: разработчик UI. Читает `Health`, `Inventory`, `InteractionFocus`.
fn update_hud() {}
