//! The sizes of the open Hole window that are pulled in the model (#41261): which field each is,
//! the wall it moves and how far that wall may go, so that a pull never ends in a hole that cannot
//! be built. `cad_geom::size_walls::Bore` stands the walls, and `canvas::size_arrows::hole` draws
//! and pulls them. With several holes the walls are the first one's, and a pull changes them all.
//!
//! The limits are the command's own (`solid.hole`): a counterbore is wider than its hole, a
//! countersink at least as wide.

use cad_geom::size_walls::Bore;
use cad_values::Vec3;
use solidcraft_engine::doc::expr::Kind as ValueKind;

use crate::SolveApp;
use crate::dialogs::{Dialog, Kind};
use crate::dialogs_hole::{bore_diameter, far_side_offered};
use crate::place_gizmo::primitive::sizes::{Range, Size};

/// The bore's diameter.
pub(crate) const DIAMETER: &str = "diameter";

/// How much wider (mm) than its hole a counterbore with bridge layers is at least: the layers
/// need an edge to lie on.
const BRIDGED: f64 = 0.04;

/// The text of the size `key` of the Hole window, for a pull or a value box to write.
pub(crate) fn text_mut<'a>(kind: &'a mut Kind, key: &str) -> Option<&'a mut String> {
    let Kind::Hole { diameter, .. } = kind else { return None };
    match key {
        DIAMETER => Some(diameter),
        _ => None,
    }
}

/// The sizes of the open Hole window for their handles, for a hole at `centre` on a face that
/// `out` (unit) points out of, whose bore is pulled along `side`. None for any other window.
pub(crate) fn sizes(app: &SolveApp, d: &Dialog, centre: Vec3, out: Vec3, side: Vec3) -> Vec<Size> {
    let Kind::Hole { diameter, kind, cb_diameter, cb_depth, cs_diameter, cs_angle, opts, .. } = &d.kind else { return Vec::new() };
    let doc = &app.session.doc;
    let eval = |text: &str, kind: ValueKind| crate::length_input::eval(doc, text, kind).ok().filter(|v| v.is_finite());
    let length = |text: &str| eval(text, ValueKind::Length).filter(|v| *v > 0.0);
    let mut sizes = Vec::new();
    // A tapped hole's diameter comes from its thread, a clearance hole's from its bolt.
    if !opts.tapped && !opts.clearance {
        let mm = bore_diameter(doc, diameter, opts, &eval);
        let bore = Bore { centre, out, side, diameter: mm.unwrap_or(0.0) };
        // Where the bore starts below the face, and the widest its recesses leave it.
        let mut from = 0.0;
        let mut range = Range::ABOVE_ZERO;
        match kind {
            1 => {
                from = length(cb_depth).unwrap_or(0.0);
                if let Some(top) = length(cb_diameter) {
                    range = if length(&opts.bridge).is_some() { range.to(top - BRIDGED, true) } else { range.to(top, false) };
                }
            }
            2 => {
                let pocket = length(&opts.head_clearance).unwrap_or(0.0);
                if let Some(top) = length(cs_diameter) {
                    from = eval(cs_angle, ValueKind::Angle).and_then(|angle| bore.cone(top, angle, pocket)).map_or(pocket, |cone| cone.end);
                    range = range.to(top, true);
                }
            }
            _ => {}
        }
        let to_object = crate::dialogs::to_object_on(&d.inputs);
        if let Some(far) = length(&opts.far_diameter).filter(|_| opts.far != 0 && far_side_offered(opts, to_object)) {
            range = range.to(far, opts.far == 2);
        }
        let plain = mm.is_some() && solidcraft_engine::doc::expr::is_literal(diameter);
        sizes.push(Size { key: DIAMETER, wall: bore.wall(from), range, mm, plain });
    }
    sizes
}
