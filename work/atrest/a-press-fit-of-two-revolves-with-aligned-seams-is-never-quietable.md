---
id: a-press-fit-of-two-revolves-with-aligned-seams-is-never-quietable
kind: issue
title: a press fit of two revolved parts whose seams lie at one azimuth is never quietable: the seams' crossing is a touch no assertion covers
status: closed
opened: 2026-12-22
closed: 2026-12-24
priority: P1
cost: M
pr: 10818
---


Found by COINCIDE's `the-at-rest-containment-check-has-no-sphere-lane`
(branch `coincide/at-rest-sphere-lane`), building a press fit whose
overlap a cone bounds.

The fixture: a tube revolved about `y` (bore 0.5, outer 1, `y` from 0
to 1) and a pin revolved about the same axis (radius 0.505, chamfered
to 0.45 between `y = 0.6` and `0.655`), each placed at the identity.
Every revolve puts its seam meridian at the same azimuth, so the bore's
seam line and the chamfer cone's seam line cross at `(0.5, 0.605, 0)`,
on the overlap's own boundary. The census records that as
`UnrecordedContact { contact: EdgeEdgeCross { side: None }, margin:
Some(..) }` (margin 1.5e-15), which `topo::census_contact_row` maps to
a row. `localize`'s `covered` (`crates/editor-core/src/checks/at_rest.rs`)
counts any contact with a row as a touch "no assertion speaks for", so
the finding carries no `quieting` pair, and `Gap(bore, pin wall) ≤ −δ`,
which holds, does not quiet it.

The same pin turned a quarter turn about its axis is quiet under that
gap (`intent_s5_c_quietable::a_press_fit_ending_in_a_chamfer_is_quietable`
pins the turned fixture). The parts are the same solids either way; only
where their seams lie differs. A seam is a chart's cut, not a feature,
so whether a fit can be quieted should not depend on it.

It is not particular to a cone. The plainest non-concentric ball press
shows it (found by the review of PR 9746, re-measured on the branch):
a ball of radius 0.5 stood 0.03 up the shared pole axis in a socket of
0.5, both revolved about `y` and placed at the identity. The two
spheres meet on a circle at `y = 0.015`, and the two seams cross on it,
on the overlap's own boundary: `EdgeEdgeCross { side: None }`, witness
`(0.49977, 0.015, 0)`, margin 0.0. `Gap(socket, ball)` reads −0.03 in
either role order and holds, and the finding carries no pair. So every
identity-placed pair of revolves whose seams meet on the overlap's
boundary is never quietable, however plain.

`intent_s5_c_quietable::two_revolves_with_aligned_seams_are_loud_today`
pins both fixtures, the chamfered press fit unturned and the raised
ball, as loud today. The fix turns its verdicts to `true`.

Band: P1, not P2. The rule is meant to treat a fit the same however its
parts are charted, and here a chart's cut decides it: a special case
where the rule should be uniform, on the everyday pose (revolve two
parts about one axis, place them at the identity). The only way through
is to turn a part, which nothing tells an author, and every check built
on the census's contact rows inherits the reading. It is not P0: the
answer is not wrong, only loud, and a loud finding with no pair refuses
at no severity.

Open: which side reads it. The census could recognise a crossing of two
seam edges (or of a seam and a real edge) lying on carriers the overlap
is bounded by as part of that overlap's boundary, or `covered` could
accept a crossing whose point lies on the component's boundary and
whose two edges lie on faces bounding it.

## Closed

2026-12-24, on `atrest/seams-crossing-on-an-overlap`. `localize` reads
it. The census's record is true, since two edges do meet there; what
`covered` got wrong was to take every touch for one apart from the
overlap. DESIGN `[assertions]` makes a touch part of the overlap where its
cells bound the overlap and it lies in the closure. So at each place a
touch is (`topo::ContactPlaces`), a face of each of its cells has to bound
the overlap there (`topo::faces_bounded_at`, on the intersection that
`localize` already holds). It asks nothing about seams, so a seam on a
real edge, a seam lying in a planar face and two real edges are one rule.
Where a part is pinched at the place its cells do not say which of its
fans the touch is of, and it stays loud.

Pinned by `intent_s5_c_quietable`:
`a_fit_is_quieted_alike_wherever_its_seams_lie` (this row's two
fixtures, by the same pairs as the turned parts),
`a_seam_crossed_on_any_wall_leaves_the_fit_quietable`,
`a_seam_crossing_a_real_edge_leaves_the_fit_quietable`,
`a_seam_lying_in_a_face_leaves_the_fit_quietable`, and
for what stays loud `a_crossing_is_spoken_for_only_on_an_overlap`,
`a_wedge_resting_beside_a_sunk_foot_keeps_it_loud` and
`a_face_resting_inside_the_overlaps_rim_keeps_it_loud`.

Left: where a seam lies in a planar face and nothing else decides the
pair, the census cannot tell that the two overlap at all, so no
interference is there to quiet
(`work/censusread/touch-sites-read-no-side-for-an-edge-on-a-ruled-face.md`).
