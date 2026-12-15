# HANDOFF → разработчик уровней (этап 3)

От: разработчик движения, физики и камеры (этап 2). Дата: 2026-12-15.

## ⚠ Главное: этап 2 НЕ прошёл проверки

В среде, где писался этап 2, не было сети (DNS не резолвит crates.io, `~/.cargo/registry` пуст, `Cargo.lock` нет), поэтому **ни один из `cargo check`, `cargo clippy`, `cargo test`, `cargo run` не запускался**. Единственное, что реально выполнено: `cargo fmt` + `cargo fmt --check` (rustfmt работает офлайн) — зелёный. Весь код и все тесты написаны без компилятора (на основе спецификации прошлой сессии и знания API Bevy 0.20) и могут содержать ошибки компиляции. Перед началом этапа 3 запустите (с сетью):

```
cargo fmt --check
cargo clippy --all-targets -- -D warnings      # при rustc 1.97.0 добавьте --ignore-rust-version
cargo test                                     # (на 2 ядрах сборка тестов очень долгая; можно сначала `cargo check --all-targets`)
```
и исправьте ошибки. Ожидаемые места риска — список в разделе «НЕПРОВЕРЕНО» и в `BEVY_020_NOTES.md` («Этап 2»). Этап 2 в `ROADMAP.md` помечен как «не подтверждён» — снимите пометку только после зелёных прогонов.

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

- `HANDOFF.md` этапа 1 писал «спавн плейсхолдера в `player::spawn_placeholder_player`» — заменён на `spawn_player`; `ARCHITECTURE.md` в разделе «Физика» говорил «Физика не выбрана» — обновлено. Других расхождений между документами и кодом скелета не найдено (сверка по прочтению; код не компилировался).
- Прошлый этап утверждал «Прошли: cargo check/fmt/clippy/test» с оговоркой (тесты с зависимостями в `opt-level=0`) — в этой среде базовая линия скелета НЕ воспроизведена (нет сети), принято на веру.

## Изменения в чужих модулях (минимальные точки подключения)

- `src/player/mod.rs` (владелец спавна — движение; запросы — взаимодействия): `spawn_placeholder_player` → `spawn_player` (+ `Collider`, позиция из `PlayerSpawnPoint`), добавлен observer `teleport_player_to_spawn`; `player_requests` не тронут.
- `src/common/components.rs`, `resources.rs`, `mod.rs`: аддитивные расширения + CR-0001 (`Wall`/`Door` `#[require(Collider)]`).
- `src/movement/`, `src/camera/`, `src/input/` — заглушки заменены реализацией (это зона этапа 2).
- `docs/ARCHITECTURE.md`, `CONTRACTS.md`, `ROADMAP.md`, `CHANGE_REQUESTS.md`, `BEVY_020_NOTES.md`, `adr/0001` (пометка о закрытии вопроса), `adr/0003-physics.md` (новый).

## НЕПРОВЕРЕНО

1. **Всё, что требует компиляции**: `cargo check/clippy/test/run` не запускались (нет сети). Возможны ошибки компиляции и lint'ы clippy (`-D warnings`); тесты не запускались ни разу. Типовые места риска: `#[derive(SystemParam)]` в `collision.rs` (путь `bevy::ecs::system::SystemParam`); конфликт доступа `Transform` между `apply_move_intent` и `Solids` (ожидается разведён через `Without<Wall>/<Door>`); `On<LevelGenerated>` + дополнительные параметры observer'а; `World::trigger` и `World::despawn` в тестах; `SystemState::get` в `tests/collision.rs`; `Color::alpha` в тестах; `Query::single` на `QueryState` в тестах.
2. **Поведение**: числа в тестах (позиции упора 32/86/88/100, значения камеры) выведены вручную, а не прогоном. `cargo run` (окно, визуал, клавиша T, плавность камеры) не проверялось — нет дисплея и сети.
3. **Тайминги тестов**: предположение, что первый `update` с `ManualDuration` даёт нулевую дельту, а далее ровно `frame`, и что шаг ровно 250 мс не клампится.
4. **Унаследованные факты** (прошлая сессия, не перепроверены): avian2d 0.8.0 / bevy_rapier2d 0.37.0 → `bevy ^0.20`; проба avian: +49 пакетов, 12 мин, конфликт имён `Collider`; `Time::DEFAULT_MAX_DELTA = 250 мс`; список системных библиотек Linux для сборки Bevy.
5. **Отклонения среды**: rustc 1.97.0 при требуемом 1.97.1 (`rust-version` в `Cargo.toml` не менялся; все cargo-команды — с `--ignore-rust-version`, кроме `cargo fetch`/`cargo fmt`); нет доступа к crates.io; `rustup` обновить нельзя; `Cargo.lock` в архиве нет (его нужно сгенерировать при первой сборке).
6. **Смысловые решения без согласования**: `CAMERA_FOLLOW_RATE = 8` 1/с; игрок рисуется с z = 2; клавиша T для тестовой двери (E оставлена будущему взаимодействию); камера следует и за мёртвым игроком.
7. **Глубина проверки столкновений**: `resolve_move` разрешает оси раздельно (X, затем Y) — при диагональном заходе в внутренний угол результат зависит от порядка осей (детерминированно, но несимметрично).
