//! How long a rolling bearing lasts, from the load on it and the rating its supplier gives.

use super::{finite, running_hours};
use crate::det;

/// What rolls in a bearing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RollingElement {
    /// Balls: they touch at points.
    Ball,
    /// Rollers: they touch along lines.
    Roller,
}

/// The equivalent load of a bearing, `X·|Fr| + Y·|Fa|` with the supplier's factors, and never less
/// than the radial load alone: the factors for a large push along the shaft would otherwise make a
/// bearing with a small one seem better off than with none.
#[must_use]
pub fn equivalent_load(radial: f64, axial: f64, x: f64, y: f64) -> Option<f64> {
    finite((x * radial.abs() + y * axial.abs()).max(radial.abs()))
}

/// The basic rating life `(C/P)^p` in millions of turns, `p` 3 for balls and 10/3 for rollers:
/// what nine in ten bearings reach whose supplier rates them for `rating`, the load they carry
/// for one million. `None` without a load: then no number of turns wears it out.
#[must_use]
pub fn basic_rating_life(rating: f64, load: f64, element: RollingElement) -> Option<f64> {
    if !(rating > 0.0 && load > 0.0) {
        return None;
    }
    let share = rating / load;
    let life = match element {
        RollingElement::Ball => share * share * share,
        RollingElement::Roller => det::powf(share, 10.0 / 3.0),
    };
    finite(life).filter(|life| *life > 0.0)
}

/// A basic rating life for another reliability and other conditions than it is rated for: each comes
/// in as a factor. `None` when it is too large or too small for a number.
#[must_use]
pub fn adjusted_rating_life(basic: f64, reliability: f64, condition: f64) -> Option<f64> {
    finite(basic * reliability * condition).filter(|life| *life > 0.0)
}

/// How many hours a life of `life` million turns takes at `rpm` turns a minute. `None` at a
/// standstill, or when the hours are no finite number.
#[must_use]
pub fn life_hours(life: f64, rpm: f64) -> Option<f64> {
    // The million comes last: the turns alone can be too many for a number when the hours aren't.
    running_hours(life, rpm).and_then(|hours| finite(hours * 1e6))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// By hand: a rating of 14 kN over 1 kN is 14, so balls last 14³ = 2744 million turns; rollers
    /// at eight times their load 8^(10/3) = 2^10 = 1024 million.
    #[test]
    fn a_life_is_the_share_of_the_rating_to_its_power() {
        assert_eq!(
            basic_rating_life(14_000.0, 1000.0, RollingElement::Ball),
            Some(2744.0)
        );
        let rollers = basic_rating_life(8000.0, 1000.0, RollingElement::Roller).unwrap();
        assert!((rollers - 1024.0).abs() < 1e-9, "{rollers}");
        // A load as large as the rating is what a million turns are rated for.
        for element in [RollingElement::Ball, RollingElement::Roller] {
            assert_eq!(basic_rating_life(5.0, 5.0, element), Some(1.0));
            for (rating, load) in [
                (0.0, 5.0),
                (5.0, 0.0),
                (f64::NAN, 5.0),
                (5.0, f64::NAN),
                (1e200, 1e-200),
                (1e-200, 1e200),
            ] {
                assert_eq!(
                    basic_rating_life(rating, load, element),
                    None,
                    "{rating} {load}"
                );
            }
        }
    }

    /// By hand: 1000 million turns at 1000 a minute are 1e9/60 000 h, and half of them half of that.
    /// 1e306 million at 1e12 a minute are 1e312/6e13 = 1.67e298 h, though 1e312 is no `f64`.
    #[test]
    fn a_life_is_adjusted_and_timed_as_long_as_the_result_is_a_number() {
        let near = |got: Option<f64>, want: f64| {
            assert!((got.unwrap() / want - 1.0).abs() < 1e-12, "{got:?} {want}");
        };
        near(adjusted_rating_life(1000.0, 0.5, 1.2), 600.0);
        assert_eq!(adjusted_rating_life(1e306, 1.0, 1000.0), None);
        assert_eq!(adjusted_rating_life(1e-300, 1e-300, 1.0), None);
        near(life_hours(1000.0, -1000.0), 1e9 / 60_000.0);
        near(life_hours(1e306, 1e12), 1e299 / 6.0);
        assert_eq!(life_hours(1e306, 1.0), None);
        assert_eq!(life_hours(1000.0, 0.0), None);
    }

    /// By hand: 0.5 · 1000 + 2 · 800 = 2100 N. With 100 N along the shaft the same factors
    /// would make 700 N of 1000 N: the radial load counts.
    #[test]
    fn an_equivalent_load_is_never_less_than_the_radial_one() {
        assert_eq!(equivalent_load(1000.0, 800.0, 0.5, 2.0), Some(2100.0));
        assert_eq!(equivalent_load(-1000.0, -800.0, 0.5, 2.0), Some(2100.0));
        assert_eq!(equivalent_load(1000.0, 100.0, 0.5, 2.0), Some(1000.0));
        assert_eq!(equivalent_load(0.0, 800.0, 0.0, 1.0), Some(800.0));
        assert_eq!(equivalent_load(f64::INFINITY, 0.0, 1.0, 0.0), None);
    }
}
