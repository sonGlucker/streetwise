# CONVENTIONS

## Именование
- Типы — `UpperCamelCase`, функции и модули — `snake_case`, константы — `SCREAMING_SNAKE_CASE`.
- Один `Plugin` на модуль: `pub struct XPlugin;` в `mod.rs`. Названия плагинов не должны совпадать с типами Bevy (`GameInputPlugin`, `GameUiPlugin`, `GameCameraPlugin`).
- Системы — глаголы: `apply_move_intent`, `update_interaction_focus`.
- Сообщения-запросы заканчиваются на `Request`/`Message`, события — прошедшее время (`Died`, `ItemPickedUp`).

## Зависимости между модулями
Фича-модули импортируют ТОЛЬКО `crate::common` (через `crate::common::prelude::*`) и собственное содержимое. Общее — в `common`.

## Message или Event
- **Message** (`#[derive(Message)]`, `MessageWriter/Reader`, `app.add_message::<T>()`): много однотипных записей за кадр, обработка пачкой в известной точке порядка (`GameSet`). Примеры: `DamageMessage`, `InteractRequest`, `UseItemRequest`, `NoiseMessage`.
- **Event** (`#[derive(Event)]`/`#[derive(EntityEvent)]`, `commands.trigger(..)`, `add_observer`): разовое происшествие, на которое подписчики реагируют сразу и независимо. Примеры: `Died`, `ItemPickedUp`, `AlarmRaised`, `LevelGenerated`.
- Сомневаетесь — Message. Не использовать `EventReader/EventWriter/add_event`.

## Системы
- Вешать только через `.in_set(GameSet::X)`; вне `GameSet` — только состояния, `Startup`, `OnEnter/OnExit`.
- Спавн в `OnEnter(GameState::InGame)` — только `.in_set(EnterGameSet::Spawn)`.
- В игровой логике нет `unwrap()`/`expect()`. Использовать `let Ok(..) = .. else { return };`, `Single<..>`, `if let`. Системы, которым нужен `Result`, возвращают `Result`.
- Запросы по живым сущностям фильтруют `Without<Dead>`.
- `RunOutcome` читается только как `Option<Res<RunOutcome>>`: он существует лишь между завершением забега и следующим входом в `InGame`.
- «Кто враг» — только `Faction::is_hostile_to`.
- Не добавляйте `DespawnOnExit` вручную сущностям уровня: достаточно `LevelEntity`.
- Системы-заглушки пусты и содержат комментарий «Наполняет: …».

## Запрещено (устаревший синтаксис)
`On<Add, T>`, `Pointer<Click>`, `EventReader/EventWriter/add_event` для буферизованных данных, любые `*Bundle` (`SpriteBundle`, `Camera2dBundle`, …), `StateScoped`, `Parent`, `Query::single().unwrap()`, `#[derive(Component, Resource)]` на одном типе, `NextState::set_if_neq`, `Interaction::Pressed` для кнопок, `bsn!` в MVP. Актуальные формы — `docs/BEVY_020_NOTES.md`. Итоговый судья — компилятор.

## Контракты
- Перед новым типом ищите его в `docs/CONTRACTS.md`.
- Расширять можно: добавьте тип в `common/` и строку в `CONTRACTS.md`.
- Менять или удалять существующее — только через `docs/CHANGE_REQUESTS.md`.

## Проверки перед коммитом
`cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`.
