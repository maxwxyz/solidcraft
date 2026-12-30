//! A hole as the line it runs along: how far a point is from it, whether a part reaches into it, and
//! the motion that takes it from where it was to where it is (tangency-labs/solidcraft#39271).

use cad_values::Vec3;

use crate::affine::{Matrix, apply_point, concat, rotation, translation};
use crate::vec_geom::{Vec3Geom, line_point_distance, span_along};

/// The line of a hole: where it starts, the way it runs and how far.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HoleLine {
    /// The end it starts at: the point it is drilled at.
    pub at: Vec3,
    /// The unit direction it runs in; zero when only a point of the hole is known.
    pub axis: Vec3,
    /// How far it runs from `at` along `axis`; 0 when that is not known.
    pub depth: f64,
}

impl HoleLine {
    /// A hole drilled at `at` in direction `way`, of a depth that is not known.
    #[must_use]
    pub fn drilled(at: Vec3, way: Vec3) -> Self {
        Self {
            at,
            axis: way.normalized().unwrap_or(Vec3::ZERO),
            depth: 0.0,
        }
    }

    /// The hole from `from` to `to`. Where the two are one point, the hole is only that point.
    #[must_use]
    pub fn between(from: Vec3, to: Vec3) -> Self {
        let line = Self::drilled(from, to - from);
        Self {
            depth: (to - from).dot(line.axis),
            ..line
        }
    }

    /// The line where the rigid motion `m` takes it.
    #[must_use]
    pub fn moved(&self, m: &Matrix) -> Self {
        let turn = |a: Vec3| {
            Vec3::new(
                a.x * m[0][0] + a.y * m[1][0] + a.z * m[2][0],
                a.x * m[0][1] + a.y * m[1][1] + a.z * m[2][1],
                a.x * m[0][2] + a.y * m[1][2] + a.z * m[2][2],
            )
        };
        Self {
            at: Vec3::from(apply_point(m, self.at.into())),
            axis: turn(self.axis).normalized().unwrap_or(Vec3::ZERO),
            depth: self.depth,
        }
    }

    /// The point halfway along the hole.
    #[must_use]
    pub fn middle(&self) -> Vec3 {
        self.at + self.axis * (self.depth * 0.5)
    }

    /// How far `point` is from the line, made longer at both ends; from the hole's point when its
    /// direction is not known.
    #[must_use]
    pub fn distance(&self, point: Vec3) -> f64 {
        line_point_distance(self.at, self.axis, point)
    }

    /// Those of `holes` whose lines are nearest to `point`, and as near as the nearest within
    /// `tolerance`: the ones on one axis. One that is no finite distance away is left out.
    #[must_use]
    pub fn on_nearest_axis<T>(
        holes: Vec<(T, Self)>,
        point: Vec3,
        tolerance: f64,
    ) -> Vec<(T, Self)> {
        let off = |line: &Self| Some(line.distance(point)).filter(|off| off.is_finite());
        let nearest = holes
            .iter()
            .filter_map(|(_, line)| off(line))
            .fold(f64::INFINITY, f64::min);
        holes
            .into_iter()
            .filter(|(_, line)| off(line).is_some_and(|off| off <= nearest + tolerance))
            .collect()
    }

    /// Whether the box `min`..`max` reaches, along the line, a stretch of the hole or comes within
    /// `tolerance` of one. The box is measured by its corners, so one that is not square to the line
    /// counts as longer than what is in it. True for a hole whose direction is not known.
    #[must_use]
    pub fn meets_box(&self, min: Vec3, max: Vec3, tolerance: f64) -> bool {
        let [low, high] = span_along(min, max, self.at, self.axis);
        low <= self.depth + tolerance && high >= -tolerance
    }

    /// The motion that takes what sits in this hole along to where the hole is `now`: the least turn
    /// from its direction to the new one, and the way it went. Across the hole that is all of it.
    /// Along it, it is what both ends went, so a hole that only gets deeper takes nothing along. A
    /// hole with a depth has no way in: run through from its other end it is the same hole. `None`
    /// for numbers that are not finite.
    #[must_use]
    pub fn motion_to(&self, now: &Self) -> Option<Matrix> {
        if self.axis == Vec3::ZERO || now.axis == Vec3::ZERO {
            return translation((now.middle() - self.middle()).into()).ok();
        }
        let turned_round = self.depth > 0.0 && now.depth > 0.0 && self.axis.dot(now.axis) < 0.0;
        let now = if turned_round {
            Self {
                at: now.at + now.axis * now.depth,
                axis: -now.axis,
                depth: now.depth,
            }
        } else {
            *now
        };
        let went = now.at - self.at;
        let start = went.dot(now.axis);
        let end = start + now.depth - self.depth;
        let both = if start * end <= 0.0 {
            0.0
        } else if start.abs() < end.abs() {
            start
        } else {
            end
        };
        let shift = translation((went + now.axis * (both - start)).into()).ok()?;
        let across = self.axis.cross(now.axis);
        let (about, sine) = match across.normalized() {
            Some(about) => (about, across.length()),
            None if self.axis.dot(now.axis) > 0.0 => return Some(shift),
            None => (self.axis.any_perp(), 0.0),
        };
        let angle = crate::det::atan2(sine, self.axis.dot(now.axis));
        let turn = rotation(self.at.into(), about.into(), angle).ok()?;
        Some(concat(&turn, &shift))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn near(a: Vec3, b: Vec3) -> bool {
        a.distance(b) < 1e-12
    }

    fn takes(m: &Matrix, p: Vec3) -> Vec3 {
        Vec3::from(apply_point(m, p.into()))
    }

    #[test]
    fn the_holes_on_the_axis_nearest_to_a_point_are_told_from_the_others() {
        let down = |x: f64, z: f64| HoleLine::drilled(Vec3::new(x, 0.0, z), -Vec3::Z);
        let nowhere = HoleLine::drilled(Vec3::new(f64::NAN, 0.0, 0.0), -Vec3::Z);
        let holes = vec![
            ('a', down(0.0, 10.0)),
            ('b', down(0.0, 30.0)),
            ('c', down(30.0, 10.0)),
            ('d', nowhere),
        ];
        let at = |x: f64| -> Vec<char> {
            HoleLine::on_nearest_axis(holes.clone(), Vec3::new(x, 1.0, -50.0), 1e-6)
                .into_iter()
                .map(|(name, _)| name)
                .collect()
        };
        assert_eq!((at(14.0), at(16.0)), (vec!['a', 'b'], vec!['c']));
        assert!(HoleLine::on_nearest_axis(vec![('d', nowhere)], Vec3::ZERO, 1e-6).is_empty());
    }

    #[test]
    fn a_hole_moves_what_sits_in_it_by_the_way_it_went() {
        let was = HoleLine::drilled(Vec3::new(10.0, 10.0, 5.0), -Vec3::Z);
        let now = HoleLine::drilled(Vec3::new(20.0, 12.0, 8.0), -Vec3::Z);
        let m = was.motion_to(&now).unwrap();
        assert!(near(
            takes(&m, Vec3::new(1.0, 2.0, 3.0)),
            Vec3::new(11.0, 4.0, 6.0)
        ));
        assert_eq!(was.motion_to(&was).unwrap(), translation([0.0; 3]).unwrap());
    }

    #[test]
    fn a_hole_drilled_in_another_direction_turns_what_sits_in_it() {
        let was = HoleLine::drilled(Vec3::new(1.0, 0.0, 0.0), Vec3::Z);
        let now = HoleLine::drilled(Vec3::new(0.0, 2.0, 0.0), Vec3::X);
        let m = was.motion_to(&now).unwrap();
        // A point 3 along the hole and one beside it, along the axis the turn leaves alone.
        assert!(near(
            takes(&m, Vec3::new(1.0, 0.0, 3.0)),
            Vec3::new(3.0, 2.0, 0.0)
        ));
        assert!(near(
            takes(&m, Vec3::new(1.0, 1.0, 0.0)),
            Vec3::new(0.0, 3.0, 0.0)
        ));
        // From the other side: a half turn, about whichever line across the hole.
        let m = was.motion_to(&HoleLine::drilled(was.at, -Vec3::Z)).unwrap();
        assert!(near(
            takes(&m, Vec3::new(1.0, 0.0, 3.0)),
            Vec3::new(1.0, 0.0, -3.0)
        ));
    }

    #[test]
    fn a_cut_takes_along_only_what_both_its_ends_went() {
        let (a, b) = (Vec3::new(4.0, 0.0, 0.0), Vec3::new(4.0, 0.0, 5.0));
        let was = HoleLine::between(a, b);
        let up = |by: f64| Vec3::Z * by;
        let went = |from: Vec3, to: Vec3| {
            takes(
                &was.motion_to(&HoleLine::between(from, to)).unwrap(),
                Vec3::ZERO,
            )
        };
        assert!(near(went(a, b + up(3.0)), Vec3::ZERO), "only deeper");
        assert!(
            near(went(a - up(3.0), b), Vec3::ZERO),
            "only deeper, at its other end"
        );
        assert!(near(went(a + up(2.0), b + up(2.0)), up(2.0)));
        assert!(
            near(went(a + up(2.0), b + up(6.0)), up(2.0)),
            "further, and deeper"
        );
        assert!(
            near(went(b, a), Vec3::ZERO),
            "run through from its other end"
        );
        assert!(near(went(b + Vec3::X, a + Vec3::X), Vec3::X));
    }

    #[test]
    fn a_hole_known_by_a_point_alone_only_shifts() {
        let was = HoleLine::between(Vec3::X, Vec3::X);
        assert_eq!((was.axis, was.depth), (Vec3::ZERO, 0.0));
        let m = was.motion_to(&HoleLine::drilled(Vec3::Y, Vec3::Z)).unwrap();
        assert!(near(takes(&m, Vec3::ZERO), Vec3::Y - Vec3::X));
        assert!((was.distance(Vec3::new(1.0, 3.0, 4.0)) - 5.0).abs() < 1e-12);
        assert!(was.meets_box(Vec3::new(8.0, 8.0, 8.0), Vec3::new(9.0, 9.0, 9.0), 0.0));
    }

    #[test]
    fn a_part_meets_the_hole_it_reaches_into() {
        let cut = HoleLine::between(Vec3::ZERO, Vec3::new(0.0, 0.0, 5.0));
        let part = |low: f64, high: f64| {
            cut.meets_box(Vec3::new(-3.0, -3.0, low), Vec3::new(3.0, 3.0, high), 1e-6)
        };
        assert!(part(-10.0, 1.0) && part(5.0, 6.0) && part(-1.0, 0.0) && part(2.0, 3.0));
        assert!(!part(5.1, 6.0) && !part(-3.0, -0.1));
        // Of a drilled hole only its mouth is known.
        let hole = HoleLine::drilled(Vec3::new(0.0, 0.0, 5.0), -Vec3::Z);
        assert!(hole.meets_box(Vec3::new(-1.0, -1.0, -4.0), Vec3::new(1.0, 1.0, 9.0), 0.0));
        assert!(!hole.meets_box(Vec3::new(-1.0, -1.0, -4.0), Vec3::new(1.0, 1.0, 4.0), 0.0));
    }

    #[test]
    fn a_moved_line_keeps_its_depth_and_numbers_that_are_not_finite_give_no_motion() {
        let line = HoleLine::between(Vec3::ZERO, Vec3::new(0.0, 0.0, 5.0));
        let quarter = rotation([0.0; 3], [1.0, 0.0, 0.0], std::f64::consts::FRAC_PI_2).unwrap();
        let moved = line.moved(&quarter);
        assert!(near(moved.axis, -Vec3::Y) && moved.depth == 5.0);
        assert!(near(moved.middle(), Vec3::new(0.0, -2.5, 0.0)));
        let lost = HoleLine::drilled(Vec3::new(f64::NAN, 0.0, 0.0), Vec3::Z);
        assert!(line.motion_to(&lost).is_none());
    }
}
