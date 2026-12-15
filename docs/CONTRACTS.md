# CONTRACTS

Все типы лежат в `src/common/`. «Владелец» — кто наполняет и отвечает за семантику.

## Компоненты

| Имя | Вид | Поля | Владелец | Пишет | Читает |
|---|---|---|---|---|---|
| `Player` | Component (маркер) | — | движение | `player` (спавн) | все |
| `Npc` | Component (маркер) | — | ИИ | `level`, `ai` | все |
| `Guard` | Component (маркер, `#[require(Npc)]`) | — | ИИ | `level` | `ai`, `combat` |
| `LevelEntity` | Component (маркер; сам получает `DespawnOnExit(InGame)`) | — | уровни | `level` | `common` (observer) |
| `Dead` | Component (маркер) | — | бой | `combat` (GameSet::Death) | `ai`, `movement`, `interaction`, `combat`, `ui` (фильтр `Without<Dead>`) |
| `Faction` | Component (enum) + `is_hostile_to(self, other) -> bool` | `Player, Guards, Civilians, Hostile` | бой/ИИ | `level`, `player` | `ai`, `combat` |
| `Health` | Component | `current: f32, max: f32` | бой | `combat`, `level`, `player` | `combat`, `ui`, `ai` |
| `MoveIntent` | Component | `Vec2` | движение | `input`, `ai` | `movement` |
| `MoveSpeed` | Component | `f32` | движение | `level`, `player` | `movement` |
| `Facing` | Component | `Vec2` (ед.) | движение | `input`, `movement`, `ai` | `ai`, `combat`, `ui` |
| `Wall` | Component (маркер) | — | уровни | `level` | `movement`, `ai` |
| `Door` | Component | `open: bool` | взаимодействия | `level`, `interaction` | `movement`, `ai`, `ui` |
| `Container` | Component (маркер) | — | взаимодействия | `level` | `interaction` |
| `Interactable` | Component | `kind: InteractionKind, range: f32` | взаимодействия | `level`, `items` | `interaction`, `ui` |
| `InteractionKind` | enum (поле `Interactable`) | `PickUp, ToggleDoor, OpenContainer, Talk` | взаимодействия | — | `interaction` |
| `InteractionFocus` | Component (на игроке) | `Option<Entity>` | взаимодействия | `interaction` | `player`, `ui` |
| `ItemId` | newtype | `u32` | предметы | — | все |
| `ItemKind` | enum | `Weapon, Tool, Consumable, Key, Misc` | предметы | — | `items`, `ui` |
| `ItemStack` | Component | `item: ItemId, count: u32` | предметы | `items`, `level` | `interaction`, `ui` |
| `Inventory` | Component | `slots: Vec<Option<ItemStack>>, selected: usize` | предметы | `items`, `interaction` | `ui`, `player` |
| `Pickup` | Component (маркер) | — | предметы | `level`, `items` | `interaction` |
| `AiState` | Component (enum) | `Idle, Patrol, Investigate, Chase, Attack, Search, Return` | ИИ | `ai` | `ai`, `ui` |
| `Perception` | Component | `range: f32, fov_deg: f32` | ИИ | `level` | `ai` |
| `PatrolRoute` | Component | `Vec<Vec2>` | ИИ | `level` | `ai` |

## Ресурсы

| Имя | Вид | Поля | Владелец | Пишет | Читает |
|---|---|---|---|---|---|
| `GameSeed` | Resource | `u64` | уровни | `common::run::reset_run` (при входе в `InGame`) | `level` |
| `SeedOverride` | Resource | `Option<u64>` | уровни | тесты, отладка, меню | `reset_run` |
| `LevelConfig` | Resource | `width: u32, height: u32` | уровни | меню/конфиг | `level` |
| `RunStats` | Resource | `kills, items_picked_up, alarms_raised: u32; elapsed_secs: f32` | UI | `reset_run` (обнуляет), `combat`, `items`, `ai` | `ui` |
| `RunOutcome` | Resource (enum) | `Victory, Defeat` | UI | `combat`, `level`; удаляется в `reset_run` | `ui` (GameOver) — только `Option<Res<..>>` |

## Состояния и наборы систем

| Имя | Вид | Значения | Владелец |
|---|---|---|---|
| `GameState` | States | `Boot (default), Loading, MainMenu, InGame, GameOver` | Архитектор/UI |
| `PlayState` | SubStates (`InGame`) | `Running (default), Paused, InventoryOpen` | UI |
| `GameSet` | SystemSet (`Update`) | `Input, Intent, Ai, Movement, Interaction, Combat, Death, Cleanup` (под `Running`), `Ui` (под `InGame`) | Архитектор |
| `EnterGameSet` | SystemSet (`OnEnter(InGame)`) | `Reset`, `Spawn` | Архитектор |

## Messages

| Имя | Поля | Владелец | Пишут | Читают |
|---|---|---|---|---|
| `DamageMessage` | `target: Entity, amount: f32, source: Option<Entity>` | бой | `combat`, `items`, `ai` | `combat` |
| `InteractRequest` | `actor: Entity, target: Entity` | взаимодействия | `player`, `ai` | `interaction` |
| `UseItemRequest` | `actor: Entity, slot: usize` | предметы | `player`, `ai` | `items` |
| `NoiseMessage` | `pos: Vec2, loudness: f32, source: Option<Entity>` | ИИ | `movement`, `combat`, `items` | `ai` |

## Events

| Имя | Вид | Поля | Владелец | Триггерит | Слушает |
|---|---|---|---|---|---|
| `Died` | EntityEvent (цель — `entity`) | `entity, killer: Option<Entity>` | бой | `combat` (один раз, вместе с `Dead`) | `combat`, `ai`, `ui`, `level` |
| `ItemPickedUp` | Event | `actor, item: ItemId, count: u32` | предметы | `interaction` | `items`, `ui` |
| `AlarmRaised` | Event | `pos: Vec2, source: Option<Entity>` | ИИ | `ai`, `interaction` | `ai`, `ui` |
| `LevelGenerated` | Event | `seed: u64` | уровни | `level` | `ai`, `items`, `camera` |

## Константы (`consts.rs`)
`TILE_SIZE = 32.0`, `PLAYER_SIZE = 24.0`, `DEFAULT_MOVE_SPEED = 160.0`, `DEFAULT_INTERACT_RANGE = 48.0`, `INVENTORY_SLOTS = 8`.
