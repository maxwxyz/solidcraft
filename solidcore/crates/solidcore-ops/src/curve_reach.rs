//! How far a set of edges reaches along x, y and z: from where each curve ends and turns back
//! ([`ExactCurve::turns_along`]), for a caller that compares an opening with the sheet it is in.

use cad_geom::values::Aabb3;
use solidcore_record::brep::Curve;

use crate::eval_curve::ExactCurve;

/// How far `curves` reach along x, y and z (mm), each over its interval; zero for none. A curve that
/// cannot be read adds nothing, and one whose turns are not known counts by points along it, so it
/// can reach a little farther than this says.
#[must_use]
pub fn reach<'a>(curves: impl IntoIterator<Item = (&'a Curve, [f64; 2])>) -> [f64; 3] {
    /// Points along a curve whose turns are not known.
    const SAMPLES: u32 = 32;
    let mut bounds = Aabb3::default();
    for (curve, range) in curves {
        let Ok(curve) = ExactCurve::read(curve) else {
            continue;
        };
        let mut add = |t: f64| {
            if let Some(p) = curve.point(t) {
                bounds.add(p);
            }
        };
        range.into_iter().for_each(&mut add);
        for axis in [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]] {
            match curve.turns_along(range, axis.into()) {
                Some(turns) => turns.into_iter().for_each(&mut add),
                None => (1..SAMPLES).for_each(|k| {
                    add(range[0] + (range[1] - range[0]) * f64::from(k) / f64::from(SAMPLES));
                }),
            }
        }
    }
    bounds.size().into()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// An arc reaches as far as where it turns back, which no end of it says, and edges together
    /// reach from the least of them to the greatest.
    #[test]
    fn curves_reach_to_where_they_turn_back() {
        let line = Curve::Line {
            start: [0.0, -3.0, 2.0],
            end: [4.0, 1.0, 2.0],
        };
        // A parabola through (0, 0, 0), (5, 5, 0) at its top and (10, 0, 0).
        let arch = Curve::Spline {
            knots: vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0],
            points: vec![[0.0, 0.0, 0.0], [5.0, 10.0, 0.0], [10.0, 0.0, 0.0]],
        };
        let near = |a: [f64; 3], b: [f64; 3]| a.iter().zip(b).all(|(a, b)| (a - b).abs() < 1e-9);
        let whole = reach([(&arch, [0.0, 1.0])]);
        assert!(near(whole, [10.0, 5.0, 0.0]), "{whole:?}");
        // Up to three tenths of it, before the top: y is 20 t (1 - t).
        let part = reach([(&arch, [0.0, 0.3])]);
        assert!(near(part, [3.0, 4.2, 0.0]), "{part:?}");
        let both = reach([(&arch, [0.0, 1.0]), (&line, [0.0, 1.0])]);
        assert!(near(both, [10.0, 8.0, 2.0]), "{both:?}");
        assert_eq!(reach([]), [0.0; 3]);
    }
}
