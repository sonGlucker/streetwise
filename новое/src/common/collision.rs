//! Столкновения: чистая AABB-геометрия и `Solids` — вид на все твёрдые тела мира.
//!
//! Здесь нет систем и расписания (ADR 0003, вариант A). `Solids` — `SystemParam`, который
//! читают `movement` (ходьба), `ai` (линия видимости), `combat` (попадания, лучи) и
//! `interaction` (пересечения). Твёрдое тело — сущность с `Wall` или `Door` (у обоих есть
//! `Collider`); дверь твёрдая только при `open == false`.
//!
//! Перебор линейный (по всем стенам и дверям): для уровня в тысячи тайлов это приемлемо.
//! Если станет узким местом — ускорять изнутри `Solids` (сетка/кэш), не меняя сигнатуры.

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;

use super::components::{Collider, Door, Wall};

/// Допуск касания. Перекрытие меньше `COLLISION_EPS` не считается перекрытием (тела,
/// прижатые вплотную, не «залипают» из-за ошибок округления f32); проникновение глубже —
/// «уже внутри»: такое тело не блокируется этим твёрдым телом и может выйти.
/// Допуск рассчитан на координаты порядка тысяч единиц (ulp f32 там ≈ 2e-4).
pub const COLLISION_EPS: f32 = 1e-3;

/// Ось-выровненный прямоугольник.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Aabb {
    pub min: Vec2,
    pub max: Vec2,
}

impl Aabb {
    pub fn from_center_half(center: Vec2, half_extents: Vec2) -> Self {
        Self {
            min: center - half_extents,
            max: center + half_extents,
        }
    }

    /// AABB сущности: центр — `translation.truncate()`; поворот и масштаб игнорируются.
    pub fn of(transform: &Transform, collider: &Collider) -> Self {
        Self::from_center_half(transform.translation.truncate(), collider.half_extents)
    }

    pub fn center(&self) -> Vec2 {
        (self.min + self.max) * 0.5
    }

    pub fn half_extents(&self) -> Vec2 {
        (self.max - self.min) * 0.5
    }

    /// Пересечение с допуском `COLLISION_EPS`: касание границами — НЕ пересечение.
    pub fn overlaps(&self, other: &Aabb) -> bool {
        self.min.x < other.max.x - COLLISION_EPS
            && self.max.x > other.min.x + COLLISION_EPS
            && self.min.y < other.max.y - COLLISION_EPS
            && self.max.y > other.min.y + COLLISION_EPS
    }

    /// Точка внутри или на границе.
    pub fn contains_point(&self, point: Vec2) -> bool {
        point.cmpge(self.min).all() && point.cmple(self.max).all()
    }
}

/// Результат луча по миру (`Solids::raycast`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RayHit {
    /// Первое твёрдое тело на пути луча.
    pub entity: Entity,
    /// Расстояние от начала луча до входа в тело (0, если начало луча внутри тела).
    pub distance: f32,
    /// Точка входа.
    pub point: Vec2,
    /// Единичная нормаль грани входа; `Vec2::ZERO`, если начало луча внутри тела.
    pub normal: Vec2,
}

/// Метод слэбов: вход луча в AABB. Возвращает расстояние и нормаль грани входа.
fn ray_aabb_entry(
    origin: Vec2,
    direction: Vec2,
    max_distance: f32,
    aabb: &Aabb,
) -> Option<(f32, Vec2)> {
    let mut t_near = f32::NEG_INFINITY;
    let mut t_far = f32::INFINITY;
    let mut normal = Vec2::ZERO;

    for axis in [0_usize, 1] {
        let o = origin[axis];
        let d = direction[axis];
        if d.abs() < 1e-9 {
            // Луч параллелен слэбу: попадание возможно, только если начало внутри слэба.
            if o < aabb.min[axis] || o > aabb.max[axis] {
                return None;
            }
            continue;
        }
        let inv = 1.0 / d;
        let mut t1 = (aabb.min[axis] - o) * inv;
        let mut t2 = (aabb.max[axis] - o) * inv;
        if t1 > t2 {
            std::mem::swap(&mut t1, &mut t2);
        }
        if t1 > t_near {
            t_near = t1;
            normal = Vec2::ZERO;
            normal[axis] = -d.signum();
        }
        t_far = t_far.min(t2);
        if t_near > t_far {
            return None;
        }
    }

    if t_far < 0.0 {
        // Тело целиком позади луча.
        return None;
    }
    if t_near <= 0.0 {
        // Начало луча внутри тела.
        return Some((0.0, Vec2::ZERO));
    }
    if t_near > max_distance {
        return None;
    }
    Some((t_near, normal))
}

/// Луч против AABB. `direction` — единичный вектор. Возвращает расстояние до входа
/// (0, если начало внутри), только если оно ≤ `max_distance`. Луч, идущий вдоль грани,
/// считается попавшим.
pub fn ray_vs_aabb(origin: Vec2, direction: Vec2, max_distance: f32, aabb: &Aabb) -> Option<f32> {
    ray_aabb_entry(origin, direction, max_distance, aabb).map(|(distance, _)| distance)
}

type SolidData = (
    Entity,
    &'static Transform,
    &'static Collider,
    Option<&'static Door>,
);
type SolidFilter = Or<(With<Wall>, With<Door>)>;

/// Вид на все стены и двери мира. Только чтение.
///
/// Совместимость доступа: системы, пишущие `Transform` двигающихся тел, обязаны исключать
/// `Wall` и `Door` (`Without<Wall>, Without<Door>`) — иначе Bevy сочтёт доступ конфликтующим.
#[derive(SystemParam)]
pub struct Solids<'w, 's> {
    query: Query<'w, 's, SolidData, SolidFilter>,
}

impl Solids<'_, '_> {
    /// Все ТВЁРДЫЕ сейчас AABB (стены и закрытые двери), кроме `exclude` (своя сущность).
    pub fn aabbs(&self, exclude: Option<Entity>) -> impl Iterator<Item = (Entity, Aabb)> + '_ {
        self.query
            .iter()
            .filter_map(move |(entity, transform, collider, door)| {
                if Some(entity) == exclude || door.is_some_and(|door| door.open) {
                    return None;
                }
                Some((entity, Aabb::of(transform, collider)))
            })
    }

    /// Твёрдые тела, пересекающиеся с `aabb` (с допуском `COLLISION_EPS`).
    pub fn overlapping<'a>(
        &'a self,
        aabb: &'a Aabb,
        exclude: Option<Entity>,
    ) -> impl Iterator<Item = Entity> + 'a {
        self.aabbs(exclude)
            .filter(move |(_, solid)| aabb.overlaps(solid))
            .map(|(entity, _)| entity)
    }

    /// Пересекается ли `aabb` хотя бы с одним твёрдым телом.
    pub fn is_blocked(&self, aabb: &Aabb, exclude: Option<Entity>) -> bool {
        self.aabbs(exclude).any(|(_, solid)| aabb.overlaps(&solid))
    }

    /// Разрешённое смещение тела (центр `center`, половины размера `half_extents`) при
    /// желаемом смещении `delta`. Оси разрешаются раздельно, сначала X, потом Y: отсюда
    /// скольжение вдоль стен. Тело упирается в ближайшее твёрдое тело на пути (туннелирования
    /// нет при любой скорости), а застрявшее глубже `COLLISION_EPS` выходит свободно.
    pub fn resolve_move(
        &self,
        center: Vec2,
        half_extents: Vec2,
        delta: Vec2,
        exclude: Option<Entity>,
    ) -> Vec2 {
        let dx = self.allowed_travel(center, half_extents, delta.x, 0, exclude);
        let moved_x = Vec2::new(center.x + dx, center.y);
        let dy = self.allowed_travel(moved_x, half_extents, delta.y, 1, exclude);
        Vec2::new(dx, dy)
    }

    /// Допустимое смещение вдоль одной оси (0 — X, 1 — Y), со знаком `delta`.
    fn allowed_travel(
        &self,
        center: Vec2,
        half_extents: Vec2,
        delta: f32,
        axis: usize,
        exclude: Option<Entity>,
    ) -> f32 {
        if delta == 0.0 || !delta.is_finite() {
            return 0.0;
        }
        let other = 1 - axis;
        let mover = Aabb::from_center_half(center, half_extents);
        let mut allowed = delta.abs();

        for (_, solid) in self.aabbs(exclude) {
            // Тело мешает, только если перекрывается с движущимся по другой оси.
            if mover.min[other] >= solid.max[other] - COLLISION_EPS
                || mover.max[other] <= solid.min[other] + COLLISION_EPS
            {
                continue;
            }
            let gap = if delta > 0.0 {
                solid.min[axis] - mover.max[axis]
            } else {
                mover.min[axis] - solid.max[axis]
            };
            // Глубже допуска — тело позади или мы уже внутри: не блокирует.
            if gap < -COLLISION_EPS {
                continue;
            }
            allowed = allowed.min(gap.max(0.0));
        }
        allowed.copysign(delta)
    }

    /// Первое твёрдое тело на луче. `direction` нормализуется (нулевой — `None`).
    /// При равных расстояниях выбор среди них не определён.
    pub fn raycast(
        &self,
        origin: Vec2,
        direction: Vec2,
        max_distance: f32,
        exclude: Option<Entity>,
    ) -> Option<RayHit> {
        let direction = direction.normalize_or_zero();
        if direction == Vec2::ZERO {
            return None;
        }
        let mut best: Option<RayHit> = None;
        for (entity, aabb) in self.aabbs(exclude) {
            let Some((distance, normal)) = ray_aabb_entry(origin, direction, max_distance, &aabb)
            else {
                continue;
            };
            if best.is_none_or(|hit| distance < hit.distance) {
                best = Some(RayHit {
                    entity,
                    distance,
                    point: origin + direction * distance,
                    normal,
                });
            }
        }
        best
    }

    /// Видна ли точка `b` из точки `a`: стены и закрытые двери закрывают обзор, открытые
    /// двери — нет. Если `a` лежит внутри твёрдого тела, обзор закрыт.
    pub fn line_of_sight(&self, a: Vec2, b: Vec2) -> bool {
        let delta = b - a;
        let distance = delta.length();
        if distance <= COLLISION_EPS {
            return true;
        }
        self.raycast(a, delta / distance, distance, None).is_none()
    }
}
