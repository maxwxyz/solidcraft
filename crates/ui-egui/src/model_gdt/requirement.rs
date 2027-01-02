//! Follow a placed requirement without leaving its existing editor. The saved row, a
//! prospective replacement pick and a STEP run on the committed model are distinct.
use super::*;
use crate::toolbar::StepOptions;
use solidcraft_engine::doc::annotations::AnnotationId;
use solidcraft_engine::schema::annotation_query::{RequirementResult, StatusWord};
use std::sync::Arc;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Page {
    #[default]
    Edit,
    Attachment,
    Step,
}

#[derive(Debug)]
struct Saved {
    session: u64,
    revision: u64,
    document: u64,
    id: AnnotationId,
    row: Result<Option<RequirementResult>, String>,
    diameter_mm: Option<f64>,
}

#[derive(Clone, Debug, Default)]
pub(super) struct Review {
    page: Page,
    edition: usize,
    saved: Option<Arc<Saved>>,
    // Compare the fields the editor opened with, not the rounded text with the stored number.
    opened: Option<(Option<Value>, [f64; 2])>,
}

pub(super) fn values(k: &Tool, standard: Standard) -> Result<Value, String> {
    Ok(match k.fields.kind {
        Kind::Frame => gdt::frame_values(&k.fields.frame(standard)?),
        Kind::Datum => json!({"letters": k.fields.letters}),
    })
}

impl Review {
    pub(super) fn opened(k: &Tool, standard: Standard) -> Self {
        Self { opened: k.at.map(|at| (values(k, standard).ok(), at)), edition: 1, ..Self::default() }
    }

    /// Keep a move a single, reversible placement change, even for an imported frame with
    /// details the editor cannot express. A new pick alone only replaces the attachment.
    pub(super) fn changes(&self, app: &SolveApp, mut fields: Value, at: [f64; 2], controls: Option<Value>) -> Result<Value, String> {
        if self.page != Page::Edit {
            return Err(tr!(app, "ui.requirement.return_first").into());
        }
        if let Some((before, start)) = &self.opened {
            if *start != at {
                if controls.is_some() || before.as_ref() != Some(&fields) {
                    return Err(tr!(app, "ui.requirement.separate").into());
                }
                return Ok(json!({"at": at}));
            }
            if let (Some(original), Some(changed)) = (before.as_ref(), fields.as_object_mut()) {
                changed.retain(|key, value| original.get(key.as_str()) != Some(&*value));
            }
        }
        if let Some(controls) = controls {
            fields["controls"] = controls;
        }
        Ok(fields)
    }

    fn read(&mut self, app: &SolveApp, id: AnnotationId) -> Option<&Saved> {
        let s = &app.session;
        if s.provisional || s.model.is_stale() {
            self.saved = None;
            return None;
        }
        if self.saved.as_ref().is_none_or(|c| c.session != s.uid || c.revision != s.revision || c.document != s.doc_revision() || c.id != id) {
            let row = s.annotation_requirement(&id).map_err(|why| why.to_string());
            let diameter_mm = match &row {
                Ok(Some(item)) if item.status == StatusWord::Ok => wall_diameter(app, &id),
                _ => None,
            };
            self.saved = Some(Arc::new(Saved { session: s.uid, revision: s.revision, document: s.doc_revision(), id, row, diameter_mm }));
        }
        self.saved.as_deref()
    }
}

/// Only the resolved wall, never a similarly sized face or the step's nominal input.
fn wall_diameter(app: &SolveApp, id: &AnnotationId) -> Option<f64> {
    let s = &app.session;
    let controls = match id {
        AnnotationId::Frame(id) => &s.doc.annotations.frame(*id)?.1.controls,
        AnnotationId::Datum(id) => &s.doc.annotations.datum(*id)?.1.controls,
        AnnotationId::Dimension { .. } => return None,
    };
    let ModelControls::Face { face, .. } = controls else { return None };
    if !s.doc.finds_one(&s.model, Reference::Face(face)) {
        return None;
    }
    s.doc.face_cylinder(&s.model, face).ok().map(|wall| 2.0 * wall.radius)
}

impl Tool {
    pub(crate) fn review_step_options(&self, app: &SolveApp) -> Option<StepOptions> {
        // Indices 2 and 3 of STEP_EDITIONS. Use the exporter's visible-body preference.
        (self.review.page == Page::Step && self.editing.is_some()).then(|| StepOptions::of(app, false, true, 2 + self.review.edition, 0, false))
    }
}

fn context(app: &SolveApp, host: &mut impl ToolBody, k: &Tool, inputs: &[SelInput]) {
    let profile = match standard(app, k.component) {
        Standard::AsmeY14_5_2018 => tr!(app, "ui.drawing_gdt.standard_asme"),
        Standard::Iso1101_2017Iso5459_2024 => tr!(app, "ui.drawing_gdt.standard_iso"),
    };
    let source = if app.session.doc.annotations.standards.contains_key(&k.component) {
        tr!(app, "ui.requirement.chosen")
    } else {
        tr!(app, "ui.requirement.units")
    };
    host.show([Field::value("requirement_component", tr!(app, "ui.requirement.component"), &format!("#{} · {profile} · {source}", k.component))]);
    if let Some((_, plane)) = on(app, k, inputs) {
        let x = plane.x;
        host.show([Field::value("requirement_direction", tr!(app, "ui.requirement.direction"), &format!("({:.3}, {:.3}, {:.3})", x.x, x.y, x.z))]);
    } else {
        host.show([Field::hint("requirement_direction_missing", tr!(app, "ui.requirement.no_plane"))]);
    }
    if let Some(sel) = selection::items(inputs, 0).first() {
        let target = match sel {
            Sel::Face { body, index, .. } => format!("{} · {body} [{index}]", tr!(app, "ui.requirement.surface")),
            Sel::Edge { body, index, .. } => format!("{} · {body} [{index}]", tr!(app, "ui.requirement.edge")),
            _ => {
                let Some((plane, key)) = plane_dimension(sel) else { return };
                format!("{} · dimension/{plane}/{key}", tr!(app, "ui.requirement.size"))
            }
        };
        let label = if k.editing.is_some() { tr!(app, "ui.requirement.replacement") } else { tr!(app, "ui.requirement.pick") };
        host.show([Field::value("requirement_pick", label, &target)]);
    }
}

fn status(app: &SolveApp, state: StatusWord) -> &'static str {
    match state {
        StatusWord::Ok => tr!(app, "ui.requirement.found"),
        StatusWord::Lost => tr!(app, "ui.requirement.lost"),
        StatusWord::Ambiguous => tr!(app, "ui.requirement.ambiguous"),
        StatusWord::Suppressed => tr!(app, "ui.requirement.suppressed"),
        StatusWord::Failed => tr!(app, "ui.requirement.failed"),
        StatusWord::Unmeasurable => tr!(app, "ui.requirement.unmeasurable"),
    }
}

fn attachment(app: &SolveApp, host: &mut impl ToolBody, row: &RequirementResult, details: bool) {
    let state = status(app, row.status);
    host.show([Field::value("requirement_id", tr!(app, "ui.requirement.saved"), &format!("{} · {state}", row.id))]);
    if let Some(size) = &row.of {
        host.show([Field::value("requirement_size", tr!(app, "ui.requirement.size"), size)]);
    }
    for (i, target) in row.targets.iter().enumerate() {
        let r = &target.reference;
        let label = match r.kind.as_str() {
            "face" => tr!(app, "ui.requirement.surface"),
            "edge" => tr!(app, "ui.requirement.edge"),
            _ => tr!(app, "ui.requirement.vertex"),
        };
        let path = r.path.iter().map(|n| format!("/{n}")).collect::<String>();
        host.show([Field::value(&format!("requirement_member_{i}"), label, &format!("{}{path} · {}", r.body, r.name))]);
        if let Some(step) = target.made_by {
            host.show([Field::value(&format!("requirement_maker_{i}"), tr!(app, "ui.requirement.maker"), &format!("#{step}"))]);
        }
        if details {
            if let Some(why) = &target.why {
                host.show([Field::hint(&format!("requirement_reason_{i}"), &crate::i18n::tr_diagnostic(why))]);
            }
        } else {
            break;
        }
    }
    if !details {
        return;
    }
    if let Some(text) = &row.text {
        host.show([Field::value("requirement_text", tr!(app, "ui.requirement.value"), text)]);
    }
    if let Some(frame) = &row.tolerance {
        for (i, datum) in frame.datums.iter().enumerate() {
            let link = datum.id.as_deref().unwrap_or_else(|| tr!(app, "ui.requirement.missing"));
            host.show([Field::value(&format!("requirement_datum_{i}"), tr!(app, "ui.requirement.datum"), &format!("{} · {link}", datum.letters))]);
        }
    }
    let display = if row.hidden { tr!(app, "ui.requirement.hidden") } else { tr!(app, "ui.requirement.placed") };
    host.show([Field::value("requirement_layout", tr!(app, "ui.requirement.layout"), &format!("{display} · #{}", row.plane))]);
    // A plane named "STEP PMI" is no proof of where the box came from.
    host.show([Field::hint("requirement_origin", tr!(app, "ui.requirement.origin"))]);
    for (i, issue) in row.findings.iter().enumerate() {
        let why = crate::i18n::tr_diagnostic(&issue.why);
        let fix = crate::i18n::tr_diagnostic(&issue.fix);
        host.show([Field::hint(&format!("requirement_issue_{i}"), &format!("{why} {fix}"))]);
    }
    host.show([Field::hint("requirement_repair", tr!(app, "ui.requirement.repair"))]);
}

fn step(app: &SolveApp, host: &mut impl ToolBody, k: &mut Tool) {
    host.show([Field::choice("requirement_edition", tr!(app, "ui.requirement.edition"), &mut k.review.edition, &["3", "4"])]);
    let scope = if app.preferences.export_visible_only { tr!(app, "ui.requirement.visible") } else { tr!(app, "ui.requirement.all") };
    host.show([Field::value("requirement_scope", tr!(app, "ui.requirement.scope"), scope)]);
    host.show([Field::hint("requirement_limit", tr!(app, "ui.requirement.limit"))]);
    if let Some(options) = k.review_step_options(app) {
        crate::step_pmi_preview::review_rows(app, host, options);
    }
}

/// Return true while reviewing. The same Tool keeps its unsaved fields, pick and placement.
pub(super) fn rows(app: &SolveApp, host: &mut impl ToolBody, k: &mut Tool, inputs: &[SelInput]) -> bool {
    context(app, host, k, inputs);
    let Some(id) = k.editing else {
        if app.session.doc.features.iter().any(|f| matches!(&f.kind, solidcraft_engine::doc::FeatureKind::Import { step, .. } if !step.is_empty())) {
            host.show([Field::hint("requirement_graphics", tr!(app, "ui.requirement.graphics"))]);
        }
        return false;
    };
    let item = match k.fields.kind {
        Kind::Frame => AnnotationId::Frame(id),
        Kind::Datum => AnnotationId::Datum(id),
    };
    let page = k.review.page;
    if page != Page::Edit {
        let mut back = false;
        let label = if page == Page::Step { tr!(app, "ui.requirement.back") } else { tr!(app, "ui.requirement.edit") };
        host.show([Field::action("requirement_back", label, true, &mut back)]);
        if back {
            k.review.page = Page::Edit;
            host.request_repaint();
            return true;
        }
        if page == Page::Attachment {
            let mut preview = false;
            host.show([Field::action("requirement_step", tr!(app, "ui.requirement.step"), true, &mut preview)]);
            if preview {
                k.review.page = Page::Step;
                host.request_repaint();
                return true;
            }
        }
    }
    let saved = k.review.read(app, item);
    match saved.map(|c| &c.row) {
        Some(Ok(Some(row))) => {
            if page == Page::Attachment {
                let state = k.fields.problem(standard(app, k.component)).unwrap_or_else(|| tr!(app, "ui.requirement.editable").into());
                host.show([Field::value("requirement_editable", tr!(app, "ui.requirement.edit"), &state)]);
            }
            attachment(app, host, row, page == Page::Attachment);
            if let Some(mm) = saved.and_then(|c| c.diameter_mm) {
                host.show([Field::value("requirement_wall", tr!(app, "ui.requirement.wall"), &format!("⌀{mm:.3} mm"))]);
            }
        }
        Some(Err(why)) => {
            host.show([Field::hint("requirement_error", why)]);
        }
        _ => {
            host.show([Field::hint("requirement_unavailable", tr!(app, "ui.requirement.unavailable"))]);
        }
    }
    if page == Page::Attachment
        && let Some([x, y]) = k.at
    {
        host.show([Field::value("requirement_position", tr!(app, "ui.requirement.position"), &format!("({x:.3}, {y:.3}) mm"))]);
    }
    if page == Page::Edit {
        if let Some((_, at)) = &k.review.opened
            && k.at != Some(*at)
        {
            let mut reset = false;
            host.show([Field::action("requirement_reset", tr!(app, "ui.requirement.reset"), true, &mut reset)]);
            if reset {
                k.at = Some(*at);
                k.moving = false;
            }
        }
        if let Some((before, at)) = &k.review.opened
            && k.at != Some(*at)
            && (!selection::items(inputs, 0).is_empty() || values(k, standard(app, k.component)).ok() != *before)
        {
            host.show([Field::hint("requirement_separate", tr!(app, "ui.requirement.separate"))]);
        }
        let mut review = false;
        host.show([Field::action("requirement_review", tr!(app, "ui.requirement.review"), !k.moving, &mut review)]);
        if review {
            k.review.page = Page::Attachment;
            host.request_repaint();
        }
        return false;
    }
    if page == Page::Step {
        step(app, host, k);
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scenario::Harness;

    fn plate() -> (Harness, u64, u64) {
        let mut h = Harness::new();
        h.app.home.open = false;
        h.app.run("solid.box", json!({"length":60,"width":30,"height":8,"body_name":"Plate"})).unwrap();
        for (x, name) in [(15, "Left"), (45, "Right")] {
            h.app.run("solid.hole", json!({"position":[x,15,8],"diameter":8,"name":name})).unwrap();
        }
        let plane = h.app.run("annotation.plane.add", json!({"on":{"view":"top"}})).unwrap()["plane"].as_u64().unwrap();
        let id = h
            .app
            .run(
                FRAME,
                json!({"plane":plane,"controls":{"face":[49,15,4]},"at":[56,35],
                    "characteristic":"cylindricity","tolerance_mm":0.05}),
            )
            .unwrap()["id"]
            .as_u64()
            .unwrap();
        h.frames(2);
        (h, plane, id)
    }

    fn opened(h: &mut Harness, id: u64) -> (Tool, Vec<SelInput>) {
        edit(&mut h.app, id);
        let d = h.app.dialog.take().unwrap();
        let DialogKind::ModelGdt(tool) = d.kind else { panic!("expected the annotation editor") };
        assert_eq!(tool.editing, Some(id));
        (*tool, d.inputs)
    }

    #[test]
    fn only_the_right_wall_keeps_the_requirement_after_resize_suppression_and_undo() {
        let (mut h, _, id) = plate();
        let mut review = Review::default();
        let mut check = |h: &mut Harness, expected, diameter| {
            let item = AnnotationId::Frame(id);
            let saved = review.read(&h.app, item.clone()).unwrap();
            let row = saved.row.as_ref().unwrap().as_ref().unwrap();
            assert_eq!(row.id, item.to_string());
            assert_eq!(row.status, expected);
            assert_eq!(row.tolerance.as_ref().unwrap().tolerance_mm, 0.05);
            assert_eq!(row.targets.len(), 1);
            assert_eq!(row.targets[0].made_by, Some(3));
            assert_eq!(row.targets[0].status, expected);
            assert_eq!(saved.diameter_mm, diameter);
            let right = h.app.run("annotation.query", json!({"feature":3,"members":true})).unwrap();
            assert_eq!(right["items"], json!([row]));
            let left = h.app.run("annotation.query", json!({"feature":2,"members":true})).unwrap();
            assert_eq!(left["total"], 0);
        };
        check(&mut h, StatusWord::Ok, Some(8.0));
        h.app.run("timeline.edit", json!({"feature":3,"set":{"diameter":10}})).unwrap();
        check(&mut h, StatusWord::Ok, Some(10.0));
        h.app.run("timeline.suppress", json!({"feature":3,"suppressed":true})).unwrap();
        check(&mut h, StatusWord::Suppressed, None);
        h.app.run("edit.undo", json!({})).unwrap();
        check(&mut h, StatusWord::Ok, Some(10.0));
        h.app.run("annotation.frame.delete", json!({"frame":id})).unwrap();
        assert!(review.read(&h.app, AnnotationId::Frame(id)).unwrap().row.as_ref().unwrap().is_none());
    }

    #[test]
    fn moving_only_a_keeps_the_face_and_has_its_own_undo_until_finish() {
        for finish in [false, true] {
            let (mut h, plane, id) = plate();
            let datum =
                h.app.run(DATUM, json!({"plane":plane,"controls":{"face":[30,15,0]},"at":[10,-8],"letters":"A"})).unwrap()["id"].as_u64().unwrap();
            let face = h.app.session.doc.annotations.datum(datum).unwrap().1.controls.clone();
            h.app.run("annotation.begin", json!({"plane":plane})).unwrap();
            let (mut frame, inputs) = opened(&mut h, id);
            let mut zone = h.app.session.doc.annotations.frame(id).unwrap().1.zone.clone();
            zone.value_mm = 0.08;
            frame.fields.set_frame(rules::Characteristic::Cylindricity, &zone, &[]);
            let edit = commands(&h.app, &frame, &inputs).unwrap();
            assert_eq!(edit[0].1["set"], json!({"tolerance_mm":0.08}));
            run(&mut h.app, &frame, &inputs).unwrap();
            let (mut a, inputs) = opened(&mut h, datum);
            a.at = Some([22., 44.]);
            assert_eq!(commands(&h.app, &a, &inputs).unwrap()[0].1["set"], json!({"at":[22.0,44.0]}));
            run(&mut h.app, &a, &inputs).unwrap();
            let check = |h: &Harness, at, value| {
                let saved = &h.app.session.doc.annotations;
                let a = saved.datum(datum).unwrap().1;
                assert_eq!(a.controls, face);
                assert_eq!(a.at, at);
                assert_eq!(saved.frame(id).unwrap().1.zone.value_mm, value);
            };
            check(&h, [22., 44.], 0.08);
            if finish {
                assert_eq!(h.app.run("annotation.finish", json!({})).unwrap()["steps"], 2);
            } else {
                h.app.run("edit.undo", json!({})).unwrap();
                check(&h, [10., -8.], 0.08);
            }
            h.app.run("edit.undo", json!({})).unwrap();
            check(&h, [10., -8.], 0.05);
        }
    }

    #[test]
    fn a_replacement_does_not_travel_with_a_move() {
        let (mut h, _, id) = plate();
        let (mut k, mut inputs) = opened(&mut h, id);
        k.at = Some([22., 44.]);
        assert_eq!(commands(&h.app, &k, &inputs).unwrap()[0].1["set"], json!({"at":[22.0,44.0]}));
        let mut mixed = k.clone();
        let mut zone = h.app.session.doc.annotations.frame(id).unwrap().1.zone.clone();
        zone.value_mm = 0.08;
        mixed.fields.set_frame(rules::Characteristic::Cylindricity, &zone, &[]);
        assert!(commands(&h.app, &mixed, &inputs).is_err());
        inputs[0].items = vec![Sel::Face { body: "Plate".into(), index: 0, point: Vec3::new(19., 15., 4.) }];
        assert!(commands(&h.app, &k, &inputs).is_err());
        k.at = Some([56., 35.]);
        assert_eq!(commands(&h.app, &k, &inputs).unwrap()[0].1["set"], json!({"controls":{"face":[19.0,15.0,4.0]}}));
        run(&mut h.app, &k, &inputs).unwrap();
        let row = h.app.session.annotation_requirement(&AnnotationId::Frame(id)).unwrap().unwrap();
        assert_eq!(row.id, AnnotationId::Frame(id).to_string());
        assert_eq!(row.targets[0].made_by, Some(2));
        assert_eq!(row.tolerance.unwrap().tolerance_mm, 0.05);
        h.app.run("edit.undo", json!({})).unwrap();
        let row = h.app.session.annotation_requirement(&AnnotationId::Frame(id)).unwrap().unwrap();
        assert_eq!(row.targets[0].made_by, Some(3));
    }

    #[test]
    fn the_saved_perpendicularity_and_its_datum_are_distinct_from_a_new_pick() {
        use crate::dialogs::tool_body::Picks;
        use solidcraft_ui_intent::form::{Element, validate};

        #[derive(Default)]
        struct Panel(std::collections::BTreeMap<String, String>);
        impl ToolBody for Panel {
            fn picks(&mut self, _: Picks<'_>) {}
            fn fields(&mut self, fields: Vec<Field<'_>>) {
                validate(&fields).unwrap();
                for field in fields {
                    if let Element::Value(_, text) | Element::Hint(text) = field.element {
                        assert!(self.0.insert(field.id.into(), text.into()).is_none());
                    }
                }
            }
        }
        let (mut h, plane, _) = plate();
        let a = h.app.run(DATUM, json!({"plane":plane,"controls":{"face":[30,15,0]},"at":[0,-10]})).unwrap()["id"].as_u64().unwrap();
        let id = h
            .app
            .run(
                FRAME,
                json!({"plane":plane,"controls":{"face":[60,15,4]},"at":[65,15],
                    "characteristic":"perpendicularity","tolerance_mm":0.05,"datums":[{"letters":"A"}]}),
            )
            .unwrap()["id"]
            .as_u64()
            .unwrap();
        let (mut k, mut inputs) = opened(&mut h, id);
        k.review.page = Page::Attachment;
        inputs[0].items = vec![Sel::Face { body: "Plate".into(), index: 0, point: Vec3::new(0., 15., 4.) }];
        let mut panel = Panel::default();
        assert!(rows(&h.app, &mut panel, &mut k, &inputs));
        assert!(panel.0["requirement_id"].contains(&format!("frame/{id}")));
        assert!(panel.0["requirement_datum_0"].contains(&format!("datum/{a}")));
        assert!(panel.0["requirement_pick"].contains("Plate"));
        assert_ne!(panel.0["requirement_member_0"], panel.0["requirement_pick"]);
        let app = &h.app;
        assert_eq!(panel.0["requirement_origin"], tr!(app, "ui.requirement.origin"));
        assert_eq!(panel.0["requirement_editable"], tr!(app, "ui.requirement.editable"));
        assert!(commands(&h.app, &k, &inputs).is_err());
    }

    #[test]
    fn step_preview_returns_to_the_same_uncommitted_frame() {
        let (mut h, _, id) = plate();
        h.call("ui.resize", json!({"width":1600,"height":1200}));
        h.app.fit_view();
        h.frames(3);
        edit(&mut h.app, id);
        let mut zone = h.app.session.doc.annotations.frame(id).unwrap().1.zone.clone();
        zone.value_mm = 0.08;
        let DialogKind::ModelGdt(k) = &mut h.app.dialog.as_mut().unwrap().kind else { panic!() };
        k.fields.set_frame(rules::Characteristic::Cylindricity, &zone, &[]);
        let before = h.app.session.undo.len();
        let click = |h: &mut Harness, name: &str| {
            h.frames(3);
            h.step(&json!({"click":{"handle":format!("dialog:action:requirement_{name}")}})).unwrap();
            h.frames(3);
            h.settle();
            assert_eq!(editing(&h.app), Some(id));
        };
        click(&mut h, "review");
        click(&mut h, "step");
        assert!(crate::scenario::rect_of("dialog:note:step_pmi_holds").is_some());
        let d = h.app.dialog.as_ref().unwrap();
        let DialogKind::ModelGdt(k) = &d.kind else { panic!() };
        assert_eq!(k.review_step_options(&h.app).unwrap().params(&h.app.session)["ap242_edition"], 4);
        assert!(commands(&h.app, k, &d.inputs).is_err());
        let DialogKind::ModelGdt(k) = &mut h.app.dialog.as_mut().unwrap().kind else { panic!() };
        k.review.edition = 0;
        h.app.preferences.export_visible_only = true;
        h.frames(3);
        h.settle();
        let DialogKind::ModelGdt(k) = &h.app.dialog.as_ref().unwrap().kind else { panic!() };
        assert_eq!(k.review_step_options(&h.app), Some(StepOptions::of(&h.app, false, true, 2, 0, false)));
        assert!(crate::scenario::rect_of("dialog:note:step_pmi_holds").is_some());
        click(&mut h, "back");
        let d = h.app.dialog.as_ref().unwrap();
        let DialogKind::ModelGdt(k) = &d.kind else { panic!() };
        assert!(k.review_step_options(&h.app).is_none());
        assert_eq!(commands(&h.app, k, &d.inputs).unwrap()[0].1["set"]["tolerance_mm"], 0.08);
        assert_eq!(h.app.session.doc.annotations.frame(id).unwrap().1.zone.value_mm, 0.05);
        assert_eq!(h.app.session.undo.len(), before);
    }
}
