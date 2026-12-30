//! `annotation.arrange` (#44981): gives the annotations of a plane, of the planes a saved view shows, or
//! some of them, places where none covers another, off the part, with short leaders that don't cross.
//! Where they can go and which place is best is [`cad_geom::label_layout`]'s; what they are, how big they
//! are drawn and what belongs together is told here.
//!
//! An annotation's text has one size on screen (RFC 0025 §5.3), so whether two overlap depends on how the
//! plane is looked at. They are arranged for a saved view as it is saved, and on a plane as the plane is
//! seen square on with the part and its annotations fitted to the window ([`square_scale`]).
//!
//! The places follow from the design alone, never from where the annotations stood, so a second run
//! changes nothing, and the window and a script get the same ones.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, Weak};

use cad_geom::Aabb2;
use cad_geom::label_layout::{self as layout, Covered, Field, Grid, Label, Leader, Placed, Spot};
use cad_geom::vec_geom::Vec2Geom as _;
use cad_values::{Plane, Vec2, Vec3};
use serde_json::Value;
use solidcraft_doc::annotations::{AnnotationPlane, Annotations, ModelControls, PlaneSource};
use solidcraft_doc::drawing::dimension::Status;
use solidcraft_doc::{Document, ModelState, PlaneRef};
use solidcraft_geom::gdt::{DatumIdentifier, Standard, Style};
use solidcraft_sketch::paper_text::PaperFonts;
use solidcraft_sketch::{Constraint, ConstraintKind, DimFrame, Sketch};
use solidcraft_viewport::Camera;

use super::CommandSpec;
use super::annotation::{PlaneNow, dimension_text, json, plane_now, reference_status, standard_of};
use super::annotation_rules::{Element, element};
use crate::drawing_scene::gdt::{TEXT_HEIGHT_MM, frame_items};
use crate::params::bad;
use crate::schema::annotation::{
    AdvisoryKind, AdvisoryResult, ArrangeItem, ArrangeParams, ArrangeResult, ArrangedResult, CheckedRecord, CoversWord, KindParam, OverlapResult,
    PinParams, PinResult, ViewOverlaps,
};
use crate::schema::{TypedContract, output_schema_for};
use crate::{Result, Session};

const ARRANGE: &str = "annotation.arrange";
const PIN: &str = "annotation.pin";
const CONTRACT: TypedContract<ArrangeParams> = TypedContract::new();
const PIN_CONTRACT: TypedContract<PinParams> = TypedContract::new();

/// Millimetres of an annotation's paper drawing in one point of the window, at the smallest size its text
/// is drawn in (16 points).
const PER_POINT: f64 = TEXT_HEIGHT_MM / 16.0;
/// The window annotations are arranged for, in those millimetres: 800 by 500 points. In a larger one a
/// text takes up less of the view, and what stands apart in this one stands apart there.
const WINDOW: Vec2 = Vec2::new(800.0 * PER_POINT, 500.0 * PER_POINT);
/// Between two annotations.
const GAP: f64 = 3.0;
/// Between the boxes of one stack.
const STACK_GAP: f64 = 1.0;
/// Round a frame's box, as the window draws it.
const PAD: f64 = 3.0 * PER_POINT;
/// A dimension's value over the model: the height of its capitals and of its box.
const VALUE_CAPS: f64 = 1.9;
const VALUE_BOX: f64 = 3.8;
/// The plane's share of the window that labels fill when they are packed as this packs them.
const PACKED: f64 = 0.35;
/// A plane seen this close to edge-on isn't drawn (10°).
const EDGE_ON_SIN: f64 = 0.173_648_177_666_930_33;
/// How many other saved views are arranged for at once, and the most annotations that is done for: each
/// view more is one more drawing of each annotation to keep apart.
const MAX_OTHER_VIEWS: usize = 3;
const MAX_IN_OTHER_VIEWS: usize = 60;
/// The most annotations one advisory names.
const MAX_NAMED: usize = 3;
/// How far apart the drawings of two views are laid, so that none meets the other's.
const VIEW_SHIFT: f64 = 1e5;

pub static COMMANDS: &[CommandSpec] = &[
    CommandSpec::new(ARRANGE, "Arrange Annotations", crate::checked!("annotation.arrange", arrange))
    .icon("drawing_space_annotations")
    .contract(&CONTRACT)
    .output(output_schema_for::<ArrangeResult>)
    .params("plane: id | view: saved view name | items: [{frame: id} | {datum: id} | {plane: id, dimension: constraint id}], dry_run?: bool → {arranged: [{kind, id, plane, from: [x, y], to: [x, y]}], changed: count, overlaps: [{object: {kind, id}, text, plane, covers: box|leader_end|dimension_line, of: {kind, id}, of_text, of_plane}], other_views?: [{view, overlaps: count}], dry_run}: gives annotations places where none covers another. With plane: every annotation of the plane, for the plane seen square on with the part fitted to the window. With view: those of each plane the saved view shows, for that view, and where it can also for the other saved views that show them. With items: only those, around the others of their planes; items and view together: for that view. In this order: no box covers another box, a leader's end or a dimension line; boxes stand outside the part where there is room; leaders are short and don't cross; the size, frames and datum feature of one feature stand in one stack; rows and columns are evenly spaced. from and to are where a frame's lower-left corner, the middle of a datum feature's lower side or the middle of a dimension's value is, in mm on its plane. overlaps lists what still covers something because there is no room: nothing is hidden or made smaller. Only places change. A pinned one (annotation.pin) stays where it is, and so does one whose face, edge or plane is lost: the others go around it. The same design always gets the same places, so a second run changes nothing. dry_run answers without changing."),
    CommandSpec::new(PIN, "Pin Annotation", crate::checked!("annotation.pin", pin))
        .contract(&PIN_CONTRACT)
        .output(output_schema_for::<PinResult>)
        .params("items: [{frame: id} | {datum: id} | {plane: id, dimension: constraint id}], pinned?: bool (default true) → {pinned, changed: count}: a pinned annotation stays where it is when annotation.arrange moves the others; it can still be moved by hand. pinned: false lets it be arranged again. annotation.list says which are pinned."),
];

/// One annotation, with what it takes to draw it anywhere on its plane.
struct Item {
    /// Its plane, among the [`Sheet`]s looked at.
    sheet: usize,
    kind: KindParam,
    /// A frame's or datum's id.
    id: u64,
    /// A dimension's constraint id, and where it is in the plane's sketch.
    dimension: Option<(String, usize)>,
    /// Its box (mm of paper), and its place measured from the box's lower-left corner.
    size: Vec2,
    foot: Vec2,
    /// Its place on the plane now (mm).
    at: Vec2,
    /// Where its leader ends on the model.
    end: Option<Vec3>,
    /// What it is about, to stack those of one feature.
    on: Element,
    /// Whether what it is about is found.
    found: bool,
    pinned: bool,
    /// What it reads.
    text: String,
}

/// A plane looked at, as it is with the model now.
struct Sheet<'a> {
    plane: &'a AnnotationPlane,
    now: PlaneNow,
    /// The plane in the design's frame.
    world: Plane,
}

/// How a plane is looked at: from its own point of view, or from a saved view's camera.
enum Eye<'a> {
    /// Square on, with so many millimetres of paper to one on the plane.
    Square(f64),
    View(&'a Camera),
}

impl Eye<'_> {
    /// Where point `p` of the design is seen, in millimetres of paper, y up.
    fn see(&self, world: &Plane, p: Vec3) -> Option<Vec2> {
        match self {
            Eye::Square(scale) => Some(world.to_local(p) * *scale),
            Eye::View(camera) => {
                let (x, y, _) = camera.to_screen(p, WINDOW.x, WINDOW.y, 1.0)?;
                Some(Vec2::new(x, WINDOW.y - y))
            }
        }
        .filter(|p| p.is_finite())
    }

    fn see_on(&self, world: &Plane, p: Vec2) -> Option<Vec2> {
        self.see(world, world.to_world(p))
    }

    /// The point of the plane seen at `p`.
    fn on_plane(&self, world: &Plane, p: Vec2) -> Option<Vec2> {
        match self {
            Eye::Square(scale) => Some(p * (1.0 / scale)),
            Eye::View(camera) => {
                let (from, along) = camera.ray(p.x, WINDOW.y - p.y, WINDOW.x, WINDOW.y);
                let across = along.dot(world.normal());
                let t = (world.origin - from).dot(world.normal()) / across;
                (across.abs() > 1e-9 && t.is_finite()).then(|| world.to_local(from + along * t))
            }
        }
        .filter(|p| p.is_finite())
    }

    /// Whether the plane is drawn: not when it is seen from its edge.
    fn draws(&self, world: &Plane) -> bool {
        match self {
            Eye::Square(_) => true,
            Eye::View(camera) => {
                let (_, along) = camera.ray(WINDOW.x / 2.0, WINDOW.y / 2.0, WINDOW.x, WINDOW.y);
                along.dot(world.normal()).abs() >= EDGE_ON_SIN
            }
        }
    }

    /// Millimetres on the plane to one of paper, at point `at` of the plane.
    fn per_paper(&self, world: &Plane, at: Vec2) -> Option<f64> {
        let from = self.see_on(world, at)?;
        let seen = [Vec2::X, Vec2::Y].into_iter().filter_map(|d| Some((self.see_on(world, at + d)? - from).length()));
        let longest = seen.fold(0.0, f64::max);
        (longest > 1e-12).then_some(1.0 / longest)
    }
}

/// The annotation planes looked at together, and their annotations.
struct Look<'a> {
    sheets: Vec<Sheet<'a>>,
    items: Vec<Item>,
    /// The corners of the exact boxes of the bodies around them.
    part: Vec<Vec3>,
}

/// A text's width as a dimension shows it over the model.
fn value_width(fonts: &PaperFonts, text: &str) -> f64 {
    let set = fonts.lines(text, VALUE_CAPS, None, &Default::default());
    let width = set.ok().and_then(|set| set.lines.iter().map(|(_, width)| *width).reduce(f64::max));
    width.unwrap_or(text.chars().count() as f64 * VALUE_CAPS)
}

/// Where a leader to dimension `constraint` ends: at the middle of the circle it sizes, or at its first point.
fn sized_point(sketch: &Sketch, c: &Constraint) -> Option<Vec2> {
    sketch.constraint_points(&c.kind).first().and_then(|i| sketch.point(*i))
}

/// The corners of the exact boxes of `component`'s bodies and of those in it, where the design has them.
fn part_corners(s: &Session, component: u64) -> Vec<Vec3> {
    let corners = |b: &cad_geom::Aabb3| {
        let (lo, hi) = (b.min, b.max);
        [lo.x, hi.x].into_iter().flat_map(move |x| [lo.y, hi.y].into_iter().flat_map(move |y| [lo.z, hi.z].map(|z| Vec3::new(x, y, z))))
    };
    if component == 0 {
        // Each placed copy of a part, not only the first.
        let Ok(world) = s.world_state() else { return Vec::new() };
        return world.bodies.iter().filter_map(|b| b.body.exact_bounds().ok()).flat_map(|b| corners(&b)).collect();
    }
    let state = s.model.state();
    let own = state.bodies.iter().filter(|b| s.doc.component_within(s.doc.model_body_component(b), component));
    own.filter_map(|b| Some((b.body.exact_bounds().ok()?, s.doc.body_frame_at(b, &[]).ok()?)))
        .flat_map(|(b, frame)| corners(&b).map(move |p| solidcraft_doc::apply_point(&frame, p)))
        .collect()
}

/// The plane of `plane` in the design's frame, where the model has it now.
fn world_plane(s: &Session, plane: &AnnotationPlane) -> Option<Plane> {
    let found = s.doc.annotation_plane_frame(&s.doc.evaluation_values(), &s.model.state(), plane).ok()?;
    match plane.on {
        PlaneSource::Plane { .. } if plane.component != 0 => solidcraft_doc::map_plane(&s.doc.component_transform(plane.component), &found),
        _ => Some(found),
    }
}

fn sheet<'a>(s: &Session, plane: &'a AnnotationPlane) -> Option<Sheet<'a>> {
    Some(Sheet { plane, now: plane_now(s, plane), world: world_plane(s, plane)? })
}

/// The box of a datum feature lettered `letters`, in millimetres of paper.
pub(super) fn datum_size(standard: Standard, letters: &str) -> Option<Vec2> {
    let label = DatumIdentifier { standard, letters: letters.to_owned() };
    Some(label.layout(Style { text_height_mm: TEXT_HEIGHT_MM }).ok()?.size_mm)
}

/// A frame or datum feature whose layout is `size` big, on what `controls` names, with no place yet.
fn boxed(s: &Session, sheet: &Sheet, kind: KindParam, size: Vec2, controls: &ModelControls) -> Item {
    let (sketch, foot) = (&sheet.now.sketch, if kind == KindParam::Datum { size.x / 2.0 } else { 0.0 });
    let end = match controls {
        ModelControls::Dimension { constraint } => {
            let sized = sketch.constraints.iter().find(|c| c.id == *constraint);
            sized.and_then(|c| sized_point(sketch, c)).map(|p| sheet.world.to_world(p))
        }
        _ => s.doc.resolve_model_controls(&s.model, sheet.plane, controls).1,
    };
    Item {
        sheet: 0,
        kind,
        id: 0,
        dimension: None,
        size: size + Vec2::new(PAD, PAD) * 2.0,
        foot: Vec2::new(PAD + foot, PAD),
        at: Vec2::ZERO,
        end,
        on: element(s, sheet.plane, &sheet.now, controls),
        found: true,
        pinned: false,
        text: String::new(),
    }
}

/// Everything drawn on `sheets`: each plane's dimensions, then its frames, then its datum features.
fn look<'a>(s: &Session, sheets: Vec<Sheet<'a>>) -> Look<'a> {
    let fonts = PaperFonts::new("", "en", true);
    let scale = solidcraft_doc::display_units::unit_scale(&s.doc.units).0;
    let mut items = Vec::new();
    for (index, sheet) in sheets.iter().enumerate() {
        let Sheet { plane, now, .. } = sheet;
        let plane_found = s.doc.annotation_plane_status(&s.model, plane) == Status::Ok;
        let sketch = &now.sketch;
        for (at, c) in sketch.constraints.iter().enumerate().filter(|(_, c)| c.kind.is_dimension()) {
            let Some(place) = text_place(sketch, c, 1.0) else { continue };
            let value = solidcraft_sketch::measure_dimension(sketch, &c.kind).or_else(|| c.kind.value()).unwrap_or_default();
            let text = dimension_text(c, value, scale);
            let size = Vec2::new(value_width(&fonts, &text) + 2.0 * PAD, VALUE_BOX);
            let controls = ModelControls::Dimension { constraint: c.id.clone() };
            items.push(Item {
                sheet: index,
                kind: KindParam::Dimension,
                id: 0,
                dimension: Some((c.id.clone(), at)),
                size,
                foot: size * 0.5,
                at: place,
                end: None,
                on: element(s, plane, now, &controls),
                found: plane_found && !now.is_lost(&c.id),
                pinned: plane.sketch.pinned_places.dimensions.contains(&c.id),
                text,
            });
        }
        let standard = standard_of(s, plane.component);
        let frames = plane.frames.iter().filter_map(|frame| {
            let size = frame_items(&frame.frame(standard)).ok()?.size_mm;
            let text = frame.frame(standard).text().unwrap_or_default();
            Some((KindParam::Frame, frame.id, size, frame.at, &frame.controls, text))
        });
        let datums = plane.datums.iter().filter_map(|datum| {
            let size = datum_size(standard, &datum.letters)?;
            Some((KindParam::Datum, datum.id, size, datum.at, &datum.controls, datum.letters.clone()))
        });
        for (kind, id, size, at, controls, text) in frames.chain(datums) {
            let mut item = boxed(s, sheet, kind, size, controls);
            (item.sheet, item.id, item.at, item.text) = (index, id, at.into(), text);
            item.found = plane_found && reference_status(s, plane, || now, controls) == Status::Ok;
            item.pinned = plane.sketch.pinned_places.items.contains(&id);
            items.push(item);
        }
    }
    let mut components: Vec<u64> = sheets.iter().map(|sheet| sheet.plane.component).collect();
    components.sort_unstable();
    components.dedup();
    if components.contains(&0) {
        components = vec![0];
    }
    let part = components.into_iter().flat_map(|c| part_corners(s, c)).collect();
    Look { sheets, items, part }
}

/// The middle of dimension `c`'s value on its plane, one screen point being `px` long there: its own place,
/// or the one the window gives it.
fn text_place(sketch: &Sketch, c: &Constraint, px: f64) -> Option<Vec2> {
    let frame = solidcraft_sketch::dim_frame_at(sketch, &c.kind, c.text)?;
    let half = Vec2::new(10.0, 4.0) * px;
    let text = c.text.or_else(|| solidcraft_sketch::default_text(&frame, middle(sketch), px, half));
    let text = text.unwrap_or_else(|| solidcraft_sketch::default_text_offset(&frame, px, half));
    Some(solidcraft_sketch::decode_text(&frame, text)).filter(|p| p.is_finite())
}

/// The middle of what `sketch` projects, which an unplaced value keeps away from.
fn middle(sketch: &Sketch) -> Vec2 {
    let centres = solidcraft_sketch::chain_centres(sketch);
    centres.iter().fold(Vec2::ZERO, |all, p| all + *p) * (1.0 / centres.len().max(1) as f64)
}

impl Look<'_> {
    /// How the first plane is looked at for itself.
    fn square(&self) -> Option<Eye<'static>> {
        let outline = self.outline(&Eye::Square(1.0), &self.sheets.first()?.world);
        Some(Eye::Square(square_scale(&outline, self.items.iter().map(|item| item.size))))
    }

    /// Gives each dimension with no place of its own the one it is drawn at, as `eye` sees it.
    fn unplaced(&mut self, eye: &Eye) {
        let drawn = |item: &Item| {
            let (sketch, c) = self.constraint(item).filter(|(_, c)| c.text.is_none())?;
            let frame = solidcraft_sketch::dim_frame(sketch, &c.kind)?;
            let per = eye.per_paper(&self.sheet(item)?.world, anchor(&frame))?;
            text_place(sketch, c, per * PER_POINT)
        };
        let places: Vec<Option<Vec2>> = self.items.iter().map(drawn).collect();
        for (item, place) in self.items.iter_mut().zip(places) {
            item.at = place.unwrap_or(item.at);
        }
    }

    fn sheet(&self, item: &Item) -> Option<&Sheet<'_>> {
        self.sheets.get(item.sheet)
    }

    fn constraint(&self, item: &Item) -> Option<(&Sketch, &Constraint)> {
        let sketch = &self.sheet(item)?.now.sketch;
        let (_, at) = item.dimension.as_ref()?;
        Some((sketch, sketch.constraints.get(*at)?))
    }

    /// The box of the part as `eye` sees it on `world`.
    fn outline(&self, eye: &Eye, world: &Plane) -> Aabb2 {
        let seen = |points: &mut dyn Iterator<Item = Vec3>| {
            points.filter_map(|p| eye.see(world, p)).fold(Aabb2::EMPTY, |mut all, p| {
                all.add(p);
                all
            })
        };
        let part = seen(&mut self.part.iter().copied());
        // A plane with no solid part: what its annotations are about.
        if part.is_empty() { seen(&mut self.items.iter().filter_map(|i| i.end)) } else { part }
    }

    /// Item `item` as `eye` sees it when its place on its plane is `at`: its box, a dimension's lines (its
    /// extension lines too with `whole`), and its leader.
    fn figure(&self, eye: &Eye, item: &Item, at: Vec2, whole: bool) -> Option<Placed> {
        let sheet = self.sheet(item)?;
        let place = eye.see_on(&sheet.world, at)?;
        let corner = place - item.foot;
        let own = Aabb2 { min: corner, max: corner + item.size };
        let lines = self.constraint(item).and_then(|(sketch, c)| dimension_lines(eye, &sheet.world, sketch, c, item.size, at, whole));
        let end = item.end.and_then(|end| eye.see(&sheet.world, end));
        let leaders: Vec<Leader> = end.map(|to| Leader { from: 0, to }).into_iter().collect();
        Some(layout::placed(&[own], &lines.unwrap_or_default(), &leaders))
    }

    /// What still covers what, with each annotation at its place in `places`, as `eye` sees it.
    fn overlaps(&self, eye: &Eye, places: &[Vec2]) -> Vec<(usize, usize, Covered)> {
        let seen = |item: &Item| self.sheet(item).is_some_and(|sheet| eye.draws(&sheet.world));
        let figures = self.items.iter().zip(places).map(|(item, at)| seen(item).then(|| self.figure(eye, item, *at, false)).flatten());
        let figures: Vec<Option<Placed>> = figures.collect();
        let mut out = Vec::new();
        for (i, a) in figures.iter().enumerate() {
            for (j, b) in figures.iter().enumerate().skip(i + 1) {
                let (Some(a), Some(b)) = (a, b) else { continue };
                let one = layout::covers(a, b, 0.0).map(|what| (what, i, j));
                let other = layout::covers(b, a, 0.0).map(|what| (what, j, i));
                if let Some((what, over, under)) = one.into_iter().chain(other).min() {
                    out.push((over, under, what));
                }
            }
        }
        out
    }
}

/// The lines of dimension `c` with its value, `size` big, in the middle of `at`.
fn dimension_lines(eye: &Eye, world: &Plane, sketch: &Sketch, c: &Constraint, size: Vec2, at: Vec2, whole: bool) -> Option<Vec<[Vec2; 2]>> {
    let plain = solidcraft_sketch::dim_frame(sketch, &c.kind)?;
    let text = solidcraft_sketch::encode_text(&plain, at);
    let frame = solidcraft_sketch::dim_frame_at(sketch, &c.kind, Some(text))?;
    let per = eye.per_paper(world, anchor(&frame))?;
    let reach = solidcraft_sketch::dim_reach(sketch, &c.kind);
    let set = solidcraft_sketch::dim_layout_reaching(&frame, Some(text), per * PER_POINT, size * (0.5 * per), reach);
    let mut out = Vec::new();
    for line in set.lines.iter().skip(if whole { 0 } else { set.extensions }) {
        // An arc in at most sixteen pieces.
        let step = (line.len() / 16).max(1);
        let last = line.len().saturating_sub(1);
        let kept = line.iter().enumerate().filter(|(i, _)| i % step == 0 || *i == last);
        let points: Vec<Vec2> = kept.filter_map(|(_, p)| eye.see_on(world, *p)).collect();
        out.extend(points.windows(2).filter_map(|pair| <[Vec2; 2]>::try_from(pair).ok()));
    }
    Some(out)
}

/// The point a dimension's sizes on screen are taken at.
fn anchor(frame: &DimFrame) -> Vec2 {
    match *frame {
        DimFrame::Linear { p0, p1, .. } => (p0 + p1) * 0.5,
        DimFrame::Radial { center, .. } | DimFrame::ArcLength { center, .. } | DimFrame::HalfAxis { center, .. } => center,
        DimFrame::Angular { vertex, .. } => vertex,
    }
}

/// How many millimetres of paper one on the plane is when the plane is seen square on with the part and
/// its annotations fitted to the window: `outline` is the part's box on the plane, and `sizes` the boxes'.
/// It follows from what there is and not from where it stands, so arranging again changes nothing.
fn square_scale(outline: &Aabb2, sizes: impl Iterator<Item = Vec2>) -> f64 {
    let part = if outline.is_empty() { Vec2::ZERO } else { outline.size() };
    // The part takes this share of the window's height when it is fitted to it.
    let fitted = 0.8 * (WINDOW.y / part.y.max(1e-3)).min(WINDOW.x / part.x.max(1e-3));
    let filled: f64 = sizes.map(|size| (size.x + GAP) * (size.y + GAP)).sum();
    // What the labels leave of it, down to a third of its size: more labels go outside of the window.
    let left = (1.0 - filled / (WINDOW.x * WINDOW.y * PACKED)).max(1.0 / 9.0).sqrt();
    (fitted * left).clamp(1e-6, 1e6)
}

/// Annotations placed as one: those of one feature that may move, a dimension first.
struct Group {
    members: Vec<usize>,
    /// Those of the same feature that stay.
    mates: Vec<usize>,
}

/// The items `movable` lets move, in groups of one feature on one plane.
fn groups(look: &Look, movable: &dyn Fn(usize) -> bool) -> Vec<Group> {
    let mut out: Vec<Group> = Vec::new();
    for (index, item) in look.items.iter().enumerate() {
        let same = |g: &&mut Group| {
            let first = g.members.iter().chain(&g.mates).next().and_then(|i| look.items.get(*i));
            // Two dimensions of one feature each keep their own lines.
            first.is_some_and(|first| first.sheet == item.sheet && item.dimension.is_none() && item.on.is(&first.on))
        };
        let group = match out.iter_mut().find(same) {
            Some(group) => group,
            None => {
                out.push(Group { members: Vec::new(), mates: Vec::new() });
                match out.last_mut() {
                    Some(group) => group,
                    None => continue,
                }
            }
        };
        if movable(index) { group.members.push(index) } else { group.mates.push(index) }
    }
    out.retain(|g| !g.members.is_empty());
    out
}

/// Where the rest of a stack stands beside its first box.
#[derive(Clone, Copy, PartialEq)]
enum Side {
    Below,
    Above,
    Right,
    Left,
}

/// `sizes` stacked on `side` of `first`, in their order away from it or down its side.
fn stacked(first: &Aabb2, sizes: &[Vec2], side: Side) -> Vec<Aabb2> {
    let mut y = match side {
        Side::Below => first.min.y - STACK_GAP,
        Side::Above => first.max.y + STACK_GAP,
        Side::Right | Side::Left => first.max.y,
    };
    let mut boxes = Vec::new();
    for size in sizes {
        let x = match side {
            Side::Below | Side::Above => first.min.x,
            Side::Right => first.max.x + STACK_GAP,
            Side::Left => first.min.x - STACK_GAP - size.x,
        };
        let low = if side == Side::Above { y } else { y - size.y };
        boxes.push(Aabb2 { min: Vec2::new(x, low), max: Vec2::new(x, low) + *size });
        y = if side == Side::Above { low + size.y + STACK_GAP } else { low - STACK_GAP };
    }
    boxes
}

fn around_all(boxes: &[Aabb2]) -> Aabb2 {
    boxes.iter().flat_map(|b| [b.min, b.max]).fold(Aabb2::EMPTY, |mut all, p| {
        all.add(p);
        all
    })
}

/// Every way a group can stand in the first view: where each member's box is, and how far that is from the
/// best place.
struct Way {
    boxes: Vec<Aabb2>,
    reach: f64,
}

struct Placing<'a> {
    look: &'a Look<'a>,
    eye: &'a Eye<'a>,
    field: Field,
    grid: Grid,
}

impl Placing<'_> {
    fn ways(&self, group: &Group) -> Vec<Way> {
        let Some(first) = group.members.first().and_then(|i| self.look.items.get(*i)) else { return Vec::new() };
        let sizes: Vec<Vec2> = group.members.iter().filter_map(|i| Some(self.look.items.get(*i)?.size)).collect();
        if first.dimension.is_some() {
            return self.dimension_ways(first, sizes.get(1..).unwrap_or_default()).unwrap_or_default();
        }
        // A column from the first down.
        let base = Aabb2 { min: Vec2::ZERO, max: first.size };
        let mut column = vec![base];
        column.extend(stacked(&base, sizes.get(1..).unwrap_or_default(), Side::Below));
        let moved = |by: Vec2| -> Vec<Aabb2> { column.iter().map(|b| Aabb2 { min: b.min + by, max: b.max + by }).collect() };
        let Some(sheet) = self.look.sheet(first) else { return Vec::new() };
        let end = first.end.and_then(|end| self.eye.see(&sheet.world, end));
        let whole = around_all(&column);
        // Beside what is of the same feature and stays, before anywhere else.
        let mates = group.mates.iter().filter_map(|i| self.look.items.get(*i));
        let mates: Vec<Aabb2> = mates.filter_map(|m| self.look.figure(self.eye, m, m.at, false)).flat_map(|p| p.boxes).collect();
        let mut ways = Vec::new();
        if !mates.is_empty() {
            let beside = around_all(&mates);
            for (turn, side) in [Side::Below, Side::Right, Side::Above, Side::Left].into_iter().enumerate() {
                if let [only] = stacked(&beside, &[whole.size()], side).as_slice() {
                    ways.push(Way { boxes: moved(only.min - whole.min), reach: turn as f64 * self.field.gap });
                }
            }
        }
        let further = if mates.is_empty() { 0.0 } else { 20.0 * self.field.gap };
        let places = layout::around(&self.field, &whole, &self.grid, end);
        ways.extend(places.into_iter().map(|at| Way { boxes: moved(at), reach: further }));
        ways
    }

    /// The ways a dimension's value can stand with `rest` (the sizes of what goes in its stack): in levels
    /// beyond the part for a length, all round it for a diameter, in its sector for an angle.
    fn dimension_ways(&self, item: &Item, rest: &[Vec2]) -> Option<Vec<Way>> {
        let sheet = self.look.sheet(item)?;
        let (sketch, c) = self.look.constraint(item)?;
        let (eye, world) = (self.eye, &sheet.world);
        let frame = solidcraft_sketch::dim_frame(sketch, &c.kind)?;
        let per = eye.per_paper(world, anchor(&frame))?;
        let value = Aabb2 { min: item.size * -0.5, max: item.size * 0.5 };
        // The value's box in the middle of nothing, then the stack's.
        let block = |side: Side| {
            let mut boxes = vec![value];
            boxes.extend(stacked(&value, rest, side));
            boxes
        };
        let mut ways = Vec::new();
        // One way for a value at point `at` of the plane.
        let mut offer = |at: Vec2, boxes: &[Aabb2], reach: f64| {
            if let Some(seen) = eye.see_on(world, at) {
                ways.push(Way { boxes: boxes.iter().map(|b| Aabb2 { min: b.min + seen, max: b.max + seen }).collect(), reach });
            }
        };
        // The part's box on the plane, and how far it goes from `from` along `n`.
        let part = self.look.outline(&Eye::Square(1.0), world);
        let beyond = |from: Vec2, n: Vec2| {
            let corners = [part.min, part.max, Vec2::new(part.min.x, part.max.y), Vec2::new(part.max.x, part.min.y)];
            corners.iter().filter(|p| p.is_finite()).map(|p| (*p - from).dot(n)).fold(0.0, f64::max)
        };
        // How far a box reaches from its place along `n`.
        let extent = |b: &Aabb2, n: Vec2| {
            [b.min.x * n.x, b.max.x * n.x].into_iter().fold(f64::MIN, f64::max) + [b.min.y * n.y, b.max.y * n.y].into_iter().fold(f64::MIN, f64::max)
        };
        let margin = 2.0 * self.field.gap;
        let levels = self.grid.rings.clamp(3, 24);
        match frame {
            DimFrame::Linear { p0, p1, dir } => {
                let (mid, length) = ((p0 + p1) * 0.5, (p1 - p0).dot(dir).abs());
                self.levels(mid, dir, length, per, &block, &beyond, &extent, levels, &mut offer);
            }
            DimFrame::HalfAxis { center, dir, len } => {
                for dir in [dir, -dir] {
                    self.levels(center + dir * (len * 0.5), dir, len, per, &block, &beyond, &extent, levels, &mut offer);
                }
            }
            DimFrame::Radial { center, radius, .. } => {
                let middle = eye.see_on(world, center);
                for side in [Side::Below, Side::Above] {
                    let boxes = block(side);
                    for corner in layout::around(&self.field, &around_all(&boxes), &self.grid, middle) {
                        if let Some(at) = eye.on_plane(world, corner) {
                            offer(at, &boxes, ((at - center).length() - radius).max(0.0) / per);
                        }
                    }
                }
            }
            DimFrame::Angular { vertex, d0, sweep } => {
                let turns = if matches!(c.kind, ConstraintKind::Angle { .. }) { &[1.0, -1.0][..] } else { &[1.0][..] };
                for (turn, share) in turns.iter().flat_map(|t| [0.5, 0.25, 0.75].map(|share| (*t, share))) {
                    let n = Vec2::from_angle((d0 * turn).angle() + sweep * share);
                    let boxes = block(if n.y < 0.0 { Side::Below } else { Side::Above });
                    let step = (extent(&around_all(&boxes), n) + extent(&around_all(&boxes), -n) + self.field.gap) * per;
                    let near = 48.0 * PER_POINT * per;
                    let past = beyond(vertex, n) + margin * per + extent(&around_all(&boxes), -n) * per;
                    for k in 0..levels {
                        for from in [near, past.max(near)] {
                            offer(vertex + n * (from + step * k as f64), &boxes, (from - near + step * k as f64) / per);
                        }
                    }
                }
            }
            DimFrame::ArcLength { center, radius, start, sweep } => {
                for share in [0.5, 0.25, 0.75] {
                    let n = Vec2::from_angle(start + sweep * share);
                    let boxes = block(if n.y < 0.0 { Side::Below } else { Side::Above });
                    let step = (extent(&around_all(&boxes), n) + extent(&around_all(&boxes), -n) + self.field.gap) * per;
                    let near = radius + 20.0 * PER_POINT * per;
                    let past = beyond(center, n) + (margin + extent(&around_all(&boxes), -n)) * per;
                    for k in 0..levels {
                        for from in [near, past.max(near)] {
                            offer(center + n * (from + step * k as f64), &boxes, (from - near + step * k as f64) / per);
                        }
                    }
                }
            }
        }
        Some(ways)
    }

    /// The ways of a length `length` long along `dir` with its middle at `mid`: its line in levels beyond the
    /// part on either side, its value in the middle of the line, off the middle, or past an end.
    #[expect(clippy::too_many_arguments, reason = "the measures of one dimension's plane")]
    fn levels(
        &self,
        mid: Vec2,
        dir: Vec2,
        length: f64,
        per: f64,
        block: &dyn Fn(Side) -> Vec<Aabb2>,
        beyond: &dyn Fn(Vec2, Vec2) -> f64,
        extent: &dyn Fn(&Aabb2, Vec2) -> f64,
        levels: usize,
        offer: &mut dyn FnMut(Vec2, &[Aabb2], f64),
    ) {
        let gap = self.field.gap;
        for n in [dir.perp(), -dir.perp()] {
            // Under the value where its line runs level, else on the side away from the part: its line runs
            // up and down through the value.
            let side = if dir.x.abs() >= dir.y.abs() {
                Side::Below
            } else if n.x >= 0.0 {
                Side::Right
            } else {
                Side::Left
            };
            let boxes = block(side);
            let whole = around_all(&boxes);
            let thick = extent(&whole, n) + extent(&whole, -n) + gap;
            let first = beyond(mid, n) + (2.0 * gap + extent(&whole, -n)) * per;
            let past = length * 0.5 + (14.0 * PER_POINT + gap) * per;
            let along = [0.0, length * 0.25, -length * 0.25, past + extent(&whole, -dir) * per, -(past + extent(&whole, dir) * per)];
            for k in 0..levels {
                // Half a level more is offered too: a row of plain values is lower than one of stacks.
                for half in [0.0, 0.5] {
                    let across = (k as f64 + half) * thick * per;
                    for a in along {
                        offer(mid + n * (first + across) + dir * a, &boxes, (first + across + a.abs()) / per);
                    }
                }
            }
        }
    }
}

/// Where each item goes: as `eyes` (the first before the others) see them, those that `movable` lets move
/// apart from each other and from the rest. The place of one that stays is the one it has.
fn places(look: &Look, eyes: &[Eye], movable: &dyn Fn(usize) -> bool) -> Vec<Vec2> {
    let mut out: Vec<Vec2> = look.items.iter().map(|item| item.at).collect();
    let (Some(eye), Some(first)) = (eyes.first(), look.sheets.first()) else { return out };
    let within = matches!(eye, Eye::View(_)).then_some(Aabb2 { min: Vec2::ZERO, max: WINDOW });
    let outline = look.outline(eye, &first.world);
    let outline = if outline.is_empty() { Aabb2 { min: Vec2::ZERO, max: Vec2::ZERO } } else { outline };
    let groups = groups(look, movable);
    let sizes = |axis: fn(Vec2) -> f64| look.items.iter().map(move |item| axis(item.size));
    let column = sizes(|s| s.x).fold(0.0, f64::max).min(WINDOW.x / 3.0) + GAP;
    let row = sizes(|s| s.y).fold(0.0, f64::max).min(WINDOW.y / 5.0) + GAP;
    let rings = layout::rings_for(look.items.len(), &outline, column, row).min(24);
    let placing = Placing { look, eye, field: Field { outline, within, gap: GAP }, grid: Grid { column, row, rings } };
    // Every view's drawing of one annotation, each view's to the side of the last one's.
    let drawn = |item: &Item, at: Vec2| {
        let mut all = Placed::default();
        for (k, eye) in eyes.iter().enumerate() {
            let drawn = look.sheet(item).is_some_and(|sheet| eye.draws(&sheet.world));
            let Some(one) = look.figure(eye, item, at, true).filter(|_| drawn) else { continue };
            let by = Vec2::new(k as f64 * VIEW_SHIFT, 0.0);
            all.boxes.extend(one.boxes.iter().map(|b| Aabb2 { min: b.min + by, max: b.max + by }));
            all.lines.extend(one.lines.iter().map(|l| l.map(|p| p + by)));
            all.leaders.extend(one.leaders.iter().map(|l| l.map(|p| p + by)));
        }
        all
    };
    let stays = look.items.iter().enumerate().filter(|(i, _)| !movable(*i));
    let fixed: Vec<Placed> = stays.map(|(_, item)| drawn(item, item.at)).collect();
    // Each way of each group: where its members are on their plane, beside the label's spots.
    let mut offered: Vec<Vec<Vec<Vec2>>> = Vec::new();
    let mut labels = Vec::new();
    for group in &groups {
        let members: Vec<&Item> = group.members.iter().filter_map(|i| look.items.get(*i)).collect();
        let (mut label, mut ats) = (Label::default(), Vec::new());
        for way in placing.ways(group) {
            let on_plane = members.iter().zip(&way.boxes).map(|(item, own)| {
                let at = eye.on_plane(&look.sheet(item)?.world, own.min + item.foot)?;
                // A tenth of a micrometre is enough for a place, and gives a tidy file.
                Some(Vec2::new((at.x * 1e4).round() / 1e4, (at.y * 1e4).round() / 1e4))
            });
            let Some(on_plane) = on_plane.collect::<Option<Vec<Vec2>>>() else { continue };
            let (mut spot, mut leaders) = (Spot { reach: way.reach, ..Spot::default() }, Vec::new());
            for (item, at) in members.iter().zip(&on_plane) {
                let one = drawn(item, *at);
                let from = spot.boxes.len();
                leaders.extend(one.leaders.iter().enumerate().map(|(k, [_, to])| Leader { from: from + k, to: *to }));
                spot.boxes.extend(one.boxes);
                spot.lines.extend(one.lines);
            }
            label.leaders = leaders;
            label.spots.push(spot);
            ats.push(on_plane);
        }
        labels.push(label);
        offered.push(ats);
    }
    let chosen = layout::arrange(&labels, &fixed, &placing.field);
    for ((group, ats), spot) in groups.iter().zip(&offered).zip(chosen) {
        let Some(ats) = spot.and_then(|spot| ats.get(spot)) else { continue };
        for (index, at) in group.members.iter().zip(ats) {
            if let Some(slot) = out.get_mut(*index) {
                *slot = *at;
            }
        }
    }
    out
}

/// The saved views but `chosen` that show one of `sheets`, with their cameras.
fn other_views(s: &Session, chosen: Option<&str>, sheets: &[Sheet]) -> Vec<(String, Camera)> {
    let views = s.doc.named_views.iter().filter(|v| Some(v.name.as_str()) != chosen);
    let cameras = views.map(|v| (v.name.clone(), super::browser::camera_of(v).in_frame(s.doc.view_frame)));
    cameras.filter(|(_, camera)| sheets.iter().any(|sheet| Eye::View(camera).draws(&sheet.world))).collect()
}

/// What an arrangement gives: the annotations looked at, where each goes, what still covers what, and how
/// often that is so in each other saved view.
struct Arranged<'a> {
    look: Look<'a>,
    movable: Vec<bool>,
    places: Vec<Vec2>,
    overlaps: Vec<(usize, usize, Covered)>,
    others: Vec<(String, usize)>,
}

fn arranged<'a>(
    s: &Session,
    planes: &[&'a AnnotationPlane],
    view: Option<&str>,
    chosen: &dyn Fn(&Item, &AnnotationPlane) -> bool,
) -> Option<Arranged<'a>> {
    let camera = match view {
        Some(name) => Some(super::browser::camera_of(s.doc.named_views.iter().find(|v| v.name == name)?).in_frame(s.doc.view_frame)),
        None => None,
    };
    let sheets = planes.iter().filter_map(|plane| sheet(s, plane));
    let sheets: Vec<Sheet> = sheets.filter(|sheet| camera.as_ref().is_none_or(|c| Eye::View(c).draws(&sheet.world))).collect();
    let mut look = look(s, sheets);
    let own = match &camera {
        Some(camera) => Eye::View(camera),
        None => look.square()?,
    };
    look.unplaced(&own);
    let free = |item: &Item| item.found && !item.pinned;
    let movable: Vec<bool> = look.items.iter().map(|item| free(item) && look.sheet(item).is_some_and(|sheet| chosen(item, sheet.plane))).collect();
    let moves = |i: usize| movable.get(i).copied().unwrap_or_default();
    // A plane arranged for itself is seen square on, and says nothing of a view.
    let others = if view.is_some() { other_views(s, view, &look.sheets) } else { Vec::new() };
    let mut eyes = vec![own];
    let mut found = None;
    if !others.is_empty() && look.items.len() <= MAX_IN_OTHER_VIEWS {
        eyes.extend(others.iter().take(MAX_OTHER_VIEWS).map(|(_, camera)| Eye::View(camera)));
        let all = places(&look, &eyes, &moves);
        eyes.truncate(1);
        // The view asked for comes first: what overlaps in it for another's sake is placed for it alone.
        found = eyes.first().is_some_and(|own| look.overlaps(own, &all).is_empty()).then_some(all);
    }
    let places = found.unwrap_or_else(|| places(&look, &eyes, &moves));
    let overlaps = eyes.first().map(|own| look.overlaps(own, &places)).unwrap_or_default();
    let others = others.iter().map(|(name, camera)| (name.clone(), look.overlaps(&Eye::View(camera), &places).len()));
    let others: Vec<(String, usize)> = others.filter(|(_, count)| *count > 0).collect();
    Some(Arranged { look, movable, places, overlaps, others })
}

fn record(item: &Item) -> CheckedRecord {
    let kind = match item.kind {
        KindParam::Frame => "frame",
        KindParam::Datum => "datum",
        KindParam::Dimension => "dimension",
    };
    let id = item.dimension.as_ref().map_or_else(|| Value::from(item.id), |(id, _)| id.clone().into());
    CheckedRecord { kind: kind.into(), id }
}

fn overlap_result(look: &Look, (over, under, what): (usize, usize, Covered)) -> Option<OverlapResult> {
    let (a, b) = (look.items.get(over)?, look.items.get(under)?);
    let covers = match what {
        Covered::Box => CoversWord::Box,
        Covered::LeaderEnd => CoversWord::LeaderEnd,
        Covered::Line => CoversWord::DimensionLine,
    };
    Some(OverlapResult {
        object: record(a),
        text: a.text.clone(),
        plane: look.sheet(a)?.plane.id,
        covers,
        of: record(b),
        of_text: b.text.clone(),
        of_plane: look.sheet(b)?.plane.id,
    })
}

/// Writes `places` into `annotations` and says which moved.
fn write(annotations: &mut Annotations, arranged: &Arranged) -> (Vec<ArrangedResult>, usize) {
    let (mut out, mut changed) = (Vec::new(), 0);
    for ((item, to), moves) in arranged.look.items.iter().zip(&arranged.places).zip(&arranged.movable) {
        let Some(sheet) = arranged.look.sheet(item).filter(|_| *moves) else { continue };
        let Some(plane) = annotations.plane_mut(sheet.plane.id) else { continue };
        let CheckedRecord { kind, id } = record(item);
        out.push(ArrangedResult { kind, id, plane: plane.id, from: item.at.into(), to: (*to).into() });
        let place: [f64; 2] = (*to).into();
        changed += usize::from(match item.kind {
            KindParam::Frame => plane.frames.iter_mut().find(|f| f.id == item.id).is_some_and(|f| std::mem::replace(&mut f.at, place) != place),
            KindParam::Datum => plane.datums.iter_mut().find(|d| d.id == item.id).is_some_and(|d| std::mem::replace(&mut d.at, place) != place),
            KindParam::Dimension => {
                let text = arranged.look.constraint(item).and_then(|(sketch, c)| solidcraft_sketch::dim_frame(sketch, &c.kind));
                let text = text.map(|frame| solidcraft_sketch::encode_text(&frame, *to));
                let saved = plane.sketch.constraints.iter_mut().find(|c| item.dimension.as_ref().is_some_and(|(id, _)| c.id == *id));
                saved.is_some_and(|c| text.is_some() && std::mem::replace(&mut c.text, text) != text)
            }
        });
    }
    (out, changed)
}

/// A design, its model and what was asked of them.
type Asked = (Weak<Document>, Weak<ModelState>, Value);

/// The last arrangement: what a preview worked out on a copy of the design is what OK takes, without
/// working it out again.
static LAST: Mutex<Option<(Asked, Annotations, ArrangeResult)>> = Mutex::new(None);

/// The last arrangement, when it was asked of the same design in the same way.
fn kept((doc, state, asked): &Asked) -> Option<(Annotations, ArrangeResult)> {
    let last = LAST.lock().ok()?;
    let ((d, m, a), annotations, reply) = last.as_ref()?;
    (d.ptr_eq(doc) && m.ptr_eq(state) && a == asked).then(|| (annotations.clone(), reply.clone()))
}

/// The plane `item` is on.
fn plane_with<'a>(annotations: &'a Annotations, item: &ArrangeItem, cmd: &str) -> Result<&'a AnnotationPlane> {
    match item {
        ArrangeItem::Frame { frame } => {
            annotations.frame(*frame).map(|(plane, _)| plane).ok_or_else(|| bad(cmd, format!("no feature control frame {frame}")))
        }
        ArrangeItem::Datum { datum } => {
            annotations.datum(*datum).map(|(plane, _)| plane).ok_or_else(|| bad(cmd, format!("no datum feature {datum}")))
        }
        ArrangeItem::Dimension { plane, dimension } => {
            let on = annotations.plane(*plane).ok_or_else(|| bad(cmd, format!("no annotation plane {plane}")))?;
            let has = on.sketch.constraints.iter().any(|c| c.id == *dimension && c.kind.is_dimension());
            has.then_some(on).ok_or_else(|| bad(cmd, format!("no dimension `{dimension}` on annotation plane {plane}")))
        }
    }
}

fn pin(s: &mut Session, p: &Value) -> Result<Value> {
    let request: PinParams = crate::schema::read(PIN, p)?;
    let mut probe = s.doc.annotations.clone();
    let mut changed = 0;
    for item in &request.items {
        let id = plane_with(&probe, item, PIN)?.id;
        let Some(plane) = probe.plane_mut(id) else { continue };
        let pinned = &mut plane.sketch.pinned_places;
        changed += usize::from(match (item, request.pinned) {
            (ArrangeItem::Frame { frame: id } | ArrangeItem::Datum { datum: id }, true) => pinned.items.insert(*id),
            (ArrangeItem::Frame { frame: id } | ArrangeItem::Datum { datum: id }, false) => pinned.items.remove(id),
            (ArrangeItem::Dimension { dimension, .. }, true) => pinned.dimensions.insert(dimension.clone()),
            (ArrangeItem::Dimension { dimension, .. }, false) => pinned.dimensions.remove(dimension),
        });
    }
    if changed > 0 {
        s.doc_mut().annotations = probe;
    }
    json(PinResult { pinned: request.pinned, changed })
}

fn arrange(s: &mut Session, p: &Value) -> Result<Value> {
    let request: ArrangeParams = crate::schema::read(ARRANGE, p)?;
    let annotations = &s.doc.annotations;
    if let Some(name) = &request.view
        && !s.doc.named_views.iter().any(|v| v.name == *name)
    {
        return Err(bad(ARRANGE, format!("no saved view `{name}`")));
    }
    let plane_of = |id: u64| annotations.plane(id).ok_or_else(|| bad(ARRANGE, format!("no annotation plane {id}")));
    // What it is about, the planes that is on, and which of their annotations it lets move.
    let mut runs: Vec<Vec<&AnnotationPlane>> = Vec::new();
    let mut chosen: Vec<ArrangeItem> = Vec::new();
    match (&request.plane, &request.view, &request.items) {
        (Some(plane), None, None) => runs.push(vec![plane_of(*plane)?]),
        (None, Some(_), None) => runs.push(annotations.planes.iter().filter(|p| !p.hidden).collect()),
        (None, view, Some(items)) => {
            for item in items {
                let plane = plane_with(annotations, item, ARRANGE)?;
                if view.is_none() && !runs.iter().flatten().any(|p| p.id == plane.id) {
                    runs.push(vec![plane]);
                }
            }
            chosen.clone_from(items);
            if view.is_some() {
                runs.push(annotations.planes.iter().filter(|p| !p.hidden).collect());
            }
        }
        _ => return Err(bad(ARRANGE, "give `plane`, `view` or `items` (with or without a `view`)")),
    }
    let all = request.items.is_none();
    let key = {
        let mut asked = p.clone();
        if let Some(asked) = asked.as_object_mut() {
            asked.remove("dry_run");
        }
        (Arc::downgrade(&s.doc), Arc::downgrade(&s.model.state()), asked)
    };
    if let Some((annotations, mut reply)) = kept(&key) {
        if !request.dry_run && reply.changed > 0 {
            s.doc_mut().annotations = annotations;
        }
        reply.dry_run = request.dry_run;
        return json(reply);
    }
    let is_chosen = |item: &Item, plane: &AnnotationPlane| {
        all || chosen.iter().any(|c| match c {
            ArrangeItem::Frame { frame } => item.kind == KindParam::Frame && item.id == *frame,
            ArrangeItem::Datum { datum } => item.kind == KindParam::Datum && item.id == *datum,
            ArrangeItem::Dimension { plane: on, dimension } => plane.id == *on && item.dimension.as_ref().is_some_and(|(id, _)| id == dimension),
        })
    };
    let mut probe = annotations.clone();
    let mut reply = ArrangeResult { arranged: Vec::new(), changed: 0, overlaps: Vec::new(), other_views: Vec::new(), dry_run: request.dry_run };
    for planes in &runs {
        let Some(arranged) = arranged(s, planes, request.view.as_deref(), &is_chosen) else { continue };
        let (moved, changed) = write(&mut probe, &arranged);
        reply.arranged.extend(moved);
        reply.changed += changed;
        reply.overlaps.extend(arranged.overlaps.iter().filter_map(|o| overlap_result(&arranged.look, *o)));
        reply.other_views.extend(arranged.others.iter().map(|(view, overlaps)| ViewOverlaps { view: view.clone(), overlaps: *overlaps }));
    }
    probe.validate().map_err(|e| bad(ARRANGE, e.to_string()))?;
    if let Ok(mut last) = LAST.lock() {
        *last = Some((key, probe.clone(), reply.clone()));
    }
    if !request.dry_run && reply.changed > 0 {
        s.doc_mut().annotations = probe;
    }
    json(reply)
}

/// The place a new frame or datum feature on `controls` is offered on `plane`: free of what is there, beside
/// what is of the same feature when something is. Its layout is `size` big.
pub(super) fn free_place(s: &Session, plane: &AnnotationPlane, kind: KindParam, size: Vec2, controls: &ModelControls) -> Option<[f64; 2]> {
    let mut look = look(s, vec![sheet(s, plane)?]);
    let new = look.items.len();
    let item = boxed(s, look.sheets.first()?, kind, size, controls);
    look.items.push(item);
    let eye = look.square()?;
    look.unplaced(&eye);
    places(&look, &[eye], &|i| i == new).get(new).map(|at| (*at).into())
}

/// Where a new annotation goes: on a plane the design has, or on the one `annotation.plane.add` makes for a
/// component's standard view.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FreePlaceOn {
    Plane(u64),
    View { view: &'static str, component: u64 },
}

/// [`free_place`] for the window's tool: `controls` as `annotation.frame.add` takes it, `size` the box's
/// layout in millimetres of paper.
pub fn annotation_free_place(s: &Session, on: FreePlaceOn, datum: bool, size: Vec2, controls: &Value) -> Option<[f64; 2]> {
    let made;
    let plane = match on {
        FreePlaceOn::Plane(id) => s.doc.annotations.plane(id)?,
        FreePlaceOn::View { view, component } => {
            made = AnnotationPlane {
                id: 0,
                component,
                name: String::new(),
                on: PlaneSource::Plane { plane: PlaneRef::Custom { plane: super::annotation::view_plane(view)? } },
                sketch: Sketch::new(),
                frames: Vec::new(),
                datums: Vec::new(),
                hidden: false,
            };
            &made
        }
    };
    let controls = serde_json::from_value(controls.clone()).ok()?;
    let controls = super::annotation::read_controls(s, &s.doc, plane, &controls, ARRANGE).ok()?;
    free_place(s, plane, if datum { KindParam::Datum } else { KindParam::Frame }, size, &controls)
}

/// Each annotation of `plane` that covers another one or is covered by it with the plane seen square on, all
/// of them where they are now: listed once, at the later of the two.
pub(super) fn advisories(s: &Session, plane: &AnnotationPlane) -> Vec<AdvisoryResult> {
    if plane.frames.len() + plane.datums.len() + plane.sketch.constraints.len() < 2 {
        return Vec::new();
    }
    let Some(sheet) = sheet(s, plane) else { return Vec::new() };
    let mut look = look(s, vec![sheet]);
    let Some(eye) = look.square() else { return Vec::new() };
    look.unplaced(&eye);
    let places: Vec<Vec2> = look.items.iter().map(|item| item.at).collect();
    let mut told: BTreeMap<usize, Vec<String>> = BTreeMap::new();
    for (over, under, what) in look.overlaps(&eye, &places) {
        let (first, later) = (over.min(under), over.max(under));
        let Some(CheckedRecord { kind, id }) = look.items.get(first).map(record) else { continue };
        let other = format!("{kind} {}", id.as_str().map_or_else(|| id.to_string(), str::to_owned));
        let says = match (what, later == over) {
            (Covered::Box, _) => other,
            (Covered::LeaderEnd, true) => format!("the leader's end of {other}"),
            (Covered::Line, true) => format!("the dimension line of {other}"),
            (Covered::LeaderEnd, false) => format!("{other}, which covers its leader's end"),
            (Covered::Line, false) => format!("{other}, which covers its dimension line"),
        };
        told.entry(later).or_default().push(says);
    }
    let listed = told.into_iter().filter_map(|(index, others)| {
        let rest = others.len().saturating_sub(MAX_NAMED);
        let mut names = others.into_iter().take(MAX_NAMED).collect::<Vec<_>>().join(", ");
        if rest > 0 {
            names.push_str(&format!(" and {rest} more"));
        }
        Some(AdvisoryResult {
            kind: AdvisoryKind::Overlap,
            object: record(look.items.get(index)?),
            plane: plane.id,
            component: plane.component,
            why: format!("seen square to its plane it overlaps {names}"),
            fix: format!("annotation.arrange {{plane: {}}} gives the plane's annotations places apart from each other", plane.id),
        })
    });
    listed.collect()
}

/// How many pairs of leaders cross on `plane` seen square on.
#[cfg(test)]
pub(super) fn crossing_leaders(s: &Session, plane: u64) -> usize {
    let look = look(s, vec![sheet(s, s.doc.annotations.plane(plane).unwrap()).unwrap()]);
    let eye = look.square().unwrap();
    let figures: Vec<Placed> = look.items.iter().map(|item| look.figure(&eye, item, item.at, false).unwrap()).collect();
    let pairs = figures.iter().enumerate().flat_map(|(i, a)| figures.iter().skip(i + 1).map(move |b| (a, b)));
    pairs.filter(|(a, b)| layout::leaders_cross(a, b)).count()
}
