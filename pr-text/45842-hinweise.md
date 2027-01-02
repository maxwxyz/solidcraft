# Answers to the review notes of 45842

All 19 notes were checked against the code at c782f7bfee. The changes are in one commit on top of it, @@SHA@@.

## Major

**5118062532**: Fixed. Break Link restores only the functions this design had, by their ids. The functions copied with the parts inside the linked design stay, with their fit, budget and annotations.

**5118062551**: Fixed. When the datums of a compartment change, each modifier stays with its letter. A datum that comes in has none, and the modifier of one that goes is dropped. Replacing one single datum by another keeps the modifier of the compartment, as on main.

**5118062574**: Fixed. A number or a sum without a unit, such as `0.1 + 0.1`, keeps its size when the unit of the design changes. It uses the same check as `length_input::carried`. An expression with its own unit stays as typed.

**5118062519**: Fixed. A suggestion now gives the face to the annotation commands by body and index, with the point where the leader ends beside it. `annotation.datum.add` and `annotation.frame.add` take `{body, index, point}` for that. So faces of two parts that touch, flat or round, get their own annotations.

**5118062521**: Fixed. A suggested frame lists the functions its datums come from in `datums_from`, and `accept` has to give that back. When they are others by then, nothing is made, the issue `datums_changed` says which datums it would name now, and the remedy `datums` takes them. The panel keeps what was shown when the suggestion was ticked.

**5118062566**: Fixed. A picked face that is gone keeps its reference. The panel names the function, OK waits, and Use Picked Faces gives it another face. Renamed bodies are still followed, and undo finds the first face again.

## Minor

**5118062506**: Done. The new `attribution/pending/pmi-from-faces.md` has a row for `common-datum.json` and one for `pmi-from-faces.json`, which was missing too.

**5118062512**: Fixed. A function belongs to the component its faces are in. Moving the feature or the body to another component takes the function along, with its fit, budget and annotations, and it can be changed there.

**5118062514**: Fixed. The path to the first placement of a component is saved as an empty path, so one face has one function however it is given. Other placements keep their path and can have a function of their own.

**5118062524**: Fixed. A datum or frame that goes on a diameter the model has is planned on the plane of that diameter. The plane the suggestion shows, its place and the saved annotation now agree.

**5118062527**: Fixed. After Extract to File, a face that one function had through two placements is there once. When two functions are left with one face, the first one goes into the file, the other one is left out of it and named in the notices.

**5118062530**: Fixed. After Break Link a function belongs to the component its own faces are in. The face it works with has no say. A function whose faces are in several components stays where it was as long as one of its faces is there, and a change to it then names the face that is elsewhere. Writing the test showed one more fault, also fixed: a face of a part inside a linked design that was picked without a path was lost by Break Link, with its function or its datum.

**5118062537**: Fixed. The comparison with the linked XML reads the whole compartment. `A-D` in the STEP file against `A` in the XML is a difference, and so is a modifier on any datum of a common datum.

**5118062543**: Fixed. PMI from Faces is now the last row of the list, so the commands of the pen wheel keep their places and it is behind More. In the menu it stays in Inspect, beside Add Note Here.

**5118062558**: Fixed. A face clicked on a further placement is sent with the body of the part and the path to that placement. It is found again there after a change.

**5118062580**: Fixed. The panel also asks again when the model was evaluated anew for the same design.

**5118062589**: Fixed. Move is off as long as the view doesn't show the annotation. When a suggestion is unticked or can't be shown any more, placing it ends and a click picks a face again.

**5118062594**: Fixed. The id of a function is recognised like the one of a measurement, so the reflections set for a picture stay. Any other id still counts as a change.

**5118062600**: Fixed. A contact is taken at the point of its plane or axis that is nearest the centre of the part. The count no longer depends on which point of the plane or axis is given, and the threshold is the same as before.

## PR text: sentences that change

**PMI from Faces**

- Old: "Load, fit with its reason, and tolerance budget belong to the function. **Use Picked Faces** moves the function to other faces and keeps them."
  New: "Load, fit with its reason, and tolerance budget belong to the function. **Use Picked Faces** moves the function to other faces and keeps them. When a body moves to another component, its functions go along."
- Old: "There is no new button in the ribbon."
  New: "There is no new button in the ribbon, and the commands of the pen wheel keep their places."

**Suggestions**

- Old: "It never shortens the datums without asking. The same goes for a datum letter that another feature got in the meantime."
  New: "It never shortens the datums without asking, also when a function was taken away after you checked the position. The same goes for a datum letter that another feature got in the meantime."

**Common datum**

- Add at the end: "When you change the datums of a compartment, each modifier stays with its letter."

**For scripts**

- Add: "A suggested frame lists in `datums_from` the functions its datums come from. `annotation.suggest.accept` takes them back and changes nothing when they are others by then."
- Add: "`annotation.datum.add` and `annotation.frame.add` also take a curved face by body and index, with the `point` where the leader ends."

**Rationale**

- Old: "When the design changes while the panel is open, the face is found again by its saved name."
  New: "When the design changes while the panel is open, the face is found again by its saved name. When it is gone, the panel says so and waits until you pick another one."
- Add: "Break Link also loses no annotation or function any more that is on a part inside the linked design and was picked without a path. The functions need this, and the annotations use the same code."
