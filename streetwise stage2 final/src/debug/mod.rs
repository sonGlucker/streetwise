//! Модуль `debug` — временные переходы состояний и отладочный текст.
//! Переходы-заглушки заменит разработчик UI (меню, пауза) — удалять только вместе с заменой.

use bevy::prelude::*;

use crate::common::prelude::*;

pub struct DebugPlugin;

impl Plugin for DebugPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_state_text).add_systems(
            Update,
            (
                boot_to_loading.run_if(in_state(GameState::Boot)),
                loading_to_menu.run_if(in_state(GameState::Loading)),
                menu_to_game.run_if(in_state(GameState::MainMenu)),
                toggle_pause.run_if(in_state(GameState::InGame)),
                update_state_text,
            ),
        );
    }
}

#[derive(Component)]
struct DebugStateText;

fn spawn_state_text(mut commands: Commands) {
    commands.spawn((
        Name::new("DebugStateText"),
        DebugStateText,
        Text::new(""),
        TextFont::from_font_size(18.0),
        TextColor(Color::WHITE),
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(8.0),
            top: Val::Px(8.0),
            ..default()
        },
    ));
}

fn boot_to_loading(mut next: ResMut<NextState<GameState>>) {
    next.set(GameState::Loading);
}

fn loading_to_menu(mut next: ResMut<NextState<GameState>>) {
    next.set(GameState::MainMenu);
}

fn menu_to_game(keys: Res<ButtonInput<KeyCode>>, mut next: ResMut<NextState<GameState>>) {
    if keys.just_pressed(KeyCode::Enter) {
        next.set(GameState::InGame);
    }
}

/// Esc: Running ↔ Paused (из InventoryOpen — назад в Running).
fn toggle_pause(
    keys: Res<ButtonInput<KeyCode>>,
    current: Option<Res<State<PlayState>>>,
    next: Option<ResMut<NextState<PlayState>>>,
) {
    if !keys.just_pressed(KeyCode::Escape) {
        return;
    }
    let (Some(current), Some(mut next)) = (current, next) else {
        return;
    };
    next.set(match current.get() {
        PlayState::Running => PlayState::Paused,
        PlayState::Paused | PlayState::InventoryOpen => PlayState::Running,
    });
}

fn update_state_text(
    game: Res<State<GameState>>,
    play: Option<Res<State<PlayState>>>,
    mut text: Single<&mut Text, With<DebugStateText>>,
) {
    let play = play.map_or_else(|| "-".to_string(), |p| format!("{:?}", p.get()));
    let hint = match game.get() {
        GameState::MainMenu => "  [Enter] start",
        GameState::InGame => "  [Esc] pause",
        _ => "",
    };
    text.0 = format!("GameState: {:?} | PlayState: {play}{hint}", game.get());
}
