//! The curves a Rib or Web runs along, read from `curves` and `plane`: curves of one sketch, or
//! model edges and 3D sketch curves among them.

use serde_json::Value;
use solidcraft_doc::construct::{GeoRef, named_edge_pick};
use solidcraft_doc::{FeatureKind, ObjectRef, RibAlong, RibCurve, SketchId};

use super::construct::geo_in;
use super::features::{feature_sketch, plane_param};
use crate::params::bad;
use crate::schema::features_more::MAX_CURVES;
use crate::{Result, Session};

/// What a rib runs along, as its feature saves it.
pub(super) struct RibCurves {
    pub sketch: SketchId,
    pub curves: Vec<String>,
    pub along: Option<RibAlong>,
}

/// Read `curves` and `plane`. Curves of one sketch alone are saved as that sketch and their ids.
pub(super) fn rib_curves(s: &Session, p: &Value, cmd: &str) -> Result<RibCurves> {
    let list: Vec<Value> = match p.get("curves") {
        Some(id @ (Value::String(_) | Value::Object(_))) => vec![id.clone()],
        Some(Value::Array(list)) => list.clone(),
        _ => Vec::new(),
    };
    if list.is_empty() || list.len() > MAX_CURVES {
        return Err(bad(cmd, "`curves` must list 1…1000 sketch curve ids or model edges"));
    }
    let state = s.model.state();
    let mut world = None;
    let mut picks = Vec::with_capacity(list.len());
    let mut edges = Vec::new();
    for (i, item) in list.iter().enumerate() {
        let pick = match item {
            Value::String(curve) => GeoRef::SketchCurve { sketch: feature_sketch(s, p, cmd)?, curve: curve.clone() },
            Value::Object(_) => {
                let world = match &world {
                    Some(world) => world,
                    None => world.insert(s.world_state()?),
                };
                geo_in(s, Some(item), cmd, &format!("curves[{i}]"), world)?
            }
            _ => return Err(bad(cmd, format!("`curves[{i}]` must be a sketch curve id, {{edge: [x, y, z]}} or {{sketch, curve}}"))),
        };
        match &pick {
            GeoRef::Edge { name: Some(_), .. } => {}
            GeoRef::Edge { at, .. } => return Err(bad(cmd, format!("`curves[{i}]`: no edge of a solid or surface at {at}"))),
            GeoRef::SketchCurve { sketch, curve } => {
                let ss = state.sketch(*sketch).ok_or_else(|| bad(cmd, "the sketch is not evaluated"))?;
                if ss.sketch.curve_index(curve).is_none() && ss.sketch.wire_index(curve).is_none() {
                    return Err(bad(cmd, format!("no curve `{curve}` in the sketch")));
                }
            }
            _ => return Err(bad(cmd, format!("`curves[{i}]` must be a model edge or a sketch curve"))),
        }
        // An edge listed twice, wherever on it each point is.
        if let (GeoRef::Edge { at, name: Some(name) }, Some(world)) = (&pick, &world)
            && let Some((body, edge, _)) = named_edge_pick(world, *at, name)
        {
            if edges.contains(&(body.clone(), edge)) {
                return Err(bad(cmd, format!("`curves[{i}]` is an edge the list already has")));
            }
            edges.push((body, edge));
        }
        picks.push(pick);
    }
    let plane = p.get("plane").filter(|v| !v.is_null());
    // Curves drawn on a sketch's plane come from one sketch, as they always did.
    let drawn = |g: &GeoRef| match g {
        GeoRef::SketchCurve { sketch, curve } => state.sketch(*sketch).filter(|ss| ss.sketch.curve_index(curve).is_some()).map(|_| *sketch),
        _ => None,
    };
    let sketch = picks.iter().find_map(drawn);
    if picks.iter().filter_map(drawn).any(|id| Some(id) != sketch) {
        return Err(bad(cmd, "the sketch curves must all be in one sketch"));
    }
    if let Some(sketch) = sketch
        && picks.iter().all(|g| drawn(g).is_some())
    {
        if plane.is_some() {
            return Err(bad(cmd, "`plane` is for model edges and 3D sketch curves: these curves have their sketch's plane"));
        }
        let curves = picks.into_iter().filter_map(|g| if let GeoRef::SketchCurve { curve, .. } = g { Some(curve) } else { None }).collect();
        return Ok(RibCurves { sketch: SketchId(sketch), curves, along: None });
    }
    let plane = plane.map(|v| plane_param(s, Some(v), cmd)).transpose()?;
    let curves: Vec<RibCurve> = picks.into_iter().enumerate().map(|(i, g)| RibCurve { id: format!("e{}", i + 1), at: ObjectRef(g) }).collect();
    Ok(RibCurves { sketch: SketchId(0), curves: curves.iter().map(|c| c.id.clone()).collect(), along: Some(RibAlong { curves, plane }) })
}

/// The curves an edited rib still runs along keep the ids they had, so the wall's faces keep
/// their names when a curve is added before them or taken away. A new one gets an unused id.
pub(super) fn keep_curve_ids(old: &FeatureKind, new: &mut FeatureKind) {
    let (FeatureKind::Rib { along: Some(was), .. }, FeatureKind::Rib { along: Some(now), curves, .. }) = (old, new) else { return };
    let mut left: Vec<&RibCurve> = was.curves.iter().collect();
    let edge_name = |c: &RibCurve| if let GeoRef::Edge { name, .. } = &c.at.0 { name.clone() } else { None };
    let mut kept: Vec<Option<String>> = Vec::with_capacity(now.curves.len());
    for curve in &now.curves {
        let same = left.iter().position(|o| o.at == curve.at).or_else(|| {
            let name = edge_name(curve)?;
            left.iter().position(|o| edge_name(o).as_ref() == Some(&name))
        });
        kept.push(same.map(|i| left.remove(i).id.clone()));
    }
    let mut unused = (1..).map(|n| format!("e{n}")).filter(|id| was.curves.iter().all(|c| c.id != *id));
    for (curve, id) in now.curves.iter_mut().zip(kept) {
        if let Some(id) = id.or_else(|| unused.next()) {
            curve.id = id;
        }
    }
    *curves = now.curves.iter().map(|c| c.id.clone()).collect();
}
