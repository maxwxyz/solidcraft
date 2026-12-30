Title: Paste New of an assembly with a component pattern leaves extra copies on top of the pattern's own

### What happened

Paste New makes an independent copy of a component. When the component is an assembly with a component pattern in it, the copy has too many parts: each copy the pattern made is there twice, at the same place. You don't see it, because the two lie inside each other, but the parts list counts them.

### Steps

1. Make a component **Unit** and in it a component **Pin** with a cylinder of radius 2 and height 10 mm at X = 10, Y = 10.
2. With **Unit** active, pattern **Pin** with a rectangular component pattern: 3 along X, 30 mm apart.
3. Activate the top level, copy **Unit** and choose **Paste New**. As a command: `component.paste_new` for that component.
4. Run `assembly.bom`.

### Expected

The new Unit has 3 pins at X offsets 0, 30 and 60 mm, like the original.

### Actual

It has 5: at 0, 30, 60, 30 and 60 mm. The parts list says 3 for **Pin** and 5 for **Pin (2)**. The original stays right.

| Pattern | Original | After Paste New |
|---|---|---|
| Rectangular, 3 | 3 | 5 |
| Circular, 3 | 3 | 5 |

So a pattern of n seems to give 2n - 1: the placements are copied and the copied pattern makes its own again. That is a guess from the numbers.

### Tested

Linux, `main` at `4ef038ed4f`, through the engine's commands in a test. Not tried by hand in the window, nor on Windows or macOS.
