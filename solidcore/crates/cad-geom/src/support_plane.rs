//! The planes a thin wall run on to the next face stands on, and where it ends in an opening of the
//! material there. The kernel holding that material finds the faces and cuts the wall; where the
//! cut goes is here.

use cad_values::Vec3;

use crate::plane_geom::{WallFace, WallPlanes};
use crate::vec_geom::Vec3Geom;

impl WallPlanes {
    /// The two ends of the segment the wall starts from.
    #[must_use]
    pub fn segment(&self) -> Option<[Vec3; 2]> {
        let ends = |face: &WallFace| *face == WallFace::End;
        let mut ends = self.planes.iter().filter(|(face, _)| ends(face));
        let mut next = || ends.next().map(|(_, [at, _])| *at);
        Some([next()?, next()?])
    }

    /// The same wall from a longer segment: each of its ends moved on by `reach` and the length of
    /// the segment, so that the wall runs past everything within `reach` of either end.
    #[must_use]
    pub fn drawn_out(&self, reach: f64) -> Option<Self> {
        let [a, b] = self.segment()?;
        let by = reach + a.dist(b);
        let mut longer = self.clone();
        for (face, [at, out]) in &mut longer.planes {
            if *face == WallFace::End {
                *at += *out * by;
            }
        }
        Some(longer)
    }
}

/// A plane a wall run on from a segment stands on, and how far past it the wall ends where the
/// material on that plane has an opening.
#[derive(Clone, Copy, Debug)]
pub struct WallFloor {
    /// Where the travel from the middle of the segment meets the plane.
    at: Vec3,
    /// The plane's unit normal, on the side the wall travels to.
    normal: Vec3,
    /// The unit direction of the travel.
    along: Vec3,
    /// The unit direction along the segment, square to the travel.
    across: Vec3,
    /// How far the wall travels to `at`.
    travel: f64,
    /// How far past the plane it ends in an opening, along the travel.
    overlap: f64,
}

impl WallFloor {
    /// The plane square to `normal` (of any length, either way round) at the far end, along the
    /// travel `along`, of what reaches from `reach[0]` to `reach[1]` along that normal, under a wall
    /// from the segment `segment`. `None` where the travel is within `grazing` (the sine of an
    /// angle) of running along the plane, the segment runs along the travel, or a direction has no
    /// length.
    #[must_use]
    pub fn new(
        (normal, reach): (Vec3, [f64; 2]),
        [a, b]: [Vec3; 2],
        along: Vec3,
        overlap: f64,
        grazing: f64,
    ) -> Option<Self> {
        let (along, normal) = (along.normalized()?, normal.normalized()?);
        let facing = normal.dot(along);
        if !(facing.is_finite() && facing.abs() > grazing) {
            return None;
        }
        let (normal, height) = if facing > 0.0 {
            (normal, reach[1])
        } else {
            (-normal, -reach[0])
        };
        let (middle, run) = (a.lerp(b, 0.5), b - a);
        let travel = (height - middle.dot(normal)) / facing.abs();
        Some(Self {
            at: middle + along * travel,
            normal,
            along,
            across: (run - along * run.dot(along)).normalized()?,
            travel,
            overlap,
        })
    }

    /// The plane's unit normal, on the side the wall travels to.
    #[must_use]
    pub fn normal(&self) -> Vec3 {
        self.normal
    }

    /// The unit direction of the wall's travel.
    #[must_use]
    pub fn along(&self) -> Vec3 {
        self.along
    }

    /// The unit direction along the wall's segment, square to its travel.
    #[must_use]
    pub fn across(&self) -> Vec3 {
        self.across
    }

    /// How far the wall travels to the plane, from the middle of its segment.
    #[must_use]
    pub fn travel(&self) -> f64 {
        self.travel
    }

    /// How deep past the plane, straight down from it, what reaches from `lo` to `hi` along
    /// [`Self::normal`] begins and ends: less than 0 before it.
    #[must_use]
    pub fn depths(&self, [lo, hi]: [f64; 2]) -> [f64; 2] {
        let height = self.at.dot(self.normal);
        [lo - height, hi - height]
    }

    /// Whether what reaches from `reach[0]` to `reach[1]` along [`Self::normal`] lies past the plane
    /// or on it, within `tol`.
    #[must_use]
    pub fn is_before(&self, reach: [f64; 2], tol: f64) -> bool {
        self.depths(reach)[0] >= -tol
    }

    /// Whether `p` lies on the plane: within `tol` of it per mm of the travel, and of 1 mm.
    #[must_use]
    pub fn holds(&self, p: Vec3, tol: f64) -> bool {
        (p - self.at).dot(self.normal).abs() <= tol * (1.0 + self.travel.abs())
    }

    /// Whether the other plane lies the same way, within the angle `tol`.
    #[must_use]
    pub fn is_parallel(&self, other: &Self, tol: f64) -> bool {
        self.normal.dist(other.normal) <= tol
    }

    /// Whether the other is the same plane, within the angle `tol` and as [`Self::holds`] says.
    #[must_use]
    pub fn is_same(&self, other: &Self, tol: f64) -> bool {
        self.is_parallel(other, tol) && self.holds(other.at, tol)
    }

    /// Ends the wall at most halfway through material `depth` deep behind the plane, straight down
    /// from it.
    pub fn end_within(&mut self, depth: f64) {
        self.overlap = self.overlap.min(0.5 * depth / self.normal.dot(self.along));
    }

    /// Where the wall ends in an opening, and the distance from there to the farthest corner of
    /// the box from `lo` to `hi`.
    fn end(&self, [lo, hi]: [Vec3; 2]) -> (Vec3, f64) {
        let at = self.at + self.along * self.overlap;
        let far = Vec3::new(
            (lo.x - at.x).abs().max((hi.x - at.x).abs()),
            (lo.y - at.y).abs().max((hi.y - at.y).abs()),
            (lo.z - at.z).abs().max((hi.z - at.z).abs()),
        );
        (at, far.len())
    }

    /// The square across the travel at which the wall ends in an opening, and how deep a block on
    /// it, straight on along [`Self::normal`], holds all of the box from `lo` to `hi` past it.
    #[must_use]
    pub fn beyond(&self, bounds: [Vec3; 2]) -> ([Vec3; 4], f64) {
        let (at, far) = self.end(bounds);
        let size = 2.0 * far;
        let u = self.normal.any_perp() * size;
        let v = self.normal.cross(u);
        ([at - u - v, at + u - v, at + u + v, at - u + v], size)
    }

    /// The rectangle square to the travel, and how far a block on it, straight on along the
    /// travel, holds all of the box from `lo` to `hi` past the plane that lies from `span[0]` to
    /// `span[1]` along [`Self::across`]. An infinite end holds the box to its end there.
    #[must_use]
    pub fn column(&self, bounds: [Vec3; 2], span: [f64; 2]) -> ([Vec3; 4], f64) {
        let (at, far) = self.end(bounds);
        let size = 2.0 * far / self.normal.dot(self.along);
        let middle = at.dot(self.across);
        // (Not `clamp`, which panics where the box is no number.)
        let side = |s: f64| self.across * (s - middle).max(-size).min(size);
        let from = at - self.along * size;
        let (a, b) = (from + side(span[0]), from + side(span[1]));
        let v = self.along.cross(self.across) * size;
        ([a - v, b - v, b + v, a + v], 2.0 * size)
    }
}

/// Whether the stretch `span` along a wall holds all of `of`, within `tol`.
#[must_use]
pub fn span_holds(span: [f64; 2], of: [f64; 2], tol: f64) -> bool {
    of[0] >= span[0] - tol && of[1] <= span[1] + tol
}

/// The stretches along a wall to end it over for its openings at `open`, clear of those at `ended`
/// where it ends on the material: each drawn on halfway to the nearest of these on either side,
/// without end where there is none. Openings with nothing ended between them share one stretch, and
/// what lies partly over an opening goes with it.
#[must_use]
pub fn opening_spans(open: &[[f64; 2]], ended: &[[f64; 2]]) -> Vec<[f64; 2]> {
    let mut all: Vec<([f64; 2], bool)> = Vec::with_capacity(open.len() + ended.len());
    all.extend(open.iter().map(|span| (*span, true)));
    all.extend(ended.iter().map(|span| (*span, false)));
    all.sort_by(|a, b| a.0[0].total_cmp(&b.0[0]));
    let mut apart: Vec<([f64; 2], bool)> = Vec::new();
    for (span, opens) in all {
        match apart.last_mut() {
            Some((last, was)) if span[0] <= last[1] => {
                last[1] = last[1].max(span[1]);
                *was |= opens;
            }
            _ => apart.push((span, opens)),
        }
    }
    let mut spans: Vec<[f64; 2]> = Vec::new();
    // The end of the last stretch, and whether it was an opening.
    let (mut before, mut opened) = (f64::NEG_INFINITY, false);
    for ([lo, hi], opens) in apart {
        let between = before + 0.5 * (lo - before);
        match (opened, opens) {
            (false, true) => {
                let from = if before.is_finite() { between } else { before };
                spans.push([from, f64::INFINITY]);
            }
            (true, false) => {
                if let Some(last) = spans.last_mut() {
                    last[1] = between;
                }
            }
            _ => {}
        }
        (before, opened) = (hi, opens);
    }
    spans
}

/// The points at `steps` equal steps along the segment, with both its ends.
pub fn even_points([a, b]: [Vec3; 2], steps: u32) -> impl Iterator<Item = Vec3> {
    (0..=steps).map(move |i| a.lerp(b, f64::from(i) / f64::from(steps.max(1))))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plane_geom::DirectedWall;

    /// A wall from 5 to 25 along x, its line drawn out by 30 and its own 20 at both ends.
    #[test]
    fn a_wall_drawn_out_starts_from_the_longer_segment() {
        let segment = [Vec3::new(5.0, 7.0, 3.0), Vec3::new(25.0, 7.0, 3.0)];
        let wall = DirectedWall::new(segment, -Vec3::Z, false).unwrap();
        let planes = wall.planes(10.0, 2.0);
        assert_eq!(planes.segment(), Some(segment));
        let longer = planes.drawn_out(30.0).unwrap();
        let drawn = [Vec3::new(-45.0, 7.0, 3.0), Vec3::new(75.0, 7.0, 3.0)];
        assert_eq!(longer.segment(), Some(drawn));
        assert_eq!(longer.planes[..4], planes.planes[..4]);
    }

    /// A wall from 5 to 25 along x at z = 15 leans 3 along x for 4 down, onto a plate at z = 5: it
    /// travels 12.5 from its middle (15, 7, 15) to (22.5, 7, 5). In a hole it ends 1 further on,
    /// 0.8 down, or halfway through a plate 1 thick. Square to its travel it lies along
    /// (0.8, 0, 0.6), where the plate's point x = 22.5 is at 0.8 * 22.5 + 0.6 * 5 = 21.
    #[test]
    fn a_wall_floor_is_the_plane_the_wall_reaches() {
        let segment = [Vec3::new(5.0, 7.0, 15.0), Vec3::new(25.0, 7.0, 15.0)];
        let along = Vec3::new(3.0, 0.0, -4.0);
        let floor = |z: f64, normal: Vec3| {
            // (What lies from 2 above the plane down to it: the wall goes on to its far end.)
            let up = [z, z + 2.0];
            let reach = if normal.z < 0.0 { [-up[1], -up[0]] } else { up };
            WallFloor::new((normal, reach), segment, along, 1.0, 1e-6)
        };
        let near = |a: Vec3, b: Vec3| a.dist(b) < 1e-12;
        for up in [Vec3::Z * 3.0, -Vec3::Z] {
            let mut plate = floor(5.0, up).unwrap();
            assert!(near(plate.normal(), -Vec3::Z) && (plate.travel() - 12.5).abs() < 1e-12);
            assert!(near(plate.across(), Vec3::new(0.8, 0.0, 0.6)));
            let [begins, ends] = plate.depths([-8.0, -4.0]);
            assert!((begins + 3.0).abs() < 1e-12 && (ends - 1.0).abs() < 1e-12);
            assert!(plate.is_before([-5.0, -4.0], 1e-9) && !plate.is_before([-5.1, -4.0], 1e-9));
            assert!(plate.is_same(&floor(5.0, Vec3::Z).unwrap(), 1e-7));
            let lower = floor(4.999, Vec3::Z).unwrap();
            assert!(!plate.is_same(&lower, 1e-7) && plate.is_parallel(&lower, 1e-7));
            let bounds = [Vec3::new(0.0, 0.0, -10.0), Vec3::new(40.0, 40.0, 20.0)];
            for (z, depth) in [(4.2, 5.0), (4.5, 1.0)] {
                plate.end_within(depth);
                let (square, size) = plate.beyond(bounds);
                assert!(square.iter().all(|p| (p.z - z).abs() < 1e-12), "{square:?}");
                let (x, y) = (square.map(|p| p.x), square.map(|p| p.y));
                let holds = |of: [f64; 4], [lo, hi]: [f64; 2]| {
                    of.iter().any(|v| *v < lo) && of.iter().any(|v| *v > hi)
                };
                assert!(holds(x, [0.0, 40.0]) && holds(y, [0.0, 40.0]) && z - size < -10.0);
                let (corners, length) = plate.column(bounds, [20.0, f64::INFINITY]);
                let at = corners.map(|p| p.dot(plate.across()));
                assert!((at[0] - 20.0).abs() < 1e-9 && (at[3] - 20.0).abs() < 1e-9);
                assert!(
                    at[1] > 60.0 && at[2] > 60.0 && length > 60.0,
                    "{at:?} {length}"
                );
                assert!(holds(corners.map(|p| p.y), [0.0, 40.0]), "{corners:?}");
            }
            // A box that is none is no reason to panic.
            let none = Vec3::new(f64::NAN, f64::NAN, f64::NAN);
            let (_, length) = plate.column([none; 2], [20.0, 30.0]);
            assert!(length.is_nan());
        }
        assert!(floor(5.0, Vec3::Y).is_none() && floor(5.0, Vec3::ZERO).is_none());
        let points: Vec<Vec3> = even_points(segment, 2).collect();
        assert_eq!(points, [segment[0], Vec3::new(15.0, 7.0, 15.0), segment[1]]);
    }

    /// An opening from 4 to 6 between ends at 0 to 2 and 10 to 12 is ended from 3 to 8. With
    /// nothing beyond it the stretch has no end there, two openings side by side share one, and an
    /// end partly over an opening goes with it.
    #[test]
    fn openings_are_ended_halfway_to_what_lies_beside_them() {
        let (no, far) = (f64::NEG_INFINITY, f64::INFINITY);
        let spans = |open: &[[f64; 2]], ended: &[[f64; 2]]| opening_spans(open, ended);
        assert_eq!(spans(&[[4., 6.]], &[[10., 12.], [0., 2.]]), [[3., 8.]]);
        assert_eq!(spans(&[[4., 6.]], &[]), [[no, far]]);
        assert_eq!(spans(&[[7., 8.], [4., 6.]], &[[0., 2.]]), [[3., far]]);
        let two = spans(&[[0., 1.], [9., 10.]], &[[3., 5.]]);
        assert_eq!(two, [[no, 2.], [7., far]]);
        assert_eq!(spans(&[[4., 6.]], &[[5., 7.], [9., 10.]]), [[no, 8.]]);
        assert!(spans(&[], &[[5., 7.]]).is_empty());
        assert!(span_holds([no, 8.], [4., 8.], 1e-9) && !span_holds([3., 8.], [2., 4.], 1e-9));
    }
}
