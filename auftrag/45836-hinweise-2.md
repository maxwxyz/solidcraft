# Kommentar 8275004786 von bherbruck zu PR 45836

@maxwxyz The geometry side is read and run too, and it does what it says. We ran Repair Part on 207 damaged parts of about 40, 100 and 400 mm on this branch and on today's `main`. Lids, sheets beside and inside a part, and voids with the part's top missing all come out with the right volume, and the repair names a face every time it leaves one out. Nothing that `main` repairs comes out worse. A cylinder's missing flat cap is patched with a dome, but `main` does that too, so it is not for this pull request.

One thing is left, and it fits in the push you are making now.

**A solid inside an open box becomes a void, and the repair doesn't say so.** The 05:52 comment asks for a warning when it can't be told whether an inner shell is a void. This is the other case: it is told, and it may be the wrong answer.

1. Make a box of 20 × 20 × 10 mm and take its top off.
2. Put a whole solid of 10 × 10 × 6 mm inside it, in the same body, so that its faces point outwards like those of any solid.
3. Repair Part with Patch holes.

`main` refuses this. Here it closes with the solid cut out of the part as a void (3400 mm³ for these sizes), and no message. We ran 24 parts of this kind: the 15 that only miss the top had no message at all, and the 9 with a loose lid named only the lid.

Making it a void is a fair choice, because a file can also carry a void that is turned the wrong way round. So please keep the result and say it in the warning of the Repair step, for example: "1 solid inside the part was made a void. Its faces pointed outwards." It is only meant for a shell that was closed before the repair (the ones `sewn` sets aside) and faced outwards there. A void that missed a face and was patched needs no message, and neither does one that already faced inwards.

A test for the part above with the message, and one for the box with a real void without it, is enough. If you'd rather have us add it, say so here and we will.
