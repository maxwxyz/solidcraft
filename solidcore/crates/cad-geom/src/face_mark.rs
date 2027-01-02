//! Where a mark stands on a flat face as an annotation plane shows it: a datum's triangle has its
//! whole base on the line the face is there, and points out of the material.
//!
//! The line lies in the face and runs along the annotation plane. It is where that plane cuts the
//! face, or, when the plane passes the face by, the face's border nearest it. Seen square to the
//! plane, a face square to it is that line, wherever along the plane's normal it is taken.

use cad_values::{Plane, Vec2, Vec3};

use crate::label_place::{segment_meets_box, segments_meet};
use crate::plane_geom::PlaneGeom as _;
use crate::polyline::point_segment_distance;
use crate::vec_geom::{Vec2Geom as _, Vec3Geom as _};

/// A face less than 10 degrees off parallel to the annotation plane, as one with a draft can be, is
/// written on as an area there and not as a line: the cosine of that angle.
const MOST_LEAN: f64 = 0.984_807_753_012_208;

/// The line a flat face is in an annotation plane, for a mark put at one point of the face.
#[derive(Clone, Debug, PartialEq)]
pub struct FaceMark {
    /// The middle of the mark's base, on the line.
    pub at: Vec3,
    /// Along the line, a unit vector.
    pub along: Vec3,
    /// Out of the material in the annotation plane, a unit vector square to `along`.
    pub out: Vec3,
    /// Where the line is on the face: distances from `at` along `along`, each from less to more.
    pub on: Vec<[f64; 2]>,
}

impl FaceMark {
    /// The mark at `near`, a point of the flat face with outward unit `normal`, in annotation plane
    /// `plane`. `reach`: how far the face reaches along the plane's normal, two points of it in either
    /// order. Where the line is on the face is for the caller to add ([`FaceMark::cover`]). None for a
    /// face parallel to the plane or less than 10 degrees off it, which has no one line there to use.
    #[must_use]
    pub fn new(near: Vec3, normal: Vec3, plane: &Plane, reach: [Vec3; 2]) -> Option<FaceMark> {
        let across = plane.normal();
        let lean = normal.dot(across);
        if lean.is_nan() || lean.abs() > MOST_LEAN {
            return None;
        }
        let along = across.cross(normal).normalized()?;
        let out = (normal - across * lean).normalized()?;
        // In the face, square to the line, to the side the plane's normal points to.
        let up = (across - normal * lean).normalized()?;
        let level = |p: Vec3| (p - plane.origin).dot(across);
        let [a, b] = reach.map(level);
        let (low, high) = (a.min(b), a.max(b));
        let to = 0.0_f64.max(low).min(high);
        let at = near + up * ((to - level(near)) / up.dot(across));
        at.is_finite().then(|| FaceMark {
            at,
            along,
            out,
            on: Vec::new(),
        })
    }

    /// The line's point as far into the face from its border as a cut there must be to find what the
    /// face is beside the border: a thousandth of its `reach` along the plane's normal. The line itself
    /// where the plane cuts the face farther in than that.
    #[must_use]
    pub fn cut_at(&self, plane: &Plane, reach: [Vec3; 2]) -> Vec3 {
        let across = plane.normal();
        let level = |p: Vec3| (p - plane.origin).dot(across);
        let [a, b] = reach.map(level);
        let (low, high) = (a.min(b), a.max(b));
        let inset = (high - low) * 1e-3;
        let now = level(self.at);
        self.at + across * (now.max(low + inset).min(high - inset) - now)
    }

    /// Says the line is on the face between each two points of `pieces`. A piece with a point that is
    /// not finite is left out.
    pub fn cover(&mut self, pieces: impl IntoIterator<Item = [Vec3; 2]>) {
        let along = |p: Vec3| (p - self.at).dot(self.along);
        let spans = pieces
            .into_iter()
            .map(|ends| ends.map(along))
            .filter(|ends| ends.iter().all(|t| t.is_finite()))
            .map(|[a, b]| [a.min(b), a.max(b)]);
        self.on.extend(spans);
    }

    /// The point of the face on the line nearest the one `t` along it from `at`, as a distance along
    /// it too: `t` itself where the line is on the face there. None when it is nowhere.
    #[must_use]
    pub fn nearest_on(&self, t: f64) -> Option<f64> {
        let on = self.on.iter().map(|[a, b]| t.max(*a).min(*b));
        on.min_by(|a, b| (a - t).abs().total_cmp(&(b - t).abs()))
    }

    /// The same mark where `to` takes a point and `turn` a direction: the face in its placement.
    #[must_use]
    pub fn placed(&self, to: impl Fn(Vec3) -> Vec3, turn: impl Fn(Vec3) -> Vec3) -> FaceMark {
        FaceMark {
            at: to(self.at),
            along: turn(self.along),
            out: turn(self.out),
            on: self.on.clone(),
        }
    }
}

/// The middle of the side of the box with corners `min` and `max` that faces `to`: of the side `to` is
/// farthest out from. A line from it to a `to` outside the box doesn't run through the box.
#[must_use]
pub fn facing_side([min, max]: [Vec2; 2], to: Vec2) -> Vec2 {
    let middle = min.lerp(max, 0.5);
    let sides = [
        (min.x - to.x, Vec2::new(min.x, middle.y)),
        (to.x - max.x, Vec2::new(max.x, middle.y)),
        (min.y - to.y, Vec2::new(middle.x, min.y)),
        (to.y - max.y, Vec2::new(middle.x, max.y)),
    ];
    let [first, rest @ ..] = sides;
    let farthest = |best: (f64, Vec2), side: (f64, Vec2)| if side.0 > best.0 { side } else { best };
    rest.into_iter().fold(first, farthest).1
}

/// How many times its usual distance off the apex a leader's bend may stand, to pass the triangle.
const MOST_STEPS: f64 = 4.0;

/// The way of a leader from the box with corners `min` and `max` to the apex of a triangle with the
/// base `base`, all on screen. It starts in the middle of the box's side that faces it
/// ([`facing_side`]), and its last piece runs in the triangle's axis, from outside. So it is straight
/// when the box stands in that axis, else it has one bend, `step` in front of the apex, or farther when
/// a box behind the triangle needs that to pass it. From a box right behind the triangle it goes round
/// it, with a second bend. With a triangle of no height, or a box over the apex, it goes straight there.
#[must_use]
pub fn leader_to_apex(bounds: [Vec2; 2], apex: Vec2, base: [Vec2; 2], step: f64) -> Vec<Vec2> {
    let [min, max] = bounds;
    let first = facing_side(bounds, apex);
    let straight = vec![first, apex];
    let middle = base[0].lerp(base[1], 0.5);
    let covers = |p: Vec2| p.x >= min.x && p.x <= max.x && p.y >= min.y && p.y <= max.y;
    let (Some(out), Some(side)) = (
        (apex - middle).unit_above(1e-9),
        (base[1] - base[0]).unit_above(1e-9),
    ) else {
        return straight;
    };
    // Seen at an angle, the axis need not be square to the base on screen.
    let square = side.cross(out);
    if square.abs() < 1e-3 || covers(apex) {
        return straight;
    }
    // How far `p` is beside the axis, along the base, and in front of the base, along the axis.
    let in_axis = |p: Vec2| {
        let p = p - middle;
        [p.cross(out) / square, side.cross(p) / square]
    };
    let height = apex.dist(middle);
    let [beside, front] = in_axis(first);
    if beside.abs() <= 0.01 * step && front > height {
        return straight;
    }
    // A box nearer than the bend: half way to it.
    let meets_box = |t: f64| segment_meets_box(apex, apex + out * t, min, max);
    let mut near = step;
    if meets_box(step) {
        let mut free = 0.0;
        for _ in 0..24 {
            let half = 0.5 * (free + near);
            if meets_box(half) {
                near = half;
            } else {
                free = half;
            }
        }
        near *= 0.5;
    }
    let half = 0.5 * base[0].dist(base[1]);
    let pass = half + 0.4 * step;
    let clear = |a: Vec2, b: Vec2| {
        let sides = [(apex, base[0]), (base[0], base[1]), (base[1], apex)];
        sides.into_iter().all(|(c, d)| !segments_meet(a, b, c, d))
            && base
                .into_iter()
                .all(|corner| point_segment_distance(corner, a, b) > 0.2 * step)
    };
    let bend = apex + out * near;
    let from = facing_side(bounds, bend);
    let [beside, front] = in_axis(from);
    // Where the line from `from` has to meet the axis to pass the base's corner.
    let past_corner = if front < 0.0 && beside.abs() > pass {
        pass * -front / (beside.abs() - pass) - height
    } else {
        near
    };
    if past_corner <= MOST_STEPS * step {
        let bend = apex + out * past_corner.max(near);
        let from = facing_side(bounds, bend);
        if !covers(bend) && clear(from, bend) {
            return vec![from, bend, apex];
        }
    }
    // Round the end of the base nearer the box.
    let [beside, _] = in_axis(min.lerp(max, 0.5));
    let past = side * ((half + step) * if beside < 0.0 { -1.0 } else { 1.0 });
    let round = bend + past;
    let from = facing_side(bounds, round);
    if covers(round) || clear(from, round) {
        return vec![from, round, bend, apex];
    }
    let level = middle + past;
    vec![facing_side(bounds, level), level, round, bend, apex]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::det::sin_cos;

    /// The front view's plane at depth `y`: X to the right, Z up, its normal to the viewer at -Y.
    fn front(y: f64) -> Plane {
        Plane::new(
            Vec3::new(0.0, y, 0.0),
            Vec3::new(1.0, 0.0, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
        )
        .unwrap()
    }

    fn close(a: Vec3, b: [f64; 3]) -> bool {
        a.dist(Vec3::new(b[0], b[1], b[2])) < 1e-12
    }

    /// The right face of a 40 x 20 x 10 box marked at its middle: the line is upright, on the face where
    /// the plane cuts it, and on its nearest border where the plane passes by.
    #[test]
    fn the_line_is_where_the_plane_cuts_the_face_or_its_nearest_border() {
        let (near, normal) = (Vec3::new(40.0, 10.0, 5.0), Vec3::new(1.0, 0.0, 0.0));
        let reach = [Vec3::new(40.0, 0.0, 0.0), Vec3::new(40.0, 20.0, 10.0)];
        for (depth, y, cut) in [
            (0.0, 0.0, 0.02),
            (7.0, 7.0, 7.0),
            (-30.0, 0.0, 0.02),
            (50.0, 20.0, 19.98),
        ] {
            let plane = front(depth);
            for reach in [reach, [reach[1], reach[0]]] {
                let mark = FaceMark::new(near, normal, &plane, reach).unwrap();
                assert!(
                    close(mark.at, [40.0, y, 5.0]) && close(mark.out, [1.0, 0.0, 0.0]),
                    "{mark:?}"
                );
                assert!(mark.along.z.abs() == 1.0, "{mark:?}");
                assert!(close(mark.cut_at(&plane, reach), [40.0, cut, 5.0]));
            }
        }
    }

    /// A face with a draft of 3 degrees still has its line; so has one that leans, until it is
    /// 10 degrees off parallel to the plane.
    #[test]
    fn a_face_seen_as_an_area_has_no_line() {
        let near = Vec3::new(1.0, 2.0, 3.0);
        for (degrees, has) in [
            (0.0, true),
            (3.0, true),
            (-45.0, true),
            (79.9, true),
            (80.1, false),
            (90.0, false),
        ] {
            let (sin, cos) = sin_cos(f64::to_radians(degrees));
            let normal = Vec3::new(cos, sin, 0.0);
            let mark = FaceMark::new(near, normal, &front(2.0), [near, near]);
            assert_eq!(mark.is_some(), has, "{degrees}");
            if let Some(mark) = mark {
                assert!(close(mark.at, [1.0, 2.0, 3.0]) && close(mark.out, [1.0, 0.0, 0.0]));
                assert!(mark.along.dot(normal).abs() < 1e-12 && mark.along.y.abs() < 1e-12);
            }
        }
        assert!(
            FaceMark::new(
                near,
                Vec3::new(f64::NAN, 0.0, 0.0),
                &front(0.0),
                [near, near]
            )
            .is_none()
        );
    }

    /// Past the face, and over a gap in it, the nearest point of the face is known.
    #[test]
    fn what_is_past_the_face_finds_the_way_back_to_it() {
        let near = Vec3::new(40.0, 10.0, 1.0);
        let mut mark =
            FaceMark::new(near, Vec3::new(1.0, 0.0, 0.0), &front(10.0), [near, near]).unwrap();
        assert_eq!(mark.nearest_on(0.0), None);
        let up = mark.along.z;
        let piece = |a: f64, b: f64| [Vec3::new(40.0, 10.0, a), Vec3::new(40.0, 10.0, b)];
        mark.cover([piece(0.0, 2.0), piece(9.0, 7.0), piece(f64::NAN, 3.0)]);
        assert_eq!(mark.on.len(), 2);
        let found =
            [-5.0, 0.0, 0.5, 3.0, 5.0, 20.0].map(|z| 1.0 + up * mark.nearest_on(up * z).unwrap());
        assert_eq!(found, [0.0, 1.0, 1.5, 2.0, 7.0, 9.0]);
        let moved = mark.placed(|p| p + Vec3::new(0.0, 0.0, 3.0), |v| v);
        assert!(close(moved.at, [40.0, 10.0, 4.0]) && moved.on == mark.on);
    }

    /// A triangle that points to the right, its apex at (7, 0), and the way to it from a box 24 x 18 with
    /// its middle at (`x`, `y`).
    fn way_from(x: f64, y: f64) -> Vec<Vec2> {
        let (middle, half) = (Vec2::new(x, y), Vec2::new(12.0, 9.0));
        let base = [Vec2::new(0.0, -6.0), Vec2::new(0.0, 6.0)];
        leader_to_apex(
            [middle - half, middle + half],
            Vec2::new(7.0, 0.0),
            base,
            8.0,
        )
    }

    /// In the axis the leader is straight, beside it there is one bend, and it starts in the middle of the
    /// side that faces the bend. Right behind the triangle it goes round it.
    #[test]
    fn a_leader_bends_once_beside_the_axis() {
        let points = |points: &[[f64; 2]]| {
            points
                .iter()
                .map(|[x, y]| Vec2::new(*x, *y))
                .collect::<Vec<_>>()
        };
        for (x, y, way) in [
            (60.0, 0.0, &[[48.0, 0.0], [7.0, 0.0]][..]),
            (60.0, 20.0, &[[48.0, 20.0], [15.0, 0.0], [7.0, 0.0]]),
            (15.0, -60.0, &[[15.0, -51.0], [15.0, 0.0], [7.0, 0.0]]),
            (-20.0, 60.0, &[[-20.0, 51.0], [15.0, 0.0], [7.0, 0.0]]),
            (
                -60.0,
                0.0,
                &[[-48.0, 0.0], [15.0, 14.0], [15.0, 0.0], [7.0, 0.0]],
            ),
        ] {
            assert_eq!(way_from(x, y), points(way), "from ({x}, {y})");
        }
        // Behind and to the side: the bend is farther out, so that the line passes the base's corner by
        // 3.2. From (-48, 30), 48 behind the base, it meets the axis 9.2 * 48 / (30 - 9.2) in front of it.
        let way = way_from(-60.0, 30.0);
        assert!(way.len() == 3 && way[1].dist(Vec2::new(9.2 * 48.0 / 20.8, 0.0)) < 1e-9);
    }

    /// From a box anywhere round the triangle the leader starts in the middle of a side, doesn't cross the
    /// box, comes to the apex along the axis from outside, and goes through no side of the triangle. Once
    /// round, it changes sides or bends at a few places only, not to and fro.
    #[test]
    fn a_leader_comes_to_the_apex_in_its_axis() {
        let (apex, base) = (
            Vec2::new(7.0, 0.0),
            [Vec2::new(0.0, -6.0), Vec2::new(0.0, 6.0)],
        );
        for away in [32.0, 60.0, 300.0] {
            let mut changes = 0;
            let mut before = (2, Vec2::new(-12.0, 0.0));
            for turn in 1..=720 {
                let (sin, cos) = sin_cos(f64::to_radians(f64::from(turn) * 0.5));
                let (x, y) = (3.0 + away * cos, away * sin);
                let way = way_from(x, y);
                let (start, last) = (way[0] - Vec2::new(x, y), way[way.len() - 2]);
                let middle = [[12.0, 0.0], [0.0, 9.0]];
                assert!(
                    middle.iter().any(|m| (start.x.abs() - m[0]).abs() < 1e-9
                        && (start.y.abs() - m[1]).abs() < 1e-9)
                );
                assert!(
                    way.last() == Some(&apex) && last.x > apex.x && last.y.abs() <= 0.08,
                    "{way:?}"
                );
                for piece in way.windows(2) {
                    let (a, b) = (piece[0], piece[1]);
                    assert!(!segments_meet(a, b, base[0], base[1]), "{way:?}");
                    assert!(
                        base.iter()
                            .all(|corner| point_segment_distance(*corner, a, b) > 1.0),
                        "{way:?}"
                    );
                    let inner = Vec2::new(11.99, 8.99);
                    let centre = Vec2::new(x, y);
                    assert!(
                        !segment_meets_box(a, b, centre - inner, centre + inner),
                        "{way:?}"
                    );
                }
                let key = (way.len(), start);
                let same = key.0 == before.0 && key.1.dist(before.1) < 1e-6;
                changes += usize::from(!same);
                before = key;
            }
            assert!(changes <= 10, "{changes} changes of way at {away}");
        }
    }
}
