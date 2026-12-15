//! ВРЕМЕННО (вместе с `movement/test_room.rs`): удалить при замене комнаты уровнем этапа 3.
//! Проверяет, что тестовая комната спавнится с коллайдерами, дверь блокирует/пропускает,
//! комната очищается при выходе из `InGame`.

mod common;

use bevy::{color::Alpha, prelude::*};
use common::*;
use streetwise::common::prelude::*;

fn count<F: bevy::ecs::query::QueryFilter>(app: &mut App) -> usize {
    app.world_mut()
        .query_filtered::<Entity, F>()
        .iter(app.world())
        .count()
}

#[test]
fn test_room_spawns_walls_with_colliders_and_one_closed_door() {
    let mut app = game_app(millis(50));
    enter_game(&mut app);

    // Периметр 13×9 тайлов: 2·13 + 2·9 − 4 = 40 клеток, одна из них — дверь.
    assert_eq!(count::<With<Wall>>(&mut app), 39);
    assert_eq!(count::<With<Door>>(&mut app), 1);
    assert_eq!(count::<(With<Wall>, With<Collider>)>(&mut app), 39);
    assert_eq!(count::<(With<Door>, With<Collider>)>(&mut app), 1);
    assert_eq!(count::<(With<Wall>, With<LevelEntity>)>(&mut app), 39);

    let door = app
        .world_mut()
        .query::<&Door>()
        .single(app.world())
        .copied()
        .unwrap();
    assert!(!door.open, "дверь изначально закрыта");

    let half = app
        .world_mut()
        .query_filtered::<&Collider, With<Wall>>()
        .iter(app.world())
        .next()
        .unwrap()
        .half_extents;
    assert_eq!(half, Vec2::splat(TILE_SIZE * 0.5));
}

#[test]
fn player_spawns_inside_room_at_spawn_point() {
    let mut app = game_app(millis(50));
    enter_game(&mut app);
    let player = player(&mut app);
    assert_eq!(pos(&app, player), Vec2::ZERO);
    assert!(app.world().get::<Collider>(player).is_some());
    assert!(
        app.world().get::<LevelEntity>(player).is_none(),
        "игрок — не LevelEntity"
    );
}

#[test]
fn closed_door_blocks_player_and_open_door_lets_through() {
    let mut app = game_app(millis(50));
    enter_game(&mut app);
    let player = player(&mut app);

    press(&mut app, KeyCode::KeyW);
    run_frames(&mut app, 30); // 30 × 8 ед. = 240 ед. — больше, чем до двери.
    // Дверь на y = 128: нижняя грань 112; игрок (половина 12) встаёт в y = 100.
    let p = pos(&app, player);
    assert!(
        approx(p.y, 100.0, 1e-2),
        "закрытая дверь блокирует: y = {}",
        p.y
    );
    assert!(approx(p.x, 0.0, 1e-3));

    let door = app
        .world_mut()
        .query_filtered::<Entity, With<Door>>()
        .single(app.world())
        .unwrap();
    app.world_mut().get_mut::<Door>(door).unwrap().open = true;
    run_frames(&mut app, 10);
    assert!(pos(&app, player).y > 140.0, "открытая дверь пропускает");
}

#[test]
fn door_toggle_key_flips_door_and_repaints_it() {
    let mut app = game_app(millis(50));
    enter_game(&mut app);
    let door = app
        .world_mut()
        .query_filtered::<Entity, With<Door>>()
        .single(app.world())
        .unwrap();
    let closed_alpha = app.world().get::<Sprite>(door).unwrap().color.alpha();

    press(&mut app, KeyCode::KeyT);
    app.update();
    release(&mut app, KeyCode::KeyT);
    // В тестах без `InputPlugin` `just_pressed` сбрасываем вручную.
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .clear();
    app.update();

    assert!(app.world().get::<Door>(door).unwrap().open);
    let open_alpha = app.world().get::<Sprite>(door).unwrap().color.alpha();
    assert!(open_alpha < closed_alpha, "открытая дверь прозрачнее");
}

#[test]
fn test_room_is_cleared_when_leaving_game() {
    let mut app = game_app(millis(50));
    enter_game(&mut app);
    assert!(count::<With<LevelEntity>>(&mut app) > 0);

    app.world_mut()
        .resource_mut::<NextState<GameState>>()
        .set(GameState::GameOver);
    app.update();
    app.update();
    assert_eq!(count::<With<LevelEntity>>(&mut app), 0);
    assert_eq!(count::<With<Wall>>(&mut app), 0);
    assert_eq!(count::<With<Player>>(&mut app), 0);
}
