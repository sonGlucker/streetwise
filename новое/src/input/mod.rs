//! Модуль `input` — чтение устройств ввода.
//! Владелец: разработчик движения и физики (клавиатура → `MoveIntent`, `Facing`).
//!
//! Модуль ничего не знает о физике: он пишет только `MoveIntent` и `Facing` живого игрока.
//! Геймпад и мышь не реализованы (расширение, см. HANDOFF).

use bevy::prelude::*;

use crate::common::prelude::*;

pub struct GameInputPlugin;

impl Plugin for GameInputPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, read_player_input.in_set(GameSet::Input));
    }
}

/// Живой игрок (алиас против `clippy::type_complexity`).
type LivePlayer = (With<Player>, Without<Dead>);

/// Направление с клавиатуры: WASD и стрелки. Противоположные клавиши гасят друг друга,
/// диагональ нормализована (не быстрее прямых направлений).
fn keyboard_direction(keys: &ButtonInput<KeyCode>) -> Vec2 {
    let axis = |positive: [KeyCode; 2], negative: [KeyCode; 2]| {
        let pressed = |codes: [KeyCode; 2]| codes.iter().any(|code| keys.pressed(*code));
        f32::from(pressed(positive)) - f32::from(pressed(negative))
    };
    let x = axis(
        [KeyCode::KeyD, KeyCode::ArrowRight],
        [KeyCode::KeyA, KeyCode::ArrowLeft],
    );
    let y = axis(
        [KeyCode::KeyW, KeyCode::ArrowUp],
        [KeyCode::KeyS, KeyCode::ArrowDown],
    );
    Vec2::new(x, y).normalize_or_zero()
}

/// Пишет `MoveIntent` и `Facing` игрока. `Facing` берётся из последнего ненулевого
/// направления: при отпущенных клавишах он сохраняется.
fn read_player_input(
    keys: Res<ButtonInput<KeyCode>>,
    mut players: Query<(&mut MoveIntent, &mut Facing), LivePlayer>,
) {
    let direction = keyboard_direction(&keys);
    for (mut intent, mut facing) in &mut players {
        intent.0 = direction;
        if direction != Vec2::ZERO {
            facing.0 = direction;
        }
    }
}
