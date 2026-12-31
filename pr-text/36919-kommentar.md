Result of a first try at opening a design for viewing, with the exact geometry left in the file's stored bytes until something needs it.

It saves nothing when a design is opened, in none of the five designs measured. Medians on 4 cores without a graphics card, from the start until the display is ready:

| design | in full, time / memory | for viewing, time / memory |
|---|---|---|
| 1,936 placements of one part | 647 ms / 1,015 MB | 630 ms / 1,010 MB |
| `bench-agent`, 1,280 bodies | 3,923 ms / 614 MB | 4,092 ms / 618 MB |
| one part with 600 different bodies, 1,800 steps | 12,758 ms / 1,771 MB | 13,474 ms / 1,797 MB |
| one dense solid, 576 free-form holes with rounds | 4,187 ms / 284 MB | 4,725 ms / 335 MB |
| STEP assembly, 512 parts, six levels | 2,077 ms / 204 MB | 2,099 ms / 211 MB |

Both columns were measured before the shared bodies described at the end were finished. With them, `bench-agent` now opens in full with 388 MB and the part with 600 bodies with 1,591 MB.

The spread is up to 12 percent, so most of these differences mean nothing. The dense solid is the exception: viewing it is slower and takes more memory. The one gain was in the STEP assembly after the first exact pick, 250 MB instead of 335 MB, and that pick took 322 ms instead of 145 ms.

The reason is that opening decodes every stored shape once to check it, and then meshes it again to draw it. Leaving the exact geometry out can only pay off after two other changes:

1. The display is saved in the file, so that drawing needs no exact geometry.
2. A stored shape is checked when it is first used, not when the file is opened.

Both change the file format or what opening promises, so they need a decision here first. Until then this part is set aside. What the measurements did show is that every step of the timeline kept its own copy of every body. That is a change of its own, independent of viewing, and saves 34 to 66 percent in the two designs with a long timeline.
