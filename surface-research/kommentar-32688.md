Part 1 of the list is on `main`: #39080 added `diameter` and `arc_length` for a drawn 3D arc. The text above still lists it as missing.

Left here are:

- [x] diameter and arc length on a 3D arc
- [ ] distance from a point to a line
- [ ] distance between two lines, parallel or skew

A small set of numbers for both remaining parts:

| Pick | Distance |
|---|---:|
| point (0, 3, 4) and the X axis | 5 mm |
| line (0,0,0) to (10,0,0) and line (0,3,4) to (10,3,4), parallel | 5 mm |
| line (0,0,0) to (10,0,0) and line (5,−5,7) to (5,5,7), skew | 7 mm |
| the last line turned about its middle by 90°, so that it's parallel to X | 7 mm |

The last two rows are the case that you mention: the value must stay 7 mm while a skew pair becomes parallel.
