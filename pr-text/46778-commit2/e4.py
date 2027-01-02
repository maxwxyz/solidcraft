p='crates/ui-egui/src/model_annotations.rs'
s=open(p).read()
def r(a,b):
    global s
    assert s.count(a)==1,(s.count(a),a)
    s=s.replace(a,b)
r('''    /// A datum on a flat face: the line the face is in the datum's plane, which its triangle stands on.
''','''    /// On a flat face: the line the face is in the annotation's plane. A datum's triangle stands on it, and
    /// a frame's arrowhead comes square to it where the view sees the face as that line.
''')
r('''    /// A datum's triangle on a dimension line or on a flat face: it stands there as its line says,
    /// wherever its leader comes from.
''','''    /// A datum's triangle on a dimension line or on a flat face, or a frame's arrowhead at a flat face seen
    /// as a line: it stands there as the line says, wherever its leader comes from.
''')
r('''/// A datum's triangle with its whole base on a line, on screen.
''','''/// A sign that stands square on a line, on screen: a datum's triangle with its whole base on it, or a
/// frame's arrowhead with its tip on it.
''')
r('''pub(crate) struct Seat {
    apex: Pos2,
    base: [Pos2; 2],
    /// On a face: for each end of the base that stands past the face, the line drawn from the face to
    /// it and a little on.
''','''pub(crate) struct Seat {
    /// The corners of the sign.
    sign: [Pos2; 3],
    /// Where the leader comes to it: a triangle's apex, or the middle of an arrowhead's back.
    apex: Pos2,
    /// Two points of the line, one on each side, that the leader doesn't pass between: the base.
    base: [Pos2; 2],
    /// On a face: for each end of a triangle's base, or an arrowhead's tip, that stands past the face, the
    /// line drawn from the face to it and a little on.
''')
r('''const TRIANGLE_PT: [f32; 2] = [7.0, 6.0];
''','''const TRIANGLE_PT: [f32; 2] = [7.0, 6.0];
/// A frame's arrowhead at the smallest size, in points: its length, and half its back.
const ARROW_PT: [f32; 2] = [10.0, 3.0];
''')
r('''const BEND_PT: f64 = 8.0;
''','''const BEND_PT: f64 = 8.0;
/// How far a frame's leader runs level from the frame's side, in points at the smallest size.
const LANDING_PT: f64 = 10.0;
''')
r('''        Seat { apex: at + way * height, base: [at + side, at - side], extensions: [None; 2], bends: false }
''','''        let (apex, base) = (at + way * height, [at + side, at - side]);
        Seat { sign: [apex, base[0], base[1]], apex, base, extensions: [None; 2], bends: false }
''')
r('''    /// The triangle on the line `mark` of a face, drawn''','''    /// The sign of a `kind` box on the line `mark` of a face, drawn''')
r('''    /// as large as [`Seat::square`]'s where the view looks square at that plane. None behind the camera.
    fn on_face(mark: &FaceMark, proj: &Proj, grow: f32) -> Option<Seat> {''','''    /// as large as elsewhere where the view looks square at that plane. None behind the camera.
    fn on_face(kind: Kind, mark: &FaceMark, proj: &Proj, grow: f32) -> Option<Seat> {''')
r('''        Some(Seat {
            apex: proj.to_screen(mark.at + mark.out * height)?,
            base: [on_line(half)?, on_line(-half)?],
            extensions: [extension(half), extension(-half)],
            bends: true,
        })
''','''        let base = [on_line(half)?, on_line(-half)?];
        Some(match kind {
            Kind::Datum => {
                let apex = proj.to_screen(mark.at + mark.out * height)?;
                Seat { sign: [apex, base[0], base[1]], apex, base, extensions: [extension(half), extension(-half)], bends: true }
            }
            Kind::Frame => {
                let [length, half] = ARROW_PT.map(|pt| f64::from(pt) * point);
                let back = |t: f64| proj.to_screen(mark.at + mark.out * length + mark.along * t);
                let sign = [on_line(0.0)?, back(half)?, back(-half)?];
                Seat { sign, apex: back(0.0)?, base, extensions: [extension(0.0), None], bends: true }
            }
        })
''')
r('''end_on_screen(self.kind, dimension, self.end.map(|at| (at, self.mark.as_deref())), proj, tile, rect, grow)''','''end_on_screen(self.kind, dimension, self.end.map(|at| (at, self.seat_line(proj))), proj, tile, rect, grow)''')
r('''    /// Where its leader's sign stands on the model: a datum's triangle on the line of its face, else
    /// the leader's end.
    fn foot(&self) -> Option<Vec3> {
        self.mark.as_ref().map(|mark| mark.at).or(self.end)
    }
''','''    /// The line of its face its leader's sign stands on ([`seat_line`]).
    fn seat_line(&self, proj: &Proj) -> Option<&FaceMark> {
        seat_line(self.kind, self.mark.as_deref(), proj, self.end, self.normal)
    }

    /// Where its leader's sign stands on the model: on the line of its face, else the leader's end.
    fn foot(&self, proj: &Proj) -> Option<Vec3> {
        self.seat_line(proj).map(|mark| mark.at).or(self.end)
    }
''')
r('''/// Where the leader of a `kind` box at `rect`''','''/// The line `mark` of a face that the sign of a `kind` box stands on, whose leader ends on it at `end`, where its
/// normal is `normal`: a datum's in any view, a frame's only where the view sees the face as a line, as its
/// leader ends with a dot on a face seen as an area.
pub(crate) fn seat_line<'a>(
    kind: Kind,
    mark: Option<&'a FaceMark>,
    proj: &Proj,
    end: Option<Vec3>,
    normal: Option<Vec3>,
) -> Option<&'a FaceMark> {
    mark.filter(|_| kind == Kind::Datum || seen_edge_on(proj, end, normal))
}

/// Where the leader of a `kind` box at `rect`''')
r('''with `end` on the model and the line of the flat face a datum stands on there: a datum's on''','''with `end` on the model and the line of the flat face its sign stands on there ([`seat_line`]): a datum's on''')
r('''        (_, Kind::Datum, Some((_, Some(mark)))) => Some(ScreenEnd { at: proj.to_screen(mark.at)?, seat: Seat::on_face(mark, proj, grow) }),''','''        (_, _, Some((_, Some(mark)))) => Some(ScreenEnd { at: proj.to_screen(mark.at)?, seat: Seat::on_face(kind, mark, proj, grow) }),''')
r('''                ModelControls::Face { face, .. } if kind == Kind::Datum => {''','''                ModelControls::Face { face, .. } => {''')
r("p.foot().filter","p.foot(proj).filter")
a=s.index("    let exact = |p: Pos2| Vec2::new(p.x.into(), p.y.into());\n    let on_screen"); b=s.index("/// The points a body must be in front of to hide")
s=s[:a]+'''    let exact = |p: Pos2| Vec2::new(p.x.into(), p.y.into());
    let on_screen = |points: Vec<Vec2>| points.into_iter().map(|p| pos2(p.x as f32, p.y as f32)).collect::<Vec<_>>();
    let bounds = [exact(rect.min), exact(rect.max)];
    let pt = f64::from(grow);
    let leaves = match kind {
        Kind::Frame => LeaderStart::Landing(LANDING_PT * pt),
        Kind::Datum => LeaderStart::Side,
    };
    if let Some(Seat { sign, apex, base: [left, right], bends, .. }) = seat {
        let line = if bends {
            on_screen(leader_to_apex(bounds, leaves, exact(apex), [exact(left), exact(right)], BEND_PT * pt))
        } else if (end - start).length() < 1.0 {
            return None;
        } else {
            vec![start, apex]
        };
        return Some((line, egui::Shape::convex_polygon(sign.to_vec(), ink, Stroke::NONE)));
    }
    let mut line = on_screen(leave_box(bounds, exact(end), leaves));
    let along = end - line.last().copied()?;
    let len = along.length();
    if len < 1.0 {
        return None;
    }
    let dir = along / len;
    // The line goes to the back of an arrowhead, not through to its tip.
    let arrow = if kind == Kind::Frame && !on_face { ARROW_PT[0] * grow } else { 0.0 };
    if len > arrow {
        line.push(end - dir * arrow);
    }
    Some((line, leader_tip(end, dir, kind, on_face, ink, grow)))
}

'''+s[b:]
r('''            let base = end - dir * (10.0 * grow);
            vec![end, base + side * (3.0 * grow), base - side * (3.0 * grow)]
''','''            let [length, half] = ARROW_PT.map(|pt| pt * grow);
            let base = end - dir * length;
            vec![end, base + side * half, base - side * half]
''')
r("use cad_geom::face_mark::{FaceMark, facing_side, leader_to_apex};","use cad_geom::face_mark::{FaceMark, LeaderStart, leader_to_apex, leave_box};")
r("    // A datum's leader meets","    // A leader meets")
r("kind == Kind::Frame || end.and_then(|end| end.seat)","end.and_then(|end| end.seat)")
open(p,'w').write(s)
p='crates/ui-egui/src/model_gdt.rs'
s=open(p).read()
r('''            let mark = picked_end.filter(|_| kind == model_annotations::Kind::Datum).and_then(|end| face_mark(app, sel, &end, &plane));
            let end = picked_end.map(|end| (end.at, mark.as_deref()));
''','''            let mark = picked_end.and_then(|end| face_mark(app, sel, &end, &plane));
            let on_line = |end: LeaderEnd| model_annotations::seat_line(kind, mark.as_deref(), proj, Some(end.at), end.normal);
            let end = picked_end.map(|end| (end.at, on_line(end)));
''')
r("for the preview of a datum whose leader ends at","for the preview of one whose leader ends at")
open(p,'w').write(s)

p='crates/ui-egui/src/joint_browser_tests.rs'
s=open(p).read()
r("(30.001, [false, true, true, false]), (35.0","(30.001, [false, false, true, false]), (35.0")
r("""/// line, and signs with leaders from below it are over the plate's front: a frame's arrowhead on the top, and one
/// on its back edge. A datum's triangle on the top stands above it, so only what rises past its apex hides it.""","""/// line, and the arrowhead of a leader from below it on its back edge is over the plate's front. A datum's triangle
/// and a frame's arrowhead on the top stand above it, so only what rises past all of them hides them.""")
m="/// RFC 0025 §5.3 (#39544): an annotation whose leader ends behind the model is drawn dimmed, however thin\n"
t=open('/tmp/claude-0/s/408010199457/scratchpad/t2.rs').read()
r(m,t+m)
open(p,'w').write(s)
