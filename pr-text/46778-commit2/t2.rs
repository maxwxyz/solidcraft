/// #46778, part of #36559: a frame's leader leaves the middle of the frame's left or right side level, on the side
/// its face is on, and passes the frame. To a face seen as a line, the right one of a 40 x 20 x 10 mm box, it ends in
/// the back of an arrowhead square to the face with its tip on it, at (40, 0, 5) in the front view's plane. Seen as an
/// area, the face has a dot where it was picked. From behind it is the same, and the one being edited looks the same.
#[test]
fn a_frames_leader_leaves_its_side_level_and_meets_its_face() {
    use cad_geom::label_place::segment_meets_box;
    let mut h = no_timeline();
    h.app.run("solid.box", json!({"length": 40, "width": 20, "height": 10, "body_name": "Plate"})).unwrap();
    let plane = h.app.run("annotation.plane.add", json!({"on": {"view": "front"}})).unwrap()["plane"].as_u64().unwrap();
    let frame = json!({"plane": plane, "controls": {"face": [40, 10, 5]}, "at": [55, 15], "characteristic": "flatness", "tolerance_mm": 0.1});
    let frame = h.app.run("annotation.frame.add", frame).unwrap()["id"].as_u64().unwrap();
    let pos = |p: egui::Pos2| Vec2::new(p.x.into(), p.y.into());
    // The pieces of the leader drawn in `ink`, from the frame on, and the sign's corners or its dot's middle.
    let drawn = |h: &Harness, ink: egui::Color32, seen_as_line: bool, why: &str| {
        let proj = crate::viewport::projection(&h.app, h.app.viewport.rect.unwrap());
        let at = |p: [f64; 3]| proj.to_screen(p.into()).unwrap();
        let placed = crate::model_annotations::placed(&h.app);
        let rect = placed.iter().find(|p| p.id == frame).and_then(|p| crate::model_annotations::screen_rect(&h.app, p, &proj)).unwrap();
        let pieces: Vec<[egui::Pos2; 2]> = h
            .shapes
            .iter()
            .filter_map(|s| match &s.shape {
                egui::Shape::LineSegment { points, stroke } if stroke.color == ink => Some(*points),
                _ => None,
            })
            .collect();
        let sides = [rect.left_center(), rect.right_center()];
        let first = pieces.iter().position(|p| sides.iter().any(|side| side.distance(p[0]) < 0.05));
        let first = first.unwrap_or_else(|| panic!("{why}: none from the middle of a side of {rect:?}: {pieces:?}"));
        // Its pieces follow one another.
        let mut way = vec![pieces[first]];
        for next in &pieces[first + 1..] {
            if way.last().is_some_and(|last| last[1].distance(next[0]) < 0.01) {
                way.push(*next);
            }
        }
        let to = if seen_as_line { at([40.0, 0.0, 5.0]) } else { at([40.0, 10.0, 5.0]) };
        assert!((way[0][0].y - way[0][1].y).abs() < 0.05, "{why}: it leaves level: {way:?}");
        assert_eq!(way[0][0].x > rect.center().x, way[0][1].x > way[0][0].x, "{why}: away from the frame: {way:?}");
        assert!((to.x > rect.center().x) == (way[0][0].x > rect.center().x), "{why}: on the side the face is on: {way:?}");
        let inner = rect.shrink(0.1);
        let through = way.iter().any(|p| segment_meets_box(pos(p[0]), pos(p[1]), pos(inner.min), pos(inner.max)));
        assert!(!through, "{why}: through its own frame {rect:?}: {way:?}");
        let last = *way.last().unwrap();
        let grow = crate::model_annotations::pixels_per_mm(proj.rect, h.app.preferences.ui_scale) * 3.5 / 16.0;
        if seen_as_line {
            let arrow = h.shapes.iter().find_map(|s| match &s.shape {
                egui::Shape::Path(path) if path.closed && path.fill == ink && path.points.len() == 3 && path.points[0].distance(to) < 0.05 => {
                    Some(path.points.clone())
                }
                _ => None,
            });
            let arrow = arrow.unwrap_or_else(|| panic!("{why}: no arrowhead at {to:?}"));
            let back = arrow[1].lerp(arrow[2], 0.5);
            let out = (at([41.0, 0.0, 5.0]) - to).normalized();
            assert!((back - to - out * (10.0 * grow)).length() < 0.1, "{why}: square to the face: {arrow:?}");
            assert!(last[1].distance(back) < 0.05 && (last[0] - last[1]).normalized().dot(out) > 0.9999, "{why}: into its back: {last:?}");
            assert!(way.len() <= 4, "{why}: {way:?}");
        } else {
            let dot = h.shapes.iter().any(|s| matches!(&s.shape, egui::Shape::Circle(dot) if dot.fill == ink && dot.center.distance(to) < 0.05));
            assert!(dot && last[1].distance(to) < 0.05, "{why}: to the dot at {to:?}: {last:?}");
            assert!(way.len() <= 3, "{why}: {way:?}");
        }
        way
    };
    let (ink, accent) = (solidcraft_theme::Tokens::get().text, solidcraft_theme::Tokens::get().accent);
    for (view, seen_as_line) in [("front", true), ("back", true), ("iso", false)] {
        look(&mut h, view);
        // To the right, level with the face, over it, under it, to the left, and far to the left.
        for at in [[55.0, 15.0], [60.0, 4.0], [36.0, 25.0], [38.0, -20.0], [5.0, 22.0], [-40.0, -12.0]] {
            h.app.run("annotation.frame.edit", json!({"frame": frame, "set": {"at": at}})).unwrap();
            h.frames(3);
            let why = format!("{view}, frame at {at:?}");
            let placed = drawn(&h, ink, seen_as_line, &why);
            crate::model_gdt::edit(&mut h.app, frame);
            h.frames(3);
            assert_eq!(drawn(&h, accent, seen_as_line, &why), placed, "{why}: the one being edited");
            h.app.dialog.as_mut().unwrap().inputs[0].items = vec![flat_face(&h, "Plate", [1.0, 0.0, 0.0], [40.0, 10.0, 5.0])];
            h.frames(3);
            let again = drawn(&h, accent, seen_as_line, &why);
            let same = again.len() == placed.len() && again.iter().flatten().zip(placed.iter().flatten()).all(|(p, q)| p.distance(*q) < 0.01);
            assert!(same, "{why}: picked again {again:?}, not {placed:?}");
            h.app.dialog = None;
        }
    }
}

