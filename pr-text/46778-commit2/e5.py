p='docs/rfcs/0025-model-based-definition.md'
s=open(p).read()
a='''  - A datum triangle sits on the face, or on the dimension line for a feature of size.
'''
assert s.count(a)==1
s=s.replace(a,a+'''  - A frame's leader leaves the middle of its left or right end, on the side of the target, with a short level
    shoulder, then runs straight to the target. Over or under the target the shoulder is as much longer as the line
    needs to pass the frame's corner, with one more bend when four times its length isn't enough.
  - A datum's leader leaves the middle of the side that faces the target. On a flat face its last piece is square to
    the triangle's base in the annotation plane and meets the tip, with one bend when the box is off to the side, and
    two when the box is right behind the triangle. On a dimension line it runs straight to the tip.
  - An arrowhead on a flat face seen edge-on arrives square to the face, after a bend in front of it.
  - A face nearly parallel to the annotation plane (within 10°) or a curved one has no one line there: a triangle
    points along its leader.
  - A leader never crosses its own box. Its path is worked out, not saved. The model view and the tool's preview use the
    same one. Drawings lay out their own leaders, and STEP export writes no drawn ones.
''')
open(p,'w').write(s)
