//! A design open for viewing (#36919): what is loaded, by the kernel's own counters, and that
//! nothing it answers differs from the design opened in full.
#![allow(clippy::unwrap_used)]

use serde_json::Value;
use solidcraft_derive::json;

use crate::Session;

fn run(s: &mut Session, cmd: &str, p: Value) -> Value {
    s.execute(cmd, &p).unwrap_or_else(|e| panic!("{cmd} {p}: {e}"))
}

/// Two subassemblies: Left holds a 40 x 30 x 10 housing and a 20 x 10 x 5 bracket, Right a
/// 50 x 20 x 2 lid and the same bracket a quarter turn about Z.
fn assembly() -> Session {
    let mut s = Session::default();
    let part = |s: &mut Session, name: &str, parent: &str, size: [f64; 3]| {
        run(s, "component.create", json!({"name": name, "parent": parent, "grounded": false}));
        let [length, width, height] = size;
        run(s, "solid.box", json!({"length": length, "width": width, "height": height, "body_name": format!("{name} body"), "name": name}));
        run(s, "component.activate", json!({"component": 0}));
    };
    for name in ["Left", "Right"] {
        run(&mut s, "component.create", json!({"name": name, "activate": false, "grounded": false}));
    }
    part(&mut s, "Housing", "Left", [40.0, 30.0, 10.0]);
    part(&mut s, "Bracket", "Left", [20.0, 10.0, 5.0]);
    part(&mut s, "Lid", "Right", [50.0, 20.0, 2.0]);
    let copy = run(&mut s, "occurrence.copy", json!({"component": "Bracket", "parent": "Right"}))["occurrence"].clone();
    run(&mut s, "occurrence.move", json!({"occurrence": copy, "translate": [100, 0, 0], "angle": 90, "axis": [0, 0, 1], "capture": true}));
    s
}

/// `s` saved in a folder of its own.
fn saved(s: &mut Session, params: Value) -> (tempfile::TempDir, String) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("assembly.sc").to_string_lossy().into_owned();
    let mut p = json!({"path": path});
    for (key, value) in params.as_object().unwrap() {
        p[key] = value.clone();
    }
    run(s, "file.save_as", p);
    (dir, path)
}

fn opened(path: &str, for_viewing: bool) -> (Session, Value) {
    let mut s = Session::default();
    let reply = run(&mut s, "doc.open", json!({"path": path, "for_viewing": for_viewing}));
    (s, reply)
}

/// Which components' own bodies are loaded, by name.
fn loaded(s: &mut Session) -> Vec<String> {
    let reply = run(s, "document.geometry", json!({"components": true}));
    let of = reply["components"].as_array().unwrap();
    of.iter().filter(|c| c["loaded"] == c["bodies"]).map(|c| c["name"].as_str().unwrap().to_owned()).collect()
}

/// Every placed body's volume and box, as measured.
fn measured(s: &mut Session) -> Value {
    run(s, "inspect.measure", json!({}))["bodies"].take()
}

fn volumes(s: &mut Session, component: &str) -> Vec<f64> {
    let bodies = measured(s);
    let of = bodies.as_array().unwrap().iter().filter(|b| b["name"].as_str().unwrap().contains(component));
    of.map(|b| b["volume_mm3"].as_f64().unwrap()).collect()
}

#[test]
fn a_design_opens_for_viewing_with_no_exact_geometry_loaded() {
    let (_dir, path) = saved(&mut assembly(), json!({}));
    let (mut s, reply) = opened(&path, true);
    assert!(reply.get("warnings").is_none(), "{reply}");
    let counts = run(&mut s, "document.geometry", json!({}));
    assert_eq!((&counts["viewing"], &counts["bodies"], &counts["shapes"], &counts["shapes_loaded"]), (&json!(true), &json!(3), &json!(3), &json!(0)));
    // The display is made without loading: 12 triangles a box, for each of the four placed ones.
    let world = solidcraft_doc::world_state(&s.doc, &s.model.state()).unwrap();
    assert_eq!(world.bodies.iter().map(|b| b.mesh().triangles.len()).sum::<usize>(), 4 * 12);
    assert_eq!(loaded(&mut s), Vec::<String>::new());

    let (mut full, _) = opened(&path, false);
    assert_eq!(run(&mut full, "document.geometry", json!({}))["viewing"], json!(false));
    assert_eq!(measured(&mut s), measured(&mut full));
}

/// The issue's first check: changing the repeated part loads neither unrelated part, and both
/// placements show the change.
#[test]
fn editing_a_repeated_part_leaves_unrelated_parts_stored_and_changes_every_placement() {
    let (_dir, path) = saved(&mut assembly(), json!({}));
    let (mut s, _) = opened(&path, true);
    let loads = run(&mut s, "document.load_geometry", json!({"components": ["Bracket"]}));
    assert_eq!((&loads["newly_loaded"], &loads["loaded"], &loads["dependencies"]), (&json!(1), &json!(["Bracket body"]), &json!([])));
    assert_eq!(loaded(&mut s), ["Bracket"]);
    run(&mut s, "timeline.edit", json!({"feature": "Bracket", "set": {"length": 30}}));
    assert_eq!(loaded(&mut s), ["Bracket"]);
    // 30 x 10 x 5, twice; the others as they were.
    for (component, expected) in [("Bracket", vec![1500.0; 2]), ("Housing", vec![12000.0]), ("Lid", vec![2000.0])] {
        let found = volumes(&mut s, component);
        assert_eq!(found.len(), expected.len(), "{component}");
        assert!(found.iter().zip(&expected).all(|(a, b)| (a - b).abs() < 1e-6), "{component}: {found:?}");
    }
}

/// So does a feature added to a part, whichever way it changes the part's body.
#[test]
fn a_feature_added_to_a_part_leaves_unrelated_parts_stored() {
    let (_dir, path) = saved(&mut assembly(), json!({}));
    let mut also = Vec::new();
    for (command, p) in [
        ("solid.fillet", json!({"body": "Bracket body", "edges": [[0, 0, 2.5]], "radius": 1})),
        ("solid.chamfer", json!({"body": "Bracket body", "edges": [[0, 0, 2.5]], "distance": 1})),
        ("solid.shell", json!({"body": "Bracket body", "faces": [[10, 5, 5]], "thickness": 1})),
        ("solid.box", json!({"length": 5, "width": 5, "height": 20, "corner": [2, 2, 0], "operation": "join", "targets": ["Bracket body"]})),
        ("solid.cylinder", json!({"radius": 2, "height": 20, "base": [10, 5, -5], "operation": "cut", "targets": ["Bracket body"]})),
        ("solid.cylinder", json!({"radius": 2, "height": 20, "base": [60, 5, 0], "operation": "new"})),
        ("solid.move", json!({"bodies": ["Bracket body"], "translate": [0, 0, 3]})),
        ("solid.mirror", json!({"bodies": ["Bracket body"], "plane": "YZ"})),
        ("solid.pattern.rectangular", json!({"bodies": ["Bracket body"], "dir1": [0, 0, 1], "count1": 3, "spacing1": 10})),
    ] {
        let (mut s, _) = opened(&path, true);
        run(&mut s, "component.activate", json!({"component": "Bracket"}));
        run(&mut s, command, p);
        run(&mut s, "model.faces", json!({"body": "Bracket body"}));
        let others: Vec<String> = loaded(&mut s).into_iter().filter(|name| name != "Bracket").collect();
        if !others.is_empty() {
            also.push((command, others));
        }
    }
    assert_eq!(also, []);
}

#[test]
fn faces_edges_and_measurements_are_those_of_the_design_opened_in_full() {
    let (_dir, path) = saved(&mut assembly(), json!({}));
    let (mut s, _) = opened(&path, true);
    let (mut full, _) = opened(&path, false);
    for (command, p) in [("model.faces", json!({"body": "Bracket body"})), ("model.edges", json!({"body": "Bracket body"}))] {
        assert_eq!(run(&mut s, command, p.clone()), run(&mut full, command, p), "{command}");
        assert_eq!(loaded(&mut s), ["Bracket"], "{command}");
    }
}

/// A 40 x 30 x 20 block with two 10 mm bores 12 mm deep and a 6 x 12 pocket 10 mm deep, placed a
/// second time a quarter turn about Z and 100 mm along X, beside a lid.
fn bored_blocks() -> Session {
    let mut s = Session::default();
    run(&mut s, "component.create", json!({"name": "Block", "grounded": false}));
    run(&mut s, "solid.box", json!({"length": 40, "width": 30, "height": 20, "name": "Stock", "body_name": "Block body"}));
    for (name, x) in [("Bore", 20), ("Second bore", 32)] {
        run(&mut s, "solid.cylinder", json!({"radius": 5, "height": 12, "base": [x, 15, 8], "operation": "cut", "name": name}));
    }
    run(&mut s, "solid.box", json!({"length": 6, "width": 12, "height": 10, "corner": [5, 9, 10], "operation": "cut", "name": "Pocket"}));
    run(&mut s, "component.activate", json!({"component": 0}));
    run(&mut s, "component.create", json!({"name": "Lid", "grounded": false}));
    run(&mut s, "solid.box", json!({"length": 10, "width": 10, "height": 5, "corner": [0, 200, 0], "name": "Lid", "body_name": "Lid body"}));
    run(&mut s, "component.activate", json!({"component": 0}));
    let copy = run(&mut s, "occurrence.copy", json!({"component": "Block"}))["occurrence"].clone();
    run(&mut s, "occurrence.move", json!({"occurrence": copy, "translate": [100, 0, 0], "angle": "90 deg", "axis": [0, 0, 1], "capture": true}));
    s
}

/// The bore, its rim and a corner of the pocket of the second block, picked through a section and
/// kept as references. The turn takes (x, y) to (100 - y, x): the bore's axis (20, 15) to
/// (85, 20), and the pocket's corner (5, 9, 10) to (91, 5, 10). The section keeps x >= 85.
fn picks_kept(s: &mut Session) -> Value {
    run(s, "inspect.section", json!({"plane": {"origin": [85, 0, 0], "normal": [-1, 0, 0]}}));
    let picks = run(
        s,
        "view.pick",
        json!({"rays": [
            // Along X at mid-depth: without the section it meets the block's side at x = 70.
            {"origin": [60, 20, 12], "dir": [1, 0, 0]},
            // Down onto the rim's farthest point, (90, 20, 20).
            {"origin": [60, 20, 50], "dir": [1, 0, -1]},
            // From the open side of the pocket into its corner.
            {"origin": [80, 9, 20], "dir": [11, -4, -10]},
        ]}),
    )["hits"]
        .take();
    let near = |hit: &Value, at: [f64; 3]| {
        let point: [f64; 3] = serde_json::from_value(hit["point"].clone()).unwrap();
        assert!(point.iter().zip(at).all(|(p, q)| (p - q).abs() < 1e-6), "{hit} is not at {at:?}");
    };
    near(&picks[0], [90.0, 20.0, 12.0]);
    near(&picks[1], [90.0, 20.0, 20.0]);
    near(&picks[2], [91.0, 5.0, 10.0]);
    assert!(!picks[2]["vertex"].is_null(), "{}", picks[2]);

    let of = |hit: &Value, kind: &str, index: &Value| json!({"type": kind, "body": hit["body"], "index": index, "point": hit["point"]});
    let items = json!([of(&picks[0], "face", &picks[0]["face"]), of(&picks[1], "edge", &picks[1]["edge"]["index"])]);
    run(s, "named_selection.save", json!({"name": "Bore and rim", "items": items}));
    picks
}

/// The selection the kept references give: how many are gone, and what the rest are.
fn applied(s: &mut Session) -> (Value, Value) {
    let skipped = run(s, "named_selection.apply", json!({"selection": "Bore and rim"}))["skipped"].take();
    (skipped, run(s, "selection.get", json!({}))["items"].take())
}

/// Each item is `diameter` across and centred on the bore's axis.
fn assert_round(items: &Value, diameter: f64) {
    assert_eq!(items.as_array().unwrap().len(), 2, "{items}");
    for item in items.as_array().unwrap() {
        assert!((item["diameter"].as_f64().unwrap() - diameter).abs() < 1e-9, "{item}");
        let centre: Vec<f64> = serde_json::from_value(item["center"].clone()).unwrap();
        assert!((centre[0] - 85.0).abs() < 1e-9 && (centre[1] - 20.0).abs() < 1e-9, "{item}");
    }
}

/// The issue's second check: a bore, its rim and a corner picked through a section have the same
/// size, place and kept reference as in the design opened in full. A changed bore is followed; a
/// deleted one is reported, though an equal bore is left beside it.
#[test]
fn picks_through_a_section_and_their_references_are_those_of_the_design_opened_in_full() {
    let (_dir, path) = saved(&mut bored_blocks(), json!({}));
    let (mut viewed, _) = opened(&path, true);
    let (mut full, _) = opened(&path, false);
    let counts = run(&mut viewed, "document.geometry", json!({}));
    assert_eq!((&counts["viewing"], &counts["shapes_loaded"]), (&json!(true), &json!(0)));

    let picks = picks_kept(&mut viewed);
    assert_eq!(picks, picks_kept(&mut full));
    assert_eq!(loaded(&mut viewed), ["Block"], "picking on a part loads that part");
    // In the part itself, where a construction point keeps the names of what it was picked on.
    let in_part = |hit: &Value| {
        let [x, y, z]: [f64; 3] = serde_json::from_value(hit["point"].clone()).unwrap();
        json!([y, 100.0 - x, z])
    };
    for s in [&mut viewed, &mut full] {
        run(s, "component.activate", json!({"component": "Block"}));
        run(s, "construct.point.center", json!({"of": {"edge": in_part(&picks[1])}, "name": "Rim centre"}));
        run(s, "construct.point.vertex", json!({"point": {"vertex": in_part(&picks[2])}, "name": "Corner"}));
        run(s, "component.activate", json!({"component": 0}));
    }
    assert_eq!(viewed.doc.named_selections, full.doc.named_selections);
    let definitions = |s: &Session| s.doc.features.iter().map(|f| serde_json::to_value(f).unwrap()).collect::<Vec<_>>();
    assert_eq!(definitions(&viewed), definitions(&full));
    let (skipped, items) = applied(&mut viewed);
    assert_eq!(skipped, json!(0));
    assert_round(&items, 10.0);
    assert_eq!((skipped, items), applied(&mut full));

    for s in [&mut viewed, &mut full] {
        run(s, "timeline.edit", json!({"feature": "Bore", "set": {"radius": 6}}));
        let (skipped, items) = applied(s);
        assert_eq!(skipped, json!(0));
        assert_round(&items, 12.0);

        let gone = run(s, "timeline.suppress", json!({"feature": "Bore"}));
        let failing = gone["failing"].as_array().unwrap();
        assert_eq!(failing.len(), 1, "{gone}");
        assert_eq!(failing[0]["feature"], json!("Rim centre"));
        assert!(failing[0]["error"].as_str().unwrap().contains("no longer exists"), "{gone}");
        assert_eq!(applied(s), (json!(2), json!([])), "neither reference moves to the second bore");
    }
}

#[test]
fn going_back_to_viewing_keeps_unsaved_changes_and_undo() {
    let (_dir, path) = saved(&mut assembly(), json!({}));
    let (mut s, _) = opened(&path, true);
    run(&mut s, "timeline.edit", json!({"feature": "Bracket", "set": {"length": 30}}));
    let before = s.doc.clone();
    let released = run(&mut s, "document.release_geometry", json!({}));
    assert_eq!((&released["recomputed"], &released["shapes_loaded"], &released["viewing"]), (&json!(0), &json!(0), &json!(true)));
    assert_eq!(*s.doc, *before);
    assert!(s.is_dirty());
    assert_eq!(volumes(&mut s, "Bracket").iter().sum::<f64>().round(), 3000.0);
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(volumes(&mut s, "Bracket").iter().sum::<f64>().round(), 2000.0);
    run(&mut s, "edit.redo", json!({}));
    assert_eq!(volumes(&mut s, "Bracket").iter().sum::<f64>().round(), 3000.0);
}

/// A body another part's feature reads is loaded with it, and named.
#[test]
fn loading_a_part_names_what_its_features_read() {
    let mut s = assembly();
    run(&mut s, "solid.combine", json!({"target": "Housing body", "tools": ["Lid body"], "operation": "cut", "keep_tools": true}));
    let (_dir, path) = saved(&mut s, json!({}));
    let (mut s, _) = opened(&path, true);
    let loads = run(&mut s, "document.load_geometry", json!({"components": ["Housing"]}));
    assert_eq!((&loads["loaded"], &loads["dependencies"]), (&json!(["Housing body"]), &json!(["Lid body"])));
    assert_eq!(loaded(&mut s), ["Housing", "Lid"]);
    // A subassembly takes what is placed in it along; everything leaves nothing stored.
    let loads = run(&mut s, "document.load_geometry", json!({"components": ["Right"]}));
    assert_eq!(loads["loaded"], json!(["Bracket body", "Lid body"]));
    assert_eq!(run(&mut s, "document.load_geometry", json!({"all": true}))["viewing"], json!(false));
}

#[test]
fn a_file_without_a_model_opens_in_full_and_says_so() {
    let (_dir, path) = saved(&mut assembly(), json!({"cache": false}));
    let mut s = Session::default();
    let reply = run(&mut s, "doc.open", json!({"path": path, "for_viewing": true, "reuse_import": false}));
    assert!(reply["warnings"].to_string().contains("Opened in full"), "{reply}");
    assert_eq!(run(&mut s, "document.geometry", json!({}))["viewing"], json!(false));
    // Going to viewing works all the same, from the model just evaluated.
    assert_eq!(run(&mut s, "document.release_geometry", json!({}))["shapes_loaded"], json!(0));
}

#[test]
fn a_design_open_for_viewing_saves_the_same_model() {
    let (dir, path) = saved(&mut assembly(), json!({}));
    let (mut s, _) = opened(&path, true);
    let copy = dir.path().join("copy.sc").to_string_lossy().into_owned();
    run(&mut s, "file.save_as", json!({"path": copy}));
    assert_eq!(loaded(&mut s), Vec::<String>::new());
    let (mut again, reply) = opened(&copy, false);
    assert!(reply.get("warnings").is_none(), "{reply}");
    assert_eq!(again.model.recomputed, 0);
    assert_eq!(measured(&mut again), measured(&mut opened(&path, false).0));
}

#[test]
fn load_geometry_refuses_what_it_cannot_find() {
    let mut s = assembly();
    for p in [json!({}), json!({"all": true, "bodies": ["Lid body"]}), json!({"bodies": ["Nothing"]}), json!({"components": ["Nothing"]})] {
        assert!(s.execute("document.load_geometry", &p).is_err(), "{p}");
    }
}
