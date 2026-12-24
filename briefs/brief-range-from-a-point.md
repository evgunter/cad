# How far a region runs from a point is read from that point

EMBED program, branch `embed/a-covers-range-is-read-from-a-point`. Read
`briefs/_common-1222.md` on `embed/w3-briefs` first, and what it points at.
Start from the current head of `embed/a-splines-run-is-read-from-its-own-ends`
(PR evgunter/cad#10420, about to land), and merge main in once it has.

## The defect

`Cover::range_along(dir)` (`crates/geom/src/cover.rs`) bounds `x · dir` over a
region with `x` read from the world's origin. Nearly every caller wants how far
the region runs **from some point `p`**, so it subtracts `p · dir` afterwards.
Two large numbers are rounded and then taken from each other: the answer is out
by about the distance to the origin times the width of `dir`, when the length
itself may be a nanometre. Where `dir` comes from a short piece its width grows
as the piece shrinks, and PR 10420 mends the one reader where that refused
valid bodies (a rod with a cross hole, half a metre off the origin). Its review
(`briefs/spline-run-review-report.md`, NOTES 2 and 3 and *Style*) names the
shape as the cause: the subtraction is written out by hand in several places
(`cover_range_from`, `curve_pair::span::window_near`, `Core::through`,
`Chord::curved`), and `Chord::curved` now holds three readings of one length,
each brought in to mend the one before.

## What is asked

That the length is read from the point, at the source: each control point,
centre or corner less `p` first, and then along `dir`. One reading where there
are two steps today. That is an idea of the review's, neither built nor
measured, so check it before you build on it, and take a better form if you
find one. Then:

1. **One home.** The callers that subtract by hand use it. `git grep
   'range_along('` finds about sixty lines; look at each non-test one and say
   which want a point, and which truly want the origin (a comparison of two
   regions' ranges along one direction may). If no caller is left that wants the
   origin, the old door goes.
2. **`Chord::curved` is simpler for it.** Try it with the new range alone, with
   neither the origin's nor PR 10420's reach from the two ends. Keep only what
   earns its place: the row
   `rows::an_edge_is_parted_from_its_own_curve_run_on_however_far_out` in no
   more cuts than now, the review's cost table (a run between two splines got
   1.3 to 1.6 times dearer with PR 10420) no worse, and
   `an_edges_start_is_its_own_span_in_even_pieces` green.
3. **It stays a bound.** Every kind of cover (points, segment, arc, patch, wall,
   cone, tube, ball, net, meets, hulls, pieces): the range from `p` holds every
   point of the region. A row fuzzes it at `Interval` and `f64`, at the origin
   and at 1e3 and 1e4 out, and can fail.
4. **No verdict gets worse.** Report what moves on the tour's 84 bodies, and
   the time.

It is a stop-and-report if the reading cannot be made at the source for some
kind of cover without a second representation of it.

File its row on EMBED (`kind: issue`, P1, cost M: one length is read by several
hand-written subtractions, and each new reader copies the defect), closed by
this branch. **Review tier: single, full, letter M**, set before the build.
Marker: `RANGE FROM A POINT READY`.
