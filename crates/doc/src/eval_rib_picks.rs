//! The curves a Rib or Web runs along: those of its sketch, or the model edges and 3D sketch
//! curves it was given instead ([`RibAlong`]), read exactly and laid on one plane.

use cad_geom::path::{Flatness, flatness, plane_holds};
use solidcraft_sketch::{LinkGeom, LinkKind, LinkSource};

use super::*;
use crate::construct::GeoRef;
use crate::{RIB_NEEDS_PLANE, RibAlong, project};

/// How far a picked curve may lie off the wall's plane: the gap at which a chain's curves still
/// meet. An imported edge may be off by its own tolerance.
const ON_PLANE: f64 = 1e-5;

/// Points an edge known only as an intersection of two surfaces is read at.
const EDGE_STEPS: u32 = 64;

/// What the walls of a rib run along.
#[derive(Clone)]
pub(super) struct RibRun {
    /// The sketch, or a plane with the picked edges and curves on it.
    pub(super) ss: SolvedSketch,
    /// The curves of `ss` each entry of the rib's `curves` is, in order: several where an edge has
    /// several pieces.
    pub(super) groups: Vec<Vec<String>>,
}

/// A picked curve before it is laid on the plane.
struct Picked<'a> {
    spans: Vec<kernel::PathSeg>,
    from: Source<'a>,
}

enum Source<'a> {
    Edge { body: &'a ModelBody, edge: usize },
    Curve { ss: std::rc::Rc<SolvedSketch>, index: usize },
    Wire { ss: std::rc::Rc<SolvedSketch>, index: usize },
}

/// The curves rib `f` runs along, its picked edges found in `st`: the model as the rib's
/// component sees it before the rib is made.
pub(super) fn rib_run(doc: &Document, vals: &BTreeMap<String, Value>, st: &ModelState, f: &Feature) -> Result<RibRun> {
    let FeatureKind::Rib { sketch, curves, along, .. } = &f.kind else {
        return Err(DocError::Invalid(format!("{} is not a rib", f.name)));
    };
    let Some(along) = along else {
        let ss = st.sketch(sketch.0).ok_or_else(|| DocError::Unknown(format!("sketch {sketch}")))?.clone();
        return Ok(RibRun { ss, groups: curves.iter().map(|id| vec![id.clone()]).collect() });
    };
    if along.curves.is_empty() || along.curves.len() > 1000 {
        return Err(DocError::Invalid("a rib needs 1…1000 curves".into()));
    }
    let mut picked = Vec::with_capacity(along.curves.len());
    let mut sketches = Vec::new();
    let mut tol = ON_PLANE;
    for curve in &along.curves {
        let pick = find(doc, st, f.component, &curve.at.0, &mut sketches)?;
        if let Source::Edge { body, edge } = &pick.from {
            tol = tol.max(body.body.edge_tolerance(*edge).unwrap_or_default());
        }
        picked.push(pick);
    }
    let plane = growth_plane(doc, vals, st, f, along, &picked, tol)?;
    let mut sketch = solidcraft_sketch::Sketch::new();
    let report = solidcraft_sketch::solve(&mut sketch);
    let mut ss = SolvedSketch {
        feature: f.id,
        name: f.name.clone(),
        plane,
        sketch,
        report,
        profiles: Vec::new(),
        profiles_3d: Vec::new(),
        ends: Default::default(),
        guessed_side_names: false,
    };
    let mut groups = Vec::with_capacity(picked.len());
    for (curve, pick) in along.curves.iter().zip(&picked) {
        let geom = pick.on_plane(&plane)?;
        groups.push(lay(&mut ss.sketch, &curve.id, &geom)?);
    }
    Ok(RibRun { ss, groups })
}

/// Put `geom` in `sketch` as the curve `id`, its pieces after the first `id.2`, `id.3` and so on.
fn lay(sketch: &mut solidcraft_sketch::Sketch, id: &str, geom: &[LinkGeom]) -> Result<Vec<String>> {
    let bad = |e: solidcraft_sketch::SketchError| DocError::Invalid(e.to_string());
    let link = sketch.add_link(LinkKind::Project, LinkSource::Edge { body: String::new(), at: Vec3::ZERO }, geom).map_err(bad)?;
    let mut ids = Vec::new();
    for ci in sketch.link_curves(&link) {
        let name = if ids.is_empty() { id.to_string() } else { format!("{id}.{}", ids.len() + 1) };
        if let Some(curve) = sketch.curves.get_mut(ci) {
            curve.id.clone_from(&name);
            ids.push(name);
        }
    }
    if ids.is_empty() {
        return Err(DocError::Invalid(format!("the picked curve `{id}` has no length")));
    }
    Ok(ids)
}

/// The curve `at` finds now. `sketches` keeps each sketch read so far in the rib's frame.
fn find<'a>(
    doc: &Document,
    st: &'a ModelState,
    component: u64,
    at: &GeoRef,
    sketches: &mut Vec<(u64, std::rc::Rc<SolvedSketch>)>,
) -> Result<Picked<'a>> {
    match at {
        GeoRef::Edge { at, name } => {
            let (body, edge) = match name {
                Some(name) => {
                    let (body, edge, _) = crate::construct::named_edge_pick(st, *at, name).ok_or_else(|| lost_blend_edge(doc, name))?;
                    (body, edge)
                }
                None => {
                    crate::construct::saved_edge(st, *at, name).ok_or_else(|| DocError::Invalid(format!("no edge at {at} for the rib to follow")))?
                }
            };
            let body = st.body(&body).ok_or_else(|| DocError::Unknown(format!("body `{body}`")))?;
            Ok(Picked { spans: edge_spans(body, edge)?, from: Source::Edge { body, edge } })
        }
        GeoRef::SketchCurve { sketch, curve } => {
            let ss = match sketches.iter().find(|(id, _)| id == sketch) {
                Some((_, ss)) => ss.clone(),
                None => {
                    let ss = std::rc::Rc::new(path_in_frame(doc, require_sketch(doc, st, *sketch, "sketch")?, component)?.into_owned());
                    sketches.push((*sketch, ss.clone()));
                    ss
                }
            };
            if let Some(index) = ss.sketch.curve_index(curve) {
                let segs = ss.sketch.exact_segs(index).unwrap_or_else(|| ss.sketch.segs(index));
                let spans = segs.iter().map(|s| kernel::PathSeg::of_sketch(&ss.plane, s)).collect();
                return Ok(Picked { spans, from: Source::Curve { ss, index } });
            }
            let index = ss.sketch.wire_index(curve).ok_or_else(|| DocError::reselect(format!("{} of {}", curve, ss.name)))?;
            let wire = ss.sketch.wires.get(index).ok_or_else(|| DocError::reselect(format!("{} of {}", curve, ss.name)))?;
            let mut spans = Vec::new();
            for piece in project::wire_exact_curves(wire)? {
                spans.extend(kernel::curve_path(&piece.curve, piece.interval)?);
            }
            if spans.is_empty() {
                // A linked curve known only as its points.
                spans = lines(&wire.pts);
            }
            Ok(Picked { spans, from: Source::Wire { ss, index } })
        }
        _ => Err(DocError::Invalid("a rib follows model edges, 3D sketch curves and sketch curves".into())),
    }
}

/// Edge `edge` of `body` as exact spans; one the body holds only as its two surfaces, as lines
/// between exact points of it.
fn edge_spans(body: &ModelBody, edge: usize) -> Result<Vec<kernel::PathSeg>> {
    let refused = match kernel::edge_path(&body.body, edge) {
        Ok(spans) => return Ok(spans),
        Err(e @ kernel::KernelError::Stopped(_)) => return Err(e.into()),
        Err(e) => e,
    };
    let Some(curve) = body.body.edge_curve(edge) else { return Err(refused.into()) };
    let [from, to] = curve.interval();
    let points: Option<Vec<Vec3>> =
        (0..=EDGE_STEPS).map(|i| curve.point(from + (to - from) * f64::from(i) / f64::from(EDGE_STEPS))).collect();
    points.map(|points| lines(&points)).ok_or_else(|| refused.into())
}

fn lines(points: &[Vec3]) -> Vec<kernel::PathSeg> {
    points.windows(2).filter_map(|w| if let [a, b] = w { Some(kernel::PathSeg::Line { a: *a, b: *b }) } else { None }).collect()
}

impl Picked<'_> {
    /// The curve on `plane`, which holds it.
    fn on_plane(&self, plane: &Plane) -> Result<Vec<LinkGeom>> {
        match &self.from {
            Source::Edge { body, edge } => project::edge_on_plane(body, plane, *edge),
            Source::Curve { ss, index } => project::project_sketch_curve(&ss.sketch, &ss.plane, *index, plane, true),
            Source::Wire { ss, index } => match ss.sketch.wires.get(*index) {
                Some(wire) => project::project_sketch_wire(wire, plane),
                None => Ok(Vec::new()),
            },
        }
    }
}

/// The plane the walls are drawn on. The reference plane, moved along its normal to the curves;
/// else the plane of the sketch the curves are in; else the only plane that holds them.
fn growth_plane(
    doc: &Document,
    vals: &BTreeMap<String, Value>,
    st: &ModelState,
    f: &Feature,
    along: &RibAlong,
    picked: &[Picked<'_>],
    tol: f64,
) -> Result<Plane> {
    let spans: Vec<kernel::PathSeg> = picked.iter().flat_map(|p| p.spans.iter().copied()).collect();
    let origin = spans.first().map(kernel::PathSeg::start).ok_or_else(|| DocError::Invalid("the picked curves have no length".into()))?;
    if let Some(reference) = &along.plane {
        let plane = Plane { origin, ..doc.resolve_plane_in(vals, reference, 0, f.component, Some(st))? };
        if !plane_holds(&spans, origin, plane.normal(), tol) {
            return Err(DocError::Invalid(
                "the picked curves do not lie in one plane parallel to the reference plane: pick another reference plane, or none".into(),
            ));
        }
        return Ok(plane);
    }
    for pick in picked {
        if let Source::Curve { ss, .. } = &pick.from
            && plane_holds(&spans, ss.plane.origin, ss.plane.normal(), tol)
        {
            return Ok(ss.plane);
        }
    }
    match flatness(&spans, tol) {
        Some(Flatness::Flat { origin, normal }) => {
            Plane::from_normal(origin, normal).ok_or_else(|| DocError::Invalid("the plane of the picked curves is not finite".into()))
        }
        Some(Flatness::Straight { .. }) => Err(DocError::Invalid(RIB_NEEDS_PLANE.into())),
        Some(Flatness::Bent) => Err(DocError::Invalid("the picked curves do not lie in one plane".into())),
        None => Err(DocError::Invalid("the picked curves have no length".into())),
    }
}
