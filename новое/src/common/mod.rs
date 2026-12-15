//! Контракты проекта: ВСЕ типы, общие для нескольких модулей.
//! Описание каждого типа — в `docs/CONTRACTS.md`.

pub mod collision;
pub mod components;
pub mod consts;
pub mod events;
pub mod messages;
pub mod resources;
pub mod run;
pub mod sets;
pub mod states;

use bevy::prelude::*;

/// Удобный импорт для фича-модулей: `use crate::common::prelude::*;`
pub mod prelude {
    pub use super::CommonPlugin;
    pub use super::collision::{Aabb, RayHit, Solids};
    pub use super::components::*;
    pub use super::consts::*;
    pub use super::events::*;
    pub use super::messages::*;
    pub use super::resources::*;
    pub use super::run::SeedOverride;
    pub use super::sets::{EnterGameSet, GameSet};
    pub use super::states::*;
}

/// Вставляет общие ресурсы и регистрирует типы в `AppTypeRegistry`.
///
/// В Bevy 0.20.1 при включённой feature `reflect_auto_register` (входит в `default_app`)
/// типы с `#[derive(Reflect)]` регистрируются автоматически; явный `register_type`
/// оставлен намеренно — на платформах без авто-регистрации (wasm, `default-features = false`).
pub struct CommonPlugin;

impl Plugin for CommonPlugin {
    fn build(&self, app: &mut App) {
        use components::*;
        use resources::*;
        use states::{GameState, RunOutcome};

        app.init_resource::<GameSeed>()
            .init_resource::<LevelConfig>()
            .init_resource::<RunStats>()
            .init_resource::<run::SeedOverride>()
            .init_resource::<PlayerSpawnPoint>();

        // Порядок входа в игру: сброс забега → спавн.
        app.configure_sets(
            OnEnter(GameState::InGame),
            (sets::EnterGameSet::Reset, sets::EnterGameSet::Spawn).chain(),
        )
        .add_systems(
            OnEnter(GameState::InGame),
            run::reset_run.in_set(sets::EnterGameSet::Reset),
        )
        .add_observer(despawn_level_entity_on_exit);

        app.register_type::<Player>()
            .register_type::<Npc>()
            .register_type::<Guard>()
            .register_type::<LevelEntity>()
            .register_type::<Faction>()
            .register_type::<Dead>()
            .register_type::<Health>()
            .register_type::<MoveIntent>()
            .register_type::<MoveSpeed>()
            .register_type::<Facing>()
            .register_type::<Collider>()
            .register_type::<Wall>()
            .register_type::<Door>()
            .register_type::<Container>()
            .register_type::<InteractionKind>()
            .register_type::<Interactable>()
            .register_type::<InteractionFocus>()
            .register_type::<ItemId>()
            .register_type::<ItemKind>()
            .register_type::<ItemStack>()
            .register_type::<Inventory>()
            .register_type::<Pickup>()
            .register_type::<AiState>()
            .register_type::<Perception>()
            .register_type::<PatrolRoute>()
            .register_type::<GameSeed>()
            .register_type::<LevelConfig>()
            .register_type::<PlayerSpawnPoint>()
            .register_type::<RunStats>()
            .register_type::<RunOutcome>()
            .register_type::<run::SeedOverride>();
    }
}

/// Любая сущность с `LevelEntity` автоматически удаляется при выходе из `InGame`.
fn despawn_level_entity_on_exit(add: On<Add<components::LevelEntity>>, mut commands: Commands) {
    commands
        .entity(add.entity)
        .insert(DespawnOnExit(states::GameState::InGame));
}
