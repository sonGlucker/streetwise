//! Общие компоненты — контракты между модулями. Расширять можно, менять — только через
//! `docs/CHANGE_REQUESTS.md`.

use bevy::prelude::*;

use super::consts::{INVENTORY_SLOTS, TILE_SIZE};

// ---------------------------------------------------------------- маркеры

#[derive(Component, Reflect, Debug, Default, Clone, Copy)]
#[reflect(Component, Default)]
pub struct Player;

#[derive(Component, Reflect, Debug, Default, Clone, Copy)]
#[reflect(Component, Default)]
pub struct Npc;

/// Охранник. Автоматически получает `Npc`.
#[derive(Component, Reflect, Debug, Default, Clone, Copy)]
#[reflect(Component, Default)]
#[require(Npc)]
pub struct Guard;

/// Сущность принадлежит уровню. При добавлении автоматически получает
/// `DespawnOnExit(GameState::InGame)` (observer в `CommonPlugin`) — вручную не нужно.
/// Игрок — не часть уровня и этот маркер не получает.
#[derive(Component, Reflect, Debug, Default, Clone, Copy)]
#[reflect(Component, Default)]
pub struct LevelEntity;

#[derive(Component, Reflect, Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[reflect(Component, Default)]
pub enum Faction {
    Player,
    Guards,
    #[default]
    Civilians,
    Hostile,
}

impl Faction {
    /// ЕДИНСТВЕННОЕ правило «кто кого считает врагом» (базовые отношения). Симметрично.
    /// `ai` и `combat` обязаны использовать его, а не писать свои таблицы.
    ///
    /// `Hostile` враждебна всем, кроме `Hostile`; остальные фракции между собой
    /// нейтральны. Динамическая вражда (охрана, спровоцированная тревогой) в базовое
    /// правило не входит: её решает `ai` по `AlarmRaised`/`AiState`.
    pub fn is_hostile_to(self, other: Faction) -> bool {
        match (self, other) {
            (Faction::Hostile, Faction::Hostile) => false,
            (Faction::Hostile, _) | (_, Faction::Hostile) => true,
            _ => false,
        }
    }
}

/// Сущность мертва. Ставит `combat` в `GameSet::Death` (вместе с одноразовым `Died`).
/// Все системы движения, ИИ, взаимодействия и нанесения урона фильтруют `Without<Dead>`.
/// `Player` с `Dead` не удаляется (нужен экрану GameOver); остальные удаляет `combat`.
#[derive(Component, Reflect, Debug, Default, Clone, Copy)]
#[reflect(Component, Default)]
pub struct Dead;

#[derive(Component, Reflect, Debug, Clone, Copy, PartialEq)]
#[reflect(Component)]
pub struct Health {
    pub current: f32,
    pub max: f32,
}

impl Health {
    pub fn new(max: f32) -> Self {
        Self { current: max, max }
    }

    pub fn is_dead(&self) -> bool {
        self.current <= 0.0
    }
}

// ---------------------------------------------------------------- движение

/// Желаемое направление/скорость движения (нормированный или нулевой вектор).
/// Пишут: ввод и ИИ. Читает: `movement`.
#[derive(Component, Reflect, Debug, Default, Clone, Copy, PartialEq)]
#[reflect(Component, Default)]
pub struct MoveIntent(pub Vec2);

#[derive(Component, Reflect, Debug, Clone, Copy, PartialEq)]
#[reflect(Component)]
pub struct MoveSpeed(pub f32);

/// Направление взгляда (единичный вектор).
#[derive(Component, Reflect, Debug, Clone, Copy, PartialEq)]
#[reflect(Component, Default)]
pub struct Facing(pub Vec2);

impl Default for Facing {
    fn default() -> Self {
        Self(Vec2::Y)
    }
}

// ---------------------------------------------------------------- мир

/// AABB-коллайдер. Центр — `Transform.translation`, оси не вращаются (поворот и масштаб
/// `Transform` игнорируются). Сущность должна быть корневой (без `ChildOf`): позиция читается
/// из `Transform`, а не из `GlobalTransform`. Сам `Collider` ничего не блокирует: стеной его
/// делают `Wall`/`Door`, двигающимся телом — `MoveIntent` + `MoveSpeed` (ADR 0003).
#[derive(Component, Reflect, Debug, Clone, Copy, PartialEq)]
#[reflect(Component, Default)]
#[require(Transform)]
pub struct Collider {
    /// Половина размера по каждой оси (мировые единицы).
    pub half_extents: Vec2,
}

impl Collider {
    /// Коллайдер по полному размеру (ширина, высота).
    pub fn from_size(size: Vec2) -> Self {
        Self {
            half_extents: size * 0.5,
        }
    }
}

/// По умолчанию — один тайл.
impl Default for Collider {
    fn default() -> Self {
        Self::from_size(Vec2::splat(TILE_SIZE))
    }
}

/// Стена: непроходима всегда. Коллайдер добавляется сам (`#[require(Collider)]`, по умолчанию —
/// тайл); нестандартный размер — явный `Collider::from_size(..)` при спавне (CR-0001).
#[derive(Component, Reflect, Debug, Default, Clone, Copy)]
#[reflect(Component, Default)]
#[require(Collider)]
pub struct Wall;

/// Дверь. Непроходима при `open == false`, при `open == true` не мешает ни ходьбе, ни лучам.
/// `Collider` — форма ЗАКРЫТОЙ двери (`#[require(Collider)]`, по умолчанию — тайл; CR-0001).
#[derive(Component, Reflect, Debug, Default, Clone, Copy)]
#[reflect(Component, Default)]
#[require(Collider)]
pub struct Door {
    pub open: bool,
}

#[derive(Component, Reflect, Debug, Default, Clone, Copy)]
#[reflect(Component, Default)]
pub struct Container;

// ---------------------------------------------------------------- взаимодействие

#[derive(Reflect, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum InteractionKind {
    PickUp,
    ToggleDoor,
    OpenContainer,
    Talk,
}

#[derive(Component, Reflect, Debug, Clone, Copy, PartialEq)]
#[reflect(Component)]
pub struct Interactable {
    pub kind: InteractionKind,
    pub range: f32,
}

/// На игроке: текущая цель взаимодействия. Пишет `interaction`, читают `player`/`ui`.
#[derive(Component, Reflect, Debug, Default, Clone, Copy, PartialEq, Eq)]
#[reflect(Component, Default)]
pub struct InteractionFocus(pub Option<Entity>);

// ---------------------------------------------------------------- предметы

#[derive(Reflect, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ItemId(pub u32);

/// Грубая категория предмета. Данные конкретных предметов — открытый вопрос (ADR 0001).
#[derive(Reflect, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ItemKind {
    Weapon,
    Tool,
    Consumable,
    Key,
    Misc,
}

/// Стопка предметов. Как компонент висит на `Pickup`-сущности в мире.
#[derive(Component, Reflect, Debug, Clone, Copy, PartialEq, Eq)]
#[reflect(Component)]
pub struct ItemStack {
    pub item: ItemId,
    pub count: u32,
}

#[derive(Component, Reflect, Debug, Clone, PartialEq)]
#[reflect(Component, Default)]
pub struct Inventory {
    pub slots: Vec<Option<ItemStack>>,
    pub selected: usize,
}

impl Inventory {
    pub fn new(slot_count: usize) -> Self {
        Self {
            slots: vec![None; slot_count],
            selected: 0,
        }
    }
}

impl Default for Inventory {
    fn default() -> Self {
        Self::new(INVENTORY_SLOTS)
    }
}

/// Маркер предмета, лежащего в мире (вместе с `ItemStack` и `Interactable`).
#[derive(Component, Reflect, Debug, Default, Clone, Copy)]
#[reflect(Component, Default)]
pub struct Pickup;

// ---------------------------------------------------------------- ИИ

#[derive(Component, Reflect, Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[reflect(Component, Default)]
pub enum AiState {
    #[default]
    Idle,
    Patrol,
    Investigate,
    Chase,
    Attack,
    Search,
    Return,
}

#[derive(Component, Reflect, Debug, Clone, Copy, PartialEq)]
#[reflect(Component)]
pub struct Perception {
    pub range: f32,
    pub fov_deg: f32,
}

#[derive(Component, Reflect, Debug, Default, Clone, PartialEq)]
#[reflect(Component, Default)]
pub struct PatrolRoute(pub Vec<Vec2>);
