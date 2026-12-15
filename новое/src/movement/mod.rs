//! Модуль `movement` — применение `MoveIntent` к миру.
//! Владелец: разработчик движения и физики. Решение о физике — ADR 0003 (вариант A:
//! собственное кинематическое движение + AABB, всё в `Update`).
//!
//! Система не привязана к `Player`: её же использует ИИ (он пишет `MoveIntent`).

mod test_room;

use bevy::prelude::*;

use crate::common::prelude::*;

pub struct MovementPlugin;

impl Plugin for MovementPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, apply_move_intent.in_set(GameSet::Movement));
        // ВРЕМЕННО: заменит разработчик уровней на этапе 3.
        test_room::build(app);
    }
}

/// Двигающиеся тела: живые, не стены и не двери. Исключение `Wall`/`Door` заодно разводит
/// доступ с `Solids` (двигающиеся пишут `Transform`, твёрдые тела читают).
type Movers = (Without<Dead>, Without<Wall>, Without<Door>);

type MoverData = (
    Entity,
    &'static mut Transform,
    &'static MoveIntent,
    &'static MoveSpeed,
    Option<&'static Collider>,
    &'static mut Facing,
);

/// Смещение за кадр = направление (длина ≤ 1) × `MoveSpeed` × `Time::delta` — результат не
/// зависит от FPS. Без `Collider` тело движется свободно; с `Collider` — упирается в стены и
/// закрытые двери (`Solids::resolve_move`) и скользит вдоль них. `Facing` обновляется по
/// ненулевому намерению, даже если стена не пускает. Шаги/`NoiseMessage` — не на этом этапе.
fn apply_move_intent(time: Res<Time>, solids: Solids, mut movers: Query<MoverData, Movers>) {
    let dt = time.delta_secs();
    for (entity, mut transform, intent, speed, collider, mut facing) in &mut movers {
        // Защита от мусора (NaN/inf) и ненормализованного ввода ИИ: длина клампится до 1.
        let direction = if intent.0.is_finite() {
            intent.0.clamp_length_max(1.0)
        } else {
            Vec2::ZERO
        };
        if direction == Vec2::ZERO {
            continue;
        }

        let look = direction.normalize_or_zero();
        if facing.0 != look {
            facing.0 = look;
        }

        let desired = direction * speed.0 * dt;
        let applied = match collider {
            None => desired,
            Some(collider) => solids.resolve_move(
                transform.translation.truncate(),
                collider.half_extents,
                desired,
                Some(entity),
            ),
        };
        if applied != Vec2::ZERO {
            transform.translation.x += applied.x;
            transform.translation.y += applied.y;
        }
    }
}
