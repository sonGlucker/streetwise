//! Геометрия и `Solids`: Aabb/EPS, лучи, двери, линия видимости. Без `GamePlugin`:
//! достаточно голого `World` и `SystemState`.

use bevy::{ecs::system::SystemState, prelude::*};
use streetwise::common::{
    collision::{COLLISION_EPS, ray_vs_aabb},
    prelude::*,
};

fn spawn_wall(world: &mut World, center: Vec2, size: Vec2) -> Entity {
    world
        .spawn((
            Wall,
            Collider::from_size(size),
            Transform::from_translation(center.extend(0.0)),
        ))
        .id()
}

fn spawn_door(world: &mut World, center: Vec2, size: Vec2, open: bool) -> Entity {
    world
        .spawn((
            Door { open },
            Collider::from_size(size),
            Transform::from_translation(center.extend(0.0)),
        ))
        .id()
}

fn tile() -> Vec2 {
    Vec2::splat(TILE_SIZE)
}

// ---------------------------------------------------------------- Aabb

#[test]
fn aabb_center_and_half_roundtrip() {
    let a = Aabb::from_center_half(Vec2::new(10.0, -4.0), Vec2::new(3.0, 5.0));
    assert_eq!(a.min, Vec2::new(7.0, -9.0));
    assert_eq!(a.max, Vec2::new(13.0, 1.0));
    assert_eq!(a.center(), Vec2::new(10.0, -4.0));
    assert_eq!(a.half_extents(), Vec2::new(3.0, 5.0));
}

#[test]
fn aabb_of_uses_translation_and_ignores_rotation_and_scale() {
    let transform = Transform::from_xyz(5.0, 6.0, 9.0)
        .with_rotation(Quat::from_rotation_z(1.0))
        .with_scale(Vec3::splat(3.0));
    let a = Aabb::of(&transform, &Collider::from_size(Vec2::new(4.0, 2.0)));
    assert_eq!(a.center(), Vec2::new(5.0, 6.0));
    assert_eq!(a.half_extents(), Vec2::new(2.0, 1.0));
}

#[test]
fn collider_default_is_one_tile() {
    assert_eq!(
        Collider::default().half_extents,
        Vec2::splat(TILE_SIZE * 0.5)
    );
    assert_eq!(
        Collider::from_size(Vec2::new(8.0, 4.0)).half_extents,
        Vec2::new(4.0, 2.0)
    );
}

#[test]
fn aabb_touching_is_not_overlap() {
    let a = Aabb::from_center_half(Vec2::ZERO, Vec2::splat(10.0));
    let b = Aabb::from_center_half(Vec2::new(20.0, 0.0), Vec2::splat(10.0));
    assert!(!a.overlaps(&b));
    assert!(!b.overlaps(&a));
}

#[test]
fn aabb_overlap_below_eps_is_ignored_and_above_counts() {
    let a = Aabb::from_center_half(Vec2::ZERO, Vec2::splat(10.0));
    let shallow = Aabb::from_center_half(
        Vec2::new(20.0 - COLLISION_EPS * 0.5, 0.0),
        Vec2::splat(10.0),
    );
    let deep = Aabb::from_center_half(
        Vec2::new(20.0 - COLLISION_EPS * 4.0, 0.0),
        Vec2::splat(10.0),
    );
    assert!(!a.overlaps(&shallow));
    assert!(a.overlaps(&deep));
    assert!(a.overlaps(&a));
}

#[test]
fn aabb_contains_point_includes_boundary() {
    let a = Aabb::from_center_half(Vec2::ZERO, Vec2::splat(10.0));
    assert!(a.contains_point(Vec2::ZERO));
    assert!(a.contains_point(Vec2::new(10.0, -10.0)));
    assert!(!a.contains_point(Vec2::new(10.1, 0.0)));
}

// ---------------------------------------------------------------- лучи

#[test]
fn ray_hits_aabb_and_reports_entry_distance() {
    let a = Aabb::from_center_half(Vec2::ZERO, Vec2::splat(16.0));
    let d = ray_vs_aabb(Vec2::new(-100.0, 0.0), Vec2::X, 1000.0, &a).unwrap();
    assert!((d - 84.0).abs() < 1e-4, "{d}");
    let d = ray_vs_aabb(Vec2::new(0.0, 100.0), Vec2::NEG_Y, 1000.0, &a).unwrap();
    assert!((d - 84.0).abs() < 1e-4, "{d}");
}

#[test]
fn ray_from_inside_returns_zero() {
    let a = Aabb::from_center_half(Vec2::ZERO, Vec2::splat(16.0));
    assert_eq!(
        ray_vs_aabb(Vec2::new(3.0, 3.0), Vec2::X, 10.0, &a),
        Some(0.0)
    );
}

#[test]
fn ray_misses_behind_beyond_range_and_parallel_outside() {
    let a = Aabb::from_center_half(Vec2::ZERO, Vec2::splat(16.0));
    // Тело позади луча.
    assert_eq!(
        ray_vs_aabb(Vec2::new(100.0, 0.0), Vec2::X, 1000.0, &a),
        None
    );
    // Слишком далеко.
    assert_eq!(ray_vs_aabb(Vec2::new(-100.0, 0.0), Vec2::X, 50.0, &a), None);
    // Параллельно, но выше.
    assert_eq!(
        ray_vs_aabb(Vec2::new(-100.0, 50.0), Vec2::X, 1000.0, &a),
        None
    );
    // Мимо по диагонали.
    let dir = Vec2::new(1.0, 1.0).normalize();
    assert_eq!(ray_vs_aabb(Vec2::new(-100.0, 0.0), dir, 1000.0, &a), None);
}

#[test]
fn raycast_returns_nearest_solid_with_point_and_normal() {
    let mut world = World::new();
    let far = spawn_wall(&mut world, Vec2::new(200.0, 0.0), tile());
    let near = spawn_wall(&mut world, Vec2::new(100.0, 0.0), tile());
    let mut state: SystemState<Solids> = SystemState::new(&mut world);
    let solids = state.get(&world).unwrap();

    let hit = solids.raycast(Vec2::ZERO, Vec2::X, 1000.0, None).unwrap();
    assert_eq!(hit.entity, near);
    assert_ne!(hit.entity, far);
    assert!((hit.distance - 84.0).abs() < 1e-3);
    assert!((hit.point - Vec2::new(84.0, 0.0)).length() < 1e-3);
    assert_eq!(hit.normal, Vec2::NEG_X);

    assert!(solids.raycast(Vec2::ZERO, Vec2::X, 50.0, None).is_none());
    assert!(solids.raycast(Vec2::ZERO, Vec2::ZERO, 50.0, None).is_none());
    assert!(
        solids
            .raycast(Vec2::ZERO, Vec2::NEG_X, 1000.0, None)
            .is_none()
    );
}

#[test]
fn raycast_can_exclude_own_entity() {
    let mut world = World::new();
    let wall = spawn_wall(&mut world, Vec2::new(100.0, 0.0), tile());
    let mut state: SystemState<Solids> = SystemState::new(&mut world);
    let solids = state.get(&world).unwrap();
    assert!(
        solids
            .raycast(Vec2::ZERO, Vec2::X, 1000.0, Some(wall))
            .is_none()
    );
}

// ---------------------------------------------------------------- двери

#[test]
fn open_door_is_not_solid_closed_door_is() {
    let mut world = World::new();
    let closed = spawn_door(&mut world, Vec2::new(0.0, 0.0), tile(), false);
    let open = spawn_door(&mut world, Vec2::new(100.0, 0.0), tile(), true);
    let mut state: SystemState<Solids> = SystemState::new(&mut world);
    let solids = state.get(&world).unwrap();

    let at_closed = Aabb::from_center_half(Vec2::ZERO, Vec2::splat(4.0));
    let at_open = Aabb::from_center_half(Vec2::new(100.0, 0.0), Vec2::splat(4.0));
    assert!(solids.is_blocked(&at_closed, None));
    assert!(!solids.is_blocked(&at_open, None));
    assert!(
        !solids.is_blocked(&at_closed, Some(closed)),
        "своя сущность исключается"
    );

    let ids: Vec<Entity> = solids.aabbs(None).map(|(entity, _)| entity).collect();
    assert!(ids.contains(&closed));
    assert!(!ids.contains(&open));
    let overlapping: Vec<Entity> = solids.overlapping(&at_closed, None).collect();
    assert_eq!(overlapping, vec![closed]);
}

#[test]
fn collider_alone_is_not_solid() {
    let mut world = World::new();
    world.spawn((Collider::default(), Transform::default()));
    let mut state: SystemState<Solids> = SystemState::new(&mut world);
    let solids = state.get(&world).unwrap();
    assert_eq!(solids.aabbs(None).count(), 0);
}

#[test]
fn wall_and_door_get_default_collider_automatically() {
    let mut world = World::new();
    let wall = world.spawn(Wall).id();
    let door = world.spawn(Door::default()).id();
    assert_eq!(
        world.get::<Collider>(wall).copied(),
        Some(Collider::default())
    );
    assert_eq!(
        world.get::<Collider>(door).copied(),
        Some(Collider::default())
    );
    assert!(world.get::<Transform>(wall).is_some());
}

// ---------------------------------------------------------------- линия видимости

#[test]
fn line_of_sight_is_blocked_by_wall_and_closed_door() {
    let mut world = World::new();
    spawn_wall(&mut world, Vec2::new(100.0, 0.0), tile());
    spawn_door(&mut world, Vec2::new(0.0, 100.0), tile(), false);
    let mut state: SystemState<Solids> = SystemState::new(&mut world);
    let solids = state.get(&world).unwrap();

    assert!(
        !solids.line_of_sight(Vec2::ZERO, Vec2::new(200.0, 0.0)),
        "стена закрывает"
    );
    assert!(
        !solids.line_of_sight(Vec2::ZERO, Vec2::new(0.0, 200.0)),
        "закрытая дверь закрывает"
    );
    assert!(
        solids.line_of_sight(Vec2::ZERO, Vec2::new(-200.0, 0.0)),
        "в другую сторону чисто"
    );
    assert!(
        solids.line_of_sight(Vec2::ZERO, Vec2::new(50.0, 0.0)),
        "цель до стены видна"
    );
    assert!(
        solids.line_of_sight(Vec2::ONE, Vec2::ONE),
        "точка видит сама себя"
    );
}

#[test]
fn line_of_sight_passes_through_open_door() {
    let mut world = World::new();
    let door = spawn_door(&mut world, Vec2::new(100.0, 0.0), tile(), false);
    {
        let mut state: SystemState<Solids> = SystemState::new(&mut world);
        let solids = state.get(&world).unwrap();
        assert!(!solids.line_of_sight(Vec2::ZERO, Vec2::new(200.0, 0.0)));
    }
    world.get_mut::<Door>(door).unwrap().open = true;
    let mut state: SystemState<Solids> = SystemState::new(&mut world);
    let solids = state.get(&world).unwrap();
    assert!(solids.line_of_sight(Vec2::ZERO, Vec2::new(200.0, 0.0)));
}

// ---------------------------------------------------------------- resolve_move

#[test]
fn resolve_move_stops_flush_and_slides() {
    let mut world = World::new();
    // Высокая стена: x ∈ [44, 76].
    spawn_wall(&mut world, Vec2::new(60.0, 0.0), Vec2::new(32.0, 400.0));
    let mut state: SystemState<Solids> = SystemState::new(&mut world);
    let solids = state.get(&world).unwrap();
    let half = Vec2::splat(12.0);

    // Прямо в стену: доходит до x = 32.
    let d = solids.resolve_move(Vec2::ZERO, half, Vec2::new(100.0, 0.0), None);
    assert!((d.x - 32.0).abs() < 1e-4 && d.y == 0.0, "{d:?}");

    // Диагональ: X упёрся, Y прошёл целиком.
    let d = solids.resolve_move(Vec2::ZERO, half, Vec2::new(100.0, 10.0), None);
    assert!(
        (d.x - 32.0).abs() < 1e-4 && (d.y - 10.0).abs() < 1e-6,
        "{d:?}"
    );

    // Вплотную (flush): движение вдоль стены не залипает, в стену — нулевое.
    let flush = Vec2::new(32.0, 0.0);
    let along = solids.resolve_move(flush, half, Vec2::new(0.0, 25.0), None);
    assert!((along.y - 25.0).abs() < 1e-6, "{along:?}");
    let into = solids.resolve_move(flush, half, Vec2::new(5.0, 0.0), None);
    assert!(into.x.abs() < 1e-6, "{into:?}");

    // Прочь от стены.
    let away = solids.resolve_move(flush, half, Vec2::new(-7.0, 0.0), None);
    assert!((away.x + 7.0).abs() < 1e-6, "{away:?}");
}
