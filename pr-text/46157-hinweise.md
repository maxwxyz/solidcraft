# Antworten zu den Hinweisen auf 46157

Commit: `89fce481927dc03b8ef008c96bdc49b08064c96e`, ein Commit direkt auf `570a3ed740573b8e2ba979e141c07451e86637a7`.

## Antwort je ID

### 5118381327
Added: `attribution/pending/45633-place-surface-on-part.md` has the exact row (author, source, licence) for this catalog.

### 5118381330
Right: a frame with a key an older release does not know makes the whole `render` section unreadable there, and that section is left out as one piece. The note now says so, and that the section goes back into the file when it is saved.

### 5118381335
Done: `cad_geom::texture_frame::direction` gives the direction between two picked points and refuses two equal points or a length that is not finite. The command only calls it.

### 5118381339
Fixed. A request that asks for nothing returns the saved frame before anything is rebuilt. For every other edit, a side whose length only rounding took past 0.001 or 1000000 mm is put back inside the range, when the frame is laid and when it is carried with its part (`TextureFrame::settled`). The engine test uses your frame on two placements: the empty request changes nothing, 19 turns in a row are accepted, and both are drawn. 1000001 mm is still refused.

### 5118381342
Fixed. The window keeps the exact length behind the text it wrote in each field. Typing V leaves U at its saved length, also in inches, and a length derived by Keep proportions is not rounded to its text either. Test: a design in inches with U = 30 mm, V typed as 2 in, U saved as 30 mm.

### 5118381346
Fixed. While the values give no placement, the arrows, the marker and the ring stay at the last placement there was, so the same drag can be pulled back. The refused placement is not drawn in the live picture and OK still refuses it. Test: U pulled past the 128 repeats and back without releasing.

### 5118381350
Done: the ring takes its reach from the engine's `repeat_mm`. The length is no longer computed in the app.

### 5118381351
Fixed for the button and for the command: both open the window through one function, which leaves an open result or comparison and returns to the product. Whether Live is paused stays as it was. Test for both ways in.

### 5118381352
Fixed. The placed surface is drawn only in the shot the window was opened for. In another shot the outline and the handles are not shown either and a click picks nothing for it; back in the first shot they are there again. Test with two shots.

### 5118381355
Fixed with a temporary preview. When the window opens while Live is paused, Live draws the picture for the placement, and the setting stays paused. When the window closes it draws what is saved once more, so that no picture of a cancelled placement stays, and is held again. If the model preview was shown before, it comes back. Pressing Pause or Resume in between is respected.

### 5118381357
Fixed. A picture now keeps the scene, the camera and the image shape it was asked for with. While a surface is placed it is used only if all of these are those of this moment; only the surface settings may differ. Otherwise the model is shown until the new picture is there, so what is picked is what is seen. Test: a landscape picture, the output then set to portrait.

### 5118381362
Fixed: Render passes a click on an arrow's stem on to the view, as Design does, before the response is read. Test: a click on the arrow of U moves the origin to the face under it, and U keeps its length.

### 5118381365
Fixed together with 5118381339. `TextureFrame::new` puts a side that rounding took out of the range back inside it. The new test takes both ends of the range along 3,540 directions, lays each again turned, and checks the resulting lengths.

