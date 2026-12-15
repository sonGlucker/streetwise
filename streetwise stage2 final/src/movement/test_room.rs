//! ВРЕМЕННО: заменит разработчик уровней на этапе 3.
//!
//! Тестовая комната для проверки движения: прямоугольник из тайловых `Wall` вокруг начала
//! координат и одна `Door`. Удалить этот файл вместе с `mod test_room;` и вызовом
//! `test_room::build(app)` в `movement/mod.rs`, а также `tests/test_room.rs`.

use bevy::prelude::*;

use crate::common::prelude::*;

/// Комната в тайлах: центр — начало координат, стены по периметру.
/// Внутри: x ∈ [-5, 5], y ∈ [-3, 3] (в тайлах); стены на |x| = 6 и |y| = 4.
const HALF_W: i32 = 6;
const HALF_H: i32 = 4;

fn wall_color() -> Color {
    Color::srgb(0.35, 0.35, 0.4)
}

fn door_color(open: bool) -> Color {
    if open {
        Color::srgba(0.8, 0.45, 0.15, 0.25)
    } else {
        Color::srgb(0.8, 0.45, 0.15)
    }
}

/// Маркер тестовой двери (для окраски и переключения клавишей).
#[derive(Component)]
struct TestRoomDoor;

type PaintedDoor = (With<TestRoomDoor>, Changed<Door>);

pub(super) fn build(app: &mut App) {
    app.add_systems(
        OnEnter(GameState::InGame),
        spawn_test_room.in_set(EnterGameSet::Spawn),
    )
    // ВРЕМЕННО: клавиша T переключает тестовую дверь для ручной проверки.
    .add_systems(Update, toggle_test_door.in_set(GameSet::Interaction))
    .add_systems(Update, paint_test_door.in_set(GameSet::Ui));
}

fn tile_center(x: i32, y: i32) -> Vec2 {
    Vec2::new(x as f32, y as f32) * TILE_SIZE
}

fn spawn_test_room(mut commands: Commands) {
    for y in -HALF_H..=HALF_H {
        for x in -HALF_W..=HALF_W {
            let on_border = x.abs() == HALF_W || y.abs() == HALF_H;
            if !on_border {
                continue;
            }
            let center = tile_center(x, y);
            // Дверь — в середине верхней стены.
            if x == 0 && y == HALF_H {
                commands.spawn((
                    Name::new("TestRoomDoor"),
                    LevelEntity,
                    TestRoomDoor,
                    Door { open: false },
                    Sprite::from_color(door_color(false), Vec2::splat(TILE_SIZE)),
                    Transform::from_translation(center.extend(1.0)),
                ));
                continue;
            }
            commands.spawn((
                Name::new("Wall"),
                LevelEntity,
                Wall,
                Sprite::from_color(wall_color(), Vec2::splat(TILE_SIZE)),
                Transform::from_translation(center.extend(0.0)),
            ));
        }
    }
}

/// ВРЕМЕННО: T — открыть/закрыть тестовую дверь.
fn toggle_test_door(
    keys: Res<ButtonInput<KeyCode>>,
    mut doors: Query<&mut Door, With<TestRoomDoor>>,
) {
    if !keys.just_pressed(KeyCode::KeyT) {
        return;
    }
    for mut door in &mut doors {
        door.open = !door.open;
    }
}

/// Вид двери по `open`. Образец для разработчика уровней: открыть/закрыть = поменять
/// `Door.open`, отрисовка — задача уровня.
fn paint_test_door(mut doors: Query<(&Door, &mut Sprite), PaintedDoor>) {
    for (door, mut sprite) in &mut doors {
        sprite.color = door_color(door.open);
    }
}
