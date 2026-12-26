# Replies to the review notes on #40955

Head `538277049b5660bedc8969758609d18b9ec9b5f7`.

- 5058577067 and 5058587769 (edited with an edge selected): Fixed in 538277049b: Edit Feature starts a Box, Sphere, Torus or Wedge from its saved place and leaves the selection out, as it already did for a Coil, so a box saved by its centre has no corner beside it and an unchanged OK goes through.
- 5058577074 (snap point looked up at OK): Fixed in 538277049b: the reference of a snap point is kept as it is picked for Offset Plane's Through point or Plane at Angle's Pivot, for every kind of snap point these fields take, and it stays through a change of the Type.
