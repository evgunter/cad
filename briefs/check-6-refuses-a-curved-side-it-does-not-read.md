# Check 6 refuses a cylinder, cone or sphere face whose side it does not read

Common brief: `briefs/implementer-common.md`. Row: `work/scalar/check-6-passes-an-analytic-curved-face-whose-side-it-does-not-read.md` (P1), as it stands on PR 11092's branch (`scalar/check-6-reads-every-curved-faces-side`), which you stack on. Size M. Single FULL review.

**Read with it**: `briefs/check-6-ruling-on-the-survey.md`, which holds for everything but the torus; PR 10817 (a spline face's side is read at a point: `spline_trim::chart_side`), PR 10970 (an unread one refuses, `SplineSideUnread`) and PR 10675 (a loop on a cylinder's wall read unrolled, `loop_winding/turn.rs`).

## Where it stands

A face's sense bit is held against its loops by check 6. On a spline face, a side that is not read refuses. On an analytic curved face it passes, with no finding. PR 11092 takes the torus out of the question: a torus face's loops encode no side, and the torus is counted instead. **You do not touch the torus's arm, `torus_cover.rs` or the closed form's torus reading**: the lane of PR 11092 is reworking them now (`briefs/fix-the-torus-is-claimed-once.md`).

What the survey found besides, over the fast sets of `topo`, `sweep`, `editor-core` and `step-import` (9678 face states of sound bodies, ε 1e-9):

| faces | why the side is not read |
|---|---|
| 12 cylinder | the closed form refuses the ellipse, and the lane's mean width is in band (3e-9 to 8.4e-9 m) |
| 5 cone | the closed form does not read a hyperbola, and a cone has no lane |
| 2 sphere | one loop with a cusp, one whose turn at a pole is in band |

94 sphere faces whose seam region encodes no side, 468 whole spheres and 62 spindle sheets are read as encoding none. The 94 are not sorted yet into lunes and caps.

## Ruled already

- The order is the closed form, then the lane as today, then a reader at a point that stands clear of every edge. A closed form that decides today keeps its answer.
- **One reader, and not a third.** The spline chart's reader (`Sheet`) and the unrolled wall's (`turn.rs`) both exist. Take one of the two for the cylinder and the cone, or make the first general over what a chart has to say. If you find yourself copying the certificate, stop and say why.
- An unread side refuses at every scalar, unless the loops encode none. A `match` names each case that encodes none by what makes it so, and no arm says "the lane was `Unencoded`" and stops there.
- One finding for a curved face whose side is not read: widen `SplineSideUnread`, name and words, so that it is true of any curved face. Its endings stay as they are. No new recourse wording.

## First, ten lines to me before you build

1. How are the hyperbola's and the ellipse's images stored on those 17 faces (which `Pcurve` and `Channel` forms)? Does a row read over an interval give the box over a stretch, and the cut in two?
2. Which of the two readers, and why not the other.
3. The 94 spheres, sorted: which are lunes, which are caps, which are neither. And the two that are left: read, or named as encoding none?
4. What on the suites would still refuse. It has to be nothing that is sound.
5. Does a sphere face have the torus's trouble anywhere: a loop that says no side, though the face has two sides? The census that PR 11092 generalises counts a region of a sphere by its whole boundary (`sphere_region_cover`). What does a cap's or a lune's turned bit hit today?

## Rows

- A body for each kind that is unread today: read, and with its bit turned refused by name (`CurvedSenseInverted`).
- One face of each kind that stays unread, if there is one that can be built: refused by the widened finding. A sound one that encodes none: passes.
- An oracle for free, in a scratch run: over the survey's faces, ask the point reader for every cylinder and cone face that the closed form or the lane reads. It must agree on every one. Report the count.
- A mutant for each arm of the match. ε 1e-9, 1e-6 and 1.37e-12: a face a few ε wide is where the lane fails.
- Check 7's rule for a negative volume (`plus_v_errors`): once nothing passes check 6 unread, is it still reachable? Say so on the row and leave it.

Before the merge: the fast sets of `topo`, `sweep`, `editor-core` and `step-import` at the final head, and the count of faces of sound bodies that refuse as unread, which has to be none.

**Done when** the row closes: no curved face of any kind passes check 6 with its side unread, except where its loops encode none and the code says why. If PR 11092's second part (the loops of arcs) is still open by then, the row says so and stays.
