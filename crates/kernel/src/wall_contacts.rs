//! The faces a thin wall meets where it grows from its curves, found on the exact solids: what is
//! left of the wall outside them, as far as it hangs together with the curves, ends on those faces.
//! None is too small or too narrow to be found.

use cad_geom::extrude::{ContactFace, WallContact, WallRun};
use solidcraft_kernel_api::eval::{CurveEval, RecordEval};
use solidcraft_kernel_api::record::Vec3;

use crate::history::FaceOrigin;
use crate::{Body, BoolOp, KernelError, Result, record_eval};

/// How far the wall is moved along its growth, back and on, as a share of its thickness: a face it
/// only touches, at its curves or at its far end, then lies clear of its own.
const SHIFT: f64 = 1e-3;

/// Where `wall`, undrafted and grown from `run`, meets the faces of `bodies` first: points of each
/// such face, among them the ends and middles of its edges and, on a face that is not flat, one
/// inside it. Faces behind another are left out. Mesh and surface bodies are passed over.
///
/// # Errors
/// The kernel's, where it can't take a body off the wall or read an edge there.
pub fn wall_contacts(wall: &Body, run: &WallRun<'_>, bodies: &[&Body], tol: f64) -> Result<Vec<WallContact>> {
    let step = run.thickness * SHIFT;
    let mut found = Vec::new();
    for shift in [-step, step] {
        let moved = crate::transform(wall, run.growth * shift, Vec3::ZERO, Vec3::Z, 0.0)?;
        let Some((rest, met)) = outside(moved, bodies)? else { continue };
        let lumps = rest.lumps()?;
        for lump in &lumps {
            let met: Vec<bool> = match lump.history() {
                Some(history) if lumps.len() > 1 => {
                    let of = |o: &FaceOrigin| matches!(*o, FaceOrigin::Face { face, .. } if met.get(face) == Some(&true));
                    history.faces.iter().map(|f| f.origins.iter().any(of)).collect()
                }
                _ => met.clone(),
            };
            let edges = (0..lump.topology().edge_count()).map(|edge| edge_points(lump, edge)).collect::<Result<Vec<_>>>()?;
            // One that hangs together with the curves reaches from them, or across them.
            let past = || edges.iter().flatten().map(|p| run.past(*p));
            if past().fold(f64::INFINITY, f64::min) > shift.max(0.0) + tol || past().fold(f64::NEG_INFINITY, f64::max) < shift.min(0.0) - tol {
                continue;
            }
            for face in (0..lump.face_count()).filter(|&face| met.get(face) == Some(&true)) {
                contacts_on(lump, face, &edges, run.thickness, &mut found)?;
            }
        }
    }
    Ok(found)
}

/// `wall` less the solids among `bodies`, and which of its faces then come from them.
fn outside(wall: Body, bodies: &[&Body]) -> Result<Option<(Body, Vec<bool>)>> {
    let mut met = vec![false; wall.face_count()];
    let mut rest = wall;
    for body in bodies.iter().filter(|b| !b.is_mesh() && !b.is_surface()) {
        let Some(next) = crate::boolean(&rest, body, BoolOp::Cut)? else { return Ok(None) };
        let history = next.history().ok_or_else(|| KernelError::Failed("a cut wall does not say where its faces come from".into()))?;
        let from_body = |o: &FaceOrigin| match *o {
            FaceOrigin::Face { operand: 0, face } => met.get(face) == Some(&true),
            FaceOrigin::Face { .. } => true,
            _ => false,
        };
        met = history.faces.iter().map(|f| f.origins.iter().any(from_body)).collect();
        rest = next;
    }
    Ok(Some((rest, met)))
}

/// The ends and the middle of `edge`.
fn edge_points(body: &Body, edge: usize) -> Result<Vec<Vec3>> {
    let unread = || KernelError::Failed("an edge where the wall meets the part has no curve to read".into());
    let exact = body.edge_exact(edge).ok_or_else(unread)?;
    let curve = record_eval().curve(exact.parameters()).map_err(|_| unread())?;
    let [from, to] = exact.interval;
    [from, (from + to) / 2.0, to].into_iter().map(|at| curve.point(at).ok_or_else(unread)).collect()
}

/// The points of `face` of `lump`, whose edges have the points `edges`, for [`wall_contacts`].
fn contacts_on(lump: &Body, face: usize, edges: &[Vec<Vec3>], thickness: f64, found: &mut Vec<WallContact>) -> Result<()> {
    let topology = lump.topology();
    let beside = |edge: usize| topology.edge_face_pair(edge).is_some_and(|pair| pair.contains(&(face as u32)));
    let mut points: Vec<Vec3> = edges.iter().enumerate().filter(|(edge, _)| beside(*edge)).flat_map(|(_, points)| points).copied().collect();
    let flat = match lump.face_plane_normal(face) {
        Ok(flat) => flat.map(|out| ContactFace::Flat(out.value.into())),
        Err(e @ KernelError::Stopped(_)) => return Err(e),
        Err(_) => Some(ContactFace::Unmeasured),
    };
    if flat.is_none() || points.is_empty() {
        let near = match points.first() {
            Some(p) => *p,
            None => {
                let bounds = lump.exact_bounds()?;
                (bounds.min + bounds.max) * 0.5
            }
        };
        points.extend(lump.face_point_clear_of_edges(face, near, thickness / 4.0)?);
    }
    if points.is_empty() {
        return Err(KernelError::Failed("a face the wall meets has no point to read".into()));
    }
    if let Some(what) = flat {
        found.extend(points.into_iter().map(|at| WallContact { at, face: what }));
        return Ok(());
    }
    let asked: Vec<_> = points.iter().map(|p| (face, *p)).collect();
    let normals = lump.face_normals_at(&asked)?;
    // A point like the tip of a cone has no normal; the others tell the face.
    let told = normals.iter().any(Option::is_some);
    found.extend(
        points
            .into_iter()
            .zip(normals)
            .filter(|(_, out)| out.is_some() || !told)
            .map(|(at, out)| WallContact { at, face: out.map_or(ContactFace::Unmeasured, ContactFace::Curved) }),
    );
    Ok(())
}
