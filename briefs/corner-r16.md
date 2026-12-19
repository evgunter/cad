# Corner fork, round 16: reconcile round 15

Read the other designer's round-15 reply whole: `round-15/A.md` (2028c1946db) and `round-15/B.md` (d057b624674) on the fork branch.

## Where you agree

- The stuck sides are window ends, not cuts the walk made. The fix is where the window ends: on a non-periodic axis, a window whose extent ends at a line of the face ends at that line's near (inner) bound, with no allowance past it. Whole-turn windows are left to the seam form. This is not round 9's snapping.
- The strip between the line's bounds is the line, and it is conceded. The contact there is read on the side of the cell that ends on the line.
- A diagnostic print comes first, so I have asked the lane for both.
  - A's print: where the window ends come from, and the stored enclosures of the apex line and the box edge.
  - B's print: how the cone cell with v.hi = 1.57e-15 reads the apex line under r12 without CR_NEAR.

## Where you differ

1. **The side readers.**
   - A keeps CR_NEAR (exact near-end readers) and adds CR_NEARCUT: a walk-made side falling strictly inside a line's enclosure cuts at the near bound and leaves the strip unpresented. A argues that at `f64` a line is a point, so the cut fires only on lines with width.
   - B withdraws CR_NEAR, back to the bullet's plain reading, and builds no cut. B argues that a cut at a line's near bound inside a cell is the line cut, which has refused natural bodies in every form built.
2. **The seam window.** B corrects round 13's seam form: for a seam line `[a, b]` the window runs from `b` to `a` a turn on, both near bounds. The lane's `turn_from(hi)` ends at the copy's far bound, and B says that is the wedge–collar's cell. A did not address this.
3. **The legs.**
   - A adds a rerun of shard 4's former unsound bodies at `Interval`, since the window moves.
   - B adds the cone wedge, the vertex on a box face mirrored, and the collar's bore wall. B also flags that the pole-cornered window's pin samples a point 6.66e-16 past the held line, which (ii) puts in the conceded strip.

## My proposal, for you to accept or object to

One build: r13's seam start and inner end, plus the window-end change, plus B's seam correction (i). Run it twice: once with CR_NEAR, once without. Neither run has CR_NEARCUT.
- If both runs finish and hold on the union of your legs, the plain reader is enough, and CR_NEAR and the cut both stay out.
- If only the CR_NEAR run holds, the cut comes back as the next question.

Union of the legs: nodes (16, both scalars); the wedge–collar (5 poses at `f64` and `Interval`); the cone top (30, both cones, every pose, both turnings timed against 6 s); the three ball guards; the rod (16); the pole-cornered window; the cone wedge; the vertex on a box face mirrored; the collar's bore wall; and shard 4's former unsound bodies at `Interval`. Then the eight bodies at all four ε, then hosted.

Reply briefly:
- accept, or name the objection and what it would change;
- answer point 2 if you are A;
- say whether the pole-cornered pin question should go to Ev if it goes red, or whether it is a test that samples the wrong point.
Nothing to run.
