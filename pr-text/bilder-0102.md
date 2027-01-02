# Pictures of 2 January

All built on Linux with the `ci` profile, without any change to the code, drawn on a software GPU. No tests were run.

## #42883

Commit: `ddd9b35a5da72957125704ab56278a5af59c9839` (`codex/sc-42359`)

Steps:

1. A 10 mm cube at the origin, exported as STEP.
2. Before the last `ENDSEC;`, two `PRESENTATION_LAYER_ASSIGNMENT` named L1 (#9001) and L2 (#9002) are added for its `MANIFOLD_SOLID_BREP`, and an `INVISIBILITY` for #9002 only (case A of `step_layer_memberships_survive_an_edit_save_and_export`).
3. New design with a reference box of 10 × 10 × 4 mm at [-15, 0, 0], then `file.insert_step` of that file with up `z`.
4. First pair of pictures. `file.step_layers` answers for `cube`: L1 not hidden, L2 hidden, `direct_hidden` false, `hidden` true.
5. `file.step_layers` with `remove_layer` 9002. It answers: only L1 is left, `hidden` false. Second pair of pictures.

`bilder-42883/`, each pair with one camera, all 1280 × 720:

- `layer-hidden.png`: The imported cube belongs to the layers L1 and L2, and L2 is invisible, so only the reference box shows.
- `layer-removed.png`: After the cube is taken out of L2 it shows next to the reference box.
- `window-layer-hidden.png`: The same state in the app: the cube is in the Browser folder L1, its eye is off.
- `window-layer-removed.png`: After the cube is taken out of L2 it still is in the folder L1, its eye is on and it shows.

The first two come from `solidcraft-cli snapshot` with `--no-grid --no-axes --supersample 2` and the camera target [-2.5, 5, 5], yaw 0.3838, pitch 0.4631, distance 31.34, fov 0, which is the eye [8, -21, 19]. The window pictures use distance 40.

The app shows only the first named layer, as a folder in the Browser. L2 is in no panel or dialog, only in the reply of `file.step_layers`, so no window picture can show both.

## #44530

Commit: `10cb721e8d33963297e2067df1af076ed29a954e` (`codex/sc-37833-scan`)

Steps, as in `docs/scan-fits.md`:

1. An XYZ file in mm with 57 points: nine on Z = 10 (X = 4, 20, 36 with Y = 4, 12, 20), then two rings around (12, 12), 24 points each, 15° apart: radius 3.02 at Z = 2 and 3.04 at Z = 8.
2. `pointcloud.insert` with units mm, then `pointcloud.edit` with `point_size` 5.
3. `scan.fit` with the request of the document: 57 of 57 points within 0.03 mm for the common axis and size, 33 of 57 for the nominal 6.00 mm, not weak.
4. `scan.fit_apply` with that `fit` and `preview`. It makes Plane1, Sketch1 with one circle and its diameter, and Axis1.
5. Grid, origin and perspective off, sketches and construction shown, Show Dimension on for Sketch1, nothing selected.

`bilder-44530/`, 1280 × 720:

- `scan-fit-applied.png`: The applied fit over its scan: the construction plane on the mounting face, the sketched circle with its ⌀6.00 mm dimension, and the construction axis through both rings of points.

Taken from the app window. Camera: target [16.5, 12, 10], yaw 0.35, pitch 0.58, distance 35. At yaw -0.32 the arrow of the dimension covers the ⌀ sign, and with the target at Z = 6 one point of the face is behind the ribbon.
