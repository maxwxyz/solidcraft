There is a change since the replies above: in the code of `main` (`bbf3c1b300`) a **double-click** on the Extrude arrow turns the direction round, like **Reverse Direction** in the window (`canvas.rs:2042`, from #17402). With Symmetric nothing happens, because there is no direction. In the web app 0.73.0 a double-click turns it round, a second one turns it back, and a single click changes nothing.

So the open question is only whether **one** click should do it. What speaks for each side:

| | One click | Double-click, as today |
|---|---|---|
| Quick to find | yes | hardly, nothing in the view tells you |
| Turned by accident | possible if you press the arrow and let go without pulling | very unlikely |
| Same place as other clicks | #34765 uses a click on a handle to open its value for typing | free |

My suggestion: keep the double-click and say it in the tooltip of the arrow. A click then can open the value for typing, the same in all tools.

Whatever is chosen should hold for all arrows with a direction. Today only Extrude has it on `main`, and #36696 adds it for Rib and Web. Hole, Emboss, Offset Plane, Extend and Fold have a direction too. In tools where the number may be negative, pulling through zero already turns the side.

The list of all tools with their handles is in main-issue.md.
