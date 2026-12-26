//! The open Hole window's sizes as arrows in the model (#41261), beside its Depth arrow: the wall
//! of the bore follows the pointer, so a pull of 1 mm is 2 mm of the diameter. They are the base
//! shapes' size arrows (the parent module); which wall moves, and how far it may go, is
//! `place_gizmo::hole::sizes`' to say.

use cad_values::Vec3;
use egui::Id;

use super::{SHORTEST, Stand, arrow_id, first_inks, pull, pulling, side, wall};
use crate::SolveApp;
use crate::canvas::{ARROW_STUB, arrow_grab, px_length};
use crate::dialogs::Dialog;
use crate::place_gizmo::hole::sizes::sizes;
use crate::place_gizmo::primitive::sizes::Size;
use crate::viewport::Proj;

/// What [`show`] drew.
#[derive(Default)]
pub(in crate::canvas) struct Drawn {
    /// What the arrows cover on the screen, for the value boxes to keep clear of.
    pub covered: Vec<egui::Rect>,
    /// The diameter is being pulled: its value box keeps the keyboard.
    pub held: bool,
    /// That pull has just ended.
    pub released: bool,
}

/// Draw the arrows of a hole at `centre` on a face that `out` (unit) points out of, and take
/// their drags.
pub(in crate::canvas) fn show(
    app: &SolveApp,
    ui: &mut egui::Ui,
    painter: &egui::Painter,
    proj: &Proj,
    d: &mut Dialog,
    (centre, out): (Vec3, Vec3),
    grid_ctx: solidcraft_engine::view::GridDrawContext,
) -> Drawn {
    let mut drawn = Drawn::default();
    let Some(way) = side(app, proj, centre, Some(out)) else { return drawn };
    let ctx = ui.ctx().clone();
    for size in sizes(app, d, centre, out, way) {
        let Some(stand) = stand(app, &ctx, proj, d, &size) else { continue };
        if let Some((tail, tip)) = pull(app, ui, painter, proj, d, &size, stand, first_inks(), grid_ctx) {
            drawn.covered.push(arrow_grab(tail, tip));
        }
        drawn.held |= pulling(&ctx, d, arrow_id(size.key));
    }
    // Whether the last frame pulled it, in this window.
    let pulled = Id::unique("sc_hole_size_pulled");
    let before = ctx.data_mut(|m| std::mem::replace(m.get_temp_mut_or_default::<Option<u64>>(pulled), drawn.held.then_some(d.opened)));
    drawn.released = !drawn.held && before == Some(d.opened);
    drawn
}

/// Where the arrow of `size` stands: at its wall, past the marker that moves the hole where that is
/// drawn over it. `None` for a field that holds a formula, or an arrow that points at the viewer.
/// While it is pulled it keeps the gap to its wall it had.
fn stand(app: &SolveApp, ctx: &egui::Context, proj: &Proj, d: &Dialog, size: &Size) -> Option<Stand> {
    let at = wall(size, Some(size.mm.filter(|_| size.plain)?));
    let tail = proj.to_screen(at)?;
    let held = crate::motion::primary_dragging(ctx, arrow_id(size.key));
    let kept = arrow_id(size.key).with("clear");
    let clear = match ctx.data(|m| m.get_temp::<f32>(kept)).filter(|_| held) {
        Some(clear) => clear,
        None if crate::place_gizmo::drawn_at(tail) => crate::place_gizmo::arrow_clearance(app, d),
        None => 0.0,
    };
    ctx.data_mut(|m| m.insert_temp(kept, clear));
    let tip = proj.to_screen(at + size.wall.dir * px_length(proj, app.cam.half_height(), ARROW_STUB))?;
    (held || (tip - tail).length() >= SHORTEST).then_some(Stand { wall: tail, clear })
}
