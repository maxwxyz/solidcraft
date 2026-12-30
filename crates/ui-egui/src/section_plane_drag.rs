//! Dragging the plane of the open Section Analysis dialog: a drag that starts on its see-through
//! square or on its cut face takes the plane along its normal, whichever field is active. A short
//! click there is no drag and picks as ever; a drag that starts beside the plane is a selection
//! box, and the rings, their centre and the arrows take their own presses first.

use cad_geom::axis_drag::{AxisDrag, Screen};
use cad_values::{Plane, Vec3};
use egui::Pos2;
use solidcraft_engine::geom::prelude::*;

use crate::SolveApp;
use crate::canvas::{format_len, format_len_drag, grid_draw_context, section_squares, snap_step};
use crate::dialogs::{Dialog, Kind, section_cut, section_plane_of};
use crate::viewport::Proj;

/// The sine of the angle from the view direction within which the normal counts as pointing at the
/// viewer, 10 degrees, as for the Distance arrow: one pixel is never worth more than 5.8.
const FACING: f64 = 0.173_648_177_666_930_36;

/// The plane held by the pointer. All a drag does is settled at the press, so nothing changes on
/// the way, and back at the press the distance is the one from before it, as it was written.
#[derive(Clone, Debug)]
pub(crate) struct Held {
    /// The dialog it was taken in.
    opened: u64,
    /// The view it was taken in: views side by side each go through the pointer's frame.
    view: View,
    drag: AxisDrag,
    press: Pos2,
    /// The grid a drag snaps to.
    step: f64,
    value: f64,
    text: String,
}

/// A view as the window draws it: its native window, and its place among the views there.
type View = (egui::ViewportId, Option<u64>);

fn drawn(app: &SolveApp, ctx: &egui::Context) -> View {
    (ctx.viewport_id(), app.viewport.tile)
}

/// Whether the view being drawn is the one the plane was taken in, whose drag it is to move and to
/// end.
pub(crate) fn held_here(app: &SolveApp, ctx: &egui::Context) -> bool {
    app.viewport.section_plane_drag.as_ref().is_some_and(|held| held.view == drawn(app, ctx))
}

/// Where the pointer at `at` is on the dialog's plane: on the cut face it leaves, or on a square
/// drawn over the view.
fn grabbed(app: &SolveApp, d: &Dialog, proj: &Proj, at: Pos2) -> Option<Vec3> {
    let moved = section_plane_of(app, d)?;
    let (origin, along) = proj.ray(at);
    let on = |middle: Vec3| Plane::from_normal(middle, moved.normal)?.intersect_ray(origin, along);
    if let Some(cut) = crate::view_pick::section_plane_at(app, at).filter(|cut| cut.id == moved.id) {
        return on(cut.origin);
    }
    let squares = section_squares(app, d, proj);
    squares.into_iter().filter(|(_, square)| crate::selection::inside_polygon(at, square)).find_map(|(middle, _)| on(middle))
}

/// Takes the plane with the press at `at`, when that is on it.
pub(crate) fn start(app: &mut SolveApp, ctx: &egui::Context, proj: &Proj, at: Pos2) {
    app.viewport.section_plane_drag = hold(app, drawn(app, ctx), proj, at);
}

fn hold(app: &SolveApp, view: View, proj: &Proj, at: Pos2) -> Option<Held> {
    // While OK computes, the dialog's values hold.
    let d = app.dialog.as_ref().filter(|_| app.applying.is_none())?;
    let Kind::Section { offset, .. } = &d.kind else { return None };
    // An emptied Distance is zero, as the preview and OK have it.
    let value =
        crate::length_input::eval_or_zero(&app.session.doc, offset, solidcraft_engine::doc::expr::Kind::Length).ok().filter(|v| v.is_finite())?;
    let point = grabbed(app, d, proj, at)?;
    let (cut, _) = section_cut(&app.session, d).ok()?;
    let screen = Screen { matrix: proj.vp.0, size: [proj.rect.width().into(), proj.rect.height().into()] };
    let [x, y]: [f32; 2] = crate::gizmo::HEAD_ON.into();
    // A distance grows against the plane's normal.
    let drag = AxisDrag::new(&screen, point, -cut.normal(), FACING, [x.into(), y.into()])?;
    let step = snap_step(app.cam.half_height(), grid_draw_context(app, proj));
    Some(Held { opened: d.opened, view, drag, press: at, step, value, text: offset.clone() })
}

/// The pointer is at `p` with the plane held.
pub(crate) fn to(app: &mut SolveApp, p: Pos2) {
    let Some(held) = &app.viewport.section_plane_drag else { return };
    let Some(d) = app.dialog.as_mut().filter(|d| d.opened == held.opened && app.applying.is_none()) else { return };
    let Kind::Section { offset, .. } = &mut d.kind else { return };
    let travel = p - held.press;
    let v = held.value + held.drag.along([travel.x.into(), travel.y.into()]);
    if !v.is_finite() {
        return;
    }
    crate::tool_modifiers::set_manipulator_dragging(true);
    let free = crate::tool_modifiers::manipulator_free();
    *offset = if v == held.value || (!free && (v - held.value).abs() < held.step * 0.5) {
        held.text.clone()
    } else if free {
        format_len(&app.session.doc, v)
    } else {
        format_len_drag(&app.session.doc, (v / held.step).round() * held.step, held.step, app.preferences.length_decimals)
    };
}
