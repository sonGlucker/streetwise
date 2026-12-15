//! Общие помощники headless-тестов этапа 2. Подключается как `mod common;`.
#![allow(dead_code)]

use std::time::Duration;

use bevy::{prelude::*, state::app::StatesPlugin, time::TimeUpdateStrategy};
use streetwise::{GamePlugin, common::prelude::*};

/// Приложение с ручным шагом времени: каждый `app.update()` двигает часы ровно на `frame`.
/// Первый `update` часы только инициализирует (дельта 0). `Time::DEFAULT_MAX_DELTA` = 250 мс:
/// шаги больше клампятся, поэтому в тестах шаг ≤ 250 мс.
pub fn game_app(frame: Duration) -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, StatesPlugin))
        .init_resource::<ButtonInput<KeyCode>>()
        .insert_resource(TimeUpdateStrategy::ManualDuration(frame))
        .add_plugins(GamePlugin);
    app
}

pub fn millis(ms: u64) -> Duration {
    Duration::from_millis(ms)
}

/// Boot → … → MainMenu → InGame (минуя клавишу Enter).
pub fn enter_game(app: &mut App) {
    for _ in 0..5 {
        app.update();
    }
    app.world_mut()
        .resource_mut::<NextState<GameState>>()
        .set(GameState::InGame);
    app.update();
    app.update();
}

/// Удалить все `LevelEntity` (изоляция от временной тестовой комнаты).
pub fn clear_level(app: &mut App) {
    let level: Vec<Entity> = app
        .world_mut()
        .query_filtered::<Entity, With<LevelEntity>>()
        .iter(app.world())
        .collect();
    for entity in level {
        app.world_mut().despawn(entity);
    }
    app.update();
}

/// Единственный игрок.
pub fn player(app: &mut App) -> Entity {
    app.world_mut()
        .query_filtered::<Entity, With<Player>>()
        .single(app.world())
        .expect("ровно один игрок")
}

pub fn pos(app: &App, entity: Entity) -> Vec2 {
    app.world()
        .get::<Transform>(entity)
        .expect("у сущности есть Transform")
        .translation
        .truncate()
}

pub fn set_pos(app: &mut App, entity: Entity, position: Vec2) {
    let mut transform = app
        .world_mut()
        .get_mut::<Transform>(entity)
        .expect("у сущности есть Transform");
    transform.translation.x = position.x;
    transform.translation.y = position.y;
}

/// Тело, которое двигает `MoveIntent` (как ИИ): без `Player`. `half` — `None` → без коллайдера.
pub fn spawn_mover(
    app: &mut App,
    position: Vec2,
    intent: Vec2,
    speed: f32,
    half: Option<f32>,
) -> Entity {
    let mut entity = app.world_mut().spawn((
        MoveIntent(intent),
        MoveSpeed(speed),
        Facing::default(),
        Transform::from_translation(position.extend(0.0)),
    ));
    if let Some(half) = half {
        entity.insert(Collider {
            half_extents: Vec2::splat(half),
        });
    }
    entity.id()
}

pub fn spawn_wall(app: &mut App, center: Vec2, size: Vec2) -> Entity {
    app.world_mut()
        .spawn((
            Wall,
            Collider::from_size(size),
            Transform::from_translation(center.extend(0.0)),
        ))
        .id()
}

pub fn spawn_door(app: &mut App, center: Vec2, size: Vec2, open: bool) -> Entity {
    app.world_mut()
        .spawn((
            Door { open },
            Collider::from_size(size),
            Transform::from_translation(center.extend(0.0)),
        ))
        .id()
}

pub fn run_frames(app: &mut App, frames: usize) {
    for _ in 0..frames {
        app.update();
    }
}

pub fn press(app: &mut App, key: KeyCode) {
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(key);
}

pub fn release(app: &mut App, key: KeyCode) {
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .release(key);
}

pub fn approx(a: f32, b: f32, tolerance: f32) -> bool {
    (a - b).abs() <= tolerance
}
