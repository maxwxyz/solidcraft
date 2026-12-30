//! Where a circular arc drawn on a plane meets the faces of a B-rep ([`arc_face_contacts`]) or
//! other segments of the same plane ([`first_arc_segment_contact`]), as lengths along the arc.
//!
//! A path that runs on along its own circle stops at the first of these, and a wall about it a little
//! further, where both its faces are in the material ([`seated_run`]). The arc is the kernel's
//! exact circle and the meetings are its curve solves, so nothing is stepped over.
//!
//! Not upstream: no counterpart in SMLib. Deviations: none. No recursion.

use core::f64::consts::TAU;

use crate::curve::curve::Curve;
use crate::error::{Result, SolidError};
use crate::eval::Frame;
use crate::geom::extent3d::Extent3d;
use crate::geom::vector3d::{Point3, Vec3};
use crate::intersect::api_intersectors::{curve_crossings, curve_face_contacts};
use crate::kernel::Kernel;
use crate::math::det;
use crate::nurbs::crv_common::DEFAULT_ANGLE_TOL;
use crate::prism::profile::{axes, curve_on_frame, to_world, Seg2};
use crate::query::face::calculate_bounding_box;
use crate::topology::Brep;

const OP: &str = "query::arc_contacts";

/// An arc of a frame's plane, moved along the frame's normal, as the kernel's curve and as the
/// numbers it is read back by.
struct PlacedArc {
    curve: Curve,
    centre: Point3,
    /// The unit direction from the centre to the arc's start, and the one a quarter turn on.
    axes: [Vec3; 2],
    radius: f64,
    turn: f64,
}

impl PlacedArc {
    fn new(k: &Kernel, frame: &Frame, level: f64, arc: &Seg2) -> Result<Self> {
        let Seg2::Arc {
            center,
            radius,
            start,
            sweep,
        } = *arc
        else {
            return Err(SolidError::invalid_input(OP, "a segment that is no arc"));
        };
        // Refuses a malformed arc and a frame whose axes are not square.
        let curve = curve_on_frame(k, frame, level, arc)?;
        let (_, x, y, _) = axes(frame);
        let ahead = if sweep < 0.0 { -1.0 } else { 1.0 };
        let (c, s) = (det::cos(start), det::sin(start));
        Ok(Self {
            curve,
            centre: to_world(frame, center, level),
            axes: [x * c + y * s, (y * c - x * s) * ahead],
            radius,
            turn: sweep.abs().min(TAU),
        })
    }

    /// The length from the arc's start to its point `p` at the curve's parameter `t`. The share of
    /// a circle's rational quadratic run through at `t` is not that of its angle, but less than a
    /// quarter turn from it, which tells the start of a nearly closed arc from its end.
    fn length_to(&self, p: Point3, t: f64) -> f64 {
        let d = p - self.centre;
        let angle = det::atan2(d.dot(self.axes[1]), d.dot(self.axes[0]));
        let range = self.curve.natural_interval();
        let near = (t - range.min()) / (range.max() - range.min()) * self.turn;
        let angle = angle + TAU * ((near - angle) / TAU).round();
        angle.clamp(0.0, self.turn) * self.radius
    }

    /// The box round the arc's whole circle.
    fn bounds(&self) -> Extent3d {
        let [x, y] = self.axes;
        let half = |a: f64, b: f64| self.radius * (a * a + b * b).sqrt();
        let r = Vec3::new(half(x.x, y.x), half(x.y, y.y), half(x.z, y.z));
        Extent3d::from_points(self.centre - r, self.centre + r)
    }
}

/// `arc` as pieces the kernel builds. One that falls short of a whole turn by less than the circle
/// builder's window would be built as the closed circle, or refused ([`curve_on_frame`]), so it is
/// cut in half; any other stays whole.
fn buildable_pieces(arc: &Seg2) -> Vec<Seg2> {
    let Seg2::Arc {
        center,
        radius,
        start,
        sweep,
    } = *arc
    else {
        return vec![*arc];
    };
    let short = TAU - sweep.abs();
    if !(short > 0.0 && short < (2.0 * DEFAULT_ANGLE_TOL).to_radians()) {
        return vec![*arc];
    }
    let half = |start: f64| Seg2::Arc {
        center,
        radius,
        start,
        sweep: 0.5 * sweep,
    };
    vec![half(start), half(start + 0.5 * sweep)]
}

/// The lengths along `arc`, a [`Seg2::Arc`] on `frame` moved by `level` along its normal, where it
/// meets a face of `b` within `tolerance`, in order. A stretch along a face gives its two ends. A
/// meeting on an edge is given for each of its faces. Empty where the arc meets no face.
///
/// The solves may add UV trim curves to `b`, as a point classification does.
///
/// # Errors
///
/// `InvalidInput` for a segment that is no arc, and those of [`curve_on_frame`]; those of the face
/// boxes and of [`curve_face_contacts`].
pub fn arc_face_contacts(
    k: &Kernel,
    b: &mut Brep,
    frame: &Frame,
    level: f64,
    arc: &Seg2,
    tolerance: f64,
) -> Result<Vec<f64>> {
    let pieces = buildable_pieces(arc)
        .iter()
        .map(|piece| PlacedArc::new(k, frame, level, piece))
        .collect::<Result<Vec<_>>>()?;
    let Some(near) = pieces.first().map(PlacedArc::bounds) else {
        return Ok(Vec::new());
    };
    let mut lengths = Vec::new();
    for f in b.face_list().to_vec() {
        k.check_cancelled(OP)?;
        if near.are_disjoint(&calculate_bounding_box(k, &mut *b, f, false)?, tolerance) {
            continue;
        }
        let mut before = 0.0;
        for arc in &pieces {
            for contact in curve_face_contacts(k, &arc.curve, b, f, tolerance)? {
                for t in contact.t {
                    lengths.push(before + arc.length_to(arc.curve.evaluate_point(k, t)?, t));
                }
            }
            before += arc.turn * arc.radius;
        }
    }
    lengths.sort_by(f64::total_cmp);
    lengths.dedup();
    Ok(lengths)
}

/// The length along `arc`, a [`Seg2::Arc`], to the first place it meets one of `others`, segments
/// of the same plane, within `tolerance`. `None` where it meets none of them.
///
/// # Errors
///
/// `InvalidInput` for a segment that is no arc, and those of [`curve_on_frame`] for any of the
/// segments; those of [`curve_crossings`].
pub fn first_arc_segment_contact(
    k: &Kernel,
    arc: &Seg2,
    others: &[Seg2],
    tolerance: f64,
) -> Result<Option<f64>> {
    let frame = Frame {
        origin: [0.0; 3],
        x_axis: [1.0, 0.0, 0.0],
        y_axis: [0.0, 1.0, 0.0],
    };
    let arc = PlacedArc::new(k, &frame, 0.0, arc)?;
    let along = arc.curve.natural_interval();
    let mut first: Option<f64> = None;
    for other in others {
        let other = curve_on_frame(k, &frame, 0.0, other)?;
        let range = other.natural_interval();
        for (t, _) in curve_crossings(k, &arc.curve, &along, &other, &range, None, tolerance)? {
            let length = arc.length_to(arc.curve.evaluate_point(k, t)?, t);
            first = Some(first.map_or(length, |f| f.min(length)));
        }
    }
    Ok(first)
}

/// How far apart along a path two meetings are still one place. Each is solved within a tolerance of
/// 1e-6 across the path, however far along it is, so this does not grow with the distance.
const SAME_PLACE: f64 = 1e-5;

/// How far a wall of `thickness` about its path runs on, from where the path first meets one of
/// `supports` at `first`, until both of the wall's faces are in the material: a support that curves
/// or leans across the thickness is met later at the faces than at the middle.
///
/// `contacts` gives the distances at which the path, moved across the wall by a level, meets a
/// support, and `holds` whether that support has the path's point at a distance and a level in or
/// on it. The levels are 0 for the middle and half the thickness to each side for the faces.
///
/// The wall goes on into the material by a twentieth of the thickness for a clear overlap, at most
/// half way to the next contact, so it does not come out of a thin support. Where no contact within
/// the thickness seats both faces (a support smaller than the wall), it stops the same overlap past
/// `first`.
///
/// A path that starts in contact (`first` is zero) stays where both faces are held there already.
/// Otherwise it runs on through the support it starts on, no further than where the middle leaves
/// it, and stays where that seats the faces nowhere.
///
/// # Errors
/// Propagates a failed `contacts` or `holds`.
pub fn seated_run<B: Copy, E>(
    first: f64,
    thickness: f64,
    supports: &[B],
    contacts: impl Fn(B, f64) -> core::result::Result<Vec<f64>, E>,
    holds: impl Fn(B, f64, f64) -> core::result::Result<bool, E>,
) -> core::result::Result<f64, E> {
    let faces = [0.5 * thickness, -0.5 * thickness];
    let overlap = 0.05 * thickness;
    let seated = |along: f64| {
        for level in faces {
            let mut held = false;
            for &support in supports {
                held = held || holds(support, along, level)?;
            }
            if !held {
                return Ok(false);
            }
        }
        Ok(true)
    };
    let in_contact = first <= 0.0;
    if in_contact && seated(0.0)? {
        return Ok(0.0);
    }
    let mut all = Vec::new();
    let mut limit = if in_contact { 0.0 } else { f64::INFINITY };
    for &support in supports {
        let middle = contacts(support, 0.0)?;
        if in_contact && holds(support, 0.0, 0.0)? {
            let leaves = middle.iter().copied().filter(|d| *d > SAME_PLACE);
            let leaves = leaves.fold(f64::INFINITY, f64::min);
            // Else it only touches the support, and runs off it.
            if holds(support, overlap.min(0.5 * leaves), 0.0)? {
                limit = f64::max(limit, leaves);
            }
        }
        all.extend(middle);
        for level in faces {
            all.extend(contacts(support, level)?);
        }
    }
    all.retain(|d| d.is_finite() && *d >= first);
    all.sort_by(f64::total_cmp);
    let into = |from: f64| {
        let next = all.iter().copied().find(|d| *d > from + SAME_PLACE);
        from + next.map_or(overlap, |next| overlap.min(0.5 * (next - from)))
    };
    for &at in all.iter().take_while(|d| **d <= first + thickness) {
        let run = into(at);
        if run <= limit && seated(run)? {
            return Ok(run);
        }
    }
    Ok(if in_contact { 0.0 } else { into(first) })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A support that holds the wall's middle over one stretch and both its faces over another.
    type Stretches = [(f64, f64); 2];

    /// The run of a wall 2 thick.
    fn run(first: f64, supports: &[Stretches]) -> f64 {
        let at = |s: Stretches, level: f64| if level == 0.0 { s[0] } else { s[1] };
        seated_run(
            first,
            2.0,
            supports,
            |s, level| Ok::<_, ()>(vec![at(s, level).0, at(s, level).1]),
            |s, along, level| Ok((at(s, level).0..=at(s, level).1).contains(&along)),
        )
        .unwrap()
    }

    /// Supports met at 8 in the middle and 8.3 at both faces: the wall goes on a twentieth of its
    /// thickness past 8.3.
    #[test]
    fn seated_run_waits_for_both_faces_and_stays_in_a_thin_support() {
        let close = |got: f64, want: f64| assert!((got - want).abs() < 1e-9, "{got} for {want}");
        close(run(8.0, &[[(8.0, 9.4), (8.3, 9.0)]]), 8.4);
        // Half way through a sheet 0.1 thick.
        close(run(8.0, &[[(8.0, 8.1); 2]]), 8.05);
        // A support lower than the wall never holds both faces.
        close(run(8.0, &[[(8.0, 12.0), (20.0, 21.0)]]), 8.1);
        // One that holds them only past the thickness is another support.
        close(run(8.0, &[[(8.0, 12.0), (10.5, 12.0)]]), 8.1);
        // A sheet far along the path is as thick as one near by.
        close(run(1e4, &[[(1e4, 1e4 + 0.005); 2]]), 1e4 + 0.0025);
    }

    #[test]
    fn seated_run_goes_on_from_a_path_that_starts_in_contact() {
        let close = |got: f64, want: f64| assert!((got - want).abs() < 1e-9, "{got} for {want}");
        // Held at both faces: it stays.
        close(run(0.0, &[[(0.0, 5.0); 2]]), 0.0);
        // Its faces are met 0.7 on.
        close(run(0.0, &[[(0.0, 5.0), (0.7, 4.0)]]), 0.8);
        // Drawn inside the support already, no contact is at the start.
        close(run(0.0, &[[(-1.0, 5.0), (0.7, 4.0)]]), 0.8);
        // The middle leaves the support before the faces are met, there or by another support.
        close(run(0.0, &[[(0.0, 0.5), (0.7, 4.0)]]), 0.0);
        close(run(0.0, &[[(0.0, 0.5), (9.0, 9.5)], [(0.7, 4.0); 2]]), 0.0);
        // It only touches at its start.
        close(run(0.0, &[[(-1.0, 0.0), (0.7, 4.0)]]), 0.0);
    }
}
