---
id: a-contact-edges-touch-encloses-microns-at-interval-at-eps-1e-12
kind: issue
title: The whole-edge contact reader leaves a fillet's contact edge unread at Interval at ε 1e-12: a barrel's touch encloses 6e-6, or a seam across a cut has no carried class, where most mixed rims now build
status: open
opened: 2026-12-22
priority: P2
cost: M
---

Found by GREEN lane D on 2026-12-22, sorting nightlies 50735113468 and 50980679397.

## What moved, and what is left

Before PR 9514 every mixed rim's fillet refused at `Interval` at ε 1e-12, its section's `shared_row_touch` enclosing about `[0, 4e-12]` (`work/band/every-mixed-rims-section-escalates-its-touch-reading-at-interval-at-eps-1e-12.md`). The whole-edge contact reader decides that touch, so about fourteen rows of `band_closed_mixed_chain{,_shapes}`, `band_mixed_rim_shared_supports` and `band_open_mixed_chain{,_shapes}` that pinned the refusal went red by building. GREEN re-blessed them: they hold tier 3, their counts and Pappus's volume there as at every other ε. Bisected: the pin holds at `48ce8e0285` (the merge's first parent) and is red at `cee484d9fd`.

PR 9695's merge (`a74605c5a`, 2026-12-23), which reads each piece of the cover at its own arm, then settled two more: the rounded pentagon and the stadium's closed rim off the grid, whose touches had enclosed `[0, 5.7e-8]` and `[0, 5.9e-8]`, build (they stop there at `f710af819f`, its first parent). What still refuses:

- `surgery contact edge` (`crates/sweep/src/blend/surgery.rs:6816`), `Escalated { check: Transversality }` on `contact_touch`, decided in `touch` (`crates/geom-brep/src/contact.rs:801`) on the bounds `sine_bounds` (`:697`) reads off each piece of `decide_cover`'s cover (`:1125`): the four-arc barrel (`h = 0.5`, `r = 0.05`), at edge `5v1`, `[0, 5.963e-6]` locally and `[0, 5.690e-6]` on a hosted runner (probe 51196093942), and of that size still since PR 9695. That is six orders wider than the `shared_row_touch` enclosure that went.
- `Join { Kernel { SeamUnspanned } }`, minted from the must-carry rule's `Span` rung in `seam_refusal` (`crates/topo/src/boolean/ops.rs:4144`), where `WedgeWalk::contact_class` (`crates/geom-brep/src/edge_wedge.rs:841`) decides no class for a tangency: a seam reads smooth at its stations and no bound carries that along it. The stadium's rim across two cuts (`r = 0.1` and `r = 0.25`, each as built and off the grid; off the grid at 0.1 it stopped on the touch before PR 9695) and the slot's run with a cut on a section's tangent point (`r = 0.25`, off the grid).
  A plain rim meets it too (BAND's annulus-beside-mixed lane, 2026-12-24): the top of a three-arc disc of radius 1.27, 0.5 thick, filleted at 0.1. `band_rims_sharing_a_face::left_out` stands it down.

- The holed plate moved, `a_hole_a_millimetre_from_a_fillet_strip_is_embedded_in_every_pose` (`crates/sweep/tests/self_intersection_proves_injectivity.rs`, added 2026-12-23 by PCERT's `pcert/mirrored-shared-rows`): `f64` passes, and at `Interval` the finish of a moved image refuses on `contact_touch`, first at edge `6v3`, `[0, 7.069e-8]`, then `8v3`, `[0, 7.459e-8]`. The row is red at 1e-12 on main `ee46b62508`, with the same edges and digits as on that branch.

All of them build at `f64` at every ε, and at `Interval` at 1e-9 and 1e-6. Each touch is exact in the geometry (a rolling ball's band meets its support tangent along the edge), so the width is the reader's. Its cause is not read.

## Pins

- `crates/sweep/tests/band_closed_mixed_chain_shapes.rs:471`, `TOUCH_UNREAD_AT_THE_TIGHTEST` (the barrel, at its touch's end).
- `crates/sweep/tests/band_mixed_chain_across_a_cut.rs:428`, `SEAM_UNREAD` (five witnesses and poses).

A listed rim that builds, or stops otherwise, reds its row. A touch is held within a factor of two of its listed end (`touch_encloses`), since its digits move with the machine's rounding.

## Fix

Read what widens the touch on the barrel's edge `5v1`, and what the seams across the cuts lack to be read, and tighten those readings, not the band. Then take the entries off both lists.

Reproduce: `CAD_TOLERANCE_EPS=1e-12 cargo nextest run -p sweep --ignore-default-filter -E 'test(/a_four_arc_barrel_fillets_whole|a_fillet_band_crosses_a_posts_cut_as_one_face_at_interval/)'`.

**2026-12-23 (PCERT, `pcert/mirrored-images`).** The stadium's sections
stand as shared rows when it is turned about a generic axis, so four of
its fillets across a cut now reach this row's touch (hi 5.3e-8 to
5.6e-8): `band_mixed_chain_across_a_cut::TOUCH_UNREAD`. The slot's run
at 0.1, off the grid, joins `SEAM_UNREAD` there.

**2026-12-24 (ONEROUND, `oneround/least-eps-rows`), at the least admitted
ε, 1.37e-12:**
- `TOUCH_UNREAD` is gone from `band_mixed_chain_across_a_cut`: the turned
  stadium's four fillets stop before their touch, at a junction's section
  that is not read as a row of both bands. Its distance off the band's
  cylinder encloses `[0, 1.588e-12]` (`ChartIncidence::Cylinder`), so it is
  read again from 1.6e-12 up. The row holds them to that stop, as it does
  the other turned witnesses.
- `SEAM_UNREAD` keeps three of its six: the stadium's rim at 0.1 and 0.25
  and the slot's run at 0.25, each off the grid. The stadium's rim as built
  at both radii, and the slot's run at 0.1, build and hold the row's
  counts, tier 3 and volume.
- The barrel's touch still reads microns, at this ε's own band.

**2026-12-29 (EMBEDGATE, PR 12144): the barrel fillets.** At 1.37e-12 on main
`aae50539f22` `a_four_arc_barrel_fillets_whole` builds at `Interval` and holds its
row: tier 3, a band face a link, Euler, and the volume removed at Pappus's closed
form. `TOUCH_UNREAD_AT_THE_TIGHTEST` and `touch_encloses` are gone, with nothing
left to list. `SEAM_UNREAD` stays; it was not run again. Which change decided the
barrel's touch was not traced.

## 2027-01-02, at the least ε (IMPORTGATE)

On main `00023a7daf5` and alike on `f4e1aa9ab2c`, the main before PR 12424, the stadium's rim across two cuts filleted at 0.1, off the
grid, builds at `Interval`, so `SEAM_UNREAD`'s first entry is stale and
`a_fillet_band_crosses_a_posts_cut_as_one_face_at_interval` is red. The test stops
there: the body's tier 3, counts and volume are not read, nor are the two other entries.
