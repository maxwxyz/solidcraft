# End Plate lights the end that was picked

Part of tangency-labs/solidcraft#44239, topic 162 (second half), assigned to @maxwxyz. Base: main 4efe8b2fa3957bf4761e2c17528b13120de29fd2.

The maintainers: "We have no case that fails on main. If you don't find one either, say so and we take it off the list; that's a useful answer too."

Suspected fault: the inspect reply numbers faces as the preview built the design, the picks as the design numbers them. If a member the preview rebuilt gives another of its ends a picked face's number, that other end is not lit although it is free.

The change on brett19's fork (same project and licence, may be used with credit):

    End plate: a pick drops a lit end only when the design numbers that end as the picked face (sc-911 G8 [204])
    
    The inspect reply numbers faces as the preview built the design, the picks as the design numbers
    them; on scx the preview's number for Post's foot (16) is the design number of the picked top, so
    the foot went unlit. lit_ends now drops an end only when design_face maps it to the picked index;
    ends_buttons already drops picks after design_face and passes none to fitting_faces. scx's diff
    (coord/notes/area-sc911-g8-1-adapter.diff, ui half), reviewed: no unwrap, no kernel change.
    
    Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
    crates/ui-egui/src/dialogs_end_plate.rs
    @@ -285,7 +285,19 @@ fn fitting_faces(inspect: &Value, picked: &[Sel]) -> Vec<LitEnd> {
     /// lights them (`viewport::build_highlight`).
     pub(crate) fn lit_ends(app: &SolveApp) -> Vec<LitEnd> {
         match app.dialog.as_ref().map(|d| (&d.kind, &d.inputs)) {
    -        Some((Kind::EndPlate(EndPlate { inspect: Some(inspect), .. }), inputs)) => fitting_faces(inspect, crate::selection::items(inputs, 0)),
    +        Some((Kind::EndPlate(EndPlate { inspect: Some(inspect), .. }), inputs)) => {
    +            // The reply numbers faces as the preview built the design, the picks as the design
    +            // numbers them: a member the preview rebuilt can give another of its ends a picked
    +            // face's number. A pick drops a lit end only when it is that very face.
    +            let picked = crate::selection::items(inputs, 0);
    +            fitting_faces(inspect, &[])
    +                .into_iter()
    +                .filter(|(body, index, [x, y, z])| {
    +                    let at = solidcraft_kernel::api::Vec3::new(*x, *y, *z);
    +                    !picked.iter().any(|s| is_face(s, body, *index)) || design_face(app, body, *index, at) != Some(*index)
    +                })
    +                .collect()
    +        }
             _ => Vec::new(),
         }
     }
    @@ -345,7 +357,7 @@ fn ends_buttons(app: &SolveApp, host: &mut impl ToolBody, k: &EndPlate, inputs:
         let lit: Vec<Sel> = k
             .inspect
             .as_ref()
    -        .map(|i| fitting_faces(i, picked))
    +        .map(|i| fitting_faces(i, &[]))
             .unwrap_or_default()
             .into_iter()
             .filter_map(|(body, index, [x, y, z])| {
    
