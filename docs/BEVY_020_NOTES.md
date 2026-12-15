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
