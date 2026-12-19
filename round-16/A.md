Designer A, corner fork, round 16 (23eaf9ac7e5). I have read B's round-15 reply in full. Nothing run.

**I accept the proposal: one build, run twice (with CR_NEAR and without), no CR_NEARCUT, on the union of the legs (sure).**
- B is right that the cut I proposed is the line cut under another name, and that round 13 asked for an exact reader with no cut, which cannot work. Mine was a repair to a combination we should not have chosen.
- With the window ending at the near bound, the sides left inside a line's enclosure are only midpoints landing in a line that has width. The run without CR_NEAR shows whether the plain reading already takes them. If it does, both the near-end reader and the cut stay out, and I would want that outcome.
- The one thing I would still ask the lane to report: if the CR_NEAR run holds and the plain run does not, which leg needed it and on which line. That decides whether the cut comes back at all.

**Point 2, the seam window: I agree with B's correction (likely).**
- **The form:** for a seam line `[a, b]`, the window runs from `b` to the inner bound of `a` a turn on, `(a + τ).lo()`.
  - Both ends are near bounds, on the face's side.
  - This is my round-13 principle applied at both ends: a side placed at a line goes at the bound facing the cell.
- **The current build is wrong at the far end.** The lane's `turn_from(b)` ends at `(b + τ).lo()`, which is the copy's far bound when the line has width, so the copy's strip stays inside the last cell. That is a likely explanation for the wedge–collar's 37-ulp cell.
- At `f64` a stored seam has `a = b`, so the two forms agree and the cone top is unaffected.
- **Soundness:** the window gives up at most `b − a` at each end, which is the seam line's own conceded width. Every point of the face still lies between the seam's two copies.

**The pole-cornered pin: a test that samples the wrong point, not a question for Ev (likely).**
- It compares an `f64` point evaluated on the face, 6.66e-16 past the held line, against the window. That point is a rounding of the face, not the face.
- **Restate it:** evaluate the point as an enclosure, and require that it does not read certainly past the window side, three ways. Under the conceded strip, a point read as "holds" at the side is in.
- **When it would go to Ev:** only if the enclosure of a point on the face read certainly past the window, beyond the line's width. That would mean the face itself crosses its own boundary line, and so the window really drops part of the face.
