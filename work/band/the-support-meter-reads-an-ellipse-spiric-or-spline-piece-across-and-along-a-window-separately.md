---
id: the-support-meter-reads-an-ellipse-spiric-or-spline-piece-across-and-along-a-window-separately
kind: issue
title: "blend: the support meters have no windowed reading of an ellipse, spiric or NURBS piece: an outer edge is read by whole boxed ranges and a ring's edge is refused unread"
status: open
opened: 2026-11-13
priority: P2
cost: H
---


Filed by the band-meter lane (2026-11-13), from the reviews of PR 6887,
the sibling its sweep missed.

`StripLevel::wedge_margin` (`crates/sweep/src/blend/surgery.rs`) clips
a line or circle piece to each wedge of a link's window
(`StripLevel::within`, through `Clippable::of`) and reads the level over
the parts inside. Any other carrier — an ellipse, a spiric or a NURBS
piece — has no `Clippable`, and `wedge_margin` returns its whole read:
the piece's boxed range across the strip (`boxed_reach`) and its range
along each window half-space, each read separately. A piece that
passes a window's edge reads neither range clear, as circles did
before PR 6887.

Witness (demonstrated by review): the rounded plate `rect(1, 0.6,
[0.3; 4])`, 0.5 thick, with only its outline rims filleted at 0.05,
and a bore of radius 0.1 at (0.849, 0.25) tilted 0.02 rad, so its cap
rings are ellipses. It refuses `RingClearance` at −0.0040, though the
ring clears the right link's strip by about 0.001. Tilts 0.05 and 0.1
refuse at −0.00013 and −0.0082. The untilted bore, whose rings are
circles, builds.

The fix is the same clip for a conic: an ellipse against a half-plane
is an arc of its parameter, `(p − o)·u = k + A·cos(t − φ)` over the
ellipse's frame as for the circle, so `arc_within` generalises with the
ellipse's own `A` and `φ`, and `piece_along` / `piece_distance`'s
ellipse arms read the parts (the distance arm is a bound there, not the
extremes). A spiric or NURBS piece needs a certified subdivision.

## Merged from `a-ring-of-ellipse-edges-refuses-the-ring-meter` (2026-12-24, tracker clean-up)

*blend: a support ring with an ellipse edge refuses the ring carry-through meter, though the outer-boundary walk bounds the same carrier*

### Finding

`ring_pieces` (`crates/sweep/src/blend/surgery.rs`) reads every ring of
a blend's support face as its pieces, and refuses a piece that is not a
line or circle with `UnsupportedGeometry` ("a ring edge's carrier is
neither a line nor a circle, the ring edges the clearance check
covers"). Its two consumers differ in what they could meter:

- `support_boundary_clearance` (a closed rim's supports) already reads
  an outer-boundary ellipse, spiric or NURBS edge through `boxed_reach`,
  a certified bound whose refusal says `bounded: true`. A ring's edges
  join the same walk, so the refusal there is the filter's, not the
  meter's.
- arm (a) of `ring_clearance_pass` (open links) reads each piece's low
  reach along the inward unit through `piece_along`, which has no
  ellipse arm; it needs one (a certified bound along a direction, as
  `boxed_reach` gives along an axis).

Reached by: a unit cube holed by a radius-0.15 bore at `(0.3, 0.5)` and
cut by `common::tilted_bore()` shifted 0.3 in `x` (an ellipse ring on
the top face). Filleting the hole's top rim refuses at r = 0.05 and at
r = 0.1 although the ellipse lies well clear of the trim. Pinned by
`ring_carry_through_by_piece::an_elliptical_ring_beside_a_hole_rim_refuses_unmetered`,
and on the open-link arm by
`review_fillet_e2_probes::the_geometry_recourse_reaches_the_front_door_at_an_elliptical_ring`.
Not a regression: the reading before polygonal rings refused it too.

**Narrowed (PR 5338):** `piece_along` has an ellipse arm, and arm (a)
reads a ring under a plane–plane band cut off at both ends against
the strip through its stored pieces (`surgery::strip_ring`) before
`ring_pieces`: an elliptic mouth wholly inside the strip goes with the
band
(`band_strip_mouth_cups::a_square_and_a_round_dimple_leaning_off_their_supports_normal_go`).
Every other ring still reaches `ring_pieces` and refuses there.

### What the taker owes

Let a ring's ellipse, spiric and NURBS pieces through on the rim arm,
read by `boxed_reach` like the outer boundary's, and give arm (a) a
certified bound along its inward unit for the same carriers, or say at
`ring_pieces` why a ring edge cannot take the bound an outer edge does.
Re-witness both rows above, and the recourse row
`blend_recourse_followability::the_geometry_recourse_names_a_ring_and_an_order_that_builds`.

## Merged from `support-boundary-meter-bounds-other-carriers-by-the-whole-carrier` (2026-12-24, tracker clean-up)

*blend: the rim support-boundary meter bounds an ellipse, spiric or NURBS edge by an axis-aligned certified box, which can over-refuse*

### Finding

`support_boundary_clearance` (`crates/sweep/src/blend/surgery.rs`)
reads a line or circle edge over its stored window exactly
(`piece_distance`, `piece_along`), and an ellipse, spiric or NURBS edge
through `boxed_reach`, off the certified axis-aligned box
`geom::curves::boxes` mints for it: an ellipse arc's over its window
(`ellipse_arc_aabb`), a spiric oval's over its WHOLE period
(`spiric_arc_aabb`), a NURBS curve's over its whole control hull
(`nurbs_curve_aabb`). An ellipse's HEIGHT along the axis is also read
exactly over its whole period (a sinusoid in any frame) and intersected
with the box's. Each range holds the piece, so the read never passes an
edge that reaches the strip, and its refusal carries `RingClearance {
bounded: true }`. It can still refuse an edge that clears:

- an ellipse's DISTANCE (a plane support) comes from the axis-aligned
  box, which overstates on a tilted ellipse;
- a spiric's and a NURBS edge's box covers the whole carrier, not the
  edge's window;
- an IN-BAND bounded margin goes out as `Escalated` with the
  two-tolerance recourse, which cannot settle a limit set by the box's
  width rather than by the tolerance.

An earlier spelling bounded an ellipse's distance by the ball of radius
`major`, which is NOT sound: tier 3 does not order `major` and `minor`
(a STEP `ELLIPSE` stores its semi-axes as given), and a swapped ellipse
leaves that ball. The box has no such premise
(`boxed_reach_holds_every_point_of_its_piece` and
`band_review_3715_swapped_ellipse_distance_ball_encloses` read both
spellings).

Rowed: an ellipse on a tilted-axis cylinder host, where the world box's
height alone over-refused and the exact sinusoid carves
(`band_annulus_host_boundary::a_tilted_cut_clear_of_a_tipped_cylinder_hosts_trim_carves`).
No row measures a distance over-refusal; a STEP-imported plate with a
spline outline near a bore, or a tilted bore crossing a cap's outer
cycle, is where one would show.

### What the taker owes

Make the in-band bounded ending honest (a recourse that names the
bound, not the tolerance). If a row shows the box over-refusing on
distance: an ellipse arc's distance in its own frame, and a NURBS edge
over its window (subdivide its control polygon to the window first) —
any window-membership read routed through the home
`arc-window-membership-has-three-spellings` asks for.
