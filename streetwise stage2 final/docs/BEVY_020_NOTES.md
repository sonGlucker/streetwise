# BEVY 0.20.1 — заметки (сверено с исходниками crates.io `0.20.1`)

Проверено чтением исходников и компиляцией (`cargo check`, `clippy`, headless-тесты); визуально (`cargo run`) не проверялось.

## Состояния
- `app.init_state::<S>()`, `app.add_sub_state::<S>()`; `#[derive(SubStates)]` + `#[source(GameState = GameState::InGame)]`.
- `StatesPlugin`: `bevy::state::app::StatesPlugin` (нужен для `MinimalPlugins`-тестов).
- Очистка: `DespawnOnExit(State)` / `DespawnOnEnter(State)` (не `StateScoped`).
- `NextState`: `set`, `set_if_different`, `reset`. `set_if_neq` нет.
- Подсостояние `State<PlayState>` существует только в `InGame` — использовать `Option<Res<..>>` или `in_state(..)`.
- `configure_sets` и `add_systems` работают и для `OnEnter(State)`.

## События и сообщения
- Буферизованное: `#[derive(Message)]`, `MessageReader/MessageWriter`, `app.add_message::<T>()`. Тип `Messages<T>` — `bevy::ecs::message::Messages`.
- Наблюдатели: `#[derive(Event)]`, `commands.trigger(..)`, `app.add_observer(|e: On<E>| ..)`.
- Событие на сущность: `#[derive(EntityEvent)]`; цель — поле `entity` или поле с `#[event_target]`.
- Lifecycle: `On<Add<T>>`, `Insert<T>`, `Discard<T>`, `Remove<T>`, `Despawn<T>` (типы в `bevy_ecs::lifecycle`). У `On<Add<T>>` доступно поле `entity` (использовано в `despawn_level_entity_on_exit`).
- Указатель: плоские события (`PointerClick`) — в проекте не использовалось, не проверялось.

## Компоненты и ресурсы
- `Resource: Component` — не писать `#[derive(Component, Resource)]` на одном типе.
- `*Bundle` не использовать: `Camera2d`, `Sprite::from_color(color, size)`, `Text2d::new(..)`, `Text::new(..)`.
- `#[require(Npc)]` на компоненте работает.
- `Query::single()` → `Result`; `Single<..>` как параметр системы.
- `commands.remove_resource::<T>()` работает (использовано в `reset_run`).
- Иерархия: `ChildOf`, `children![..]` (не использовалось).

## Текст и UI
- `TextFont::font_size` теперь `FontSize` (не `f32`): `TextFont::from_font_size(18.0)`.
- Для кнопок не использовать `Interaction::Pressed`; ожидается `ui_widgets::Button` + `Activate` — **не проверено**, проверить разработчику UI.

## Рефлексия
- `reflect_auto_register` входит в `default_app` ⇒ в default features типы регистрируются автоматически. В проекте всё равно вызван `register_type` (`CommonPlugin`).

## Прочее
- `bevy = "=0.20.1"`, default features (включая `3d`, `audio`). Для ускорения сборки можно сузить features через ADR.
- `SystemTime` недоступен на wasm (используется в `reset_run`; там задавайте `SeedOverride`).
- `bsn!` не используется.

## Этап 2 (движение, физика, камера) — происхождение фактов

Метки: **[компиляция]** — проверено компиляцией; **[исходники]** — по исходникам; **[унаследовано]** — получено из прошлой сессии, в этой не перепроверялось; **[НЕ ПРОВЕРЕНО]** — не проверено ничем. После появления сети в среде всё, что в этом разделе было [НЕ ПРОВЕРЕНО], прошло `cargo check --all-targets`, `clippy -D warnings` и `cargo test` и перенесено в [компиляция] (исключение — `cargo run`, визуал не проверялся).

### Исправление по итогам первой компиляции
- **[компиляция]** `SystemState::get(&world)` в Bevy 0.20 возвращает `Result<_, SystemParamValidationError>` — в тестах `.unwrap()`.

### Время и тесты
- **[унаследовано, исходники bevy_time 0.20.1]** `TimeUpdateStrategy::ManualDuration(Duration)` существует (путь `bevy::time::TimeUpdateStrategy`).
- **[унаследовано, исходники]** `Time::DEFAULT_MAX_DELTA = 250 мс`: дельта `Time<Virtual>` клампится — тесты независимости от шага используют шаги ≤ 250 мс.
- **[тесты]** Первый `app.update()` с `ManualDuration` только инициализирует часы (дельта 0); дальше каждый `update` = ровно `frame`. Тесты от этого не зависят: счёт идёт после `enter_game`.
- **[компиляция, тесты]** В `Update` `Res<Time>` — это `Time<Virtual>`; `delta_secs()` → `f32`.

### Физика
- **[унаследовано]** `avian2d 0.8.0` → `bevy "0.20"`; проба `cargo check --lib` зелёная; +49 пакетов; физика в `FixedPostUpdate`; конфликт имён `Collider` (E0659) при двух glob-импортах. `bevy_rapier2d 0.37.0` → `bevy ^0.20`, `0.36.0` → `^0.19` (crates.io API).

### API, использованный в коде этапа 2 (все — [компиляция] + [тесты], rustc 1.97.0)
- `#[require(Collider)]` на `Wall`/`Door`, `#[require(Transform)]` на `Collider` (форма `#[require(..)]` подтверждена в скелете на `Guard`: [компиляция], этап 1).
- `#[derive(SystemParam)]` на структуре с `Query<'w, 's, ..>`; `use bevy::ecs::system::SystemParam;`.
- `Or<(With<Wall>, With<Door>)>` как фильтр; непересечение с `Without<Wall>, Without<Door>` в системе движения (иначе конфликт доступа `Transform`).
- `Query::single()` / `single_mut()` → `Result` ([компиляция], этап 1, `Single`/`single`); `Local<Option<Entity>>`.
- `On<LevelGenerated>` как первый параметр observer'а + дополнительные системные параметры (`Res`, `ResMut`, `Query`) — ожидается по аналогии с `On<Add<..>>, Commands` из этапа 1.
- `World::trigger(event)` (в тестах), `World::despawn(entity)`.
- `Vec2` индексируется `v[0]`, `v[1]` (`Index`/`IndexMut<usize>`), `cmpge(..).all()`, `clamp_length_max`, `normalize_or_zero`, `is_finite`; `f32::copysign`; `Option::is_none_or` (std ≥ 1.82).
- `Sprite::from_color(color, size)` и поле `Sprite::color` ([компиляция] для `from_color`, этап 1; поле `color` — не проверено); `Color::alpha()` требует `use bevy::color::Alpha;` (в тестах импортирован явно).
- `SystemState<Solids>` + `state.get(&world)` для `ReadOnlySystemParam` (тесты collision).
- `ButtonInput::press/release/clear` в тестах без `InputPlugin`.

### Системные требования сборки (унаследовано)
- Linux: `apt-get install -y --no-install-recommends libwayland-dev libasound2-dev libudev-dev libxkbcommon-dev` (+ `pkg-config`).
- Rust: проект требует 1.97.1; в прошлой песочнице был 1.97.0, использовался `--ignore-rust-version`. В среде этой сессии — тоже 1.97.0.
- Сборка тестов с зависимостями в `opt-level = 3` очень долгая (прошлая сессия: > 20 мин на 2 ядрах не завершилась); для итераций — `cargo check --all-targets` (≈ 2 мин) и `cargo clippy`. Сужение features Bevy (ускорение сборки) — решение пользователя, см. `HANDOFF.md`.
