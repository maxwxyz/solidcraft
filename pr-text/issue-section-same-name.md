Title: Section Analysis: two cuts can both be called "Section 1" in the browser

### What happened

A cut made by a command and a cut saved in the Section Analysis window can get the same name. The browser's Analysis folder then shows "Section 1" twice, and only trying the eyes tells which row is which cut.

### Steps

1. Preferences › Interface › **Show viewport section status** off, so that the Section button adds a cut.
2. Make a box of 60 × 36 × 30 mm.
3. Run `inspect.section` with `{"plane":"XY","at":22}`. The browser lists **Section 1**.
4. Select the YZ plane, start **Section Analysis**, enter -20 mm for **Distance** and press **Save**.

### Expected

The second cut gets a name that is not on show yet, such as **Section 2**.

### Actual

Both rows are called **Section 1**. The planes themselves are told apart: `inspect.section` lists them with the ids 1 and 2.

A cut that is not saved is named after its plane number, which is 1 here. It looks as if the window names a saved cut by the names of the saved cuts alone and does not look at the ones that are not saved. I have not followed that part in the code.

### Tested

Linux, software graphics, `main` at `838ec51f49` (shows v0.77.0). Not tried on Windows or macOS.

Picture: `pr-text/issue-section-same-name/two-rows-section-1.png`
