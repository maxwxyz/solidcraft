#![allow(clippy::disallowed_methods)] // the tests' closed forms

use core::f64::consts::{FRAC_1_SQRT_2, FRAC_PI_2, PI};

use super::*;

/// The quarter circle of radius `r` about the z axis from the angle `quarter` quarter turns.
fn quarter(r: f64, quarter: usize) -> Vec<[f64; 4]> {
    let turn = [[1.0, 0.0], [0.0, 1.0], [-1.0, 0.0], [0.0, -1.0]];
    let (a, b) = (turn[quarter % 4], turn[(quarter + 1) % 4]);
    let w = FRAC_1_SQRT_2;
    vec![
        [r * a[0], r * a[1], 0.0, 1.0],
        [r * (a[0] + b[0]) * w, r * (a[1] + b[1]) * w, 0.0, w],
        [r * b[0], r * b[1], 0.0, 1.0],
    ]
}

/// `y = x^2 / 20` from `x = 0` to 12 in two spans, parted at `x = 5`.
fn parabola() -> Vec<Vec<[f64; 4]>> {
    let span = |a: f64, b: f64| {
        vec![
            [a, a * a / 20.0, 0.0, 1.0],
            [0.5 * (a + b), a * b / 20.0, 0.0, 1.0],
            [b, b * b / 20.0, 0.0, 1.0],
        ]
    };
    vec![span(0.0, 5.0), span(5.0, 12.0)]
}

/// The arc length of `y = x^2 / 20` from 0 to `x`: with `t = x / 10`,
/// `5 (t sqrt(1 + t^2) + asinh t)`.
fn parabola_length(x: f64) -> f64 {
    let t = x / 10.0;
    5.0 * (t * (1.0 + t * t).sqrt() + t.asinh())
}

fn stations(at: &[[f64; 2]], smooth: bool) -> Stations {
    Stations::new(at, smooth).unwrap()
}

fn feet(guide: &Guide, x: Vec3, reach: f64) -> core::result::Result<Vec<Cell>, Unclear> {
    let k = Kernel::default();
    guide
        .feet(&k, &mut (1 << 24), x, reach, guide.cells())
        .unwrap()
}

/// Positions on a half circle are the angle's share, whatever the distance from it, and on a
/// parabola the arc length's of the point whose normal goes through.
#[test]
fn the_position_is_the_feet_share_of_the_arc_length() {
    let half = Guide::new(&[quarter(10.0, 0), quarter(10.0, 1)], 1e-6).unwrap();
    assert!((half.length() - 10.0 * PI).abs() < 1e-12 && !half.is_closed());
    for i in 0..=60 {
        let angle = PI * f64::from(i) / 60.0;
        for r in [0.5, 7.0, 10.0, 42.0] {
            let x = Vec3::new(r * angle.cos(), r * angle.sin(), 3.0);
            assert!((half.position(x) - angle / PI).abs() < 1e-12, "{angle} {r}");
        }
        let (at, tangent) = half.at_position(angle / PI).unwrap();
        let (c, s) = (angle.cos(), angle.sin());
        assert!((at - Vec3::new(10.0 * c, 10.0 * s, 0.0)).length() < 1e-12);
        assert!((tangent - Vec3::new(-s, c, 0.0)).length() < 1e-12);
    }
    let bowl = Guide::new(&parabola(), 1e-6).unwrap();
    let whole = parabola_length(12.0);
    assert!((bowl.length() - whole).abs() < 1e-12 * whole);
    for i in 0..=48 {
        let x = 0.25 * f64::from(i);
        let up = Vec3::new(-x / 10.0, 1.0, 0.0);
        for m in [-20.0, -1.0, 0.0, 5.0] {
            let p = Vec3::new(x, x * x / 20.0, 0.0) + up * (m / up.length());
            let got = bowl.position(p);
            assert!((got - parabola_length(x) / whole).abs() < 1e-12, "{x} {m}");
        }
    }
}

/// A ball of space is clear of a guide's jumps and centres of curvature, or says which is there:
/// a half circle's centre bends, the ray opposite its middle jumps from one end to the other, and
/// beside its end the end is the foot. The answer is safe, not sharp: a ball is clear of a second
/// foot where the ends are farther apart in distance than its diameter (30 and
/// 36.06 from `(10, -30)`).
#[test]
fn a_ball_with_two_feet_or_a_centre_of_curvature_says_so() {
    let half = Guide::new(&[quarter(10.0, 0), quarter(10.0, 1)], 1e-6).unwrap();
    let feet = |x: f64, y: f64, reach: f64| feet(&half, Vec3::new(x, y, 1.0), reach);
    assert!(feet(0.0, 8.0, 0.5).is_ok());
    assert!(feet(10.0, -30.0, 0.5).is_ok());
    assert!(feet(0.0, 200.0, 2.0).is_ok());
    assert!(matches!(feet(0.0, -30.0, 0.0), Err(Unclear::Jumps)));
    assert!(matches!(feet(1.0, -30.0, 3.0), Err(Unclear::Jumps)));
    assert!(feet(0.0, 0.2, 0.0).is_err());
    // a third of a turn past a quarter circle's start, still nearer to it than to its end
    let short = Guide::new(&[quarter(10.0, 0)], 1e-6).unwrap();
    let past = Vec3::new(-5.0, -5.0 * 3.0_f64.sqrt(), 1.0);
    assert!(self::feet(&short, past, 0.5).is_ok());
    assert_eq!(short.position(past), 0.0);
    // 130 degrees past its other end, where it curves away from there
    let past = Vec3::new(
        -10.0 * (40.0_f64).to_radians().cos(),
        -10.0 * (40.0_f64).to_radians().sin(),
        1.0,
    );
    assert_eq!(short.position(past), 1.0);
    let round: Vec<_> = (0..4).map(|q| quarter(10.0, q)).collect();
    let round = Guide::new(&round, 1e-6).unwrap();
    assert!(round.is_closed());
    // over the closed guide's start
    assert!(self::feet(&round, Vec3::new(9.0, 0.0, 0.0), 1.0).is_ok());
}

/// The arc length of a curve whose speed piles up at its start is that of the curve: with weights
/// 0.01 and 0.0001 against 1 the conic through `(0, 0)`, `(1, 0)` and `(1, 1)` lies between the
/// 40000 chords through its points (worked out here from its formula, closer together at the start)
/// and the chords over the cosine of the largest angle between two that meet. Positions grow
/// along it and are the chords' share.
#[test]
fn an_uneven_curve_has_its_length_and_its_positions() {
    for w in [0.01, 1e-4] {
        let net = vec![
            [0.0, 0.0, 0.0, w],
            [1.0, 0.0, 0.0, 1.0],
            [1.0, 1.0, 0.0, 1.0],
        ];
        let guide = Guide::new(&[net], 1e-9).unwrap();
        let on = |t: f64| {
            let (a, b, c) = (w * (1.0 - t) * (1.0 - t), 2.0 * t * (1.0 - t), t * t);
            Vec3::new((b + c) / (a + b + c), c / (a + b + c), 0.0)
        };
        let count = 40_000_u32;
        let at = |i: u32| (f64::from(i) / f64::from(count)).powi(4);
        let chords: Vec<Vec3> = (0..count).map(|i| on(at(i + 1)) - on(at(i))).collect();
        let turn = chords.windows(2).fold(1.0_f64, |least, c| {
            least.min(c[0].dot(c[1]) / (c[0].length() * c[1].length()))
        });
        let sum: f64 = chords.iter().map(|c| c.length()).sum();
        let length = guide.length();
        assert!(
            length >= sum * (1.0 - 1e-12) && length <= sum / turn,
            "{w}: {length} for {sum} to {}",
            sum / turn
        );
        let (mut before, mut upto) = (-1.0, 0.0);
        for i in 0..=count {
            if i % 500 == 0 {
                let p = guide.position(on(at(i)));
                assert!(p > before && (p - upto / sum).abs() < 1e-7, "{w} {i}: {p}");
                let (x, _) = guide.at_position(p).unwrap();
                assert!((x - on(at(i))).length() < 1e-9, "{w} {i}");
                before = p;
            }
            upto += chords.get(i as usize).map_or(0.0, |c| c.length());
        }
    }
}

/// What bounds a stretch of a guide holds at 60 points of it: how far it goes from its middle, how
/// far its tangent turns and its curvature changes. By the formulas of the parabola
/// `y = x^2 / 20` (curvature `10 / (1 + t^2)^(3/2)` over 100, `t = x / 10`, towards its normal), of a
/// circle, and by differences of the module's own jet for a cubic with uneven weights.
#[test]
fn a_cells_bounds_hold_all_over_it() {
    let uneven = vec![
        [0.0, 0.0, 0.0, 1.0],
        [0.6, 1.2, 0.0, 0.3],
        [6.0, -4.0, 8.0, 2.0],
        [9.0, 2.0, 1.0, 1.0],
    ];
    let guides = [
        (0, Guide::new(&parabola(), 1e-6).unwrap()),
        (1, Guide::new(&[quarter(10.0, 0)], 1e-6).unwrap()),
        (2, Guide::new(&[uneven], 1e-6).unwrap()),
    ];
    for (which, guide) in &guides {
        for cell in guide.cells() {
            for part in [[0.0, 1.0], [0.25, 0.5]] {
                let [from, to] = part.map(|s| cell.from + (cell.to - cell.from) * s);
                let cell = guide.cell(cell.span, from, to).unwrap();
                for i in 0..=60 {
                    let t = from + (to - from) * f64::from(i) / 60.0;
                    let j = guide.spans[cell.span].jet(t);
                    let ([x, ..], [mut along, mut bend, _]) = (j, bends(j));
                    if *which == 0 {
                        let t = x.x / 10.0;
                        let v = (1.0 + t * t).sqrt();
                        along = Vec3::new(1.0 / v, t / v, 0.0);
                        bend = Vec3::new(-t / v, 1.0 / v, 0.0) * (0.1 / (v * v * v));
                    } else if *which == 1 {
                        along = Vec3::new(-x.y, x.x, 0.0) * 0.1;
                        bend = x * -0.01;
                    }
                    let near = 1.0 + 1e-9;
                    assert!((x - cell.middle).length() <= cell.radius * near);
                    assert!((along - cell.along).length() <= cell.turn * near + 1e-12);
                    assert!((bend - cell.bend).length() <= cell.bend_change * near + 1e-12);
                    assert!(bend.length() <= cell.largest_bend * near + 1e-12);
                }
            }
        }
    }
}

/// A curve that bends far more at its start than at five points of the stretch there says so: the
/// centre of curvature at `t = 0.01` of this cubic is no point with one foot to trust.
#[test]
fn a_centre_of_curvature_between_a_cells_points_is_found() {
    let net = vec![
        [0.0, 0.0, 0.0, 1.0],
        [0.2 / 3000.0, -0.01 / 3.0, 0.0, 1.0],
        [-0.0032, 0.16, 0.0, 1.0],
        [0.970_6 / 3.0, 0.49, 0.0, 1.0],
    ];
    let guide = Guide::new(&[net], 1e-9).unwrap();
    let j = guide.spans[0].jet(0.01);
    let ([c, ..], [_, k, _]) = (j, bends(j));
    let centre = c + k * (1.0 / k.length_squared());
    assert!(matches!(feet(&guide, centre, 0.0), Err(Unclear::Bends)));
}

/// Looking for the one foot of a circle's centre, which has none, ends early on a guide of as
/// many spans as one may have, makes no more cells than it is given, and stops where it is told to.
#[test]
fn a_search_with_no_end_is_bounded_and_stops() {
    let part = 2.0 * PI / MOST_SPANS as f64;
    let spans: Vec<_> = (0..MOST_SPANS)
        .map(|i| {
            let (a, b) = (part * i as f64, part * (i + 1) as f64);
            let (m, w) = (0.5 * (a + b), (0.5 * part).cos());
            vec![
                [10.0 * a.cos(), 10.0 * a.sin(), 0.0, 1.0],
                [10.0 * m.cos(), 10.0 * m.sin(), 0.0, w],
                [10.0 * b.cos(), 10.0 * b.sin(), 0.0, 1.0],
            ]
        })
        .collect();
    let round = Guide::new(&spans, 1e-6).unwrap();
    let mut k = Kernel::default();
    let mut left = 1 << 24;
    let feet =
        |k: &Kernel, left: &mut usize, among: &[Cell]| round.feet(k, left, Vec3::ZERO, 0.0, among);
    assert!(feet(&k, &mut left, round.cells()).unwrap().is_err());
    assert!((1 << 24) - left <= 2 * MOST_CELLS, "{left}");
    let mut left = 100;
    assert!(feet(&k, &mut left, &round.cells()[..64]).unwrap().is_err());
    assert_eq!(left, 100, "128 are more than the 100 left");
    k.set_cancel_token(crate::kernel::CancelToken::after_polls(1));
    assert!(feet(&k, &mut 1000, round.cells()).is_err());
}

/// A corner, a net with a weight of nothing and no spans make no guide; a closed one needs one
/// distance where it starts and ends.
#[test]
fn curves_that_are_no_guide_are_refused() {
    assert!(matches!(Guide::new(&[], 1e-6), Err(GuideRefusal::NoCurve)));
    let flat = vec![vec![[0.0, 0.0, 0.0, 1.0], [1.0, 0.0, 0.0, 0.0]]];
    assert!(matches!(
        Guide::new(&flat, 1e-6),
        Err(GuideRefusal::NoCurve)
    ));
    let line = |a: [f64; 2], b: [f64; 2]| vec![[a[0], a[1], 0.0, 1.0], [b[0], b[1], 0.0, 1.0]];
    let bent = [line([0.0, 0.0], [5.0, 0.0]), line([5.0, 0.0], [5.0, 5.0])];
    assert!(matches!(
        Guide::new(&bent, 1e-6),
        Err(GuideRefusal::Corner { at }) if at == [5.0, 0.0, 0.0]
    ));
    let round: Vec<_> = (0..4).map(|q| quarter(10.0, q)).collect();
    let round = Guide::new(&round, 1e-6).unwrap();
    let by = |at: &[[f64; 2]]| {
        DistanceByGuide::new(stations(at, false), round.clone(), 20.0, 1e-3).map(|c| c.planes())
    };
    assert!(matches!(
        by(&[[0.0, 1.0], [1.0, 2.0]]),
        Err(GuideRefusal::ClosedEnds)
    ));
    let planes = by(&[[0.0, 1.0], [0.25, 4.0], [1.0, 1.0]]).unwrap();
    assert_eq!(planes.len(), 2, "a circle's own joints part nothing");
    assert!((planes[0].at - Vec3::new(0.0, 10.0, 0.0)).length() < 1e-12);
    assert!((planes[1].at - Vec3::new(10.0, 0.0, 0.0)).length() < 1e-12);
}

/// An open guide's ends hold the distance past them, and each run goes on smoothly past its own
/// ends: on a quarter circle turned on, the angle's share runs on below 0 and above 1.
#[test]
fn a_run_goes_on_past_its_ends() {
    let arc = Guide::new(&[quarter(10.0, 0)], 1e-6).unwrap();
    let at = [[0.0, 2.0], [1.0, 5.0]];
    let by = DistanceByGuide::new(stations(&at, false), arc, 20.0, 1e-3).unwrap();
    let [before, on, after] = by.runs() else {
        panic!("{}", by.runs().len())
    };
    assert_eq!(
        (before.constant(), after.constant()),
        (Some(2.0), Some(5.0))
    );
    for i in -10..=100 {
        let share = f64::from(i) / 90.0;
        let angle = share * FRAC_PI_2;
        let x = Vec3::new(8.0 * angle.cos(), 8.0 * angle.sin(), 0.0);
        assert!(
            (by.on_run(on, x) - (2.0 + 3.0 * share)).abs() < 1e-11,
            "{i}"
        );
        let held = 2.0 + 3.0 * share.clamp(0.0, 1.0);
        assert!((by.at(x).unwrap() - held).abs() < 1e-11, "{i}");
    }
    let run = |p: &[f64]| by.run_of(p).map(Run::constant);
    assert_eq!(run(&[0.0, 0.2]), Some(None));
    assert_eq!(
        (run(&[0.0]), run(&[1.0])),
        (Some(Some(2.0)), Some(Some(5.0)))
    );
}
