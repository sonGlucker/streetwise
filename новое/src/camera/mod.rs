//! Модуль `camera` — камера. Владелец: разработчик движения и физики.
//!
//! Камера следует за `Player` экспоненциальным сглаживанием, не зависящим от FPS. Она
//! мгновенно снапается к игроку при его появлении и после `LevelGenerated`; если игрока нет —
//! стоит на месте. Система живёт в `GameSet::Ui` (обоснование — `docs/ARCHITECTURE.md`).

use bevy::prelude::*;

use crate::common::prelude::*;

/// Скорость сглаживания, 1/с. Постоянная времени = 1/k = 0.125 с: камера проходит ~63 %
/// расстояния за 125 мс и ~95 % за 375 мс — заметное, но не вязкое запаздывание.
pub const CAMERA_FOLLOW_RATE: f32 = 8.0;

/// Расстояние до цели (ед.), ближе которого камера прыгает точно в цель — чтобы
/// экспонента не «ползла» бесконечно и камера не дрожала субпиксельно.
const CAMERA_REST_DISTANCE: f32 = 0.01;

pub struct GameCameraPlugin;

impl Plugin for GameCameraPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<CameraSnap>()
            .add_systems(Startup, spawn_camera)
            .add_systems(Update, camera_follow_player.in_set(GameSet::Ui))
            .add_observer(request_camera_snap);
    }
}

/// Запрос мгновенного снапа камеры (после `LevelGenerated`).
#[derive(Resource, Default)]
struct CameraSnap(bool);

fn spawn_camera(mut commands: Commands) {
    commands.spawn((Name::new("MainCamera"), Camera2d));
}

fn request_camera_snap(_generated: On<LevelGenerated>, mut snap: ResMut<CameraSnap>) {
    snap.0 = true;
}

/// Шаг сглаживания: доля пути к цели за `dt`. FPS-независима:
/// `(1 - e^{-k·dt1})` применённая последовательно дважды равна `(1 - e^{-k·(dt1+dt2)})`.
pub fn follow_factor(dt: f32) -> f32 {
    1.0 - (-CAMERA_FOLLOW_RATE * dt.max(0.0)).exp()
}

type FollowedPlayer = (With<Player>, Without<Camera2d>);
type FollowingCamera = (With<Camera2d>, Without<Player>);

/// Двигает камеру к игроку. Нет игрока — камера стоит. Снап: появился новый игрок
/// (другая сущность, чем в прошлый раз) или пришёл `LevelGenerated`.
fn camera_follow_player(
    time: Res<Time>,
    mut snap: ResMut<CameraSnap>,
    mut followed: Local<Option<Entity>>,
    players: Query<(Entity, &Transform), FollowedPlayer>,
    mut cameras: Query<&mut Transform, FollowingCamera>,
) {
    let Ok((player, player_transform)) = players.single() else {
        return;
    };
    let Ok(mut camera) = cameras.single_mut() else {
        return;
    };

    let target = player_transform.translation.truncate();
    let current = camera.translation.truncate();

    let new_player = *followed != Some(player);
    let jump = new_player || snap.0 || current.distance(target) <= CAMERA_REST_DISTANCE;
    let next = if jump {
        target
    } else {
        current + (target - current) * follow_factor(time.delta_secs())
    };
    *followed = Some(player);
    if snap.0 {
        snap.0 = false;
    }

    if next != current {
        camera.translation.x = next.x;
        camera.translation.y = next.y;
    }
}
