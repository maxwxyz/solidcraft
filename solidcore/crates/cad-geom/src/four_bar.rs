//! A planar four-bar linkage: two pins on the ground, an arm on each, and a coupler between the
//! arms' free pins that carries a marker. Its poses are closed form, and how far apart the coupler
//! is spread is a cosine of the input, so whether the loop closes, stays on its branch and keeps
//! its transmission angle between two inputs is decided from the extremes there, not from samples.
//! A search over some of its sizes brings the marker near given points.

use std::f64::consts::{PI, TAU};

use cad_values::Vec2;

use crate::det::DetMath;
use crate::least;
use crate::vec_geom::Vec2Geom;

/// Sizes a [`Family`] varies at most: a search looks at a grid over them.
pub const MAX_SIZES: usize = 6;
/// Targets a [`search`] takes at most.
pub const MAX_TARGETS: usize = 64;

/// A four-bar's sizes, and the branch it is on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FourBar {
    /// The pins on the ground: the driven arm's, then the other arm's.
    pub ground: [Vec2; 2],
    /// The driven arm's length, the coupler's from pin to pin, the other arm's.
    pub lengths: [f64; 3],
    /// The marker on the coupler, from the driven arm's pin: along the coupler and to its left.
    pub marker: Vec2,
    /// Which way the driven arm points at input 0 (radians, from x).
    pub zero: f64,
    /// Whether the coupler's far pin is on the left, looking from the driven arm's free pin to the
    /// other pin on the ground.
    pub left: bool,
}

/// The members of a four-bar ([`FourBar::of_members`]), each by its two pins, and the marker's
/// place beside the coupler's.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Members {
    pub ground: [Vec2; 2],
    pub driven: [Vec2; 2],
    pub coupler: [Vec2; 2],
    pub other: [Vec2; 2],
    pub marker: Vec2,
}

/// A four-bar at one input.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pose {
    /// The coupler's pins: on the driven arm, on the other arm.
    pub pins: [Vec2; 2],
    pub marker: Vec2,
    /// The angle between the coupler and the other arm, or its supplement if that is less
    /// (radians): near 0 the coupler no longer turns that arm.
    pub transmission: f64,
    /// Which way each member points (radians): the driven arm, the coupler, the other arm.
    ways: [f64; 3],
}

/// What a motion must keep.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rules {
    /// The least transmission angle (radians).
    pub transmission: f64,
    /// How far each may turn from the start of the motion (radians, counterclockwise): the coupler
    /// on the driven arm, the other arm on the coupler, the other arm on the ground.
    pub turns: [Option<[f64; 2]>; 3],
}

/// What ends a motion.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Why {
    /// The loop does not close.
    Loop,
    /// The transmission angle is less than asked for.
    Transmission,
    /// One of [`Rules::turns`], by its place there.
    Turn(usize),
}

/// What is known of the motion between two inputs.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Holds {
    /// It closes, stays on its branch and keeps the rules at every input between.
    Yes,
    /// It breaks one, first at this input.
    No(Why, f64),
    /// It cannot be told: at this input the arms and the coupler are in line, where it can go on
    /// on either branch, or it runs too near a limit.
    Open(f64),
}

/// The same turn the short way round: from −π to π.
fn wrapped(turn: f64) -> f64 {
    turn - (turn / TAU).round() * TAU
}

/// How near the ends of its spread the loop counts as in line, as a part of its size squared.
const IN_LINE: f64 = 1e-9;
/// Pieces a stretch is cut into, at most, to tell a turn from its limit.
const MAX_PIECES: usize = 20_000;

impl FourBar {
    fn arms(&self) -> [f64; 3] {
        let [a, b, c] = self.lengths;
        [a, b, c]
    }

    /// Whether every size is finite and every member longer than nothing.
    #[must_use]
    pub fn is_sound(&self) -> bool {
        let plain = [self.zero, self.marker.x, self.marker.y];
        let ground = self.ground.iter().all(|p| p.is_finite());
        ground
            && plain.iter().all(|v| v.is_finite())
            && self.lengths.iter().all(|l| l.is_finite() && *l > 1e-9)
    }

    /// The linkage of four members as they stand at `input`, each given by its two pins where it
    /// has them: the ground's and the driven arm's from the driven joint on, the coupler's from the
    /// driven arm on, the other arm's from the coupler on. `None` for a member without a length, or
    /// with the coupler and the other arm in line, where its branch cannot be told.
    #[must_use]
    pub fn of_members(members: &Members, input: f64) -> Option<FourBar> {
        let Members {
            ground,
            driven,
            coupler,
            other,
            marker,
        } = *members;
        let length = |[p, q]: [Vec2; 2]| p.dist(q);
        let [[from, to], [near, far]] = [driven, coupler];
        let [_, hub] = ground;
        let (arm, along) = (to - from, (far - near).normalized()?);
        let off = marker - near;
        let bar = FourBar {
            ground,
            lengths: [length(driven), length(coupler), length(other)],
            marker: Vec2::new(off.dot(along), along.cross(off)),
            zero: wrapped(arm.y.det_atan2(arm.x) - input),
            left: (hub - to).cross(far - near) > 0.0,
        };
        let stands = bar.pose(input)?;
        (stands.transmission > 1e-6).then_some(bar)
    }

    /// The least transmission angle from one input to another, where the loop closes all the way.
    #[must_use]
    pub fn least_transmission(&self, inputs: [f64; 2]) -> Option<f64> {
        let [x, y] = self
            .extremes(inputs)
            .map(|v| self.pose(v).map(|p| p.transmission));
        Some(x?.min(y?))
    }

    fn span(&self) -> (f64, f64) {
        let [from, to] = self.ground;
        let way = to - from;
        (from.dist(to), way.y.det_atan2(way.x))
    }

    /// The square of the distance the coupler and the other arm have to bridge at `input`.
    fn spread(&self, input: f64) -> f64 {
        let ([a, ..], (g, way)) = (self.arms(), self.span());
        a * a + g * g - 2.0 * a * g * (self.zero + input - way).det_cos()
    }

    /// The least and the greatest [`FourBar::spread`] the coupler and the other arm bridge with at
    /// least this angle between them, or its supplement.
    fn bridged(&self, transmission: f64) -> [f64; 2] {
        let [_, b, c] = self.arms();
        let (whole, part) = (b * b + c * c, 2.0 * b * c * transmission.det_cos());
        [whole - part, whole + part]
    }

    /// The linkage at `input`; `None` where the loop does not close.
    #[must_use]
    pub fn pose(&self, input: f64) -> Option<Pose> {
        if !(self.is_sound() && input.is_finite()) {
            return None;
        }
        let [a, b, c] = self.arms();
        let [from, to] = self.ground;
        let way = self.zero + input;
        let (sin, cos) = way.det_sin_cos();
        let first = from + Vec2::new(cos, sin) * a;
        let spread = first.dist(to);
        let [least, most] = self.bridged(0.0);
        let slack = IN_LINE * most;
        if spread <= 1e-9 || spread * spread < least - slack || spread * spread > most + slack {
            return None;
        }
        let u = (to - first) * (1.0 / spread);
        let along = (spread * spread + b * b - c * c) / (2.0 * spread);
        let up = (b * b - along * along).max(0.0).sqrt();
        let up = if self.left { up } else { -up };
        let second = first + u * along + Vec2::new(-u.y, u.x) * up;
        let e = (second - first) * (1.0 / b);
        let marker = first + e * self.marker.x + Vec2::new(-e.y, e.x) * self.marker.y;
        let bend = ((b * b + c * c - spread * spread) / (2.0 * b * c))
            .clamp(-1.0, 1.0)
            .det_acos();
        let f = second - to;
        let ways = [way, e.y.det_atan2(e.x), f.y.det_atan2(f.x)];
        Some(Pose {
            pins: [first, second],
            marker,
            transmission: bend.min(PI - bend),
            ways,
        })
    }

    /// The first input from `from` toward `to` at which the spread is `value`.
    fn first_at(&self, value: f64, [from, to]: [f64; 2]) -> Option<f64> {
        let ([a, ..], (g, way)) = (self.arms(), self.span());
        let cos = (a * a + g * g - value) / (2.0 * a * g);
        if !(-1.0..=1.0).contains(&cos) {
            return None;
        }
        let base = way - self.zero;
        let half = cos.det_acos();
        let [lo, hi] = [from.min(to), from.max(to)];
        let every = |at: f64| {
            let first = at + ((lo - at) / TAU).ceil() * TAU;
            let last = at + ((hi - at) / TAU).floor() * TAU;
            [first, last]
        };
        let met = [base + half, base - half].into_iter().flat_map(every);
        let met = met.filter(|v| (lo..=hi).contains(v));
        met.min_by(|x, y| (x - from).abs().total_cmp(&(y - from).abs()))
    }

    /// Between which inputs' extremes the spread runs: the inputs at the least and the greatest.
    fn extremes(&self, [from, to]: [f64; 2]) -> [f64; 2] {
        let (_, way) = self.span();
        let [lo, hi] = [from.min(to), from.max(to)];
        // Least where the arm points at the other ground pin, greatest where it points away.
        let turned = |offset: f64| {
            let base = way - self.zero + offset;
            let at = base + ((lo - base) / TAU).ceil() * TAU;
            (at <= hi).then_some(at)
        };
        let ends = |least: bool| {
            let first = (self.spread(from) <= self.spread(to)) == least;
            if first { from } else { to }
        };
        [
            turned(0.0).unwrap_or_else(|| ends(true)),
            turned(PI).unwrap_or_else(|| ends(false)),
        ]
    }

    /// What is known of the motion from one input to another. The linkage stands on its branch at
    /// the first; `start` is where the turns are counted from.
    #[must_use]
    pub fn between(&self, inputs: [f64; 2], start: f64, rules: &Rules) -> Holds {
        let [from, to] = inputs;
        if !(self.is_sound() && from.is_finite() && to.is_finite()) || self.pose(from).is_none() {
            return Holds::No(Why::Loop, from);
        }
        let [_, most] = self.bridged(0.0);
        let slack = IN_LINE * most;
        let at = self.extremes(inputs);
        let spreads = at.map(|v| self.spread(v));
        // The first input at which the spread leaves what is bridged with this angle.
        let leaves = |transmission: f64, slack: f64| {
            let [least, greatest] = self.bridged(transmission);
            let [lo, hi] = spreads;
            let low = (lo < least - slack).then(|| self.first_at(least, inputs).unwrap_or(from));
            let high =
                (hi > greatest + slack).then(|| self.first_at(greatest, inputs).unwrap_or(from));
            low.into_iter()
                .chain(high)
                .min_by(|x, y| (x - from).abs().total_cmp(&(y - from).abs()))
        };
        let open = leaves(0.0, slack);
        let weak = if rules.transmission > 0.0 {
            leaves(rules.transmission, slack)
        } else {
            None
        };
        // In line without leaving it: the branch is not told past there.
        let [least, greatest] = self.bridged(0.0);
        let [lo, hi] = spreads;
        let [at_least, at_most] = at;
        let in_line = [
            ((lo - least).abs() <= slack, at_least),
            ((hi - greatest).abs() <= slack, at_most),
        ];
        let in_line = in_line.into_iter().filter(|(on, _)| *on).map(|(_, v)| v);
        let in_line = in_line.min_by(|x, y| (x - from).abs().total_cmp(&(y - from).abs()));
        let far = |v: f64| (v - from).abs();
        let end = open
            .into_iter()
            .chain(in_line)
            .fold(to, |e, v| if far(v) < far(e) { v } else { e });
        let turned = self.turns([from, end], start, rules);
        let mut first: Option<(f64, Holds)> = None;
        let mut take = |v: Option<f64>, holds: Holds| {
            if let Some(v) = v
                && first.is_none_or(|(f, _)| far(v) < far(f))
            {
                first = Some((v, holds));
            }
        };
        take(
            turned.map(|(v, _)| v),
            turned.map_or(Holds::Yes, |(_, holds)| holds),
        );
        take(weak, Holds::No(Why::Transmission, weak.unwrap_or(from)));
        take(open, Holds::No(Why::Loop, open.unwrap_or(from)));
        take(in_line, Holds::Open(in_line.unwrap_or(from)));
        first.map_or(Holds::Yes, |(_, holds)| holds)
    }

    /// How far each of [`Rules::turns`]' angles has turned from `pose` to `next`, the short way.
    fn step(pose: &Pose, next: &Pose) -> [f64; 3] {
        let [d, k, f] = [0, 1, 2].map(|i| {
            let [from, to] = [pose, next].map(|p| p.ways.get(i).copied().unwrap_or(0.0));
            wrapped(to - from)
        });
        [k - d, f - k, f]
    }

    /// The first of the turns to pass its limit, or to run too near it to tell.
    fn turns(&self, [from, to]: [f64; 2], start: f64, rules: &Rules) -> Option<(f64, Holds)> {
        if rules.turns.iter().all(Option::is_none) {
            return None;
        }
        let [a, b, c] = self.arms();
        // The bend's sine is least at an end of the spread's range, and with it both speeds are
        // bounded: the coupler turns a·sin/(b·sin bend) and the other arm a·sin/(c·sin bend) as
        // fast as the driven arm.
        let sine = |[p, q]: [f64; 2]| {
            let bends = self
                .extremes([p, q])
                .map(|v| self.pose(v).map_or(0.0, |p| p.transmission.det_sin()));
            let [x, y] = bends;
            x.min(y)
        };
        let speed = |s: f64| 1.0 + a / (b * s) + a / (c * s);
        // Counted from the start of the motion: first what was turned before this stretch.
        let mut turned = [0.0; 3];
        let (mut at, mut pose) = (start, self.pose(start)?);
        for (end, watch) in [(from, false), (to, true)] {
            let mut pieces = 0;
            while at != end {
                let left = end - at;
                let least = sine([at, end]).max(1e-6);
                // As far as the fastest turn keeps clear of every limit, and of half a turn.
                let fastest = speed(least);
                let mut reach = 0.5 / fastest;
                if watch {
                    for (now, limit) in turned.iter().zip(rules.turns) {
                        if let Some([lo, hi]) = limit {
                            let clear = (now - lo).min(hi - now) / fastest;
                            reach = reach.min(clear.max(1e-7));
                        }
                    }
                }
                let next = if left.abs() <= reach {
                    end
                } else {
                    at + reach.copysign(left)
                };
                let Some(then) = self.pose(next) else {
                    return Some((next, Holds::Open(next)));
                };
                for (sum, by) in turned.iter_mut().zip(Self::step(&pose, &then)) {
                    *sum += by;
                }
                (at, pose, pieces) = (next, then, pieces + 1);
                if watch {
                    let past = turned.iter().zip(rules.turns).position(|(now, limit)| {
                        limit.is_some_and(|[lo, hi]| *now < lo - 1e-9 || *now > hi + 1e-9)
                    });
                    if let Some(k) = past {
                        return Some((at, Holds::No(Why::Turn(k), at)));
                    }
                }
                if pieces >= MAX_PIECES {
                    return Some((at, Holds::Open(at)));
                }
            }
        }
        None
    }
}

/// Four-bars whose sizes follow some values evenly: the linkage of a design and how it changes
/// with each of the design's sizes.
#[derive(Clone, Debug, PartialEq)]
pub struct Family {
    base: FourBar,
    at: Vec<f64>,
    /// What each value adds per unit.
    per: Vec<[f64; 10]>,
}

fn numbers(bar: &FourBar) -> [f64; 10] {
    let ([p, q], [a, b, c]) = (bar.ground, bar.lengths);
    [
        p.x,
        p.y,
        q.x,
        q.y,
        a,
        b,
        c,
        bar.marker.x,
        bar.marker.y,
        bar.zero,
    ]
}

impl Family {
    /// The linkage `base` with the values `at`, and the linkage with each value alone set to
    /// another. `None` with more than [`MAX_SIZES`] values, none, or one that was not moved.
    #[must_use]
    pub fn new(base: FourBar, at: &[f64], moved: &[(f64, FourBar)]) -> Option<Family> {
        if at.is_empty() || at.len() > MAX_SIZES || at.len() != moved.len() || !base.is_sound() {
            return None;
        }
        let from = numbers(&base);
        let mut per = Vec::new();
        for (now, (to, bar)) in at.iter().zip(moved) {
            let by = to - now;
            if !(by.is_finite() && by.abs() > 1e-9 && bar.is_sound()) {
                return None;
            }
            let mut each = numbers(bar);
            for (v, was) in each.iter_mut().zip(from) {
                *v = (*v - was) / by;
            }
            // An angle that went round is the same angle.
            if let Some(zero) = each.last_mut() {
                *zero = wrapped(*zero * by) / by;
            }
            per.push(each);
        }
        Some(Family {
            base,
            at: at.to_vec(),
            per,
        })
    }

    /// The linkage with these values.
    #[must_use]
    pub fn bar(&self, values: &[f64]) -> FourBar {
        let mut now = numbers(&self.base);
        for ((v, was), per) in values.iter().zip(&self.at).zip(&self.per) {
            for (n, by) in now.iter_mut().zip(per) {
                *n += (v - was) * by;
            }
        }
        let [px, py, qx, qy, a, b, c, mx, my, zero] = now;
        FourBar {
            ground: [Vec2::new(px, py), Vec2::new(qx, qy)],
            lengths: [a, b, c],
            marker: Vec2::new(mx, my),
            zero,
            left: self.base.left,
        }
    }

    /// Whether the linkage a design has with these values is the one the family gives, within
    /// `tol` in every length: false where a size does not follow the values evenly.
    #[must_use]
    pub fn explains(&self, values: &[f64], bar: &FourBar, tol: f64) -> bool {
        let said = self.bar(values);
        let size = said.lengths.iter().copied().fold(1.0, f64::max);
        let (said, is) = (numbers(&said), numbers(bar));
        said.iter().zip(is).enumerate().all(|(k, (x, y))| {
            let off = if k == 9 { wrapped(x - y) * size } else { x - y };
            off.abs() <= tol
        })
    }
}

/// A point the marker is to come to, at a given input or at any after the target before.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Target {
    pub at: Vec2,
    pub input: Option<f64>,
}

/// What to search.
#[derive(Clone, Debug, PartialEq)]
pub struct Search {
    /// The range of each value.
    pub ranges: Vec<[f64; 2]>,
    /// The inputs the motion runs over, the first where it starts: targets without an input are
    /// met between them.
    pub inputs: [f64; 2],
    pub rules: Rules,
}

/// Sizes the search came to.
#[derive(Clone, Debug, PartialEq)]
pub struct Found {
    pub values: Vec<f64>,
    /// The input each target is met at, and how far the marker is from it there.
    pub inputs: Vec<f64>,
    pub errors: Vec<f64>,
    pub worst: f64,
}

/// What a [`search`] found, and how far it got.
#[derive(Clone, Debug, PartialEq)]
pub struct Answer {
    /// The best of each neighbourhood, the least worst error first.
    pub found: Vec<Found>,
    /// Grid points looked at, and those whose motion runs through every target within the rules.
    pub tried: usize,
    pub running: usize,
    /// Whether the whole grid was looked at.
    pub whole: bool,
    /// Without one that runs: the first target none of them comes to.
    pub blocked: Option<usize>,
}

/// Inputs looked at for targets that give none.
const FREE_STEPS: usize = 240;
/// Neighbourhoods refined, and candidates given.
const REFINED: usize = 12;
const GIVEN: usize = 5;

struct Fit<'a> {
    family: &'a Family,
    targets: &'a [Target],
    search: &'a Search,
}

/// How a linkage meets the targets.
struct Met {
    inputs: Vec<f64>,
    /// The marker less the target, x and y of each.
    off: Vec<f64>,
}

impl Met {
    fn total(&self) -> f64 {
        self.off.iter().map(|v| v * v).sum()
    }
}

impl Fit<'_> {
    fn values(&self, parts: &[f64]) -> Vec<f64> {
        parts
            .iter()
            .zip(&self.search.ranges)
            .map(|(t, [lo, hi])| lo + (hi - lo) * t)
            .collect()
    }

    /// The targets met with values at these parts of their ranges, or the first target not come to.
    fn met(&self, parts: &[f64]) -> Result<Met, usize> {
        let bar = self.family.bar(&self.values(parts));
        let inputs = self.inputs(&bar)?;
        let [start, _] = self.search.inputs;
        let mut from = start;
        let mut off = Vec::new();
        for (k, (target, input)) in self.targets.iter().zip(&inputs).enumerate() {
            if matches!(
                bar.between([from, *input], start, &self.search.rules),
                Holds::No(..)
            ) {
                return Err(k);
            }
            let at = bar.pose(*input).ok_or(k)?.marker - target.at;
            off.extend([at.x, at.y]);
            from = *input;
        }
        Ok(Met { inputs, off })
    }

    /// The input of each target: its own, or where the marker comes nearest, in the targets' order.
    fn inputs(&self, bar: &FourBar) -> Result<Vec<f64>, usize> {
        if let Some(given) = self
            .targets
            .iter()
            .map(|t| t.input)
            .collect::<Option<Vec<f64>>>()
        {
            return Ok(given);
        }
        let [start, end] = self.search.inputs;
        let step = (end - start) / FREE_STEPS as f64;
        let at = |k: usize| start + step * k as f64;
        let path: Vec<Vec2> = (0..=FREE_STEPS)
            .map_while(|k| bar.pose(at(k)).map(|p| p.marker))
            .collect();
        // For each target, the least sum of squares up to it with it at each input, and where the
        // one before is then.
        let mut sums = vec![0.0; path.len()];
        let mut before: Vec<Vec<usize>> = Vec::new();
        for (n, target) in self.targets.iter().enumerate() {
            let mut least = (f64::INFINITY, 0);
            let mut chosen = Vec::with_capacity(path.len());
            let mut next = Vec::with_capacity(path.len());
            for (k, (p, sum)) in path.iter().zip(&sums).enumerate() {
                if *sum < least.0 {
                    least = (*sum, k);
                }
                let off = p.dist(target.at);
                let there = target
                    .input
                    .is_none_or(|v| (v - at(k)).abs() <= step.abs() * 0.5);
                next.push(if there {
                    least.0 + off * off
                } else {
                    f64::INFINITY
                });
                chosen.push(least.1);
            }
            if next.iter().all(|v| !v.is_finite()) {
                return Err(n);
            }
            sums = next;
            before.push(chosen);
        }
        let last = sums
            .iter()
            .enumerate()
            .min_by(|(_, x), (_, y)| x.total_cmp(y))
            .map(|(k, _)| k);
        let mut k = last.ok_or(0_usize)?;
        let mut steps = Vec::new();
        for chosen in before.iter().rev() {
            steps.push(k);
            k = chosen.get(k).copied().unwrap_or(0);
        }
        steps.reverse();
        // Between the steps beside it, and not before the target before.
        let mut from = start;
        let mut inputs = Vec::new();
        for (k, target) in steps.iter().zip(self.targets) {
            let input = target.input.unwrap_or_else(|| {
                let clip = |v: f64| {
                    if step > 0.0 {
                        v.clamp(from, end)
                    } else {
                        v.clamp(end, from)
                    }
                };
                let [lo, hi] = [clip(at(k.saturating_sub(1))), clip(at(k + 1))];
                let off = |v: f64| Some(bar.pose(v)?.marker.dist(target.at));
                least::narrowed(&off, lo, hi, 60).map_or(at(*k), |(v, _)| v)
            });
            inputs.push(input);
            from = input;
        }
        Ok(inputs)
    }

    /// Down from `parts` by damped Gauss-Newton steps inside the ranges, while the motion runs.
    fn refined(&self, mut parts: Vec<f64>, mut met: Met) -> (Vec<f64>, Met) {
        let mut damping = 1e-3;
        for _ in 0..200 {
            let mut slopes = Vec::new();
            for k in 0..parts.len() {
                slopes.push(self.slope(&parts, k, &met));
            }
            let Some((next, there)) = self.lower(&parts, &met, &slopes, &mut damping) else {
                break;
            };
            let moved = parts
                .iter()
                .zip(&next)
                .map(|(x, y)| (x - y).abs())
                .fold(0.0, f64::max);
            (parts, met) = (next, there);
            if moved < 1e-14 {
                break;
            }
        }
        (parts, met)
    }

    /// How the offsets change with one part; none where it can move neither way.
    fn slope(&self, parts: &[f64], k: usize, met: &Met) -> Vec<f64> {
        const H: f64 = 1e-6;
        let at = |by: f64| {
            let mut p = parts.to_vec();
            let v = p.get_mut(k)?;
            *v = (*v + by).clamp(0.0, 1.0);
            let v = *v;
            self.met(&p).ok().map(|m| (v, m.off))
        };
        let now = || parts.get(k).map(|v| (*v, met.off.clone()));
        let (Some((p, x)), Some((q, y))) = (at(-H).or_else(now), at(H).or_else(now)) else {
            return vec![0.0; met.off.len()];
        };
        if (q - p).abs() < H * 0.5 {
            return vec![0.0; met.off.len()];
        }
        x.iter().zip(&y).map(|(x, y)| (y - x) / (q - p)).collect()
    }

    fn lower(
        &self,
        parts: &[f64],
        met: &Met,
        slopes: &[Vec<f64>],
        damping: &mut f64,
    ) -> Option<(Vec<f64>, Met)> {
        let dot = |x: &[f64], y: &[f64]| x.iter().zip(y).map(|(x, y)| x * y).sum::<f64>();
        while *damping < 1e12 {
            // A part at the end of its range that would go past it stays out of the step.
            let mut held = vec![false; parts.len()];
            for _ in 0..=parts.len() {
                let free: Vec<&Vec<f64>> = slopes
                    .iter()
                    .zip(&held)
                    .filter(|(_, h)| !**h)
                    .map(|(s, _)| s)
                    .collect();
                let rows = free.iter().enumerate().map(|(i, x)| {
                    let mut row: Vec<f64> = free.iter().map(|y| dot(x, y)).collect();
                    if let Some(d) = row.get_mut(i) {
                        *d += *damping * d.max(1e-12);
                    }
                    row.push(-dot(x, &met.off));
                    row
                });
                let mut steps = solved(rows.collect())?.into_iter();
                let mut next = parts.to_vec();
                let mut past = false;
                for (v, held) in next.iter_mut().zip(&mut held).filter(|(_, held)| !**held) {
                    let to = *v + steps.next().unwrap_or(0.0);
                    if (*v <= 0.0 && to < 0.0) || (*v >= 1.0 && to > 1.0) {
                        (*held, past) = (true, true);
                    }
                    *v = to.clamp(0.0, 1.0);
                }
                if past {
                    continue;
                }
                if let Ok(there) = self.met(&next)
                    && there.total() < met.total()
                {
                    *damping = (*damping * 0.1).max(1e-12);
                    return Some((next, there));
                }
                break;
            }
            *damping *= 10.0;
        }
        None
    }

    fn found(&self, parts: &[f64], met: &Met) -> Found {
        let errors: Vec<f64> = met
            .off
            .chunks(2)
            .map(|xy| xy.iter().map(|v| v * v).sum::<f64>().sqrt())
            .collect();
        let worst = errors.iter().copied().fold(0.0, f64::max);
        Found {
            values: self.values(parts),
            inputs: met.inputs.clone(),
            errors,
            worst,
        }
    }
}

/// The solution of a small symmetric system, each row with its right side last.
fn solved(mut rows: Vec<Vec<f64>>) -> Option<Vec<f64>> {
    let n = rows.len();
    for k in 0..n {
        let most = (k..n).max_by(|i, j| {
            let size = |i: &usize| rows.get(*i).and_then(|r| r.get(k)).map_or(0.0, |v| v.abs());
            size(i).total_cmp(&size(j))
        })?;
        rows.swap(k, most);
        let row = rows.get(k)?.clone();
        let pivot = row.get(k).copied().filter(|p| p.abs() > 1e-300)?;
        for (_, other) in rows.iter_mut().enumerate().filter(|(i, _)| *i != k) {
            let by = other.get(k)? / pivot;
            other.iter_mut().zip(&row).for_each(|(x, y)| *x -= by * y);
        }
    }
    rows.iter()
        .enumerate()
        .map(|(k, row)| Some(row.last()? / row.get(k)?))
        .collect()
}

/// Look for sizes that bring the marker near the targets, in their order: a grid over the ranges,
/// then down from the best of it. `stop` is asked now and then; stopped, the answer is of what was
/// looked at so far and not `whole`. `None` for input that is no search: no or too many targets,
/// ranges that are not the family's, a value that is not finite.
#[must_use]
pub fn search(
    family: &Family,
    targets: &[Target],
    search: &Search,
    stop: &dyn Fn() -> bool,
) -> Option<Answer> {
    let finite = |v: &[f64]| v.iter().all(|v| v.is_finite());
    let sound = !targets.is_empty()
        && targets.len() <= MAX_TARGETS
        && targets
            .iter()
            .all(|t| t.at.is_finite() && t.input.is_none_or(f64::is_finite))
        && search.ranges.len() == family.at.len()
        && search.ranges.iter().all(|r| finite(r))
        && finite(&search.inputs);
    if !sound {
        return None;
    }
    let fit = Fit {
        family,
        targets,
        search,
    };
    let n = search.ranges.len();
    let steps: usize = match n {
        1 => 256,
        2 => 64,
        3 => 16,
        4 => 8,
        _ => 4,
    };
    let count = (steps + 1).pow(u32::try_from(n).ok()?);
    let cell = |k: usize| -> Vec<usize> {
        (0..n)
            .scan(k, |k, _| Some((*k % (steps + 1), *k /= steps + 1).0))
            .collect()
    };
    let parts =
        |cell: &[usize]| -> Vec<f64> { cell.iter().map(|c| *c as f64 / steps as f64).collect() };
    let mut totals = Vec::with_capacity(count);
    let (mut furthest, mut whole) = (0, true);
    for k in 0..count {
        if k % 64 == 0 && stop() {
            whole = false;
            break;
        }
        totals.push(match fit.met(&parts(&cell(k))) {
            Ok(met) => met.total(),
            Err(target) => {
                furthest = furthest.max(target);
                f64::INFINITY
            }
        });
    }
    let running = totals.iter().filter(|t| t.is_finite()).count();
    let mut answer = Answer {
        found: Vec::new(),
        tried: totals.len(),
        running,
        whole,
        blocked: None,
    };
    if running == 0 {
        answer.blocked = Some(furthest);
        return Some(answer);
    }

    // The grid points no neighbour is better than, the best first.
    let lowest = |k: usize, total: f64| {
        (0..n).all(|d| {
            let stride = (steps + 1).pow(d as u32);
            let place = (k / stride) % (steps + 1);
            let beside = [
                (place > 0).then(|| k.wrapping_sub(stride)),
                (place < steps).then(|| k + stride),
            ];
            beside
                .into_iter()
                .flatten()
                .filter_map(|k| totals.get(k))
                .all(|t| *t >= total)
        })
    };
    let mut starts: Vec<(usize, f64)> = totals
        .iter()
        .copied()
        .enumerate()
        .filter(|(k, t)| t.is_finite() && lowest(*k, *t))
        .collect();
    starts.sort_by(|(_, x), (_, y)| x.total_cmp(y));
    let mut found: Vec<Found> = Vec::new();
    for (k, _) in starts.into_iter().take(REFINED) {
        if stop() {
            answer.whole = false;
        }
        let from = parts(&cell(k));
        let Ok(met) = fit.met(&from) else { continue };
        let (at, met) = if answer.whole {
            fit.refined(from, met)
        } else {
            (from, met)
        };
        let next = fit.found(&at, &met);
        let same = |f: &Found| {
            f.values
                .iter()
                .zip(&next.values)
                .zip(&search.ranges)
                .all(|((x, y), [lo, hi])| (x - y).abs() <= 1e-6 * (hi - lo).abs().max(1e-9))
        };
        if !found.iter().any(same) {
            found.push(next);
        }
    }
    found.sort_by(|x, y| x.worst.total_cmp(&y.worst));
    found.truncate(GIVEN);
    answer.found = found;
    Some(answer)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The parallelogram of the issue with arms of `arm`: ground pins 60 apart, a coupler of 60,
    /// the arms upright at input 0, the marker in the coupler's middle.
    fn parallelogram(arm: f64) -> FourBar {
        FourBar {
            ground: [Vec2::new(0.0, 0.0), Vec2::new(60.0, 0.0)],
            lengths: [arm, 60.0, arm],
            marker: Vec2::new(30.0, 0.0),
            zero: PI / 2.0,
            left: true,
        }
    }

    /// Read from its members where they stand, also from ones set apart from each other: only the
    /// marker's place beside the coupler, the lengths and the arm's direction count.
    #[test]
    fn members_make_the_linkage() {
        let v = |x: f64, y: f64| Vec2::new(x, y);
        let up = Members {
            ground: [v(0.0, 0.0), v(60.0, 0.0)],
            driven: [v(0.0, 0.0), v(0.0, 20.0)],
            coupler: [v(5.0, 27.0), v(65.0, 27.0)],
            other: [v(60.0, 20.0), v(60.0, 0.0)],
            marker: v(35.0, 27.0),
        };
        let bar = FourBar::of_members(&up, 0.0).unwrap();
        assert_eq!(bar, parallelogram(20.0));
        let least = bar.least_transmission([0.0, 60_f64.to_radians()]).unwrap();
        assert!((least - 30_f64.to_radians()).abs() < 1e-9);
        // Level, all four pins are in line.
        let level = Members {
            driven: [v(0.0, 0.0), v(-20.0, 0.0)],
            coupler: [v(-20.0, 0.0), v(40.0, 0.0)],
            ..up
        };
        assert!(FourBar::of_members(&level, 0.0).is_none());
    }

    /// Both arms as one value.
    fn arms(now: f64) -> Family {
        Family::new(
            parallelogram(now),
            &[now],
            &[(now + 1.0, parallelogram(now + 1.0))],
        )
        .unwrap()
    }

    /// The marker of the parallelogram: its coupler only shifts, by the end of an arm of 20 at
    /// θ from the vertical, so it is at (30 − 20 sin θ, 20 cos θ).
    fn targets(inputs: bool) -> Vec<Target> {
        let at = |degrees: f64, x: f64, y: f64| Target {
            at: Vec2::new(x, y),
            input: inputs.then(|| degrees.to_radians()),
        };
        vec![
            at(0.0, 30.0, 20.0),
            at(30.0, 20.0, 17.320_508),
            at(60.0, 12.679_492, 10.0),
        ]
    }

    fn to_60(ranges: Vec<[f64; 2]>) -> Search {
        Search {
            ranges,
            inputs: [0.0, 60_f64.to_radians()],
            rules: Rules::default(),
        }
    }

    #[test]
    fn parallelogram_shifts_its_coupler() {
        let bar = parallelogram(20.0);
        for degrees in [0.0_f64, 30.0, 60.0] {
            let t = degrees.to_radians();
            let pose = bar.pose(t).unwrap();
            let end = Vec2::new(-20.0 * t.det_sin(), 20.0 * t.det_cos());
            assert!(
                pose.pins[0].dist(end) < 1e-12
                    && pose.pins[1].dist(end + Vec2::new(60.0, 0.0)) < 1e-9
            );
            assert!(pose.marker.dist(end + Vec2::new(30.0, 0.0)) < 1e-9);
            // The coupler is level and the arm stands 90° + θ from it: 90° − θ the smaller way.
            assert!((pose.transmission - (PI / 2.0 - t)).abs() < 1e-9);
        }
    }

    /// The arms tied to one size of 15 to 25: 20 is where the marker meets all three points.
    #[test]
    fn search_finds_the_arm_of_20() {
        for inputs in [true, false] {
            let r = search(
                &arms(17.0),
                &targets(inputs),
                &to_60(vec![[15.0, 25.0]]),
                &|| false,
            )
            .unwrap();
            let best = &r.found[0];
            // The points are rounded to six places.
            assert!(
                (best.values[0] - 20.0).abs() < 1e-6 && best.worst < 1e-6,
                "{r:?}"
            );
            assert!(r.whole && r.running == r.tried && r.blocked.is_none());
        }
    }

    /// Between 15 and 18 every arm is short by 20 less its length at each point, 2 at least.
    #[test]
    fn a_range_without_the_answer_leaves_its_error() {
        let r = search(
            &arms(17.0),
            &targets(true),
            &to_60(vec![[15.0, 18.0]]),
            &|| false,
        )
        .unwrap();
        let best = &r.found[0];
        assert!(
            (best.values[0] - 18.0).abs() < 1e-9
                && best.errors.iter().all(|e| (e - 2.0).abs() < 1e-6),
            "{r:?}"
        );
        assert!(best.worst >= 2.0 - 1e-6);
    }

    /// The arms level: the parallelogram's four pins are in line at 90°, and past it the coupler
    /// can go either way.
    #[test]
    fn a_dead_point_between_two_inputs_is_not_told() {
        let bar = parallelogram(20.0);
        let to = |degrees: f64| bar.between([0.0, degrees.to_radians()], 0.0, &Rules::default());
        assert_eq!(to(89.0), Holds::Yes);
        let Holds::Open(at) = to(120.0) else {
            panic!("{:?}", to(120.0))
        };
        assert!((at - PI / 2.0).abs() < 1e-6);
    }

    /// With a coupler of 59 the linkage is stretched where the arm's pin is 59 + 20 from the other
    /// ground pin: 20² + 60² + 2·20·60·sin θ = 79², sin θ = 2241/2400.
    #[test]
    fn an_open_loop_is_found_between_the_inputs() {
        let mut bar = parallelogram(20.0);
        bar.lengths = [20.0, 59.0, 20.0];
        let at = (2241.0_f64 / 2400.0).det_asin();
        let Holds::No(Why::Loop, v) =
            bar.between([0.0, 80_f64.to_radians()], 0.0, &Rules::default())
        else {
            panic!()
        };
        assert!((v - at).abs() < 1e-9, "{v} {at}");
        assert_eq!(
            bar.between([0.0, at - 1e-3], 0.0, &Rules::default()),
            Holds::Yes
        );
        // A whole turn is told from the extremes, also between two inputs that both close.
        let r = bar.between([0.0, TAU], 0.0, &Rules::default());
        assert!(
            matches!(r, Holds::No(Why::Loop, v) if (v - at).abs() < 1e-9),
            "{r:?}"
        );
    }

    /// The parallelogram's transmission angle is 90° − θ: 40° are left at 50°. Its other arm turns
    /// with the driven one, so a limit of 45° there is met at 45°, and the coupler turns back by
    /// as much on the driven arm.
    #[test]
    fn rules_are_met_between_the_inputs() {
        let bar = parallelogram(20.0);
        let to = [0.0, 60_f64.to_radians()];
        let weak = Rules {
            transmission: 40_f64.to_radians(),
            ..Rules::default()
        };
        let r = bar.between(to, 0.0, &weak);
        assert!(
            matches!(r, Holds::No(Why::Transmission, v) if (v - 50_f64.to_radians()).abs() < 1e-9),
            "{r:?}"
        );
        let limit = 45_f64.to_radians();
        for (k, range) in [(2, [-1.0, limit]), (0, [-limit, 1.0])] {
            let mut rules = Rules::default();
            rules.turns[k] = Some(range);
            let r = bar.between(to, 0.0, &rules);
            assert!(
                matches!(r, Holds::No(Why::Turn(j), v) if j == k && (v - limit).abs() < 1e-5),
                "{k} {r:?}"
            );
            assert_eq!(bar.between([0.0, limit - 1e-3], 0.0, &rules), Holds::Yes);
        }
    }

    /// Two sizes at once: the arms and the coupler's length with the ground pin that keeps it a
    /// parallelogram have one answer for the three points and a marker on the coupler.
    #[test]
    fn two_sizes_are_found_together() {
        let bar = |arm: f64, off: f64| FourBar {
            marker: Vec2::new(30.0, off),
            ..parallelogram(arm)
        };
        let family = Family::new(
            bar(16.0, 0.0),
            &[16.0, 0.0],
            &[(17.0, bar(17.0, 0.0)), (1.0, bar(16.0, 1.0))],
        )
        .unwrap();
        // An arm of 22 and a marker 3 over the coupler: (30 − 22 sin θ, 22 cos θ + 3).
        let at = |degrees: f64| {
            let t = degrees.to_radians();
            Target {
                at: Vec2::new(30.0 - 22.0 * t.det_sin(), 22.0 * t.det_cos() + 3.0),
                input: Some(t),
            }
        };
        let r = search(
            &family,
            &[at(0.0), at(30.0), at(60.0)],
            &to_60(vec![[15.0, 25.0], [-5.0, 5.0]]),
            &|| false,
        )
        .unwrap();
        let best = &r.found[0];
        assert!(
            (best.values[0] - 22.0).abs() < 1e-6
                && (best.values[1] - 3.0).abs() < 1e-6
                && best.worst < 1e-6,
            "{r:?}"
        );
        assert!(
            family.explains(&[22.0, 3.0], &bar(22.0, 3.0), 1e-9)
                && !family.explains(&[22.0, 3.0], &bar(22.0, 3.1), 1e-3)
        );
    }

    /// A coupler of 20 and an arm of 18 at most do not reach over a ground of 60: nothing runs, and
    /// the first target is the one not come to. A search stopped at once says it is not whole.
    #[test]
    fn what_cannot_run_and_what_was_not_searched_are_said() {
        let bar = |arm: f64| FourBar {
            lengths: [arm, 20.0, arm],
            ..parallelogram(arm)
        };
        let family = Family::new(bar(16.0), &[16.0], &[(17.0, bar(17.0))]).unwrap();
        let r = search(&family, &targets(true), &to_60(vec![[15.0, 18.0]]), &|| {
            false
        })
        .unwrap();
        assert_eq!(
            (r.running, r.blocked, r.found.len(), r.whole),
            (0, Some(0), 0, true)
        );
        let r = search(
            &arms(17.0),
            &targets(true),
            &to_60(vec![[15.0, 25.0]]),
            &|| true,
        )
        .unwrap();
        assert!(!r.whole && r.found.is_empty());
    }

    #[test]
    fn hostile_values_are_refused() {
        let nan = FourBar {
            zero: f64::NAN,
            ..parallelogram(20.0)
        };
        assert!(nan.pose(0.0).is_none() && parallelogram(20.0).pose(f64::INFINITY).is_none());
        assert!(parallelogram(0.0).pose(0.0).is_none());
        assert!(matches!(
            nan.between([0.0, 1.0], 0.0, &Rules::default()),
            Holds::No(Why::Loop, _)
        ));
        assert!(Family::new(nan, &[1.0], &[(2.0, nan)]).is_none());
        assert!(Family::new(parallelogram(20.0), &[1.0], &[(1.0, parallelogram(20.0))]).is_none());
        let bad = Search {
            ranges: vec![[f64::NAN, 1.0]],
            ..to_60(vec![])
        };
        assert!(search(&arms(20.0), &targets(true), &bad, &|| false).is_none());
        assert!(search(&arms(20.0), &[], &to_60(vec![[15.0, 25.0]]), &|| false).is_none());
    }
}
