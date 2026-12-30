//! What a Rib or Web window runs its walls along: sketch curves, or model edges and 3D sketch
//! curves, with a reference plane where the picks lie in many planes (#36518).

use serde_json::{Value, json};
use solidcraft_engine::doc::construct::{GeoRef, named_edge_pick};
use solidcraft_engine::doc::{Feature, FeatureKind, apply_point, naming};
use solidcraft_engine::{Sel, Session};

use crate::SolveApp;
use crate::dialogs::{Dialog, construct_ref, feature_frame, picks_sketch, refill_plane_input};
use crate::selection::{self, EDGES, PLANAR_FACES, PLANES, SelInput, SelectionExt as _};

/// The label of the reference plane's input.
pub(crate) const PLANE: &str = "Reference plane";

/// A saved plane no pick stands for, sent again until one replaces it.
const SAVED_PLANE: &str = "plane";
/// The references of an edited rib's edges, each with the point its pick shows. A pick still at
/// that point sends the reference itself, so its edge is not named again.
pub(crate) const SAVED_EDGES: &str = "rib_edges";

/// A new window's inputs.
pub(crate) fn inputs() -> Vec<SelInput> {
    vec![SelInput::new("Curves", selection::CURVES | EDGES, true)]
}

/// The place of input `label`.
pub(crate) fn input_at(d: &Dialog, label: &str) -> Option<usize> {
    d.inputs.iter().position(|i| i.label == label)
}

/// Whether the picks run along anything but curves drawn on one sketch's plane.
fn off_sketch(s: &Session, picks: &[Sel]) -> bool {
    picks.iter().any(|pick| match pick {
        Sel::Edge { .. } => true,
        Sel::SketchCurve { id, sketch } => wire(s, id, *sketch).is_some(),
        _ => false,
    })
}

/// The points of 3D sketch curve `id`, and `None` for any other curve.
fn wire(s: &Session, id: &str, sketch: Option<u64>) -> Option<usize> {
    let world = crate::open_meshing::session_world(s);
    let ss = world.sketch(sketch.or(s.active_sketch)?)?;
    ss.sketch.curve_index(id).is_none().then(|| ss.sketch.wire_index(id)).flatten().and_then(|w| ss.sketch.wires.get(w)).map(|w| w.fit.len())
}

/// Show the reference plane's input while the picks can need one, after Curves. Its pick stays
/// with the window while it is hidden no longer than the picks are.
pub(crate) fn sync(s: &Session, d: &mut Dialog) {
    let on = d.inputs.first().is_some_and(|curves| off_sketch(s, &curves.items)) || !d.missing_edges.is_empty();
    match (on, input_at(d, PLANE)) {
        (true, None) => {
            d.inputs.insert(1, SelInput::new(PLANE, PLANES | PLANAR_FACES, false).tip("ui.rib_plane_tip"));
            if d.active >= 1 {
                d.active += 1;
            }
        }
        (false, Some(at)) => {
            d.inputs.remove(at);
            d.extra.remove(SAVED_PLANE);
            if d.active >= at {
                d.active = d.active.saturating_sub(1);
            }
        }
        _ => {}
    }
}

/// `curves`, and `sketch` or `plane` with them, as the command takes them.
pub(crate) fn put_curves(app: &SolveApp, d: &Dialog, p: &mut Value) -> Result<(), String> {
    let s = &app.session;
    let picks = selection::items(&d.inputs, 0);
    if !off_sketch(s, picks) {
        p["sketch"] = json!(picks_sketch(app, picks, None).ok_or("the curves must be in one sketch")?);
        p["curves"] = json!(picks.curve_ids());
        return Ok(());
    }
    let plane = input_at(d, PLANE).and_then(|i| selection::items(&d.inputs, i).first());
    let saved = d.extra.get(SAVED_PLANE).filter(|v| !v.is_null());
    if plane.is_none() && saved.is_none() && one_line(s, picks) {
        return Err(tr!("ui.rib_plane_needed").into());
    }
    p["curves"] = picks.iter().map(|pick| curve_ref(app, d, pick)).collect::<Result<Vec<_>, _>>()?.into();
    match (saved, plane) {
        (Some(saved), _) => p["plane"] = saved.clone(),
        (None, Some(Sel::Plane { name, feature })) => p["plane"] = json!(Sel::pick_key(name, *feature)),
        (None, Some(Sel::Face { point, .. })) => p["plane"] = json!({"face": [point.x, point.y, point.z]}),
        (None, Some(_)) => return Err("pick a plane or planar face".into()),
        (None, None) => {}
    }
    Ok(())
}

/// Whether the one pick is a straight line. Several on one line are the command's to refuse.
fn one_line(s: &Session, picks: &[Sel]) -> bool {
    match picks {
        [Sel::Edge { body, index, .. }] => crate::open_meshing::session_world(s)
            .body(body)
            .and_then(|b| b.body.edge_curve(*index))
            .is_some_and(|c| matches!(c.kind(), solidcraft_kernel::EdgeCurveKind::Line)),
        [Sel::SketchCurve { id, sketch }] => wire(s, id, *sketch) == Some(2),
        _ => false,
    }
}

fn curve_ref(app: &SolveApp, d: &Dialog, pick: &Sel) -> Result<Value, String> {
    let Sel::Edge { body, index, point } = pick else { return construct_ref(app, pick) };
    let at = json!([point.x, point.y, point.z]);
    let saved = d.extra.get(SAVED_EDGES).and_then(Value::as_array);
    if let Some(edge) = saved.into_iter().flatten().find(|saved| saved.get("at") == Some(&at)) {
        return Ok(edge.clone());
    }
    let name = crate::open_meshing::session_world(&app.session)
        .body(body)
        .filter(|b| !b.body.is_mesh())
        .and_then(|b| naming::edge_names(b).get(*index).cloned())
        .filter(|name| !name.is_empty())
        .ok_or(tr!("ui.rib_solid_edge"))?;
    Ok(json!({"type": "edge", "at": at, "name": name}))
}

/// Fill `d` with the edges, 3D sketch curves and plane of the edited rib. An edge the model no
/// longer has is listed apart, with the point it was picked at.
pub(crate) fn refill(s: &Session, d: &mut Dialog, f: &Feature) {
    let Some(FeatureKind::Rib { along: Some(along), .. }) = s.doc.feature(f.id).map(|f| &f.kind) else { return };
    let world = crate::open_meshing::session_world(s);
    let frame = feature_frame(s, f.component);
    let mut picks = Vec::new();
    let mut saved = Vec::new();
    for curve in &along.curves {
        match &curve.at.0 {
            GeoRef::Edge { at, name } => {
                let at = apply_point(&frame, *at);
                match name.as_deref().and_then(|name| named_edge_pick(&world, at, name)) {
                    Some((body, index, point)) => {
                        picks.push(Sel::Edge { body, index, point });
                        saved.push(json!({"type": "edge", "at": [point.x, point.y, point.z], "name": name}));
                    }
                    None => d.missing_edges.push(at),
                }
            }
            GeoRef::SketchCurve { sketch, curve } => picks.push(selection::curve_pick(curve, *sketch, s.active_sketch)),
            _ => {}
        }
    }
    if let Some(input) = d.inputs.first_mut() {
        input.items = picks;
    }
    d.extra.insert(SAVED_EDGES.into(), saved.into());
    sync(s, d);
    if let Some(plane) = &along.plane
        && let Some(at) = input_at(d, PLANE)
    {
        refill_plane_input(s, d, f.component, plane, at, SAVED_PLANE);
    }
}
