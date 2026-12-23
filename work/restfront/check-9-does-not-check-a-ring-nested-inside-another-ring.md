---
id: check-9-does-not-check-a-ring-nested-inside-another-ring
kind: issue
title: tier 3 accepts a face whose ring lies inside another ring of the same face: check 9 nests each ring against the outer loop only
status: closed
opened: 2026-09-25
priority: P1
cost: M
pr: 9509
branch: restfront/check-9-ring-inside-ring
closed: 2026-12-17
---


## Finding

Check 9 (`crates/topo/src/validate.rs`, `ring_outer_contact` +
`ring_nesting`) decides each ring against its face's OUTER loop only
(`ring_nesting(body, face.outer, ring, …)`). Nothing asks whether one
ring of a face lies inside ANOTHER ring of it — a ring in a region the
face does not cover, which check 9's outer test cannot see because
that region is inside the outer loop.

## Repro (measured 2026-09-25, `band/ruled-d-hole-ring-crease`)

A keyhole through-hole: block `[−1, 1]² × [0, 1]` with profile rings
(a) the keyhole — disc R = 0.5 about the origin plus the slot
`[√0.21, 0.8] × [−0.2, 0.2]`
(`crates/sweep/tests/review_band_ruled_ring_probes.rs`, `keyhole_block`)
— and (b) a bore `profile::circle((0.4623, 0.204), 0.001)`. Extruded;
tier 3 `Ok`. `fillet_edges` on the two disc/slot creases (`rod_creases`)
at r = 0.1 carves both. The bore sat in material the convex band
removes, so on each cap the bore's ring now lies inside the keyhole
ring's (rounded) region. `validate_geometric` returns `Ok(())`, and
`mass_properties` still subtracts the bore: `ΔV` = −2·A exactly
(`keyhole_cut(0.1)`), off from the true body by π·1e-6.

The upstream defect that produces this body is
`work/band/ruled-cut-off-leaves-a-cap-ring-inside-the-removed-sliver`;
this row is that tier 3 does not catch it.

## What the taker owes

A ring-vs-ring nesting arm in check 9 (two disjoint rings of one face:
neither inside the other), on the instrument check 9's nesting arm
already has — `splitting::containment::point_in_carrier_loop`, which
reads an arc-bearing loop such as the keyhole ring on its own carriers
(ATREST-12) — with this fixture as its row, or the gap stated in check
9's banner beside its nesting residue.

## Second shape: two rings that touch (CLEAVE, 2026-10-01)

Reported by the second reviewer of PR 3658 (`cleave/section-rings`).
The lane passed it on without re-measuring it. Two rings of one face that
touch at a corner also pass tier 3. Check 9 compares each ring only
against the face's outer loop: `ring_outer_contact` and `ring_nesting`
take `face.outer`. Nothing compares ring against ring, so ring-ring
contact goes as unchecked as ring-in-ring nesting.

This now has a producer. The split nests every section hole into the
face that encloses it (the rule is `section_loops::nest` in
`crates/topo/src/splitting/section_loops.rs`; the split applies it in
`finish.rs`, `nest_hole_sections`), so two holes whose sections touch
could land as two touching rings of one face. `nest_hole_sections`
guards against that itself: a hole joins a face only when it is
decided disjoint from every ring the face already holds. Tier 3 has no such guard, so it would not catch
a producer that skipped the check.

The taker's ring-vs-ring arm should decide contact as well as nesting,
and should run the split's nesting rows
(`crates/sweep/tests/split_section_rings.rs`) for a regression.

## The touching shape is built (branch `join/tier3-pinch-checks`)

Check 9 now runs its contact arms over every pair of rings of a face
and refuses `RingMeetsRing` (pinned by
`validate::tests::check_9_refuses_two_rings_touching_at_a_vertex`).
The nesting shape, one ring inside another, is still not asked, so this
row stays open for it. `split_section_rings.rs` is in the suite and
passes with the new arm.

## The nesting shape is built (branch `restfront/check-9-ring-inside-ring`)

On every pair of rings of a planar face the contact arms clear, check
9 now reads each ring's vertices against the other ring's region
(`ring_pair_nesting`, through `ring_side`, the outer-loop nesting
arm's reading generalised to the face's side of either kind of loop)
on the instrument that arm uses today, `contain::loop_placement` (the
`splitting::containment::point_in_carrier_loop` this row names no
longer exists). A vertex of one ring inside the other is
`RingInsideRing`, naming both rings and the vertex; a pair no query
placed is `RingPairNestingUndecided`; a ring on the other at every
vertex is `RingMeetsRing`. The row is
`validate::tests::check_9_refuses_a_ring_inside_another_ring` (a small
witness: a triangle ring inside a larger one on one lamina face, in
both planting orders, red with the arm switched off). The keyhole
fixture no longer produces the body: the bore wholly inside the
removed sliver now goes with it
(`review_band_ruled_ring_probes::a_bore_in_a_keyhole_creases_removed_sliver_goes_with_it_at_the_closed_form`),
so it is no witness. Residue, stated at check 9's banner: a
lone-vertex ring is in no pair (`ring_pairs`), so it is read against
no other ring by either half.

## Closed

PR 9509 (2026-12-17, worked by a cross-program sitting while RESTFRONT is `ready`). Check 9 reads every ring pair of a planar face that its contact arms clear, in both directions, and refuses `RingInsideRing` (or `RingPairNestingUndecided` when neither reading is definite); a lone-vertex ring is read as its point. Rows: `validate::tests::check_9_refuses_a_ring_inside_another_ring`, `check_9_reads_a_lone_vertex_ring_against_the_other_rings`, `check_9_reads_a_whole_turn_disc_ring_against_another_ring`. Residue stated at check 9's banner: crossings along ellipse, spiric and NURBS edges with no vertex inside (`check-9-meeting-arms-silent-off-a-plane-and-on-ellipse-spiric-nurbs-edges`), and a whole-turn circle ring, whose loop the walk refuses (`work/inside/a-whole-turn-circle-cap-refuses-corrupt-loop-over-a-box-where-f64-answers.md`). Review: single FULL review, mergeable with folds; all folds taken in the fix pass.
