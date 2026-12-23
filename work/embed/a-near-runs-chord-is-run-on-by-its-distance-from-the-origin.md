---
id: a-near-runs-chord-is-run-on-by-its-distance-from-the-origin
kind: issue
title: A near run's curved piece is run on along its chord by a difference of supports read from the world's origin, so far out an edge is never parted from its own curve run on
status: closed
opened: 2026-12-23
priority: P1
closed: 2026-12-23
pr: 9867
---

Found by the trace of the curved rests that spend the cut budget (EMBED,
2026-12-23), with the rest ask wired (`embed/rest-ask-wired`), on
`sweep::all`'s
`a_curved_pair_parting_beside_a_shared_arc::the_difference_holds_in_every_pose_at_f64`.
In the pose a hundred units out, both solids refuse `RunFloor`; the other
four poses pass.

**The pair.** An ellipse edge is read against a cylinder face whose own
edge is the same ellipse run on past the shared vertex. The rest starts
1.09999767e-8 from that vertex (closed form), a tenth of a band past the
band, and lies on the face's carrier. Only the trim's distance can clear
it, and that reads **zero**, so neither the projection nor the placement is
asked.

**Why.** `Chord::curved` (`crates/geom-brep/src/extent/near_run.rs`) ran
the chord on to its cover's range along it:
`cover.range_along(u) - (p - origin) . u`, a difference of supports read
from the world's origin along an enclosed direction. Its rounding is about
the distance out times `u`'s width, and `u`, the chord over its length,
widens as the piece shrinks. Measured at `Interval` on that ellipse, the
run-on past one end:

| piece length | at the origin | 100 units out |
|---|---|---|
| 1e-3 | 3.3e-12 | 2.0e-8 |
| 1e-5 | 3.3e-10 | 2.0e-6 |
| 1e-8 | 3.3e-7 | 2.0e-3 |

So a hundred units out every cut makes the reading worse, and it stops at
the cutter's floor.

## Built (2026-12-23, `embed/near-run-chord`)

Where the curve's rate along its chord is certified positive over the whole
piece (`near_run::runs_along`, the derivative over the hull of the piece's
two ends), the coordinate along the chord rises all along the piece, so its
feet lie between its two ends and the chord is run on by nothing. Elsewhere
the run-on stands, and so it does for every curved piece at a point scalar,
where the hull of two parameters is poison.

**A run cut to its floor keeps what it proved.** A pair's low is folded
into its two halves' readings one bound at a time (`near_run::raised`), a
bound that is no enclosure left out, so no cut lowers the low end. A piece
is cut only where both its halves have a direction (`RunPiece::halves`),
and the run ends at the first least pair neither piece of which can be cut.

Folded at once, one poison reading took the pair's low with it, and the low
end fell to zero. The guard before a cut asked only that the piece's own
segment be certainly longer than nothing. A segment run on has ends as wide
as the run-on's rounding, so it failed that guard before its halves lost
their direction; a bare chord does not. Over 4000 ellipse pieces from
3e-16 to 1e-12 wide, a piece past the guard had a half with no direction
143 times one unit out and 318 times a hundred out, and never once run on.

| row | red with |
|---|---|
| `an_edge_is_parted_from_its_own_curve_run_on_however_far_out` (an ellipse and a spiric oval to 10 000 units out, two splines to 100, each cut on to its floor) | the run-on always taken; a cut pair's low not passed to its halves; a cut making a half with no direction |
| `a_piece_that_turns_back_along_its_chord_is_run_on_past_its_ends` (a cubic, and an ellipse over more than a turn) | no sign asked; the sign asked at the two ends alone, or at the middle; the bulge dropped |
| `a_piece_with_box_ends_is_its_chord_only_where_every_member_runs_one_way` | the hull taken of the ends' middles; no sign asked; the run-on always taken; the sign asked at the middle |
| `piece_fuzz::no_piece_leaves_its_bulge_and_no_low_end_passes_a_sampled_distance` | no sign asked; the sign asked at the middle; the bulge dropped |
| `piece_fuzz::no_cut_lowers_a_low_end` | a cut pair's low not passed to its halves; a cut making a half with no direction |
| `a_bound_that_is_no_enclosure_takes_nothing_from_the_others` | a reading that is no enclosure folded in with the rest |

A spline farther out than 100 units is
`a-splines-rate-over-a-span-is-read-off-its-control-points-where-they-stand`.

**The row's own pose** (`the_difference_holds_in_every_pose_at_f64`, and at
`Interval`): green in all five on this branch, where the rest ask is not
wired. With the ask wired (a scratch merge with `embed/rest-ask-wired`),
the pose a hundred units out refuses `RunFloor` on 3v1 and 4v1 with main's
near-run reading and no longer does with this one. The `f64` row is still
red there, on `HeadFloor` in four poses under either reading:
`the-curved-pairs-rests-refuse-head-floor-in-four-poses-with-the-rest-ask-wired`.

**Review tier: dual, letter M** (EMBED orchestrator, 2026-12-23, before any draw): a mistake is a silent wrong verdict on a short argument.
