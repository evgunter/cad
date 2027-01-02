# Cause C: a cross hole in a cone, printed to 8 digits

Read and run on main at 7d28a42b12c (PRs 11562, 11743, 12458 and 12479 are in), ε 1e-9
unless said. Nothing here is a fix.

**The cause is the hole's own seam against the hole's rim, and no corner is involved.**
Where the rim is one closed edge, import opens its curve at the printed vertex, before any
vertex is built. Then it moves that vertex along the rim, to where the hole's seam meets the
cone. The curve still starts at the old place, so the edge starts off its own vertex.

## 1. Do they still refuse?

Yes. The exhibit (`cross-hole-8-digits.step`) refuses, and so do 53 of 56 fresh files.

The draw (`probes/cc_make.rs`, ids 0 to 55) is a cone of radius 1 and height 3, turned off
the axes, with a hole of radius 0.05 to 0.2 through it. In half of them one rim of
the hole crosses the cone's seam. `probes/cut.py` cuts the files to 8 digits and declares 1e-6.

| Files that read, of 56 | 1.37e-12 | 1e-9 | 1e-8 | 1e-7 | 1e-6 |
|---|---|---|---|---|---|
| full print | not run | 56 | not run | not run | not run |
| 8 digits | 0 | **3** | 18 | 56 | 56 |

At 1e-9 all 53 refuse in the same words as the exhibit: "the start-endpoint residual at sample 0", 38
past the band and 15 inside it.

## 2. Which edge, which reading, which two statements?

- **Edge**: in all 53, and in the exhibit (#1359), a closed rim of the hole, where the
  cone and the cylinder meet. It is never a piece of the cone's seam.
- **Reading**: `EndpointStart`, the distance from the curve's start to the edge's start vertex.
- **The two statements**, both in `crates/step-import/src/build.rs`:
  1. The rim's curve starts where the *printed vertex* stands on it. `opened` (2480) cuts the marched
     loop there (or at a knot within ε/16) when the curve is chosen. `params` (5270) later takes the
     loop's own domain as it is, and does not look at the built vertex.
  2. The rim's vertex is where the *hole's seam* meets the cone. `build_vertices` (4280) foots
     the vertex at the seam's other end, builds the seam's line through that, and `rooted`
     (4738) puts the rim's vertex where this line meets the cone.

  The print rounds the two ends of the seam separately, so the line through one misses the
  other. Over the 56 files the curve starts 3e-10 to 7e-8 m from a vertex so moved, 1.6e-8 m in
  the middle. The exhibit has 3.8e-9 m.

An open edge does not have this: `params` reads its ends off the built vertices and cuts there.
A circular rim is not cut beforehand either.

**Shown by these runs:**

| Run on the 8-digit files, 1e-9 | Read |
|---|---|
| as they are | 3 of 56 |
| the loop cut again at its built vertex (`probes/trace-and-recut.diff`, `CC_FIX`) | **56 of 56**, and the exhibit |
| the same bodies with the hole's wall in two halves, so that no rim is closed | 56 of 56 |
| the rim's vertex given the smallest id, one closed rim (28 files) | 28 of 28, and the exhibit |
| the same, two closed rims (28 files) | 2 of 28 |

With the loop cut again, all 56 read at 1.37e-12 and at 1e-8 too.

**The suspicion was half right.** A seam does tie two vertices that are placed apart,
but it is the hole's seam. The pieces of the cone's seam do no harm: the vertices at their far ends are
placed on them, and every edge there is open or a circle, so it follows its vertex. This is
the order of `a-seam-vertex-is-footed-by-the-files-order`: whichever end of the seam is met
first stays, and the other moves. With one closed rim the file's numbering alone decides
whether it reads. With two, one rim's vertex always moves, and no order helps.

## 3. Is there a corner of more than three surfaces?

No, in none of them. By `probes/corners.py`, in the exhibit and the 56 files every vertex is on two
surfaces, or on one (the cone's apex). None is even on three.

## What this says of the tracker

- `a-corner-of-four-faces-printed-coarser-than-eps-has-no-point` should lose its
  paragraph on cause C. Its own ten wedges are another matter, and I did not run them.
- Cause C is the row `a-loop-cut-at-a-knot-ends-past-eps-of-a-vertex-its-seam-carries-over`, reached
  with no knot: all 53 refusals, and the exhibit. A cut at a knot is at most ε/16 (6e-11 m) from the foot, and
  each of these starts more than 1e-9 m from its vertex. So the row is wider than its
  title and its "three things at once": a coarse print needs only the seam. Of
  its two closings, opening the loop after its vertex is built is what the probe does, and all 56 read.
  Cutting at the loop's own start would not close these, since that is the cut they have.
  The probe has no rule for a knot beside the cut, which the row's short spans need, and I did not run the row's 8 files.
- By reading, nothing in it is special to a cone: any
  closed rim that is marched, on a wall with a seam that ends at the rim, goes the same way.
  I did not draw another pair.

## Not covered

- The 102 files themselves are not in the repository. I have their one exhibit, and the same kind drawn
  afresh, so that all 102 are this cause is likely and not shown. Theirs also had slanted,
  stepped and spline-cut bases.
- The recut is a probe: I ran no test suite with it, and looked only at whether the files read.

## Files

At 1e-9, in `exhibits/`: `c4-one-rim-8-digits.step` and `c5-two-rims-8-digits.step` refuse.
`cross-hole-8-digits-rim-vertex-first.step` is the exhibit with #7 and #707 exchanged, and reads.
The exhibit itself is `review/PR-11932/sound-cones/cross-hole-8-digits.step` on
`importgate/review-two-bands`.
