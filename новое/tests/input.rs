//! Ввод: WASD/стрелки → `MoveIntent` и `Facing` игрока.

mod common;

use bevy::prelude::*;
use common::*;
use streetwise::common::prelude::*;

fn game_with_player() -> (App, Entity) {
    let mut app = game_app(millis(100));
    enter_game(&mut app);
    clear_level(&mut app);
    let player = player(&mut app);
    (app, player)
}

fn intent(app: &App, player: Entity) -> Vec2 {
    app.world().get::<MoveIntent>(player).unwrap().0
}

fn facing(app: &App, player: Entity) -> Vec2 {
    app.world().get::<Facing>(player).unwrap().0
}

#[test]
fn wasd_gives_unit_directions() {
    let cases = [
        (KeyCode::KeyW, Vec2::Y),
        (KeyCode::KeyS, Vec2::NEG_Y),
        (KeyCode::KeyD, Vec2::X),
        (KeyCode::KeyA, Vec2::NEG_X),
    ];
    for (key, expected) in cases {
        let (mut app, player) = game_with_player();
        press(&mut app, key);
        app.update();
        assert_eq!(intent(&app, player), expected, "{key:?}");
    }
}

#[test]
fn arrows_give_unit_directions() {
    let cases = [
        (KeyCode::ArrowUp, Vec2::Y),
        (KeyCode::ArrowDown, Vec2::NEG_Y),
        (KeyCode::ArrowRight, Vec2::X),
        (KeyCode::ArrowLeft, Vec2::NEG_X),
    ];
    for (key, expected) in cases {
        let (mut app, player) = game_with_player();
        press(&mut app, key);
        app.update();
        assert_eq!(intent(&app, player), expected, "{key:?}");
    }
}

#[test]
fn diagonal_is_normalized() {
    let (mut app, player) = game_with_player();
    press(&mut app, KeyCode::KeyW);
    press(&mut app, KeyCode::KeyD);
    app.update();
    let v = intent(&app, player);
    assert!(
        (v.length() - 1.0).abs() < 1e-5,
        "длина диагонали {}",
        v.length()
    );
    assert!(v.x > 0.0 && v.y > 0.0);
    assert!((v.x - v.y).abs() < 1e-5);
}

#[test]
fn opposite_keys_cancel_each_other() {
    let (mut app, player) = game_with_player();
    press(&mut app, KeyCode::KeyA);
    press(&mut app, KeyCode::KeyD);
    app.update();
    assert_eq!(intent(&app, player), Vec2::ZERO);

    // Одна ось гасится, другая остаётся.
    press(&mut app, KeyCode::KeyW);
    app.update();
    assert_eq!(intent(&app, player), Vec2::Y);
}

#[test]
fn wasd_and_arrows_do_not_add_up() {
    let (mut app, player) = game_with_player();
    press(&mut app, KeyCode::KeyD);
    press(&mut app, KeyCode::ArrowRight);
    app.update();
    assert_eq!(intent(&app, player), Vec2::X);
}

#[test]
fn facing_follows_last_nonzero_direction_and_is_kept_on_release() {
    let (mut app, player) = game_with_player();
    assert_eq!(facing(&app, player), Vec2::Y, "по умолчанию Facing = Y");

    press(&mut app, KeyCode::KeyA);
    app.update();
    assert_eq!(facing(&app, player), Vec2::NEG_X);

    release(&mut app, KeyCode::KeyA);
    app.update();
    assert_eq!(intent(&app, player), Vec2::ZERO);
    assert_eq!(facing(&app, player), Vec2::NEG_X, "Facing сохраняется");
}

#[test]
fn key_to_movement_end_to_end() {
    let (mut app, player) = game_with_player();
    set_pos(&mut app, player, Vec2::ZERO);
    press(&mut app, KeyCode::KeyD);
    run_frames(&mut app, 10);
    // 10 кадров по 0.1 с на скорости DEFAULT_MOVE_SPEED.
    let expected = DEFAULT_MOVE_SPEED * 0.1 * 10.0;
    let p = pos(&app, player);
    assert!(
        approx(p.x, expected, 0.01),
        "x = {}, ожидали {expected}",
        p.x
    );
    assert!(approx(p.y, 0.0, 1e-4));
}

#[test]
fn dead_player_ignores_input() {
    let (mut app, player) = game_with_player();
    app.world_mut().entity_mut(player).insert(Dead);
    press(&mut app, KeyCode::KeyD);
    run_frames(&mut app, 5);
    assert_eq!(intent(&app, player), Vec2::ZERO);
    assert!(approx(pos(&app, player).x, 0.0, 1e-4));
}
