# FreeCAD import: a moved face in a compound warns about free curves that the file does not have

Tested: SolidCraft main `f449fcde2c4ec4530a1701a06ad0ee1f0ab98b9c`, command line, Linux. Not searched for an existing issue on GitHub.

## Steps

1. Make a FreeCAD file with a compound of one flat face that was moved after it was made. In FreeCAD 26.3's Python console:

   ```python
   import Part
   face = Part.makeBox(10, 20, 30).Faces[0].copy()
   face.translate(FreeCAD.Vector(5, 0, 0))
   doc = FreeCAD.newDocument("Moved")
   doc.addObject("Part::Feature", "Moved").Shape = Part.Compound([face])
   doc.recompute()
   doc.saveAs("moved.FCStd")
   ```

2. Open `moved.FCStd` in SolidCraft.

## Result

The face comes in, with the warning "4 free curve(s) not imported: curves that belong to no face or edge can't be imported yet". The file holds no curve but the four edges of the face.

Without the compound (the moved face alone), or with a face that was not moved, there is no warning. Six faces of a box, five of them moved, warn about 20 curves.

## Expected

No warning: nothing of the file is missing.
