# A picked snap point is saved on another part when points of two parts lie at the same place

When a tool asks for a point, hovering an edge shows its snap points: ends, middle, centre. If points of two parts lie at exactly the same place, hovering the other part after the pick changes what is saved. The dialog still shows the part you picked.

## Steps

1. Add a parameter `l` = 40 mm.
2. Make a box `Box`, `l` × 30 × 20 mm, with its corner at the origin.
3. Make a box `Block`, 10 × 10 × 10 mm, as a new body with its corner at (20, 0, 20). That corner lies exactly on the middle of the top front edge of `Box`.
4. Select the YZ plane and start Offset Plane. Click the **Through point** field.
5. Click the corner of `Block` at (20, 0, 20). The field shows `Block`.
6. Move the pointer over the top front edge of `Box`, near its left end. Do not click.
7. Press OK.
8. Change `l` to 80 mm.

## Expected

The plane stays on the corner of `Block`, at x = 20 mm.

## Actual

The plane moves to x = 40 mm, the new middle of the edge of `Box`. It was saved with the middle of that edge, not with the corner of `Block`.

It also happens the other way round: a picked middle of an edge of `Box` can be saved as the centre of a round rim of another part, if that centre lies at the same place.

## Checked

`main` at `4efe8b2fa3957bf4761e2c17528b13120de29fd2`, release 0.80.0, built on Linux with the `ci` profile. Steps 4 to 8 were run in the app.
