//! Движение: `speed * dt`, диагональ, стены, скольжение, двери, `Dead`, независимость от шага.

mod common;

use std::time::Duration;

use bevy::prelude::*;
use common::*;
use streetwise::common::prelude::*;

/// Игра в `Running`, без тестовой комнаты.
fn world(frame: Duration) -> App {
    let mut app = game_app(frame);
    enter_game(&mut app);
    clear_level(&mut app);
    app
}

#[test]
fn intent_moves_by_speed_times_dt() {
    let mut app = world(millis(100));
    let mover = spawn_mover(&mut app, Vec2::ZERO, Vec2::X, 100.0, None);
    run_frames(&mut app, 5);
    let p = pos(&app, mover);
    assert!(approx(p.x, 100.0 * 0.1 * 5.0, 1e-3), "x = {}", p.x);
    assert!(approx(p.y, 0.0, 1e-5));
}

#[test]
fn diagonal_is_not_faster() {
    let mut app = world(millis(100));
    let diag = Vec2::new(1.0, 1.0).normalize();
    let straight = spawn_mover(&mut app, Vec2::new(0.0, 500.0), Vec2::X, 100.0, None);
    let diagonal = spawn_mover(&mut app, Vec2::new(0.0, -500.0), diag, 100.0, None);
    run_frames(&mut app, 10);
    let s = pos(&app, straight) - Vec2::new(0.0, 500.0);
    let d = pos(&app, diagonal) - Vec2::new(0.0, -500.0);
    assert!(approx(s.length(), d.length(), 1e-3), "{s:?} vs {d:?}");
    assert!(approx(d.length(), 100.0, 1e-2));
}

#[test]
fn unnormalized_intent_is_clamped() {
    let mut app = world(millis(100));
    let mover = spawn_mover(&mut app, Vec2::ZERO, Vec2::new(10.0, 0.0), 100.0, None);
    run_frames(&mut app, 5);
    assert!(approx(pos(&app, mover).x, 50.0, 1e-3));
}

#[test]
fn nan_intent_does_not_move() {
    let mut app = world(millis(100));
    let mover = spawn_mover(&mut app, Vec2::ZERO, Vec2::new(f32::NAN, 0.0), 100.0, None);
    run_frames(&mut app, 3);
    let p = pos(&app, mover);
    assert!(p.x == 0.0 && p.y == 0.0, "{p:?}");
}

#[test]
fn facing_updates_from_nonzero_intent() {
    let mut app = world(millis(100));
    let mover = spawn_mover(&mut app, Vec2::ZERO, Vec2::NEG_X, 100.0, None);
    app.update();
    assert_eq!(app.world().get::<Facing>(mover).unwrap().0, Vec2::NEG_X);
    app.world_mut().get_mut::<MoveIntent>(mover).unwrap().0 = Vec2::ZERO;
    app.update();
    assert_eq!(
        app.world().get::<Facing>(mover).unwrap().0,
        Vec2::NEG_X,
        "нулевое намерение Facing не меняет"
    );
}

#[test]
fn facing_updates_even_when_wall_blocks() {
    let mut app = world(millis(100));
    spawn_wall(&mut app, Vec2::new(40.0, 0.0), Vec2::splat(32.0));
    let mover = spawn_mover(&mut app, Vec2::ZERO, Vec2::X, 100.0, Some(12.0));
    run_frames(&mut app, 10);
    assert_eq!(app.world().get::<Facing>(mover).unwrap().0, Vec2::X);
}

#[test]
fn wall_blocks_movement_flush() {
    let mut app = world(millis(100));
    // Стена: x ∈ [44, 76]. Тело с половиной 12 должно встать в x = 32.
    spawn_wall(&mut app, Vec2::new(60.0, 0.0), Vec2::splat(32.0));
    let mover = spawn_mover(&mut app, Vec2::ZERO, Vec2::X, 100.0, Some(12.0));
    run_frames(&mut app, 30);
    let p = pos(&app, mover);
    assert!(approx(p.x, 32.0, 1e-2), "x = {}", p.x);
}

#[test]
fn fast_body_does_not_tunnel_through_thin_wall() {
    let mut app = world(millis(100));
    spawn_wall(&mut app, Vec2::new(100.0, 0.0), Vec2::new(4.0, 200.0));
    // 5000 ед./с × 0.1 с = 500 ед. за кадр — намного больше толщины стены.
    let mover = spawn_mover(&mut app, Vec2::ZERO, Vec2::X, 5000.0, Some(12.0));
    run_frames(&mut app, 5);
    let p = pos(&app, mover);
    assert!(p.x < 100.0, "туннелирование: x = {}", p.x);
    assert!(approx(p.x, 86.0, 1e-2), "x = {}", p.x);
}

#[test]
fn diagonal_into_wall_slides_along_it() {
    let mut app = world(millis(100));
    // Высокая стена справа: x ∈ [44, 76], y ∈ [-200, 200].
    spawn_wall(&mut app, Vec2::new(60.0, 0.0), Vec2::new(32.0, 400.0));
    let diag = Vec2::new(1.0, 1.0).normalize();
    let mover = spawn_mover(&mut app, Vec2::ZERO, diag, 100.0, Some(12.0));
    run_frames(&mut app, 20);
    let p = pos(&app, mover);
    assert!(approx(p.x, 32.0, 1e-2), "x упёрся в стену: {}", p.x);
    // y растёт на полной «диагональной» скорости по оси: 100 * 0.7071 * 0.1 за кадр.
    assert!(p.y > 50.0, "скольжение по стене: y = {}", p.y);
}

#[test]
fn sliding_along_flush_wall_keeps_full_speed() {
    let mut app = world(millis(100));
    // Тело вплотную к стене (flush) и идёт вдоль неё: не должно залипать.
    spawn_wall(&mut app, Vec2::new(60.0, 0.0), Vec2::new(32.0, 1000.0));
    let mover = spawn_mover(&mut app, Vec2::new(32.0, 0.0), Vec2::Y, 100.0, Some(12.0));
    run_frames(&mut app, 10);
    let p = pos(&app, mover);
    assert!(approx(p.y, 100.0, 1e-2), "y = {}", p.y);
    assert!(approx(p.x, 32.0, 1e-3));
}

#[test]
fn does_not_catch_on_seam_between_adjacent_tiles() {
    let mut app = world(millis(100));
    // Ряд тайлов-стен: стык на y = 16. Идём вдоль стены по оси Y сквозь стык.
    for i in -5..5 {
        spawn_wall(
            &mut app,
            Vec2::new(60.0, 16.0 + i as f32 * 32.0),
            Vec2::splat(32.0),
        );
    }
    let mover = spawn_mover(
        &mut app,
        Vec2::new(32.0, -100.0),
        Vec2::Y,
        100.0,
        Some(12.0),
    );
    run_frames(&mut app, 20);
    let p = pos(&app, mover);
    assert!(
        approx(p.y, -100.0 + 200.0, 1e-2),
        "залипание на стыке: y = {}",
        p.y
    );
}

#[test]
fn body_stuck_inside_wall_can_leave() {
    let mut app = world(millis(100));
    spawn_wall(&mut app, Vec2::ZERO, Vec2::splat(32.0));
    // Тело центром внутри стены; идёт вправо — должно выйти, а не быть запертым.
    let mover = spawn_mover(&mut app, Vec2::new(10.0, 0.0), Vec2::X, 100.0, Some(12.0));
    run_frames(&mut app, 5);
    let p = pos(&app, mover);
    assert!(approx(p.x, 10.0 + 50.0, 1e-2), "x = {}", p.x);
}

#[test]
fn closed_door_blocks_open_door_does_not() {
    let mut app = world(millis(100));
    let door = spawn_door(&mut app, Vec2::new(60.0, 0.0), Vec2::splat(32.0), false);
    let mover = spawn_mover(&mut app, Vec2::ZERO, Vec2::X, 100.0, Some(12.0));
    run_frames(&mut app, 15);
    assert!(
        approx(pos(&app, mover).x, 32.0, 1e-2),
        "закрытая дверь блокирует"
    );

    app.world_mut().get_mut::<Door>(door).unwrap().open = true;
    run_frames(&mut app, 15);
    assert!(pos(&app, mover).x > 100.0, "открытая дверь пропускает");
}

#[test]
fn door_closing_again_blocks_again() {
    let mut app = world(millis(100));
    let door = spawn_door(&mut app, Vec2::new(60.0, 0.0), Vec2::splat(32.0), true);
    let mover = spawn_mover(
        &mut app,
        Vec2::new(200.0, 0.0),
        Vec2::NEG_X,
        100.0,
        Some(12.0),
    );
    // Закрываем дверь до того, как тело дошло до неё.
    app.world_mut().get_mut::<Door>(door).unwrap().open = false;
    run_frames(&mut app, 30);
    // Стена-дверь: x ∈ [44, 76]; тело (половина 12) встаёт при x = 88.
    assert!(approx(pos(&app, mover).x, 88.0, 1e-2));
}

#[test]
fn dead_entity_does_not_move() {
    let mut app = world(millis(100));
    let mover = spawn_mover(&mut app, Vec2::ZERO, Vec2::X, 100.0, None);
    app.world_mut().entity_mut(mover).insert(Dead);
    run_frames(&mut app, 5);
    assert_eq!(pos(&app, mover), Vec2::ZERO);
}

#[test]
fn body_does_not_collide_with_itself_or_other_movers() {
    let mut app = world(millis(100));
    let a = spawn_mover(&mut app, Vec2::ZERO, Vec2::X, 100.0, Some(12.0));
    // Другое двигающееся тело на пути — не твёрдое (столкновения тел между собой — расширение).
    spawn_mover(
        &mut app,
        Vec2::new(30.0, 0.0),
        Vec2::ZERO,
        100.0,
        Some(12.0),
    );
    run_frames(&mut app, 5);
    assert!(approx(pos(&app, a).x, 50.0, 1e-3));
}

/// Финальная позиция при движении на `total_ms` мс шагами по `step_ms`.
fn final_x(step_ms: u64, total_ms: u64, with_wall: bool) -> f32 {
    let mut app = world(millis(step_ms));
    if with_wall {
        spawn_wall(&mut app, Vec2::new(60.0, 0.0), Vec2::splat(32.0));
    }
    let mover = spawn_mover(&mut app, Vec2::ZERO, Vec2::X, 100.0, Some(12.0));
    run_frames(&mut app, (total_ms / step_ms) as usize);
    pos(&app, mover).x
}

#[test]
fn free_movement_is_independent_of_time_step() {
    // Шаги ≤ 250 мс: `Time<Virtual>` клампит дельту до max_delta = 250 мс.
    let reference = final_x(10, 1000, false);
    assert!(approx(reference, 100.0, 1e-2), "{reference}");
    for step in [5, 20, 50, 100, 250] {
        let x = final_x(step, 1000, false);
        assert!(
            approx(x, reference, 0.05),
            "шаг {step} мс: {x} vs {reference}"
        );
    }
}

#[test]
fn wall_stop_is_independent_of_time_step() {
    for step in [5, 16, 50, 100, 250] {
        let x = final_x(step, 2000, true);
        assert!(approx(x, 32.0, 1e-2), "шаг {step} мс: x = {x}");
    }
}

#[test]
fn player_is_blocked_by_wall() {
    let mut app = game_app(millis(50));
    enter_game(&mut app);
    clear_level(&mut app);
    let player = player(&mut app);
    set_pos(&mut app, player, Vec2::ZERO);
    // Стена: x ∈ [44, 76]; игрок (половина 12) встаёт в x = 32.
    spawn_wall(&mut app, Vec2::new(60.0, 0.0), Vec2::splat(32.0));
    press(&mut app, KeyCode::KeyD);
    run_frames(&mut app, 40);
    assert!(approx(pos(&app, player).x, 32.0, 1e-2));
}
