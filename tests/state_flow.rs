//! Headless-тесты графа состояний, порядка `GameSet` и базовых контрактов.

use bevy::{ecs::message::Messages, prelude::*, state::app::StatesPlugin};
use streetwise::{GamePlugin, common::prelude::*};

fn test_app() -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, StatesPlugin))
        .init_resource::<ButtonInput<KeyCode>>()
        .add_plugins(GamePlugin);
    app
}

/// Нажать клавишу на один кадр. Без `InputPlugin` сбрасываем `just_pressed` вручную.
fn tap(app: &mut App, key: KeyCode) {
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(key);
    app.update();
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .reset_all();
    // Применить переход состояния, запрошенный в этом кадре.
    app.update();
}

fn game_state(app: &App) -> GameState {
    *app.world().resource::<State<GameState>>().get()
}

fn play_state(app: &App) -> Option<PlayState> {
    app.world()
        .get_resource::<State<PlayState>>()
        .map(|s| *s.get())
}

fn enter_game(app: &mut App) {
    for _ in 0..5 {
        app.update();
    }
    tap(app, KeyCode::Enter);
}

#[test]
fn boot_reaches_main_menu_without_play_state() {
    let mut app = test_app();
    assert_eq!(game_state(&app), GameState::Boot);
    for _ in 0..5 {
        app.update();
    }
    assert_eq!(game_state(&app), GameState::MainMenu);
    assert_eq!(play_state(&app), None);
}

#[test]
fn enter_starts_game_and_play_state_exists_only_in_game() {
    let mut app = test_app();
    enter_game(&mut app);
    assert_eq!(game_state(&app), GameState::InGame);
    assert_eq!(play_state(&app), Some(PlayState::Running));

    let players = app
        .world_mut()
        .query_filtered::<Entity, With<Player>>()
        .iter(app.world())
        .count();
    assert_eq!(
        players, 1,
        "в InGame должен быть ровно один плейсхолдер-игрок"
    );

    app.world_mut()
        .resource_mut::<NextState<GameState>>()
        .set(GameState::GameOver);
    app.update();
    app.update();
    assert_eq!(game_state(&app), GameState::GameOver);
    assert_eq!(play_state(&app), None);
    let players = app
        .world_mut()
        .query_filtered::<Entity, With<Player>>()
        .iter(app.world())
        .count();
    assert_eq!(players, 0, "сущности должны удаляться при выходе из InGame");
}

#[test]
fn escape_toggles_running_and_paused() {
    let mut app = test_app();
    enter_game(&mut app);
    tap(&mut app, KeyCode::Escape);
    assert_eq!(play_state(&app), Some(PlayState::Paused));
    tap(&mut app, KeyCode::Escape);
    assert_eq!(play_state(&app), Some(PlayState::Running));
}

#[derive(Resource, Default)]
struct Ticks(u32);

#[test]
fn game_sets_run_only_while_running() {
    let mut app = test_app();
    app.init_resource::<Ticks>().add_systems(
        Update,
        (|mut t: ResMut<Ticks>| t.0 += 1).in_set(GameSet::Movement),
    );
    for _ in 0..5 {
        app.update();
    }
    assert_eq!(
        app.world().resource::<Ticks>().0,
        0,
        "вне InGame GameSet не выполняется"
    );

    tap(&mut app, KeyCode::Enter);
    let running = app.world().resource::<Ticks>().0;
    assert!(running > 0, "в Running GameSet выполняется");

    tap(&mut app, KeyCode::Escape);
    let at_pause = app.world().resource::<Ticks>().0;
    app.update();
    app.update();
    assert_eq!(
        app.world().resource::<Ticks>().0,
        at_pause,
        "в Paused GameSet не выполняется"
    );
}

#[test]
fn guard_requires_npc() {
    let mut app = test_app();
    let guard = app.world_mut().spawn(Guard).id();
    assert!(app.world().entity(guard).contains::<Npc>());
}

#[test]
fn messages_and_resources_are_registered() {
    let app = test_app();
    let w = app.world();
    assert!(w.get_resource::<Messages<DamageMessage>>().is_some());
    assert!(w.get_resource::<Messages<InteractRequest>>().is_some());
    assert!(w.get_resource::<Messages<UseItemRequest>>().is_some());
    assert!(w.get_resource::<Messages<NoiseMessage>>().is_some());
    assert!(w.get_resource::<GameSeed>().is_some());
    assert!(w.get_resource::<LevelConfig>().is_some());
    assert!(w.get_resource::<RunStats>().is_some());
}

#[derive(Resource, Default)]
struct UiTicks(u32);

#[test]
fn ui_set_runs_in_game_even_when_paused_but_not_outside() {
    let mut app = test_app();
    app.init_resource::<UiTicks>().add_systems(
        Update,
        (|mut t: ResMut<UiTicks>| t.0 += 1).in_set(GameSet::Ui),
    );
    for _ in 0..5 {
        app.update();
    }
    assert_eq!(
        app.world().resource::<UiTicks>().0,
        0,
        "вне InGame Ui не работает"
    );

    tap(&mut app, KeyCode::Enter);
    tap(&mut app, KeyCode::Escape);
    assert_eq!(play_state(&app), Some(PlayState::Paused));
    let before = app.world().resource::<UiTicks>().0;
    app.update();
    app.update();
    assert!(
        app.world().resource::<UiTicks>().0 > before,
        "на паузе Ui должен продолжать работать"
    );
}

#[test]
fn faction_hostility_is_symmetric_and_hostile_not_self_hostile() {
    let all = [
        Faction::Player,
        Faction::Guards,
        Faction::Civilians,
        Faction::Hostile,
    ];
    for a in all {
        for b in all {
            assert_eq!(a.is_hostile_to(b), b.is_hostile_to(a), "{a:?} / {b:?}");
        }
    }
    assert!(!Faction::Hostile.is_hostile_to(Faction::Hostile));
    assert!(Faction::Hostile.is_hostile_to(Faction::Player));
    assert!(Faction::Guards.is_hostile_to(Faction::Hostile));
    assert!(!Faction::Player.is_hostile_to(Faction::Guards));
}

#[test]
fn level_entity_is_despawned_when_leaving_game() {
    let mut app = test_app();
    enter_game(&mut app);
    let e = app.world_mut().spawn(LevelEntity).id();
    app.update();
    assert!(app.world().get_entity(e).is_ok());
    app.world_mut()
        .resource_mut::<NextState<GameState>>()
        .set(GameState::GameOver);
    app.update();
    app.update();
    assert!(
        app.world().get_entity(e).is_err(),
        "LevelEntity должен удаляться сам"
    );
}

#[test]
fn entering_game_resets_run_state() {
    let mut app = test_app();
    app.insert_resource(SeedOverride(Some(42)));
    app.world_mut().resource_mut::<RunStats>().kills = 5;
    app.insert_resource(RunOutcome::Defeat);
    enter_game(&mut app);
    assert_eq!(app.world().resource::<RunStats>().kills, 0);
    assert!(app.world().get_resource::<RunOutcome>().is_none());
    assert_eq!(app.world().resource::<GameSeed>().0, 42);
}
