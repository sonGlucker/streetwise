//! Камера: снап при появлении игрока, сходимость без перелёта и дёрганья, независимость от FPS.

mod common;

use bevy::prelude::*;
use common::*;
use streetwise::common::prelude::*;

fn camera_pos(app: &mut App) -> Vec2 {
    app.world_mut()
        .query_filtered::<&Transform, With<Camera2d>>()
        .single(app.world())
        .expect("ровно одна камера")
        .translation
        .truncate()
}

/// Игра в `Running`, игрок появился в (500, 300), камера уже снапнулась.
fn game_at_spawn_point(frame_ms: u64) -> (App, Entity) {
    let mut app = game_app(millis(frame_ms));
    app.world_mut().resource_mut::<PlayerSpawnPoint>().0 = Vec2::new(500.0, 300.0);
    enter_game(&mut app);
    clear_level(&mut app);
    let player = player(&mut app);
    (app, player)
}

#[test]
fn camera_snaps_to_player_on_spawn() {
    let (mut app, player) = game_at_spawn_point(16);
    let p = pos(&app, player);
    assert_eq!(p, Vec2::new(500.0, 300.0));
    let c = camera_pos(&mut app);
    assert!(c.distance(p) < 1e-3, "камера {c:?}, игрок {p:?}");
}

#[test]
fn camera_converges_without_overshoot() {
    let (mut app, player) = game_at_spawn_point(16);
    set_pos(&mut app, player, Vec2::new(800.0, 300.0));

    let mut previous = camera_pos(&mut app).x;
    for frame in 0..400 {
        app.update();
        let x = camera_pos(&mut app).x;
        assert!(
            x >= previous - 1e-4,
            "кадр {frame}: камера пошла назад ({previous} → {x})"
        );
        assert!(x <= 800.0 + 1e-3, "кадр {frame}: перелёт ({x})");
        previous = x;
    }
    let c = camera_pos(&mut app);
    assert!(
        c.distance(Vec2::new(800.0, 300.0)) < 0.05,
        "не сошлась: {c:?}"
    );
}

#[test]
fn camera_follows_smoothly_not_instantly() {
    let (mut app, player) = game_at_spawn_point(16);
    set_pos(&mut app, player, Vec2::new(800.0, 300.0));
    app.update();
    let x = camera_pos(&mut app).x;
    assert!(
        x > 500.0 && x < 800.0,
        "за один кадр камера не прыгает в цель: {x}"
    );
}

#[test]
fn camera_is_still_when_player_is_still() {
    let (mut app, _player) = game_at_spawn_point(16);
    run_frames(&mut app, 60);
    let a = camera_pos(&mut app);
    run_frames(&mut app, 30);
    let b = camera_pos(&mut app);
    assert_eq!(a, b, "камера дрожит при неподвижном игроке");
}

#[test]
fn camera_follow_is_independent_of_frame_rate() {
    // Экспоненциальное сглаживание: за одно и то же время камера проходит одну и ту же долю.
    let reference = {
        let (mut app, player) = game_at_spawn_point(10);
        set_pos(&mut app, player, Vec2::new(800.0, 300.0));
        run_frames(&mut app, 50); // 500 мс
        camera_pos(&mut app).x
    };
    assert!(reference > 500.0 && reference < 800.0);
    for (step, frames) in [(5_u64, 100_usize), (20, 25), (50, 10), (250, 2)] {
        let (mut app, player) = game_at_spawn_point(step);
        set_pos(&mut app, player, Vec2::new(800.0, 300.0));
        run_frames(&mut app, frames);
        let x = camera_pos(&mut app).x;
        assert!(
            approx(x, reference, 0.5),
            "шаг {step} мс: {x} против эталона {reference}"
        );
    }
}

#[test]
fn camera_stays_when_there_is_no_player() {
    let (mut app, player) = game_at_spawn_point(16);
    let before = camera_pos(&mut app);
    app.world_mut().despawn(player);
    run_frames(&mut app, 10);
    assert_eq!(camera_pos(&mut app), before);
}

#[test]
fn camera_snaps_after_level_generated() {
    let (mut app, player) = game_at_spawn_point(16);
    // Уровень пишет точку спавна ДО события.
    app.world_mut().resource_mut::<PlayerSpawnPoint>().0 = Vec2::new(-1000.0, 2000.0);
    app.world_mut().trigger(LevelGenerated { seed: 1 });
    assert_eq!(
        pos(&app, player),
        Vec2::new(-1000.0, 2000.0),
        "игрок телепортирован"
    );
    app.update();
    let c = camera_pos(&mut app);
    assert!(
        c.distance(Vec2::new(-1000.0, 2000.0)) < 1e-3,
        "камера снапнулась: {c:?}"
    );
}

#[test]
fn camera_keeps_converging_while_paused() {
    // `Ui` работает на паузе: сглаживание корректно завершается.
    let (mut app, player) = game_at_spawn_point(16);
    set_pos(&mut app, player, Vec2::new(800.0, 300.0));
    app.world_mut()
        .resource_mut::<NextState<PlayState>>()
        .set(PlayState::Paused);
    run_frames(&mut app, 300);
    assert_eq!(
        *app.world().resource::<State<PlayState>>().get(),
        PlayState::Paused
    );
    let c = camera_pos(&mut app);
    assert!(c.distance(Vec2::new(800.0, 300.0)) < 0.05, "{c:?}");
}
