//! Compare Bodies (`inspect.compare`) in the window: two bodies and a tolerance, Compute, and the
//! places where only one of them has material. OK colours the faces there when asked to, else it
//! only closes.

use super::Asm;
use crate::SolveApp;
use crate::dialogs::tool_body::ToolBody;
use crate::selection::{BODIES, SelInput, SelectionExt as _};
use crate::tool_form::{Control, Field};
use serde_json::{Value, json};
use solidcraft_engine::Sel;
use solidcraft_engine::doc::expr::Kind;
use solidcraft_engine::doc::progress::Progress;
use solidcraft_ui_intent::form::{ResultGroup, ResultRow, ResultSeverity};
use std::sync::{Arc, OnceLock};

/// The tolerance `inspect.compare` takes when none is given, and the range it takes (mm).
const TOLERANCE: f64 = 0.01;
const TOLERANCES: std::ops::RangeInclusive<f64> = 0.001..=10.0;

#[derive(Clone, Debug)]
pub struct CompareForm {
    /// Surfaces closer than this agree, as typed.
    pub tolerance: String,
    /// OK colours the faces that differ.
    pub color: bool,
    pub result: Option<Value>,
    /// What the result, or the comparison under way, is for ([`key`]).
    of: String,
    /// Compute's comparison under way.
    pub check: Option<Arc<Comparing>>,
}

/// A comparison started: where it leaves its reply, and its own stop. Dropped (Cancel, the window
/// closed, other bodies picked), it stops at the kernel's next check.
#[derive(Debug)]
pub struct Comparing {
    reply: Arc<OnceLock<Value>>,
    pub(super) progress: Arc<Progress>,
    started: f64,
}

impl Drop for Comparing {
    fn drop(&mut self) {
        self.progress.cancel();
    }
}

/// What a comparison is of: the design with its parts where they are placed now (an exploded view
/// or a moved part changes that, not the document), the bodies and the tolerance. Selecting or
/// hiding an item leaves it.
fn key(app: &SolveApp, picked: &[Sel], tolerance: &str) -> String {
    let s = &app.session;
    format!("{:?}:{}:{picked:?}:{tolerance}", s.design_token(), s.model_revision())
}

pub fn start(app: &SolveApp) -> (Asm, Vec<SelInput>) {
    let s = &app.session;
    let form = CompareForm { tolerance: crate::length_input::model(&s.doc, TOLERANCE), color: false, result: None, of: String::new(), check: None };
    let mut inputs = vec![SelInput::new("dialog.compare_body_1", BODIES, false), SelInput::new("dialog.compare_body_2", BODIES, false)];
    // With nothing selected the command takes the design's only two bodies: show them.
    if !s.has_selection() {
        let world = crate::open_meshing::session_world(s);
        if let [a, b] = world.bodies.as_slice() {
            for (input, body) in inputs.iter_mut().zip([a, b]) {
                input.items.push(Sel::Body { name: body.name.clone() });
            }
        }
    }
    (Asm::Compare(Box::new(form)), inputs)
}

/// The two bodies picked. `None` until they are two.
fn pair(inputs: &[SelInput]) -> Option<[String; 2]> {
    let mut picked = inputs.iter().take(2).map(|input| input.items.body_names().into_iter().next());
    let pair = [picked.next()??, picked.next()??];
    let [a, b] = &pair;
    (a != b).then_some(pair)
}

/// What `inspect.compare` is asked for, or what is missing.
fn params(app: &SolveApp, f: &CompareForm, inputs: &[SelInput]) -> Result<Value, String> {
    let [a, b] = pair(inputs).ok_or_else(|| tr!("dialog.compare_pick").to_owned())?;
    let out_of_range = || {
        let [min, max] = [TOLERANCES.start(), TOLERANCES.end()].map(|v| crate::length_input::precise(&app.session.doc, *v));
        tr!("dialog.compare_tolerance_range", min = &min, max = &max)
    };
    let tolerance =
        crate::length_input::eval_optional(&app.session.doc, &f.tolerance, Kind::Length).ok_or_else(out_of_range)?.map_err(|e| e.to_string())?;
    if !TOLERANCES.contains(&tolerance) {
        return Err(out_of_range());
    }
    Ok(json!({ "a": a, "b": b, "tolerance": tolerance }))
}

pub fn rows(app: &mut SolveApp, host: &mut impl ToolBody, f: &mut CompareForm, inputs: &[SelInput]) -> bool {
    let picked: Vec<Sel> = inputs.iter().flat_map(|i| i.items.clone()).collect();
    let enter = host.show([Field::expr("tolerance", "Tolerance", &mut f.tolerance, "")]);
    host.show([Field::toggle("compare_color", tr!("dialog.compare_color"), &mut f.color)]);
    // A comparison of other bodies, with another tolerance or of a design since changed is not
    // this pair's: its result goes, and one under way stops.
    let now = key(app, &picked, &f.tolerance);
    if f.of != now {
        (f.result, f.check) = (None, None);
    }
    if let Some(reply) = f.check.as_ref().and_then(|c| c.reply.get().cloned()) {
        (f.result, f.check) = (Some(reply), None);
    }
    let mut action = false;
    let label = if let Some(started) = f.check.as_ref().map(|c| c.started) {
        let seconds = ((crate::now_ms() - started) / 1000.0).floor().max(0.0);
        host.show([Field::hint("compare_running", &tr!("dialog.computing", seconds = &format!("{seconds:.0}")))]);
        host.request_frame_after(std::time::Duration::from_millis(100));
        tr!("ui.cancel")
    } else {
        tr!("dialog.compute")
    };
    host.show([Field::action("compare_check", label, true, &mut action)]);
    if action {
        if f.check.is_some() {
            f.check = None;
        } else {
            f.result = None;
            f.of = now;
            f.check = Some(Arc::new(compare(app, params(app, f, inputs))));
        }
        host.request_frame_after(std::time::Duration::ZERO);
    }
    if f.check.is_none()
        && let Some(r) = f.result.as_ref()
    {
        result_rows(app, host, r);
    }
    enter
}

/// Start the comparison, off the window thread where the app runs commands there.
fn compare(app: &SolveApp, asked: Result<Value, String>) -> Comparing {
    let comparing = Comparing { reply: Default::default(), progress: Default::default(), started: crate::now_ms() };
    let reply = match asked {
        Err(e) => json!({ "error": e }),
        Ok(p) => {
            #[cfg(not(target_arch = "wasm32"))]
            if app.apply_off_thread.is_some() {
                let (ahead, params) = (app.session.ahead(), p.clone());
                let (out, progress) = (comparing.reply.clone(), comparing.progress.clone());
                #[cfg(test)]
                let gate = app.apply_gate.clone();
                let spawned = solidcraft_engine::kernel::kernel_thread("compare bodies").spawn(move || {
                    // Tests hold the comparison until let go (`apply_gate`).
                    #[cfg(test)]
                    if let Some(gate) = gate {
                        let _ = gate.lock().unwrap().recv();
                    }
                    let run = || solidcraft_engine::doc::progress::watch(progress, || compare_now(ahead, params));
                    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(run));
                    let _ = out.set(r.unwrap_or_else(|_| json!({ "error": "the comparison failed" })));
                });
                if spawned.is_ok() {
                    return comparing;
                }
            }
            compare_now(app.session.ahead(), p)
        }
    };
    let _ = comparing.reply.set(reply);
    comparing
}

/// `inspect.compare` with `p` on a copy of the session.
fn compare_now(ahead: solidcraft_engine::Ahead, p: Value) -> Value {
    match ahead.replies(&[("inspect.compare".to_string(), p)]).pop() {
        Some(Ok(r)) => r,
        Some(Err(e)) => json!({ "error": e.to_string() }),
        None => json!({}),
    }
}

/// An `inspect.compare` reply: how far the surfaces are apart at most, then the regions where only
/// one body has material, by body, largest first.
fn result_rows(app: &SolveApp, host: &mut impl ToolBody, r: &Value) {
    if let Some(e) = r.get("error").and_then(Value::as_str) {
        host.show([Field::error_status("compare_error", e)]);
        return;
    }
    let length = |v: &Value| crate::prefs::show_mm(app, v.as_f64().unwrap_or(0.0), 1);
    host.show([Field::value("compare_largest", tr!("dialog.compare_largest"), &length(&r["deviation"]["max_mm"]))]);
    if r["identical"] == true {
        host.show([Field::hint("compare_same", &tr!("dialog.compare_same", tolerance = &length(&r["tolerance_mm"])))]);
    }
    for (i, warning) in r["warnings"].as_array().into_iter().flatten().filter_map(Value::as_str).enumerate() {
        host.show([Field::warning(&format!("compare_warning_{i}"), warning)]);
    }
    let regions = r["regions"].as_array().map_or(&[][..], Vec::as_slice);
    let mut groups = Vec::new();
    for side in ["only_in_a", "only_in_b"] {
        let of_side: Vec<&Value> = regions.iter().filter(|region| region["side"] == side).collect();
        let Some(first) = of_side.first() else { continue };
        let heading = tr!("dialog.compare_only_in", body = first["material_of"].as_str().unwrap_or_default());
        // The volume goes in the wide column: it is the longer number.
        let rows = of_side.iter().enumerate().map(|(i, region)| {
            let volume = match region["volume_mm3"].as_f64() {
                Some(volume) => crate::prefs::show_mm(app, volume, 3),
                None => tr!("dialog.compare_not_measured").to_owned(),
            };
            let value = length(&region["max_deviation_mm"]);
            let help = region["not_measured"].as_str().unwrap_or(&value).to_owned();
            ResultRow { label: format!("{} · {volume}", i + 1), value, help }
        });
        groups.push(ResultGroup { key: side.to_owned(), label: heading, severity: ResultSeverity::Warning, rows: rows.collect() });
    }
    if !groups.is_empty() {
        let columns = [solidcraft_ui_text::tr_label("Volume"), tr!("dialog.compare_deviation")];
        host.show([Field::control("compare_results", Control::Results { id: "compare_results", columns, groups })]);
    }
    let unlisted = r["unlisted_regions"].as_u64().unwrap_or(0);
    if unlisted > 0 {
        host.show([Field::hint("compare_unlisted", &tr!("dialog.compare_unlisted", count = &unlisted.to_string()))]);
    }
}

/// What OK runs: the comparison again with its colours, where they are asked for. It only closes
/// otherwise.
pub fn commands(app: &SolveApp, f: &CompareForm, inputs: &[SelInput]) -> Result<Vec<(String, Value)>, String> {
    if !f.color {
        return Ok(Vec::new());
    }
    let mut p = params(app, f, inputs)?;
    p["color"] = json!(true);
    Ok(vec![("inspect.compare".to_string(), p)])
}
