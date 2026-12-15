# HANDOFF → разработчик уровней (этап 3)

От: разработчик движения, физики и камеры (этап 2). Дата: 2026-12-15.

## Статус проверок (этап 2)

Выполнено в среде исполнителя (rustc 1.97.0, 2 ядра, Linux; все cargo-команды с `--ignore-rust-version`):
- `cargo fmt --check` — зелёный;
- `cargo check --all-targets` — зелёный (единственная ошибка компиляции при первом запуске — в `tests/collision.rs`: `SystemState::get` в Bevy 0.20 возвращает `Result`; исправлено `.unwrap()`);
- `cargo clippy --all-targets -- -D warnings` — зелёный;
- `cargo test` — зелёный: 67 тестов, 0 падений (camera 8, collision 17, input 8, movement 19, state_flow 10 — прежние, не менялись, test_room 5).

НЕ выполнялось: `cargo run` (нет дисплея/GPU: окно, визуал, клавиша T, плавность камеры «на глаз» не проверялись). Сборка с `Cargo.lock` — файл теперь в архиве (сгенерирован при первой сборке); `cargo fetch` и `rustup` с rustc 1.97.1 не пробовались (стоит 1.97.0).

## Что сделано (этап 2)

- **ADR 0003** (`docs/adr/0003-physics.md`): вариант A — своё кинематическое движение + AABB, без новых зависимостей; расписание и `GameSet` НЕ менялись (CR на расписание не нужен). Сравнение с avian2d (B) и bevy_rapier2d (C) — в ADR, факты помечены как унаследованные.
- **Контракты** (`common/`, описаны в `CONTRACTS.md`): `Collider { half_extents }`; `Wall` и `Door` получают `#[require(Collider)]` (**CR-0001**, выполнен); ресурс `PlayerSpawnPoint(Vec2)`; модуль `collision.rs` (`Aabb`, `COLLISION_EPS`, `ray_vs_aabb`, `RayHit`, `Solids`). `LevelGenerated` теперь читает и `player`.
- **Ввод** (`input/`): WASD и стрелки → `MoveIntent` (нормализован, диагональ не быстрее, противоположные клавиши гасятся) и `Facing` (последнее ненулевое направление; при отпущенных клавишах сохраняется). Пишет только живого игрока (`Without<Dead>`), о физике не знает.
- **Движение** (`movement/`): `apply_move_intent` в `GameSet::Movement`; смещение = `clamp_length(intent, 1) × MoveSpeed × Time::delta`; FPS-независимо; не привязано к `Player` (годится ИИ); `Without<Dead>`; стены и закрытые двери (`Solids::resolve_move`), скольжение (оси раздельно X→Y), без туннелирования; `Facing` обновляется даже при упоре в стену; тела без `Collider` движутся свободно.
- **Игрок** (`player/`): `spawn_player` вместо плейсхолдера (+ `Collider` 24×24, спавн в `PlayerSpawnPoint`, z = 2); observer `LevelGenerated` телепортирует игрока в `PlayerSpawnPoint`.
- **Камера** (`camera/`): `camera_follow_player` в `GameSet::Ui` (обоснование — `ARCHITECTURE.md`, «Камера»); экспоненциальное сглаживание `k = 8` 1/с; снап при появлении нового игрока и после `LevelGenerated`; нет игрока — стоит.
- **Временная тестовая комната** `movement/test_room.rs` (помечена «ВРЕМЕННО: заменит разработчик уровней на этапе 3»): рамка из `Wall` 13×9 тайлов вокруг начала координат + одна `Door` (закрыта, в середине верхней стены, y = 128) с маркером `TestRoomDoor`; клавиша **T** переключает дверь (тоже временно); `paint_test_door` перекрашивает дверь по `open`.
- **Тесты**: `tests/common/mod.rs` (помощники), `input.rs`, `movement.rs`, `camera.rs`, `collision.rs`, `test_room.rs`; `tests/state_flow.rs` не менялся. Важно: `state_flow.rs` спавнит игрока через вход в `InGame` — теперь он имеет `Collider`; тест `enter_starts_game_...` ожидает «ровно один игрок» — должно остаться верным.

## Что вам делать (этап 3)

1. **Стены и двери**: спавнить как обычно, `Collider` придёт сам (по умолчанию — тайл):
```rust
// Стена на тайл: Collider добавится сам (тайл).
commands.spawn((Name::new("Wall"), LevelEntity, Wall,
    Sprite::from_color(Color::srgb(0.35, 0.35, 0.4), Vec2::splat(TILE_SIZE)),
    Transform::from_translation(tile_center.extend(0.0))));
// Длинная стена одним прямоугольником (стыки тайлов не «залипают», меньше перебор).
let size = Vec2::new(10.0 * TILE_SIZE, TILE_SIZE);
commands.spawn((LevelEntity, Wall, Collider::from_size(size),
    Sprite::from_color(Color::srgb(0.35, 0.35, 0.4), size),
    Transform::from_translation(center.extend(0.0))));
// Дверь: Collider — форма ЗАКРЫТОЙ двери; открытая не мешает ни ходьбе, ни лучам.
commands.spawn((LevelEntity, Door { open: false },
    Sprite::from_color(Color::srgb(0.8, 0.45, 0.15), Vec2::splat(TILE_SIZE)),
    Transform::from_translation(door_center.extend(1.0))));
```
2. **Открыть/закрыть дверь** = поменять `Door.open`, больше ничего (физика и лучи подхватят сами). Вид двери по `open` — задача уровня; образец — `paint_test_door` (`Changed<Door>`).
3. **Точка спавна игрока**: записать `PlayerSpawnPoint` через `ResMut` ДО `commands.trigger(LevelGenerated { seed })`. Игрок появляется в `OnEnter(InGame)` (в тот момент в `PlayerSpawnPoint` — прежнее значение, по умолчанию ноль), а на `LevelGenerated` телепортируется в новую точку; камера снапается. Порядок внутри `EnterGameSet::Spawn` не важен (оба порядка дают верный результат).
4. **Игрок — не `LevelEntity`** (у него явный `DespawnOnExit`). Не удаляйте и не пересоздавайте его в генераторе.
5. **Удалить временное**: `src/movement/test_room.rs`, строки `mod test_room;` и `test_room::build(app);` в `src/movement/mod.rs`, файл `tests/test_room.rs`. Тесты этапа 2 (`input`, `movement`, `camera`) уже вызывают `clear_level`, т. е. не зависят от комнаты. `tests/camera.rs` и `tests/movement.rs` строятся на игре без комнаты после `clear_level`.
6. **Запросы к миру**: `Solids` (из prelude) — вид на стены и двери: `line_of_sight`, `raycast`, `overlapping`, `is_blocked`, `resolve_move`. Для проверки связности уровня можно пользоваться `resolve_move`/`is_blocked` на AABB.

## Правила и ограничения физики (коротко; полностью — ADR 0003)

- Коллайдеры — на КОРНЕВЫХ сущностях (без `ChildOf`): позиция читается из `Transform`. Поворот и масштаб `Transform` игнорируются. Только AABB.
- `Collider` сам ничего не блокирует: стеной его делают `Wall`/`Door`, двигающимся — `MoveIntent` + `MoveSpeed`.
- Касание границами — не пересечение (`COLLISION_EPS = 1e-3`); тело, застрявшее глубже EPS, не блокируется этим телом и может выйти.
- Двигающиеся тела друг друга не блокируют; нокбэка нет.
- Системы, пишущие `Transform` двигающихся тел, обязаны исключать `Wall` и `Door` (`Without<Wall>, Without<Door>`), иначе конфликт доступа с `Solids`.
- Перебор линейный по всем `Wall`/`Door`. Для больших уровней предпочитайте длинные стены одним прямоугольником.

## Решения, оставленные пользователю

- **Время сборки / сужение features Bevy** (задача 0): ADR о сужении features нет, `Cargo.toml` НЕ менялся (`bevy = "=0.20.1"`, default features, включая `3d`, `audio`). Решение — за пользователем; любое сужение должно сохранить 2D-рендер, спрайты, текст/UI и окно (и требует ADR). Полная сборка тестов в профиле проекта очень долгая.
- **Расширения, не сделанные** (по ТЗ): геймпад и мышь (добавить в `input/` как ещё один источник направления), шаги и `NoiseMessage` в `movement`, столкновения двигающихся тел между собой, нокбэк.
- **Динамическая вражда** (`Provoked`/`Wanted`): этап 2 её не вводит. Заметка для этапов 5–6 — в `ROADMAP.md` (аддитивный компонент в `common/` + строка в `CONTRACTS.md`).

## Расхождения документов и кода (сверка скелета)

- `HANDOFF.md` этапа 1 писал «спавн плейсхолдера в `player::spawn_placeholder_player`» — заменён на `spawn_player`; `ARCHITECTURE.md` в разделе «Физика» говорил «Физика не выбрана» — обновлено. Других расхождений между документами и кодом скелета не найдено (сверка по прочтению).
- Базовая линия скелета воспроизведена: после первой полной сборки `tests/state_flow.rs` (10 тестов) проходит вместе с новыми. Оговорка этапа 1 про тесты в `opt-level=0` к этапу 2 не относится: прогон был в профиле проекта.

## Изменения в чужих модулях (минимальные точки подключения)

- `src/player/mod.rs` (владелец спавна — движение; запросы — взаимодействия): `spawn_placeholder_player` → `spawn_player` (+ `Collider`, позиция из `PlayerSpawnPoint`), добавлен observer `teleport_player_to_spawn`; `player_requests` не тронут.
- `src/common/components.rs`, `resources.rs`, `mod.rs`: аддитивные расширения + CR-0001 (`Wall`/`Door` `#[require(Collider)]`).
- `src/movement/`, `src/camera/`, `src/input/` — заглушки заменены реализацией (это зона этапа 2).
- `docs/ARCHITECTURE.md`, `CONTRACTS.md`, `ROADMAP.md`, `CHANGE_REQUESTS.md`, `BEVY_020_NOTES.md`, `adr/0001` (пометка о закрытии вопроса), `adr/0003-physics.md` (новый).

## НЕПРОВЕРЕНО / РИСКИ

1. **`cargo run`**: визуальная часть (окно, спрайты, цвета, перекраска двери, клавиша T, ощущение от камеры и `k = 8`) не проверялась.
2. **Rust 1.97.0 вместо 1.97.1**: `rust-version` в `Cargo.toml` не менялся; в среде исполнителя все cargo-команды шли с `--ignore-rust-version`. Результат от патч-версии зависеть не должен, но под 1.97.1 не прогонялось.
3. **Профиль**: тесты собраны и прогнаны в профиле проекта (зависимости в opt-level 3); сборка тестов с нуля на 2 ядрах заняла ≈ 40 минут.
4. **Унаследованные факты** (прошлая сессия, не перепроверялись): avian2d 0.8.0 / bevy_rapier2d 0.37.0 → `bevy ^0.20`; проба avian: +49 пакетов, ≈12 мин, конфликт имён `Collider`. (Факты про `TimeUpdateStrategy::ManualDuration` и кламп 250 мс теперь подтверждены поведением тестов, но не чтением исходников.)
5. **Смысловые решения без согласования**: `CAMERA_FOLLOW_RATE = 8` 1/с; игрок рисуется с z = 2; клавиша T для тестовой двери (E оставлена будущему взаимодействию); камера следует и за мёртвым игроком.
6. **Глубина столкновений**: `resolve_move` разрешает оси раздельно (X, затем Y) — при диагональном заходе во внутренний угол результат зависит от порядка осей (детерминированно, но несимметрично). Тела между собой не сталкиваются, нокбэка нет.
7. **Допуск `COLLISION_EPS = 1e-3`** рассчитан на координаты порядка тысяч единиц; на очень больших картах (десятки тысяч) пересмотреть.
8. **Системные библиотеки** для сборки Bevy на Linux пришлось ставить вручную: `libwayland-dev libasound2-dev libudev-dev libxkbcommon-dev`.
