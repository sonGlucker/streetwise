//! Streetwise — рабочее название 2D top-down roguelite-песочницы.
//!
//! Правило зависимостей: фича-модули импортируют ТОЛЬКО `crate::common` и собственное
//! содержимое. Весь обмен между модулями — через компоненты, ресурсы, сообщения и события
//! из `common`. См. `docs/ARCHITECTURE.md`.

pub mod ai;
pub mod camera;
pub mod combat;
pub mod common;
pub mod debug;
pub mod input;
pub mod interaction;
pub mod items;
pub mod level;
pub mod movement;
pub mod player;
pub mod ui;

use bevy::prelude::*;

use crate::common::prelude::*;

/// Корневой плагин игры. Единственное место, где настраивается порядок `GameSet`,
/// регистрируются состояния и сообщения.
pub struct GamePlugin;

impl Plugin for GamePlugin {
    fn build(&self, app: &mut App) {
        // Состояния.
        app.init_state::<GameState>().add_sub_state::<PlayState>();

        // Порядок систем. Геймплейные системы (кроме `Ui`) выполняются только в PlayState::Running.
        app.configure_sets(
            Update,
            (
                GameSet::Input,
                GameSet::Intent,
                GameSet::Ai,
                GameSet::Movement,
                GameSet::Interaction,
                GameSet::Combat,
                GameSet::Death,
                GameSet::Cleanup,
            )
                .chain()
                .run_if(in_state(PlayState::Running)),
        );
        // `Ui` не заперт под Running: работает в InGame при любом PlayState (пауза, инвентарь).
        app.configure_sets(
            Update,
            GameSet::Ui
                .after(GameSet::Cleanup)
                .run_if(in_state(GameState::InGame)),
        );

        // Буферизованные сообщения (см. docs/CONVENTIONS.md: Message vs Event).
        app.add_message::<DamageMessage>()
            .add_message::<InteractRequest>()
            .add_message::<UseItemRequest>()
            .add_message::<NoiseMessage>();

        // Контракты (ресурсы, регистрация типов) и фича-плагины.
        // Наблюдатели (`add_observer`) для `Died`, `ItemPickedUp`, `AlarmRaised`,
        // `LevelGenerated` регистрируются в плагинах владельцев (combat, items, ai, level).
        app.add_plugins((
            CommonPlugin,
            input::GameInputPlugin,
            player::PlayerPlugin,
            movement::MovementPlugin,
            camera::GameCameraPlugin,
            level::LevelPlugin,
            items::ItemsPlugin,
            interaction::InteractionPlugin,
            combat::CombatPlugin,
            ai::AiPlugin,
            ui::GameUiPlugin,
            debug::DebugPlugin,
        ));
    }
}
