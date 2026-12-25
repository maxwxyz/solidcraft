Continuity Analysis: measure the seam between two surface bodies before Stitch

### What are you trying to do

I build a shape from several surfaces. Before I stitch them, I want to know which seam is good enough and which one needs work: is there a gap, do the surfaces meet at an angle, does the curvature jump?

Continuity Analysis answers this only inside one body. For two separate surfaces I have to stitch first and look afterwards. If the gap is too large to stitch, I get no number at all.

### Where it stands

Read on `main` at `0b976da3bc`, not run:

- [`inspect.continuity`](https://github.com/tangency-labs/solidcraft/blob/0b976da3bc2406ccde5b057f049805e1a13a8ab6/crates/engine/src/cmd/surface_analysis.rs#L123) measures gap, angle, curvature jump and two further orders on each edge **of a body**.
- An edge pick that fits two bodies is refused: "`edges` matches edges of more than one body: name the `body` to analyse" ([line 1637](https://github.com/tangency-labs/solidcraft/blob/0b976da3bc2406ccde5b057f049805e1a13a8ab6/crates/engine/src/cmd/surface_analysis.rs#L1637)). With the body named, the free edge has only one face, so there is no second side to compare.
- The measurement itself is in [`seam_diagnostics`](https://github.com/tangency-labs/solidcraft/blob/0b976da3bc2406ccde5b057f049805e1a13a8ab6/crates/kernel-solidcore/src/continuity.rs#L168), which takes one body.

### How you imagine it working

The same tool, the same colours, the same table. One more way to pick:

1. Start **Continuity Analysis** and pick two surface bodies, or one free edge of each.
2. The tool finds the parts of the free edges that lie along each other, within a search distance that is shown and can be changed.
3. Each part is coloured and listed like a seam inside a body: gap, angle, curvature jump, reached order, and where the worst spot is.
4. Parts of an edge without a partner are listed as **open**, with their length. They never count as a pass.
5. The model doesn't change. Stitch stays a separate step.

Proposal for the command. Without `between` nothing changes:

```json
{"command": "inspect.continuity", "params": {
  "between": ["Side", "Top"], "search_mm": 0.5}}
```

### How to check

Sheet A is the line (0,0) to (20,0) extruded by 8 mm. Sheet B starts at (20,0), so the seam is the 8 mm long edge at x = 20.

| Sheet B | Gap | Angle | Curvature jump | Order |
|---|---:|---:|---:|---|
| line to (32,0) | 0 mm | 0° | 0 | G4 |
| the same, moved by 0.02 mm across the sheet | 0.02 mm | 0° | 0 | none, gap |
| the same, turned by 1.5° about the seam | 0 mm | 1.5° | 0 | G0 |
| tangent arc ⌀20 | 0 mm | 0° | 0.1 1/mm | G1 |
| line to (32,0), only 5 mm high | 0 mm | 0° | 0 | G4 over 5 mm, 3 mm open |

- [ ] The five rows give these values with the default tolerances.
- [ ] After Stitch, the analysis inside the new body gives the same numbers for rows 1, 3 and 4.
- [ ] Two edges that cross at one point only are not reported as a seam.
- [ ] The order of the two bodies doesn't change the numbers.
- [ ] A mesh body is refused with a message.
- [ ] The result is the same from the window, a script and an agent.

### Where the work goes

- **Kernel:** find the parts of two free edges that run along each other, and measure a seam whose two sides belong to different bodies. It should be the same measurement as today, so there is one definition of gap, angle and curvature jump. #36297 already lists a shared continuity report.
- **App:** picking, the search distance and the list.

### Related

Follow-up to #770, whose scope is on `main`. Useful for #36287, #38491 and #23996, which all discuss seams. No open issue or pull request was found for this case.
