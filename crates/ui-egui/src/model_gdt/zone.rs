//! A placed frame's tolerance zone, only while its editor is open. The boundaries come from
//! annotation.zone. The display mesh only trims the two pictures to the face, including holes.

use std::sync::Arc;

use cad_geom::{point_layout, vec_geom::ray_point};
use cad_values::Vec3;
use solidcraft_engine::doc::{apply_point, drawing::dimension::faces_named};
use solidcraft_engine::geom::Aabb3;
use solidcraft_engine::schema::annotation_zone::{CylinderZone, PlaneZone, ZoneDescription, ZoneFreedom, ZoneParams};
use solidcraft_theme::Tokens;

use super::{Field, Proj, SolveApp, ToolBody};
use crate::gpu::GpuScene;

/// The most triangles of a face the zone is filled with. The highlight scene is built again when the
/// pointer lights something else and when the view zooms, so a larger face shows its outline only.
pub(super) const MAX_FILL: usize = 100_000;

#[derive(Clone, Debug)]
pub(super) struct Preview {
    shown: bool,
    pub(super) scale: usize,
    cache: Option<Arc<Cached>>,
}

impl Default for Preview {
    fn default() -> Self {
        Self { shown: false, scale: 2, cache: None }
    }
}

#[derive(Debug)]
struct Cached {
    frame: u64,
    revision: u64,
    picture: Result<Picture, String>,
}

#[derive(Debug)]
pub(super) enum Picture {
    Planes(Box<Planes>),
    Cylinder(Box<Cylinder>),
}

#[derive(Debug)]
pub(super) struct Cylinder {
    zone: CylinderZone,
    ends: [Vec3; 2],
    radial: Vec<Vec3>,
}

impl Cylinder {
    fn new(zone: CylinderZone) -> Option<Self> {
        let start = Vec3::from(zone.axis.start);
        let direction = Vec3::from(zone.axis.direction);
        let ends = [start, ray_point(start, direction, zone.axis.length_mm)];
        let radial = point_layout::circle(Vec3::ZERO, point_layout::axes(direction, None)?, 1.0, 64, 0.0)?;
        Some(Self { zone, ends, radial })
    }

    /// The two points at each angle, one on each end ring. Only the radius is exaggerated.
    pub(super) fn sides(&self, factor: u32) -> impl Iterator<Item = [Vec3; 2]> + '_ {
        let radius = self.zone.radius_mm * f64::from(factor);
        self.radial.iter().map(move |&out| self.ends.map(|at| ray_point(at, out, radius)))
    }

    fn light(&self, scene: &mut GpuScene, factor: u32) {
        let t = Tokens::get();
        let fill = scene.color(crate::viewport::c4(t.accent.gamma_multiply(0.13)));
        let line = scene.color(crate::viewport::c4(t.accent));
        let axis = scene.color(crate::viewport::c4(t.preview_cut));
        let [start, end] = self.ends;
        scene.line(start.to_f32(), end.to_f32(), axis, 1.6, true);
        let mut sides = self.sides(factor);
        let Some(first) = sides.next() else { return };
        let mut previous = first;
        for (i, next) in sides.chain([first]).enumerate() {
            let [a, b] = previous;
            let [c, d] = next;
            for corner in [a, c, d, a, d, b] {
                scene.xray_tri(corner.to_f32(), [0.0; 3], fill);
            }
            scene.line(a.to_f32(), c.to_f32(), line, 1.6, true);
            scene.line(b.to_f32(), d.to_f32(), line, 1.6, true);
            if i % 8 == 0 {
                scene.line(a.to_f32(), b.to_f32(), line, 1.0, true);
            }
            previous = next;
        }
    }
}

#[derive(Debug)]
pub(super) struct Planes {
    pub(super) zone: PlaneZone,
    datums: Vec<String>,
    fill: Vec<[Vec3; 3]>,
    pub(super) rims: Vec<Vec<Vec3>>,
    /// The corners of the box round `rims`: where the zone is on the screen, without going through them.
    corners: [Vec3; 8],
}

impl Picture {
    pub(super) fn read(app: &SolveApp, frame: u64) -> Result<Self, String> {
        let reply = app.session.annotation_zone(ZoneParams { frame, occurrence: None }).map_err(|e| e.to_string())?;
        let missing = || tr!(app, "ui.model_zone.missing").to_owned();
        let Some(zone) = reply.zone else {
            // Keep the command's detailed diagnostic for scripts. These are the actionable
            // reference failures for a saved position frame, in the user's language.
            if let Some((_, saved)) = app.session.doc.annotations.frame(frame)
                && saved.characteristic == super::rules::Characteristic::Position
                && matches!(saved.controls, super::ModelControls::Dimension { .. })
            {
                match reply.status.as_str() {
                    "lost" => return Err(tr!(app, "ui.model_zone.axis_lost").to_owned()),
                    "ambiguous" => return Err(tr!(app, "ui.model_zone.axis_ambiguous").to_owned()),
                    "unmeasurable" => return Err(tr!(app, "ui.model_zone.axis_unmeasurable").to_owned()),
                    "not_yet" => return Err(tr!(app, "ui.model_zone.axis_unsupported").to_owned()),
                    _ => {}
                }
            }
            return Err(reply.why.unwrap_or_else(missing));
        };
        let zone = match zone {
            ZoneDescription::Cylinder(zone) => {
                return Cylinder::new(zone).map(Box::new).map(Self::Cylinder).ok_or_else(|| tr!(app, "ui.model_zone.axis_missing").to_owned());
            }
            ZoneDescription::BetweenTwoPlanes(zone) => zone,
        };
        let doc = app.session.design_document();
        let state = app.session.model.state();
        let face = &zone.covers;
        let body = state.body(&face.body).ok_or_else(missing)?;
        let (indices, _) = faces_named(body, &face.face);
        let &[index] = indices.as_slice() else { return Err(missing()) };
        let transform = if face.path.is_empty() {
            doc.body_frame_at(body, &[]).map_err(|_| missing())?
        } else {
            // A flexible assembly can give this copy its own pose.
            let placement = doc.path_transform(doc.model_body_component(body), &face.path).ok_or_else(missing)?;
            doc.placed_body_frame(body, &placement)
        };
        let world = |p| apply_point(&transform, p);
        let mesh = body.mesh();
        let face_id = u32::try_from(index).map_err(|_| missing())?;
        let fill = mesh.face_facets(face_id, world).ok_or_else(missing)?;
        let mut rims: Vec<Vec<Vec3>> = Vec::new();
        for i in mesh.face_edges(face_id) {
            let edge = mesh.edges.get(i).ok_or_else(missing)?;
            if edge.len() >= 2 {
                rims.push(edge.iter().copied().map(world).collect());
            }
        }
        if fill.is_empty() || rims.is_empty() {
            return Err(missing());
        }
        let mut bounds = Aabb3::EMPTY;
        rims.iter().flatten().for_each(|p| bounds.add(*p));
        let Aabb3 { min, max } = bounds;
        let corners = std::array::from_fn(|i| {
            Vec3::new(if i & 1 == 0 { min.x } else { max.x }, if i & 2 == 0 { min.y } else { max.y }, if i & 4 == 0 { min.z } else { max.z })
        });
        Ok(Self::Planes(Box::new(Planes { zone, datums: reply.datums, fill: kept_fill(fill), rims, corners })))
    }

    // Display-only moves can change without invalidating the saved zone or its cache.
    pub(super) fn displaced(&self, app: &SolveApp) -> bool {
        let path = match self {
            Self::Planes(planes) => &planes.zone.covers.path,
            Self::Cylinder(cylinder) => &cylinder.zone.covers.path,
        };
        path.iter().any(|id| app.session.exploded.get(id).is_some_and(|placement| app.session.pending_moves.get(id) == Some(placement)))
    }

    fn legend(&self, app: &SolveApp, host: &mut impl ToolBody, factor: u32) {
        match self {
            Self::Planes(planes) => planes.legend(app, host, factor),
            Self::Cylinder(cylinder) => {
                let zone = &cylinder.zone;
                let size = tr!(
                    app,
                    "ui.model_zone.cylinder",
                    diameter = &zone.diameter_mm.to_string(),
                    radius = &zone.radius_mm.to_string(),
                    length = &zone.axis.length_mm.to_string()
                );
                host.show([Field::hint("model_zone_width", &size)]);
                if factor != 1 {
                    host.show([Field::hint("model_zone_factor", &enlarged(app, factor))]);
                }
            }
        }
    }

    fn light(&self, scene: &mut GpuScene, factor: u32) {
        match self {
            Self::Planes(planes) => planes.light(scene, factor),
            Self::Cylinder(cylinder) => cylinder.light(scene, factor),
        }
    }

    /// The label. The boundaries are in the highlight scene ([`Preview::light`]).
    fn paint(&self, app: &SolveApp, painter: &egui::Painter, proj: &Proj, factor: u32) {
        let t = Tokens::get();
        let mut bounds = egui::Rect::NOTHING;
        let mut include = |point| {
            if let Some(at) = proj.to_screen(point) {
                bounds.extend_with(at);
            }
        };
        match self {
            Self::Planes(planes) => {
                for offset in planes.offsets(f64::from(factor)) {
                    for corner in planes.corners {
                        include(corner + offset);
                    }
                }
            }
            Self::Cylinder(cylinder) => cylinder.sides(factor).flatten().for_each(include),
        }
        if !bounds.intersects(painter.clip_rect()) {
            return;
        }
        crate::scenario::publish_rect("viewport:model_zone", bounds);
        if factor != 1 {
            let text = painter.layout_no_wrap(enlarged(app, factor), egui::FontId::proportional(t.font_body), t.text);
            let clip = painter.clip_rect().shrink(6.0);
            let at = bounds.center_top() - egui::vec2(0.0, text.size().y * 0.5 + 9.0);
            let rect = egui::Rect::from_center_size(at, text.size());
            let pos = rect.min.min(clip.max - rect.size()).max(clip.min);
            painter.rect_filled(egui::Rect::from_min_size(pos, rect.size()).expand(4.0), 3.0, t.panel);
            painter.galley(pos, text, t.text);
        }
    }
}

impl Planes {
    pub(super) fn offsets(&self, factor: f64) -> [Vec3; 2] {
        let half = Vec3::from(self.zone.middle.normal) * (self.zone.width_mm * 0.5 * factor);
        [-half, half]
    }

    fn legend(&self, app: &SolveApp, host: &mut impl ToolBody, factor: u32) {
        let width = self.zone.width_mm;
        let total = tr!(app, "ui.model_zone.width", width = &width.to_string(), half = &(width * 0.5).to_string());
        host.show([Field::hint("model_zone_width", &total)]);
        if factor != 1 {
            host.show([Field::hint("model_zone_factor", &enlarged(app, factor))]);
        }
        let list = |items: &[ZoneFreedom]| {
            items
                .iter()
                .map(|item| match item {
                    ZoneFreedom::Angle => tr!(app, "ui.model_zone.angle"),
                    ZoneFreedom::Direction => tr!(app, "ui.model_zone.direction"),
                    ZoneFreedom::Turn => tr!(app, "ui.model_zone.turn"),
                    ZoneFreedom::Position => tr!(app, "ui.model_zone.position"),
                })
                .collect::<Vec<_>>()
                .join(", ")
        };
        if !self.zone.held.is_empty() {
            let held = tr!(app, "ui.model_zone.held", datums = &self.datums.join(", "));
            host.show([Field::value("model_zone_held", &held, &list(&self.zone.held))]);
        }
        host.show([Field::value("model_zone_free", tr!(app, "ui.model_zone.free"), &list(&self.zone.free))]);
    }

    /// Both boundaries, drawn over the model.
    fn light(&self, scene: &mut GpuScene, factor: u32) {
        let t = Tokens::get();
        for (offset, ink) in self.offsets(f64::from(factor)).into_iter().zip([t.preview_cut, t.accent]) {
            let fill = scene.color(crate::viewport::c4(ink.gamma_multiply(0.13)));
            for corner in self.fill.iter().flatten() {
                scene.xray_tri((*corner + offset).to_f32(), [0.0; 3], fill);
            }
            let line = scene.color(crate::viewport::c4(ink));
            for pair in self.rims.iter().flat_map(|rim| rim.windows(2)) {
                if let &[a, b] = pair {
                    scene.line((a + offset).to_f32(), (b + offset).to_f32(), line, 1.6, true);
                }
            }
        }
    }
}

pub(super) fn kept_fill(fill: Vec<[Vec3; 3]>) -> Vec<[Vec3; 3]> {
    if fill.len() > MAX_FILL { Vec::new() } else { fill }
}

fn enlarged(app: &SolveApp, factor: u32) -> String {
    tr!(app, "ui.model_zone.enlarged", factor = &factor.to_string())
}

impl Preview {
    fn factor(&self) -> u32 {
        [1, 10, 50, 100].get(self.scale).copied().unwrap_or(1)
    }

    pub(super) fn rows(&mut self, app: &SolveApp, host: &mut impl ToolBody, frame: u64) {
        host.show([Field::toggle("model_zone_show", tr!(app, "ui.model_zone.show"), &mut self.shown)]);
        if !self.shown {
            self.cache = None;
            return;
        }
        // Unlike a command, a repaint does not bring an unevaluated model up to date.
        if app.session.model.is_stale() {
            self.cache = None;
            host.show([Field::hint("model_zone_reason", tr!(app, "ui.model_zone.missing"))]);
            return;
        }
        let revision = app.session.revision;
        if self.cache.as_ref().is_none_or(|c| (c.frame, c.revision) != (frame, revision)) {
            self.cache = Some(Arc::new(Cached { frame, revision, picture: Picture::read(app, frame) }));
        }
        let Some(c) = &self.cache else { return };
        match &c.picture {
            Ok(picture) if picture.displaced(app) => {
                host.show([Field::hint("model_zone_reason", tr!(app, "ui.model_zone.exploded"))]);
            }
            Ok(picture) => {
                host.show([Field::choice("model_zone_scale", tr!(app, "ui.model_zone.scale"), &mut self.scale, &["1×", "10×", "50×", "100×"])]);
                picture.legend(app, host, self.factor());
            }
            Err(why) => {
                host.show([Field::hint("model_zone_reason", why)]);
            }
        }
    }

    /// The picture to draw for the frame being edited, when it is that frame's and up to date.
    fn picture(&self, app: &SolveApp, frame: Option<u64>) -> Option<(&Cached, &Picture)> {
        let cache = self.cache.as_ref().filter(|c| self.shown && frame == Some(c.frame) && c.revision == app.session.revision)?;
        let picture = cache.picture.as_ref().ok()?;
        (!app.session.model.is_stale() && !picture.displaced(app)).then_some((cache, picture))
    }

    /// What [`Preview::light`] draws, for the highlight scene's key: the scene is built again when
    /// this changes, not when the view turns.
    pub(super) fn key(&self, app: &SolveApp, frame: Option<u64>) -> Option<(u64, u64, u32)> {
        self.picture(app, frame).map(|(c, _)| (c.frame, c.revision, self.factor()))
    }

    pub(super) fn light(&self, app: &SolveApp, scene: &mut GpuScene, frame: Option<u64>) {
        if let Some((_, picture)) = self.picture(app, frame) {
            picture.light(scene, self.factor());
        }
    }

    pub(super) fn paint(&self, app: &SolveApp, painter: &egui::Painter, proj: &Proj, frame: Option<u64>) {
        if let Some((_, picture)) = self.picture(app, frame) {
            picture.paint(app, painter, proj, self.factor());
        }
    }
}
