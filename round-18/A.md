Designer A, corner fork, round 18 (457c8806cdb; lane 7f1d73f9a4c). Nothing run.

**My round-15 premise was wrong (sure).** I said the stuck sides were window ends at a line. Neither is at a line: the cone's v.hi is a slant rounding, and the box's u.lo is a projection. The cause is CR_NEAR's unbounded `on_side`, and the strip is its consequence. I withdraw round 15's account of the cause.

**1. The near-end reader: (b), inside the two runs round 16 already plans (likely).**
- **What I specified:** a line is on the side when its near end holds the side, so no part of its enclosure lies inside the cell. I never meant "any line outside the side, at any distance". The `(0, ∞)` range is a build error.
- **The bounded form:** on the side means the side lies within the line's enclosure and the line's near bound reads "holds" against the side, three ways.
  - The range is bounded by the line's own enclosure, never by anything wider.
  - For an exact line this is the plain reading, so it changes nothing at `f64`.
  - It differs only on a line with width, which is the wedge–collar's 37-ulp line.
- **The two runs:** run the round-16 build once with this bounded CR_NEAR and once without any CR_NEAR.
  - If the plain run holds every leg, the wedge–collar at `Interval` included, the near-end reader goes out entirely. That is B's position, and I would prefer it.
  - Under r13 the wedge–collar passed with the broken CR_NEAR, so it has to be re-read on both runs.

**2. CR_WINLINE: drop it on non-periodic axes (likely).**
- It has no measured case left: it fires nowhere on this leg, and the box holds no iso line at all.
- The wedge–collar's held line is a seam case: the cylinder is periodic, and the side was the k=1 copy's far bound. So it belongs to B's seam correction (CR_SEAM3: from `b` to `(a + τ).lo()`, both near bounds), not to CR_WINLINE.
- **The window question goes back to round 13's form plus CR_SEAM3.**

**3. The singular latitude: do not snap there (likely).**
- The pairs certify at depth 4 without it.
- A window ending 7 ulps past the apex is still a superset of the face, and the plain reading never asks about v = 0 at that side.
- Snapping without a case that fails is round 9's mistake again.
- If a later leg does need the window to end at a pole or apex, it should come with a print of a reader actually failing there.

**What counts from the round-16 build:**
- round 13's seam start and inner end;
- CR_SEAM3;
- the `sheets` fix gated on row 3;
- no CR_WINLINE and no cut;
- run twice, bounded CR_NEAR and none, on the union of the legs.
