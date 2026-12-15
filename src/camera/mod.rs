//! Модуль `camera` — камера. Владелец: разработчик движения и физики.

use bevy::prelude::*;

use crate::common::prelude::*;

pub struct GameCameraPlugin;

impl Plugin for GameCameraPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_camera)
            .add_systems(Update, camera_follow_player.in_set(GameSet::Ui));
    }
}

fn spawn_camera(mut commands: Commands) {
    commands.spawn((Name::new("MainCamera"), Camera2d));
}

/// ЗАГЛУШКА. Наполняет: разработчик движения и физики. Плавное следование за `Player`.
fn camera_follow_player() {}
