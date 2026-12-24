**When two walls share an edge, the kernel now compares each wall with the edge, and stops asking whether the two walls' stored copies of it are equal.** Ev agreed to this rule on [PR 10036](https://github.com/evgunter/cad/pull/10036) (2026-12-23). This PR replaces 10036 and is the same rule on main alone. 10036 stood on [PR 10099](https://github.com/evgunter/cad/pull/10099), which is held, and the rule turned out not to need it.

**One thing in 10036 is not here.** Its body said that a curved wall whose first row of control points strays by almost ε is refused. That came from 10099's way of measuring a crease. Here such a wall keeps the class main gives it today, a crease. That class is wrong, and it is no worse than now.

## Why

The body already says that the two walls meet along this edge. Asking again whether two stored lists of numbers are equal can only spoil that answer, because it fails for reasons that have nothing to do with the shape.

- **Over a range.** To certify a document over a range of a parameter, the kernel evaluates it twice, once at a single value and once over the whole range, and certifies only if both runs decide alike. Over a range a coordinate is an interval, and two intervals with equal ends aren't thereby equal numbers. So one run finds one curve, the other finds two, and the loft never certifies.
- **At one value.** Two copies that differ only in their last digit, as in a file, fail in the same way.

## The rule

How two faces meet along an edge (a crease, or a smooth join) is the angle between the directions in which they leave the edge, seen along the edge's own tangent. Each face only has to hold the edge's curve to within the tolerance ε, and that is certified already.

**Why it is right.** Let `C(t)` be the edge and `S` a wall whose copy misses it by `δ(t) = C(t) − S(t, 0)`, with `|δ| ≤ ε`, and let `v` run across the wall, away from the edge.

1. Move the wall by `δ(t)·b(v)`, where `b` falls smoothly from 1 at the edge to 0 further in, with `b(0) = 1` and `b′(0) = 0`.
2. The moved wall lies within ε of the stored one everywhere, and it holds the edge exactly. (Where two walls' breakpoints are taken as one, below, a wall is also slid along the edge by up to ε, so by both it moves less than 2 ε.)
3. Because `b′(0) = 0`, it leaves the edge in the same direction as the stored wall.

So the angle read about the edge is exactly the angle between two walls that hold the edge exactly, each within ε of the one stored. Nothing in this uses how a crease is measured, so it stands without 10099.

**What it follows from.** `[intrinsic.absolute]`: everything is correct "within ε of what it describes". What each wall's copy describes is the edge. The sentences that change are C2's and C7's in `crates/geom-brep/README.md`, as Ev approved them, with two *Not yet* marks added (below).

## What changes for a body

**Read now, and refused or undecided before:**
- A loft whose section moves with a parameter. Both runs now decide alike, building and finishing, over every range the tests try, and the document that showed the bug certifies.
- Two spline walls whose copies of a straight edge differ in the last digit, in weights, in knots or in direction. Along a spline edge, a copy in other knots or weights still has no certificate, so nothing is read along it.
- A wall whose copy ripples along the edge by less than ε. It is a smooth join where its lines across leave the edge square.

**Refused now, and given a class before:**
- An edge that runs on past the end of the wall's side it lies on. Main read it as ending there. No certificate holds such an image.

**No class by design, in two rare cases:**
- One surface split into two walls, with their breakpoints (the places where a wall's polynomial pieces end) within ε of each other but not equal, on a climb of 45° within tens of ε.
- An edge with a run of polynomial pieces each about as long as the tolerance band, where more than 64 pairings of pieces would have to be read.

**At a join's vertex** the same angle is read (new since 10036, below). No test's class changes by it: the bodies built here hold their copies to rounding, and there the two angles agree. A class could change only at a wall whose copy strays.

## Where main had changed under the rule

Main's whole-edge reader was rewritten after 10036 was cut, so this is where a reviewer should read. Everything else in that merge is text.

1. **Arc rims (`rim_cover`, `rim_plane_cover`).** Main's reader now reads two walls that meet along an arc, and ours never did. They keep main's own reading, by themselves, so there two copies are still compared number for number. Over a range, main reads a class at the single value and none over the range, and so does this branch, line for line (`an_arc_rim_in_two_copies_is_not_read_over_a_box` pins it). So it is no regression, and the rule isn't finished there: *Not yet* in C7, and `work/embedsmooth/an-arc-rim-of-two-walls-is-read-off-their-copies-and-not-the-edge.md` (P1).
2. **Whether an edge has a direction (`Regular::about`).** Main's new check measures how far the row runs over one polynomial piece, which would leave every piece shorter than ε without a class. Here it is how far the edge would go at that piece's rate over the edge's whole length. A short piece keeps its direction. Where the curve stands still it is decided to have none. In between, as where a curve slows toward a cusp, the reading is in the band and is refused as that. Two rows hold it.
3. **Pieces whose order isn't decided (`PieceRead::AtOdds`).** Main reads an undecided piece again to record it. One of our pairings can disagree with its neighbours and still read a class by itself, so it has an outcome of its own. The cause named is always the open order, never the pairing's own, which would depend on which wall is read first.
4. **The class at a join's vertex (`class_beside_a_spline` in `edge_join.rs`).** Main added this reader since. C7 says every reading of the class takes this angle, so it does.
5. **Four functions in `dihedral.rs`** (`read_faces`, `classify_faces`, `classify_seam`, `seam_face_reading`) take the edge's direction as an argument, where on 10036 they took 10099's station.
6. **A touch is levered at the farther face's extent**, as main does, and not over 10099's shorter run.

## What is left, each with a row

- **The curved wall whose first row strays**, a crease of 180 ε at degree 2 and 270 ε at degree 3 where the walls part by less than ε. 10099's meter cures it: `work/restfront/a-curved-wall-whose-first-row-strays-by-less-than-eps-reads-a-crease.md`. *Not yet* in C7.
- **A wall that is straight across its first stretch** reads a stray copy as a crease at its sample points: `work/embedsmooth/a-ripple-within-eps-across-a-short-first-span-reads-as-a-lean.md`.
- **A ripple still bends a wall a little at second order**, where its lines across leave the edge at a slant: `work/embedsmooth/a-row-rippling-along-the-edge-bends-its-wall-by-the-ripple-in-its-lines-across.md`.
- **One bound still uses the walls' own normals**: `work/embedsmooth/the-turn-bound-carries-the-stored-charts-normals-not-the-angle-about-the-edge.md`. *Not yet* in C7.
- **One steep surface split at two knots within ε of each other** gets no class: `work/embedsmooth/one-steep-surface-on-two-knots-within-the-band-is-given-no-class.md`.
- **A spline edge whose wall writes it in other knots or weights** has no certified image: `work/embedsmooth/a-spline-edges-copy-in-other-knots-or-weights-is-refused-by-its-image-certificate.md`. *Not yet* in C7.
- **A certificate doesn't say which edge it is of.** One planted from another edge is read as this edge's. The at-rest check of stored images refuses such a body.

**For PR 10099,** a note in `work/restfront/log.md` says what its meter has to read once this is on main.

## What ran

| what | where | on | result |
|---|---|---|---|
| fast tests of `geom`, `geom-core`, `geom-brep`, `topo`, `sweep`, `step-import`, `editor-core`, `mesh`, ε 1e-9 | hosted (51592531732) | `10d9903d92` | 19,921 of 19,921 |
| fast tests of `geom-brep`, `topo`, `sweep`, ε 1e-6 | hosted (51592547241) | `10d9903d92` | 12,983 of 12,983 |
| the same at the least ε, 1.37e-12 | hosted (51592562131) | `10d9903d92` | 12,983 of 12,983 |
| the first row's eight packages again, ε 1e-9 | hosted (51599503881) | `440b9ea242` | still running |
| `geom-brep`, fast, ε 1e-9, 1e-6 and 1.37e-12 | local | `440b9ea242` | 3,768 of 3,768 at each |
| the whole-edge reader's tests, with the two of main's put back | local | `2580dd1c10` | all pass |
| the loft rows with their slow ones, both of the moving loft's (`a_boxed_loft_records_alike_at_every_scalar`), and `a_wall_against_itself_at_its_collapsed_side` | local | `10d9903d92` | 52 of 52 |
| LEVER's scan of 1,080 typed sketches | local | `440b9ea242` | the same as main's `53c87b10a1`, row for row |
| lint of `geom-core`, `geom-brep`, `topo`, `sweep`, `editor-core` | local | `440b9ea242` | clean |
| the repository's gates, whole | local | `2580dd1c10` | all pass |
| slow tests of `topo`, `sweep`, `geom-brep` | hosted | to be sent by the BOXFINISH orchestrator | not run yet |
| the plate tolerance study (`demo-tour certified`), against main | local | | not finished yet |

`10d9903d92` is the merge. The commits after it touch `geom-brep`'s reader, tests, counts and rows, and one test of `geom-core`.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_013QoYWUUT2ArBPwEbJ4dDZ8
