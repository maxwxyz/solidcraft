# 46168: review notes 5118378659 and 5118378663

Commit: `37d500c668b7fd57896585d3d76d2bb7cf0e42b7`, one commit directly on `2d5cf4838665e0f9ae1a69bd4289dc0feabd7860`, reachable through the session branch `claude/determined-cerf-oue589`. Not pushed to the pull request's branch.

## Replies

### 5118378659 (solidcore-cadir/src/poles.rs)

Right, the first vertex won. Fixed in 37d500c668b: a point that several vertices share is moved only when all of them stand for the same pole. Otherwise it stays where the file has it.

`a_point_of_two_vertices_goes_only_to_a_pole_both_stand_for` has two domes, one 0.002 mm above the other, whose top vertices share a point between the two poles. The point stays. With both balls at the same place it goes to their pole. The test fails without the change.

I looked for the same gap in `solidcore-step`. Its vertices each have a point of their own, so two of them can't be pulled apart at a pole. The step after it had the gap, though: where the seams of two faces end at one rim vertex, the vertex was put on the first seam, even if the second ended somewhere else. It now stays where it is unless both seams end at one point. `a_vertex_where_two_seams_end_apart_stays_between_them` (a ball in two halves) fails without the change.

### 5118378663 (solidcore-step/src/assembly/poles.rs)

Right. Fixed in 37d500c668b: a vertex that is on the pole already stays in the map that the guard reads, and only the move skips it. The vertex beside it then stays where it is, and the edge between them keeps its length.

`a_vertex_beside_one_on_the_pole_stays_off_it` has a seam with a vertex 0.0012 mm before the pole and one on it, in a file that states 0.005 mm. Without the change both end up at the same point. With it the dome is closed, passes the kernel's check and has the volume of its formula.

`solidcore-cadir` had the gap in a narrower form: it missed a vertex that is on the pole only up to rounding and states no tolerance. That is fixed too, and `a_vertex_beside_one_at_the_pole_stays_off_it` fails without the change.

## Changes to the pull request text

In "Change", replace "A point farther away stays where the file has it." with:

> A point farther away stays where the file has it. So does a point whose neighbour along an edge is at the same pole already, and one that two corners share when they don't both belong to that pole.

In "Two smaller causes", replace the first item with:

> - The other end of a seam that runs to a pole is put on the seam where it is off by no more than the same accuracy. Where two seams end there at different points, it stays.

In "New tests", replace the first two items with:

> - `solidcore-step`: a dome and a pointed cone with the point moved in every direction, a point with its own tolerance, points too far off, a seam with one point on the pole and one just before it, and a ball in two halves whose seams end apart.
> - `solidcore-cadir`: the same for a point with and without its own tolerance, a point shared by two corners, and a point beside one at the pole.
>
> With the new step switched off, 4 of the first 5 tests in `solidcore-step` fail; the fifth holds the limit and passes either way. The four tests added in 37d500c668b fail on the commit before it.

Replace the whole list of runs, with the sentence before it, with:

> Each run with the commit it was made on.
>
> - On 37d500c668b: all of `solidcore-step` (608 unit tests and 23 in its other test files), `solidcore-cadir` (76), the unit tests of `solidcraft-io` (1,854) and all of `solidcraft-cadmpeg` (107) passed. So did `cargo xtask lists`, `layers`, `app-geometry`, `mesh-decisions` and `licences --check`, and the format check of both workspaces.
> - On 37d500c668b: all of `solidcraft-kernel-solidcore`. 3,466 unit tests passed and 3 failed; its other test files passed. The three, `a_round_ending_in_an_earlier_round_matches_both_together`, `the_box_corner_g2_patch_is_a_closed_solid_curvature_continuous_to_its_neighbours` and `a_long_setback_keeps_the_g2_patch_inside_the_box`, are about rounds and fail on the commit this branch starts from too.
> - On 2d5cf483866, the commit before: the `solidcraft-engine` unit tests whose names hold step, import, freecad, fcstd or exchange (1,038 passed), the check of the pending result numbers, and a check build of `solidcraft-cadmpeg` without its default features.
> - Clippy for all targets with warnings as errors: `solidcore-step` and `solidcore-cadir` on 37d500c668b, `solidcraft-cadmpeg`, `solidcraft-kernel-solidcore` and `solidcraft-io` on 44caab26927.

The table of measured files stays as it is.

## For the project (German)

- Alle 58 Beispieldateien mit der CLI aus 37d500c668b neu gemessen: Die Ausgabe ist Zeile für Zeile gleich wie bei der Messung für den PR-Text.
- Die zusätzliche Lücke (zwei Nähte an einer Ecke) kam erst mit diesem PR hinein. Im STEP-Leser allein ging dadurch bei 0,002 und 0,0045 mm eine Kugelhälfte verloren. In der CLI blieb der Körper geschlossen, weil dort eine angenäherte Kurve einspringt, aber die Kante lag bis 0,009 mm neben der Fläche statt 0,0047 mm.
- Unverändert gegenüber dem Claim: Endet eine der beiden Nähte genau an der Ecke und die andere 0,0045 mm daneben, verliert der STEP-Leser allein in einer der beiden Anordnungen die Fläche. In der CLI kommt die Kugel geschlossen an.
- Für die Regel in scx kommen zwei Sätze dazu. Ein Punkt bleibt, wo er ist, wenn sein Nachbar an einer Kante schon auf demselben Pol liegt. Ein Punkt, an dem mehrere Ecken hängen, geht nur zu einem Pol, für den alle stehen.
- Nicht erneut gelaufen: die Engine-Tests und Clippy für `cadmpeg`, `kernel-solidcore` und `io`. An deren Code hat der Commit nichts geändert.
