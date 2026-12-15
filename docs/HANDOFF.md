# HANDOFF → разработчик движения и физики

## Что сделано
- Каркас проекта (Rust edition 2024, `bevy = "=0.20.1"`), `GamePlugin`, все модули-заглушки.
- Контракты в `src/common/` (описаны в `docs/CONTRACTS.md`), включая `Dead`, `Faction::is_hostile_to`, автоочистку `LevelEntity`, сброс забега (`EnterGameSet`, `SeedOverride`).
- Состояния `GameState` / `PlayState`, переходы-заглушки и отладочный текст в `debug/`.
- Порядок `GameSet` настроен в `GamePlugin`; `GameSet::Ui` работает в `InGame` на паузе тоже.
- Плейсхолдер игрока (цветной квадрат) и `Camera2d`.
- Headless-тесты: `tests/state_flow.rs` (10 тестов).
- Прошли: `cargo check --all-targets`, `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` (см. оговорку ниже).

## Что вам делать (этап 2, см. ROADMAP)
1. Решить физику (ADR; варианты — в `adr/0001`). Решение блокирует этап 3: определите, как `Wall`/`Door` получают коллайдеры.
2. `input/`: `read_player_input` → `MoveIntent` и `Facing` игрока.
3. `movement/`: `apply_move_intent` (с `Without<Dead>`), коллизии со стенами.
4. `camera/`: `camera_follow_player`.
5. Заменить плейсхолдер в `player::spawn_placeholder_player` на настоящего игрока (коллайдер). Спавн остаётся в `EnterGameSet::Spawn`.

## Правила
- Импортируйте только `crate::common::prelude::*` и свой модуль.
- Системы — только `.in_set(GameSet::X)`; спавн в `OnEnter(InGame)` — `.in_set(EnterGameSet::Spawn)`.
- Менять существующие контракты — только через `docs/CHANGE_REQUESTS.md`.
- Без `unwrap` в игровой логике.

## НЕПРОВЕРЕНО
- Тесты прогнаны с зависимостями в `opt-level=0` (одноядерная среда, лимит времени), а не в профиле проекта. Результат от этого зависеть не должен, но полный `cargo test` в профиле проекта не запускался.
- `cargo run` не запускался (нет дисплея/GPU): окно, камера, квадрат и текст состояния не проверялись визуально.
- Сборка вместе с `avian2d` не проверялась (по индексу crates.io 0.8.0 зависит от `bevy ^0.20`).
- `ui_widgets::Button` + `Activate` и плоские события указателя (`PointerClick`) не проверялись.
- `rust-toolchain.toml` (требует `rustup`) в среде архитектора не применялся: использовался Rust 1.97.1 из apt.
- Компиляция проверена только со стандартными features Bevy (включая `3d`, `audio`); wasm и `default-features = false` не пробовались; на wasm `SystemTime` в `reset_run` недоступен.
- Базовая вражда Player↔Guards = нейтрально: смысловое решение, не согласовано.

## На что обратить внимание
- `GameSet::Ui` работает при `InGame` в любом `PlayState`; остальные наборы — только в `Running`.
- Фокус взаимодействия виден игроку с задержкой в один кадр (см. ARCHITECTURE).
- Подсостояние `PlayState` отсутствует вне `InGame`: используйте `in_state(..)` или `Option<Res<State<PlayState>>>`.
- `RunOutcome` читается только через `Option<Res<..>>`.
- `TextFont::font_size` — теперь `FontSize`, не `f32`.
- Сборка Bevy долгая (на 1 ядре ≈ 15 минут): используйте `cargo check` и кэш `target/`.
