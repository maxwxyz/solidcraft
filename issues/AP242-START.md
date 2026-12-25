# STEP AP242, PMI and neighbouring formats: where things stand on 2026-12-25

Starting point for a coverage study. Collected by script, so check a line before you build on it. Issue texts with comments: `issues/<number>.md` for the app, `issues/scx/<number>.md` for the kernel. All open titles of the app: `issues/open-titles.tsv`.

## App: issues by the same author, with linked pull requests

| Issue | State | Title | Pull requests |
|---|---|---|---|
| 36548 | open | PMI: Keep unit-based ISO GPS and ASME defaults and add a JIS option for model annotations | #39564 open |
| 36549 | open | PMI: Select a whole bore, axis, slot or pattern as the feature a 3D tolerance controls | #39743 open |
| 36550 | open | PMI: Specify how a 3D size, distance or angle is measured and show its effective limits | #39563 open |
| 36551 | open | PMI: Define datum targets, common datums and reusable ordered datum systems on the model | none |
| 36552 | open | PMI: Control hole patterns and profiles with linked tolerance zones and multi-row frames | none |
| 36553 | open | PMI: Resolve general specifications on the 3D part and explain which features they cover | none |
| 36554 | open | PMI: Save annotated model views with selected requirements, section cuts and visibility | #38951 open |
| 36555 | open | PMI: Find every requirement on a feature in Annotate and export an inspection table | #39068 open |
| 36556 | open | PMI: Preview and repair broken 3D annotation references without recreating dimensions | #40677 open |
| 36558 | open | PMI: Guide tolerance choices from selected geometry and check the whole specification | #38946 open |
| 36559 | open | PMI: Stack frames, dimensions and datum labels and share numbered manufacturing notes | #39549 open |
| 36560 | open | PMI: Attach surface texture and edge requirements to model faces and boundaries | #40681 open |
| 36561 | open | PMI: STEP AP242 import should keep dimensions, every referenced face and unsupported requirements | #39072 open |
| 36562 | open | PMI: STEP AP242 export should target Edition 3 or 4 and report what survives a round trip | #38947 landed on main, #39075 open |
| 36564 | open | PMI: Exchange visible callouts, leaders and saved views alongside semantic STEP AP242 data | none |
| 36565 | open | PMI: Keep part and assembly requirements attached to the correct STEP occurrences | none |
| 36566 | open | PMI: Derive linked 2D drawing sheets from annotated 3D views and list every unplaced requirement | none |
| 36583 | open | Tolerance Analysis: plan 1D, 2D and 3D studies for functional gaps, fits and assembly variation | none |
| 36614 | open | Engineering Review: track model review, inspection and machine design gaps across imported files | none |
| 36625 | open | PMI: propose a datum system, fits and controls from the function of selected faces | none |
| 36626 | open | PMI: show actual tolerance-zone boundaries, sections and remaining datum motion | #39513 open |
| 36627 | open | PMI: review graphical callouts and promote confirmed readings to semantic requirements | none |
| 36628 | open | PMI: compare requirements across revisions and report changed scope to manufacturing | none |
| 36629 | open | PMI: reconcile supplier PDF annotations with the 3D model across views and sheets | none |
| 36630 | open | PMI: evaluate measured scan points against tolerances in the specified datum frame | none |
| 36631 | open | PMI: read QIF models, link measurement results and export verified QIF Plans | none |
| 36632 | open | STEP AP242: preserve stable identities across exports, revisions and inspection records | none |
| 36633 | open | STEP AP242: verify part and assembly properties and preserve shape-quality findings | none |
| 36634 | open | STEP AP242: exchange explicit sketches, constraints and ordered construction steps alongside the solid | none |
| 36635 | open | STEP AP242: exchange a revisioned assembly with linked parts, variants and external documents | #39705 open, #39704 open |
| 36636 | open | STEP AP242: exchange assembly mates, kinematic links, motion limits and mechanism states | none |
| 36637 | open | STEP AP242: keep typed material properties, conditions, local assignments and engineering attributes | none |
| 36639 | open | STEP AP242: exchange harness branches, cable routes, conductors and connector pins | none |
| 36640 | open | STEP AP242: keep composite plies, stacking order, layup directions and validation properties | none |
| 36641 | open | STEP AP242: preserve additive build orientation, plate, part placements and support structures | none |
| 36642 | open | STEP AP242: retain machining features, process stages and tool references for CAM planning | none |
| 36643 | open | STEP AP242: trace requirements, verification evidence and as-built items to the right revision | none |
| 36644 | open | STEP AP242: export alternate shapes and distinguish exact, tessellated, scan and hybrid geometry | none |
| 36646 | open | STEP AP242: open compressed STEP packages and distinguish XML exchange profiles | #39704 open, #39705 open |
| 36647 | open | Engineering Review: open 3D PDF and PRC content with saved views and graphical annotations | none |
| 36648 | open | Engineering Review: open JT assemblies with distinct display, exact-shape and PMI coverage | none |
| 36649 | open | PMI: recover reviewed plate and stepped-shaft dimensions from legacy drawings | none |
| 36921 | open | STEP import: caching one plate placed 128 times runs 128 mass integrations | #38438 withdrawn |
| 37702 | open | Show a cross-section in place or beside its parent drawing view | #40676 open |
| 37703 | open | Let a drawing note use a curved leader | none |
| 37704 | open | Add drawing symbols for folded, pressed and adhesive joints | none |
| 37705 | open | Place an ISO 13715 edge indication directly on a drawing sheet | none |
| 37706 | open | Export a standalone STEP XML file with the .stpx extension | none |
| 37724 | open | Export a model as one interactive HTML file with searchable PMI, drawings and assembly instructions | none |
| 37879 | open | Exchange snapshot: let analysis tools tell which welds and cable routes a design contains | none |
| 38195 | open | Link import errors to the file size limit and highlight it in Preferences | #38198 open |
| 38801 | open | Use PMI instead of GD&T for the tolerance and datum tools, on the model and in drawings | #38806 open, #39047 open |
| 38932 | closed | STEP export: a tolerance can point to another part's datum A when two parts both have a datum A | #38944 landed on main |
| 38933 | open | STEP import: a second file's tolerances attach to the first file's datum, because imported PMI is not put on the imported part | #38939 open |
| 38934 | open | STEP import: tolerances lose conditions such as free state or per unit length, and some datums disappear, without a message | #38945 open |
| 39134 | open | PMI: Set tolerances on sketch dimensions and feature values while modelling, and carry them to STEP and drawings | #39140 open, #39179 open |
| 39233 | open | STEP import: name the kinds of information that were not used | #40678 open |
| 39234 | open | STEP export: say which parts of the design the file does not hold | #39896 open |
| 39235 | open | JT export: write an assembly with names, colours and meshes | none |
| 39236 | open | QIF export: write the part with its dimensions and tolerances | none |
| 39239 | open | STEP: keep records SolidCraft can't use with the imported part and write them back | none |
| 39289 | open | Check a body in one step: geometry errors, open edges, tiny edges and faces, each shown in 3D | #40559 open |
| 39295 | open | STEP import: open the readable part of a cut-off or partly unreadable file and say what is missing | #39575 landed on main |
| 39407 | open | IGES import: bodies that are hidden in the file come in as visible | #39673 open |
| 39408 | open | IGES export: letters such as ä or 板 in body names become "_", and two names can end up the same | #39521 open |
| 39544 | open | PMI on the model: leaders end with the wrong sign, and the datum triangle stands on its tip | #39701 open |
| 39568 | open | PMI: an angle dimension jumps from 33.7° to 326.3° when an edit tilts its edge the other way | #39703 open |

Umbrella issues of the maintainers: 13736 (AP242 Edition 1 complete, then 2, 3, 4), 18275 (annotations on the model), 13799 (one STEP pipeline), 23211 (typed metadata), 25201, 1017.

## Kernel scx: issues and pull requests

| Issue | State | Title | Pull requests |
|---|---|---|---|
| 417 | open | STEP import gives the wrong side of some balls and refuses others | #479 landed on main, #496 landed on main, #497 open, #538 open |
| 418 | closed | Finish the STEP reader cases still open against the pin | #442 landed on main, #443 landed on main, #473 landed on main, #479 landed on main |
| 419 | closed | Read tessellated STEP solids and shells, and link them to the exact shape | #466 landed on main, #487 landed on main, #491 landed on main |
| 420 | open | Keep product descriptions, user attributes and reference designators from STEP | #460 open, #469 open, #474 open |
| 421 | closed | PMI import must name every modifier, zone and note it does not keep | #444 landed on main |
| 422 | closed | Let STEP export choose the edition and report what it leaves out | #439 landed on main, #446 landed on main |
| 423 | open | Give PMI its own data crate and complete geometric tolerances | #445 landed on main, #467 open |
| 424 | open | Complete PMI dimensions: modifiers, number format, angles, limits and standards | #470 open |
| 425 | open | Read and write notes, surface texture, welds and general tolerances | #454 open, #455 open, #456 open, #519 open |
| 426 | open | Read drawn PMI and saved views from STEP, then write them | #468 open, #477 open, #478 open |
| 427 | open | STEP import must name what it does not use and keep construction geometry apart | #458 landed on main, #459 landed on main, #489 landed on main, #490 landed on main, #494 open, #527 open |
| 428 | open | Check assemblies, faces and attributes against the values a STEP file states | #447 landed on main, #482 landed on main, #488 open, #492 open, #519 open, #539 open |
| 429 | closed | Read and write the persistent identifiers of AP242 edition 4 | #461 landed on main, #465 landed on main |
| 430 | closed | Read and write STEP assemblies whose parts are in other files | #450 landed on main, #464 landed on main |
| 431 | open | Bounded Deflate and XML crates on the standard library | #448 withdrawn, #449 withdrawn |
| 432 | open | Read and write JT: structure, meshes, exact shapes and PMI | #440 withdrawn, #441 withdrawn, #451 withdrawn, #452 withdrawn, #453 withdrawn |
| 433 | open | Read and write PRC, the model inside a 3D PDF | none |
| 434 | open | Read and write QIF: the part, its requirements and the results | #462 open, #471 open, #472 open, #475 open |
| 435 | open | Read composite plies, their order and fibre directions from STEP | #457 open, #463 open |
| 436 | open | Track STEP AP242, PMI, JT, PRC and QIF | #439 landed on main, #448 withdrawn, #449 withdrawn, #460 open, #446 landed on main, #494 open, #498 landed on main, #469 open, #474 open, #501 landed on main, #520 landed on main, #527 open, #462 open, #471 open, #472 open, #475 open, #536 open, #537 open, #470 open, #539 open |
| 521 | open | A pin tilted in its bore: `contact` takes 0.2 to 1 s, and an overlap of 0.001 mm is answered as 0 to 15 mm | #530 open |
| 522 | open | Take over the tolerance chain maths: a chain of placements with a proved range, and `erfc` and `ln_gamma` | #533 open, #534 open |
| 523 | open | Say how a gap changes under a small motion, and name every place that is nearest | #540 open |
| 524 | open | Find the first contact of two bodies along a motion, proved for the whole way | #543 open |
| 525 | open | Build a datum system from an ordered list of planes, axes and points, and say which motions it leaves free | #532 open |
| 526 | open | Track what tolerance analysis needs from the kernel | #530 open, #532 open, #533 open, #534 open, #540 open, #543 open |

scx has no assembly mates, sketches or harness types. Maintainer decisions for scx are in the comments of `issues/scx/436.md`. JT and PRC are not planned there for now.

## Measured with 0.71.0 on 2026-12-24 (own small files and the 17 public NIST AP242 files)

- 31 of 362 tolerances in the NIST files came in, 23 of them complete. Newer pull requests change this, so take the numbers as a starting point only.
- Drawn PMI: neither read nor written. The 17 files hold 900 annotations, 800 with a drawing, 149 view models and 131 cameras.
- The writer produced Edition 1 (2014). Edition 3 or 4 is in 36562 and its pull request.
- External part files were not followed. `.stpZ` was refused. Part number, revision and text attributes were lost on a normal insert.
- User attributes with a unit and thermal expansion of a material were dropped.
- A mesh named as an alternative shape came in as a second body, so the mass doubled.
- No public CAx-IF practice was found for sketches and construction history, additive manufacturing, harness, requirements, machining or shape quality. Kinematics was found for the Domain Model XML only.
