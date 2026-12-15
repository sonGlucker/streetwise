# ARCHITECTURE

Streetwise — 2D top-down roguelite-песочница (рабочее название). Один крейт: `lib.rs` (`GamePlugin`, `pub mod`) + тонкий `main.rs`.

## Карта модулей

| Модуль | Назначение | Владелец |
|---|---|---|
| `common` | ВСЕ общие типы: компоненты, ресурсы, сообщения, события, состояния, `GameSet`, `EnterGameSet`, сброс забега, константы, `collision.rs` (AABB, лучи, `Solids`) | Архитектор; `collision.rs` — движение и физика |
| `input` | чтение устройств ввода → `MoveIntent`, `Facing` | движение и физика |
| `player` | сборка игрока, запросы игрока (`InteractRequest`, `UseItemRequest`) | движение; взаимодействия |
| `movement` | применение `MoveIntent` к миру; ВРЕМЕННАЯ `test_room.rs` (заменит `level` на этапе 3) | движение и физика |
| `camera` | камера и слежение | движение и физика |
| `level` | процедурная генерация, спавн уровня | уровни |
| `items` | данные предметов, инвентарь, использование | предметы и взаимодействия |
| `interaction` | фокус, обработка `InteractRequest` | предметы и взаимодействия |
| `combat` | урон, смерть | бой |
| `ai` | поведение охраны, шум | ИИ |
| `ui` | HUD, меню, пауза, инвентарь, GameOver | UI |
| `debug` | временные переходы состояний, отладочный текст | UI (заменит) |

## Правило зависимостей

Фича-модули импортируют ТОЛЬКО `crate::common` и собственное содержимое. Никаких `use crate::ai::..` внутри `player` и т. п. Взаимодействие — через компоненты, ресурсы, сообщения и события из `common`. Исключение — `lib.rs` (собирает плагины).

## Граф состояний

```
Boot → Loading → MainMenu → InGame → GameOver
                              └─ PlayState (SubStates, только в InGame):
                                 Running ⇄ Paused,  Running ⇄ InventoryOpen
```

- Boot→Loading→MainMenu — автоматически (заглушка в `debug`).
- `Enter` в меню → InGame; `Esc` в InGame: Running ↔ Paused.
- Сущности уровня очищаются автоматически (см. «Очистка уровня»).
- `RunOutcome` (ресурс) вставляют перед переходом в `GameOver`.

## Порядок GameSet (`Update`)

```
Input → Intent → Ai → Movement → Interaction → Combat → Death → Cleanup   (только PlayState::Running)
                                                                   └→ Ui  (GameState::InGame, любой PlayState)
```

Настраивается один раз в `GamePlugin`. Системы вешаются ТОЛЬКО через `.in_set(GameSet::X)`.

`Ui` намеренно не заперт под `Running`: меню паузы и экран инвентаря живут в `GameSet::Ui`, пока идёт `InGame`. Экраны `MainMenu`/`GameOver` не входят в `GameSet`: они на `OnEnter`/`OnExit` и `run_if(in_state(..))`.

### Кто что может читать и писать

| Набор | Пишет | Читает |
|---|---|---|
| Input | `MoveIntent`, `Facing` игрока | клавиатура/геймпад |
| Intent | `InteractRequest`, `UseItemRequest` | ввод, `InteractionFocus`, `Inventory` |
| Ai | `AiState`, `MoveIntent`, `Facing` NPC; `DamageMessage`, `InteractRequest` | `NoiseMessage`, `Perception`, `PatrolRoute`, `Transform` |
| Movement | `Transform`, `Facing`; `NoiseMessage` (шаги — пока не реализованы) | `MoveIntent`, `MoveSpeed`, `Collider`, `Wall`, `Door` (через `Solids`) |
| Interaction | `InteractionFocus`, `Inventory`, `Door`; события `ItemPickedUp`, `AlarmRaised`; `NoiseMessage`, `DamageMessage` | `InteractRequest`, `UseItemRequest`, `Interactable` |
| Combat | `Health` | `DamageMessage` |
| Death | вставляет `Dead`, триггерит `Died` | `Health` |
| Cleanup | удаляет сущности с `Dead` (кроме `Player`) | `Dead` |
| Ui | HUD, меню, `Transform` камеры | всё (только чтение игрового состояния); работает и на паузе |

Правило: система пишет только то, что указано для её набора; чужие данные читает. Всё остальное — через сообщения.

### Известная задержка: фокус взаимодействия

`Intent` идёт раньше `Interaction`, а `InteractionFocus` обновляется в `Interaction`. Поэтому `player` в `Intent` видит фокус предыдущего кадра, и игрок использует цель с задержкой в один кадр. Для MVP принято; если станет заметно — менять порядок через `CHANGE_REQUESTS.md`.

## Смерть

`combat` в `GameSet::Death` для `Health <= 0` вставляет `Dead` и ОДИН раз триггерит `Died` (запрос с `Without<Dead>`). `movement`, `ai`, `interaction` и нанесение урона обязаны фильтровать `Without<Dead>`. В `Cleanup` `combat` удаляет все `Dead`, кроме `Player` (он нужен экрану GameOver до выхода из `InGame`).

## Вражда

Единое базовое правило — `Faction::is_hostile_to` (симметрично; `Hostile` враждебна всем, кроме `Hostile`; остальные нейтральны). `ai` и `combat` не заводят свои таблицы. Динамическая вражда (охрана, спровоцированная тревогой) — ответственность `ai` (`AlarmRaised`/`AiState`); отдельного контракта для неё пока нет.

## Жизненный цикл забега

`OnEnter(GameState::InGame)`: `EnterGameSet::Reset` (`run::reset_run`: `RunStats` в ноль, `RunOutcome` удалён, новый `GameSeed` либо `SeedOverride`) → `EnterGameSet::Spawn` (игрок, уровень). Любая система спавна в `OnEnter(InGame)` обязана стоять в `Spawn`. `RunOutcome` читать только через `Option<Res<RunOutcome>>`.

## Очистка уровня

Сущность с `LevelEntity` получает `DespawnOnExit(GameState::InGame)` автоматически (observer в `CommonPlugin`). Игрок — не `LevelEntity`; у него явный `DespawnOnExit`.

## Потоки данных

- **Ввод → движение:** `input` → `MoveIntent` → `movement` → `Transform`.
- **Взаимодействие:** `player` → `InteractRequest`/`UseItemRequest` → `interaction`/`items` → эффекты (`Inventory`, `Door`, `ItemPickedUp`, `DamageMessage`).
- **Шум → ИИ:** `movement`/`combat`/`items` → `NoiseMessage` → `ai` → `AiState`.
- **Урон:** кто угодно → `DamageMessage` → `combat` → `Health` → `Dead` + `Died`.

## Физика

Принят ADR 0003, вариант A: собственное кинематическое движение + AABB-коллизии, без физического движка и без новых зависимостей. Всё работает в `Update`, `GameSet` и расписание не менялись. `Wall`/`Door` получают `Collider` автоматически (`#[require(Collider)]`, по умолчанию — тайл), дверь твёрдая только при `open == false`. Геометрия, лучи и `line_of_sight` — в `common/collision.rs` (`Solids`). Подробности и последствия для этапов 3–6 — `docs/adr/0003-physics.md`.

## Камера

`camera_follow_player` стоит в `GameSet::Ui`. Обоснование:
- `Ui` идёт после `Movement` и `Cleanup`: камера видит итоговую позицию игрока ЭТОГО же кадра, без лага на кадр (в `Input`/`Intent`/`Ai` она отстала бы).
- `Ui` работает в `InGame` в любом `PlayState`: на паузе и в инвентаре сглаживание корректно завершается, а не «зависает» на полпути.
- Камера только читает игровое состояние (`Transform` игрока) и пишет собственный `Transform` — это ровно роль презентационного набора.

Следование: экспоненциальное сглаживание `pos += (target − pos)·(1 − e^{−k·dt})`, `k = 8` 1/с (`CAMERA_FOLLOW_RATE`): FPS-независимо, перелёта нет. Мгновенный снап — когда появилась новая сущность `Player` и после события `LevelGenerated` (`player` телепортирует игрока в `PlayerSpawnPoint`, камера снапается). Нет игрока — камера стоит. Камеру не нужно двигать из других модулей.
