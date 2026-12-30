//! What a round hole leaves about it in the bodies it is drilled in, as `solidcraft_kernel::hole_walls`:
//! whether its bore meets them ([`bore_meets`]), whether the material behind its bottom is all there
//! ([`solid_behind`]), whether a pocket comes near a tool that cuts them ([`pocket_nears`]), and the
//! counterbore with a leaning wall that a bore opens into ([`leaning_counterbore`]).
//!
//! Exact: the bodies classify points, answer distances and are cut by the router's own operations,
//! whichever kernel runs them. The shapes asked with are `cad_geom::axis_geom`'s.

use std::collections::BTreeSet;
use std::f64::consts::TAU;

use cad_geom::axis_geom::{self, RoundPocket};
use cad_geom::plane_geom::{PlaneGeom, normals_aligned};
use cad_geom::vec_geom::Vec3Geom;
use solidcraft_kernel_api::record::{Loop2, Plane, Region2, Vec2, Vec3};

use crate::{Body, BoolOp, FaceSurface, KernelError, PointClass, Result, boolean, extrude, revolve};

/// The bottom of a round hole: `radius` down to its shoulder, then a flat floor (`tip` 0) or a drill
/// point `tip` deep.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HoleFloor {
    pub radius: f64,
    pub tip: f64,
}

/// The plane at `at` square to an axis, its normal `up` along it.
fn across(at: Vec3, up: Vec3) -> Result<Plane> {
    Plane::from_normal(at, up).ok_or_else(|| KernelError::Invalid("hole axis".into()))
}

/// The cylinder of `radius` about the axis of `plane`, from `deep` under it up to it.
fn column(plane: &Plane, radius: f64, deep: f64) -> Result<Option<Body>> {
    let disc = Region2 { outer: Loop2::circle_from(Vec2::ZERO, radius, 0.4), holes: vec![] };
    Ok(extrude(plane, &[disc], -deep, 0.0)?.pop())
}

/// Everything nearer than `wall` to the bottom `floor` of a hole whose shoulder is at `shoulder`, and
/// no higher than it, `up` the way out of the hole.
fn surroundings(shoulder: Vec3, up: Vec3, floor: HoleFloor, wall: f64) -> Result<Option<Body>> {
    let axis = || KernelError::Invalid("hole axis".into());
    let section = axis_geom::hole_bottom_surroundings(floor.radius, floor.tip, wall).ok_or_else(axis)?;
    let turned = Plane::new(shoulder, up.any_perp(), up).ok_or_else(axis)?;
    Ok(revolve(&turned, &[Region2 { outer: section, holes: vec![] }], Vec2::ZERO, Vec2::Y, TAU)?.pop())
}

/// What is left of `room` once all of `bodies` are cut from it.
fn outside(room: Option<Body>, bodies: &[&Body]) -> Result<Option<Body>> {
    let mut left = room;
    for b in bodies {
        let Some(room) = left else { break };
        left = boolean(&room, b, BoolOp::Cut)?;
    }
    Ok(left)
}

/// Whether a bore of `radius`, `deep` long along the unit `dir` from `mouth`, takes any material of
/// `bodies`.
///
/// # Errors
/// The kernel's refusal of the bore or of its intersection with a body.
pub fn bore_meets(bodies: &[&Body], mouth: Vec3, dir: Vec3, deep: f64, radius: f64) -> Result<bool> {
    let middle = mouth + dir * (deep / 2.0);
    let about = axis_geom::cylinder_reach(radius, deep);
    let mut bore = None;
    for b in bodies.iter().filter(|b| b.faces_within(middle, about).map_or(true, |near| !near.is_empty())) {
        if bore.is_none() {
            bore = column(&across(mouth, -dir)?, radius, deep)?;
        }
        if let Some(bore) = &bore
            && boolean(bore, b, BoolOp::Intersect)?.is_some()
        {
            return Ok(true);
        }
    }
    Ok(false)
}

/// Whether all the material nearer than `wall` to a hole's bottom `floor` is there in `bodies`, behind
/// its shoulder at `shoulder` and drilling along the unit `dir`. A side of the part or a slot that runs
/// past the hole along its axis is no opposite face, however near: only the hole's own width must then
/// be solid.
///
/// # Errors
/// A `floor` or `wall` of no size, or the kernel's refusal to cut a body from that room.
pub fn solid_behind(bodies: &[&Body], shoulder: Vec3, dir: Vec3, floor: HoleFloor, wall: f64) -> Result<bool> {
    let HoleFloor { radius, tip } = floor;
    let deep = tip + wall;
    // Most holes have no other face about their bottom, which one distance tells.
    let middle = shoulder + dir * (deep / 2.0);
    let about = axis_geom::cylinder_reach(radius + wall, deep);
    if bodies
        .iter()
        .any(|b| matches!(b.classify_point(middle), Ok(PointClass::Inside)) && b.faces_within(middle, about).is_ok_and(|near| near.is_empty()))
    {
        return Ok(true);
    }
    let plane = across(shoulder, -dir)?;
    let Some(missing) = outside(column(&plane, radius + wall, deep)?, bodies)? else { return Ok(true) };
    // The column's far corner is farther away than the wall is thick: a slanted face may cross it.
    if outside(surroundings(shoulder, -dir, floor, wall)?, bodies)?.is_none() {
        return Ok(true);
    }
    Ok(runs_past(&missing, &plane, deep) && outside(column(&plane, radius, deep)?, bodies)?.is_none())
}

/// Whether every piece of `missing`, cut out of a column `deep` long down from `plane`, runs its whole
/// length with straight sides along it.
fn runs_past(missing: &Body, plane: &Plane, deep: f64) -> bool {
    let slack = missing.tolerance().max(1e-9);
    let level = |normal: Vec3| [normal, -normal].into_iter().any(|n| normals_aligned(n, plane.normal(), 1e-12));
    let ends_at =
        |face: usize, depth: f64| missing.planar_face(face).is_some_and(|p| level(p.normal()) && (plane.height(p.origin) + depth).abs() <= slack);
    let faces = 0..missing.face_count();
    let mut sides = BTreeSet::new();
    for top in faces.clone().filter(|f| ends_at(*f, 0.0)) {
        if !crate::walls_draft_to(missing, top).flatten().is_some_and(|lean| lean.abs() <= 1e-9) {
            return false;
        }
        sides.extend(crate::face_neighbours(missing, top));
    }
    faces.into_iter().all(|f| sides.contains(&f) || ends_at(f, 0.0) || ends_at(f, deep))
}

/// Whether `pocket`, flat at its floor, comes nearer than `wall` to what `tool` cuts out of `bodies`:
/// less than that is then left between the two cuts, or they run into each other. Its open end does
/// not count: only what lies beside it or behind its floor does.
///
/// # Errors
/// A `pocket` or `wall` of no size, or the kernel's refusal of an intersection.
pub fn pocket_nears(bodies: &[&Body], pocket: RoundPocket, tool: &Body, wall: f64) -> Result<bool> {
    let RoundPocket { floor, out, radius, depth } = pocket;
    for room in [
        // Behind its floor and round the edge of it, then beside its wall.
        surroundings(floor, out, HoleFloor { radius, tip: 0.0 }, wall)?,
        column(&across(floor + out * depth, out)?, radius + wall, depth)?,
    ] {
        let Some(room) = room else { continue };
        let Some(shared) = boolean(&room, tool, BoolOp::Intersect)? else { continue };
        for b in bodies {
            if boolean(&shared, b, BoolOp::Intersect)?.is_some() {
                return Ok(true);
            }
        }
    }
    Ok(false)
}

/// A cone face of a body: its index, its apex, the unit axis into the cone and the angle between the
/// axis and the wall, in radians.
#[derive(Clone, Copy, Debug)]
pub struct ConeFace {
    pub face: usize,
    pub apex: Vec3,
    pub axis: Vec3,
    pub half: f64,
}

/// A counterbore whose wall leans out from its hole's axis: a cone that stands on the flat floor round
/// the bore. Its radii at the floor and at the mouth, its depth and the angle between its wall and the
/// axis, in radians.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LeaningCounterbore {
    pub seat: f64,
    pub mouth: f64,
    pub depth: f64,
    pub angle: f64,
}

/// Two axes are parallel when their unit vectors' dot is no more than this short of one either way round.
const TURNED: f64 = 1e-7;
/// Two axes are one when they are this near each other, and two levels along one, in mm.
const COAXIAL_MM: f64 = 1e-3;
/// How near a point must lie to a face to be on it, in mm.
const ON_FACE_MM: f64 = 1e-4;
/// A counterbore is wider than its bore by more than this share of it.
const WIDER: f64 = 1e-3;

/// The counterbore with a leaning wall that a bore of `radius` in `body` opens into at `end`, the unit
/// `out` the way out of the material: of `cones`, the body's cone faces, a coaxial one, wider than the
/// bore where it meets the floor's level, whose narrow rim lies on a flat face there that reaches round
/// the bore.
#[must_use]
pub fn leaning_counterbore(body: &Body, cones: &[ConeFace], end: Vec3, out: Vec3, radius: f64) -> Option<LeaningCounterbore> {
    let mut found = None;
    for c in cones {
        let Some((below, seat)) = axis_geom::coaxial_cone_at(c.apex, c.axis, c.half, [end, out], TURNED, COAXIAL_MM) else { continue };
        if below <= 0.0 || seat <= radius * (1.0 + WIDER) {
            continue;
        }
        let Some((wall, _)) = crate::cone_face(body, c.face).filter(|(wall, _)| wall.internal) else { continue };
        // Its narrow rim at the floor, from its apex, which is behind the floor.
        if (wall.start - below).abs() > COAXIAL_MM {
            continue;
        }
        let beside = end + out.any_perp() * ((radius + seat) * 0.5);
        let floor = body.face_and_dist_at(beside, ON_FACE_MM).and_then(|(_, face)| crate::face_surface(body, face));
        if matches!(floor, Some(FaceSurface::Plane { normal, .. }) if normals_aligned(normal.vec(), out, TURNED)) {
            found = Some(LeaningCounterbore { seat, mouth: wall.radius, depth: wall.end - wall.start, angle: c.half });
            break;
        }
    }
    found.filter(|w| w.depth > COAXIAL_MM && w.mouth > w.seat)
}

#[cfg(all(test, feature = "solidcore"))]
mod tests {
    use super::*;
    use crate::box_solid;

    fn cut(body: &Body, tool: &Body) -> Option<Body> {
        boolean(body, tool, BoolOp::Cut).ok().flatten()
    }

    /// A bore 5 long and ⌀2 meets a 10 mm cube it enters or only grazes with its side, not one it misses.
    #[test]
    fn a_bore_meets_the_bodies_it_takes_from() {
        let cube = box_solid(Vec3::ZERO, Vec3::new(10.0, 10.0, 10.0)).unwrap();
        let meets = |x: f64| bore_meets(&[&cube], Vec3::new(x, 5.0, 10.0), -Vec3::Z, 5.0, 1.0).unwrap();
        assert!(meets(5.0) && meets(-0.5) && !meets(-1.5));
        assert!(!bore_meets(&[], Vec3::new(5.0, 5.0, 10.0), -Vec3::Z, 5.0, 1.0).unwrap());
    }

    /// A ⌀4 bottom 4 above the underside of a block: 3 mm behind it are there and 5 are not. Nor are 3
    /// with a pocket from below 1 mm off its rim, but a slot past the hole's whole depth is no face
    /// behind it.
    #[test]
    fn the_material_behind_a_bottom_is_there_or_not() {
        let block = box_solid(Vec3::ZERO, Vec3::new(20.0, 20.0, 10.0)).unwrap();
        let solid = |body: &Body, tip: f64, wall: f64| {
            solid_behind(&[body], Vec3::new(10.0, 10.0, 4.0), -Vec3::Z, HoleFloor { radius: 2.0, tip }, wall).unwrap()
        };
        assert!(solid(&block, 0.0, 3.0) && !solid(&block, 0.0, 5.0));
        assert!(solid(&block, 1.0, 2.9) && !solid(&block, 1.0, 3.1), "counted from the tip");
        let pocket = box_solid(Vec3::new(13.0, 7.0, -1.0), Vec3::new(16.0, 13.0, 3.5)).unwrap();
        assert!(!solid(&cut(&block, &pocket).unwrap(), 0.0, 3.0));
        let slot = box_solid(Vec3::new(13.0, 7.0, -1.0), Vec3::new(16.0, 13.0, 11.0)).unwrap();
        assert!(solid(&cut(&block, &slot).unwrap(), 0.0, 3.0));
    }

    /// A ⌀8 pocket up to z = 8 in a 20 mm block, and a ⌀4 bore down to z = 5 with its axis `x` from the
    /// pocket's: they leave x − 6 between them. Over the block's top there is nothing for the bore to take.
    #[test]
    fn a_pocket_nears_a_bore_beside_it() {
        let block = box_solid(Vec3::new(-20.0, -10.0, 0.0), Vec3::new(20.0, 10.0, 20.0)).unwrap();
        let nears = |x: f64, low: f64| {
            let plane = across(Vec3::new(x, 0.0, 25.0), Vec3::Z).unwrap();
            let bore = column(&plane, 2.0, 25.0 - low).unwrap().unwrap();
            let pocket = RoundPocket { floor: Vec3::new(0.0, 0.0, 8.0), out: -Vec3::Z, radius: 4.0, depth: 8.0 };
            pocket_nears(&[&block], pocket, &bore, 2.0).unwrap()
        };
        assert!(nears(5.0, 5.0) && nears(7.9, 5.0) && !nears(8.1, 5.0));
        assert!(nears(0.0, 9.9) && !nears(0.0, 10.1), "behind the floor");
        assert!(!nears(0.0, 20.5), "in the air");
    }

    /// A ⌀4 bore under a counterbore ⌀8 at its floor, 4 deep, whose wall leans out 45°: ⌀16 at the face.
    #[test]
    fn a_leaning_counterbore_is_read_from_its_cone_and_floor() {
        let block = box_solid(Vec3::new(-20.0, -20.0, -20.0), Vec3::new(20.0, 20.0, 0.0)).unwrap();
        let section = axis_geom::leaning_pocket_section(4.0, 4.0, std::f64::consts::FRAC_PI_4, 4.0, 1.0).unwrap();
        let turned = Plane::new(Vec3::ZERO, Vec3::X, Vec3::Z).unwrap();
        let region = Region2 { outer: Loop2::polygon(&section), holes: vec![] };
        let tool = revolve(&turned, &[region], Vec2::ZERO, Vec2::Y, TAU).unwrap().pop().unwrap();
        let bore = column(&across(Vec3::Z, Vec3::Z).unwrap(), 2.0, 15.0).unwrap().unwrap();
        let body = cut(&cut(&block, &tool).unwrap(), &bore).unwrap();
        let cones: Vec<ConeFace> = (0..body.face_count())
            .filter_map(|face| match crate::face_surface(&body, face)? {
                FaceSurface::Cone { apex, axis, half_angle } => Some(ConeFace { face, apex, axis: axis.vec(), half: half_angle }),
                _ => None,
            })
            .collect();
        let at = |z: f64, radius: f64| leaning_counterbore(&body, &cones, Vec3::new(0.0, 0.0, z), Vec3::Z, radius);
        let found = at(-4.0, 2.0).unwrap();
        for (is, want) in [(found.seat, 4.0), (found.mouth, 8.0), (found.depth, 4.0), (found.angle, std::f64::consts::FRAC_PI_4)] {
            assert!((is - want).abs() < 1e-6, "{found:?}");
        }
        assert_eq!(at(-3.0, 2.0), None, "no floor at that level");
        assert_eq!(at(-4.0, 4.0), None, "no wider than the bore");
    }
}
