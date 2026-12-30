//! Directions square to an edge of a face, or to a curve on one: the ones a strip leaving the edge
//! at an angle turns between (a ruled surface, a law extension), and the ones to either side of the
//! curve in the face.

use cad_values::Vec3;

use crate::det::DetMath;
use crate::vec_geom::Vec3Geom;

/// The directions a strip leaving an edge turns between: `zero` at no angle and `quarter` a quarter
/// turn on. Both are unit, square to the edge and to each other.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StripTurn {
    /// The unit way at no angle.
    pub zero: Vec3,
    /// The unit way a quarter turn on.
    pub quarter: Vec3,
}

impl StripTurn {
    /// The turn about an edge running along `along` (unit), from `reference` square to the edge
    /// towards the side `toward` lies on. `None` where the reference runs along the edge.
    #[must_use]
    pub fn new(along: Vec3, reference: Vec3, toward: Vec3) -> Option<Self> {
        let zero = (reference - along * reference.dot(along)).normalized()?;
        let quarter = along.cross(zero);
        Some(Self { zero, quarter: if quarter.dot(toward) < 0.0 { quarter * -1.0 } else { quarter } })
    }

    /// The unit direction at `angle` (radians).
    #[must_use]
    pub fn at(&self, angle: f64) -> Vec3 {
        self.zero * angle.det_cos() + self.quarter * angle.det_sin()
    }

    /// The same directions on the other side of the edge.
    #[must_use]
    pub fn reversed(&self) -> Self {
        Self { zero: self.zero * -1.0, quarter: self.quarter * -1.0 }
    }

    /// The turn read the other way: from the quarter back to the start. The direction at `angle`
    /// is this one's at a quarter turn less `angle`.
    #[must_use]
    pub fn from_quarter(&self) -> Self {
        Self { zero: self.quarter, quarter: self.zero }
    }
}

/// The unit direction to the left of a curve running along `along`, seen with `normal` pointing up,
/// in the plane square to `normal`. `None` where the curve runs along the normal.
#[must_use]
pub fn left_of(along: Vec3, normal: Vec3) -> Option<Vec3> {
    normal.cross(along).normalized()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn near(a: Vec3, b: Vec3) -> bool {
        (a - b).len() < 1e-12
    }

    /// An edge along y whose face lies at x < 0 facing up: no angle is the normal, a quarter turn
    /// on leaves the face; the reverse is the other side of both.
    #[test]
    fn a_strip_turns_from_its_reference_away_from_the_face() {
        for along in [Vec3::Y, Vec3::Y * -1.0] {
            let turn = StripTurn::new(along, Vec3::new(0.0, 3.0, 2.0), Vec3::X).unwrap();
            assert!(near(turn.zero, Vec3::Z) && near(turn.quarter, Vec3::X), "{turn:?}");
            let (s, c) = (0.5, 0.75f64.sqrt());
            assert!(near(turn.at(30f64.to_radians()), Vec3::new(s, 0.0, c)));
            assert!(near(turn.reversed().at(30f64.to_radians()), Vec3::new(-s, 0.0, -c)));
            // From the face's own direction, 30 degrees up to its normal.
            assert!(near(turn.from_quarter().at(30f64.to_radians()), Vec3::new(c, 0.0, s)));
        }
        assert_eq!(StripTurn::new(Vec3::Y, Vec3::Y, Vec3::X), None);
    }

    #[test]
    fn left_of_a_curve_is_seen_from_its_normal() {
        assert!(near(left_of(Vec3::X, Vec3::Z).unwrap(), Vec3::Y));
        assert!(near(left_of(Vec3::X, Vec3::Z * -2.0).unwrap(), Vec3::Y * -1.0));
        assert_eq!(left_of(Vec3::Z, Vec3::Z), None);
    }
}
