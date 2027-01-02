//! Where a mark stands on a flat face as an annotation plane shows it: a datum's triangle has its
//! whole base on the line the face is there, and points out of the material.
//!
//! The line lies in the face and runs along the annotation plane. It is where that plane cuts the
//! face, or, when the plane passes the face by, the face's border nearest it. Seen square to the
//! plane, a face square to it is that line, wherever along the plane's normal it is taken.

use cad_values::{Plane, Vec2, Vec3};

use crate::label_place::segments_meet;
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

/// The way of a leader from the box with corners `min` and `max` to the apex of a triangle with the
/// base `base`, all on screen: points from the box's border to `apex`. Its last piece comes from
/// outside, never through the triangle's side or base: straight from a box in front of the apex (up to
/// 45 degrees off the way it points), else with a bend `step` in front of it, and round the triangle
/// from a box behind it. Straight too when the triangle has no height or the box covers the bend.
#[must_use]
pub fn leader_to_apex([min, max]: [Vec2; 2], apex: Vec2, base: [Vec2; 2], step: f64) -> Vec<Vec2> {
    let border = |to: Vec2| Vec2::new(to.x.max(min.x).min(max.x), to.y.max(min.y).min(max.y));
    let straight = vec![border(apex), apex];
    let middle = base[0].lerp(base[1], 0.5);
    let (Some(out), Some(side)) = (
        (apex - middle).unit_above(1e-9),
        (base[1] - base[0]).unit_above(1e-9),
    ) else {
        return straight;
    };
    let from = border(apex) - apex;
    if from.dot(out) >= from.len() * std::f64::consts::FRAC_1_SQRT_2 {
        return straight;
    }
    let bend = apex + out * step;
    if border(bend) == bend {
        return straight;
    }
    let clear = |a: Vec2, b: Vec2| {
        let sides = [(apex, base[0]), (base[0], base[1]), (base[1], apex)];
        sides.into_iter().all(|(c, d)| {
            let ends = [(a, c, d), (b, c, d), (c, a, b), (d, a, b)];
            !segments_meet(a, b, c, d)
                && ends
                    .into_iter()
                    .all(|(p, q, r)| point_segment_distance(p, q, r) > step * 0.3)
        })
    };
    if clear(border(bend), bend) {
        return vec![border(bend), bend, apex];
    }
    // Round the end of the base nearer the box.
    let to_box = (min.lerp(max, 0.5) - middle).dot(side);
    let way = side * if to_box < 0.0 { -1.0 } else { 1.0 };
    let past = way * (base[0].dist(base[1]) * 0.5 + step);
    let round = bend + past;
    if clear(border(round), round) {
        return vec![border(round), round, bend, apex];
    }
    let beside = middle + past;
    vec![border(beside), beside, round, bend, apex]
}

#[cfg(test)]
mod tests {
    use super::*;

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
            let (sin, cos) = f64::to_radians(degrees).sin_cos();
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

    /// From a box anywhere round the triangle the leader starts on the box's border, ends at the apex,
    /// comes there from outside and goes through no side of the triangle.
    #[test]
    fn a_leader_comes_to_the_apex_from_outside() {
        let (apex, base) = (
            Vec2::new(7.0, 0.0),
            [Vec2::new(0.0, -6.0), Vec2::new(0.0, 6.0)],
        );
        let path = |x: f64, y: f64| {
            let middle = Vec2::new(x, y);
            let half = Vec2::new(12.0, 9.0);
            leader_to_apex([middle - half, middle + half], apex, base, 8.0)
        };
        assert_eq!(path(60.0, 0.0), [Vec2::new(48.0, 0.0), apex]);
        // Straight above: one bend, 8 in front of the apex.
        assert_eq!(
            path(7.0, -60.0),
            [Vec2::new(15.0, -51.0), Vec2::new(15.0, 0.0), apex]
        );
        // Behind: round the lower end of the base, level with it or nearer.
        assert_eq!(
            path(-60.0, 0.0),
            [
                Vec2::new(-48.0, 9.0),
                Vec2::new(15.0, 14.0),
                Vec2::new(15.0, 0.0),
                apex
            ]
        );
        for turn in 0..72 {
            for away in [32.0, 60.0, 300.0] {
                let (sin, cos) = f64::to_radians(f64::from(turn) * 5.0).sin_cos();
                let (x, y) = (3.0 + away * cos, away * sin);
                let path = path(x, y);
                let (start, last) = (path[0], path[path.len() - 2]);
                assert_eq!(path.last(), Some(&apex));
                let on_border = ((start.x - x).abs() - 12.0)
                    .abs()
                    .min(((start.y - y).abs() - 9.0).abs());
                assert!(on_border < 1e-9, "{turn} {away}: {path:?}");
                let off = last - apex;
                assert!(off.x >= off.len() * 0.7, "{turn} {away}: {path:?}");
                for piece in path.windows(2) {
                    for corner in base {
                        assert!(
                            point_segment_distance(corner, piece[0], piece[1]) > 1.0,
                            "{turn} {away}: {path:?}"
                        );
                    }
                    assert!(
                        !segments_meet(piece[0], piece[1], base[0], base[1]),
                        "{turn} {away}: {path:?}"
                    );
                }
            }
        }
    }
}
