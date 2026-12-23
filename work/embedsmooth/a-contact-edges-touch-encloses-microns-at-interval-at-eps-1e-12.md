---
id: a-contact-edges-touch-encloses-microns-at-interval-at-eps-1e-12
kind: issue
title: The whole-edge contact reader leaves a fillet's contact edge unread at Interval at ε 1e-12: its touch encloses 6e-8 to 6e-6, or its seam has no carried class, where most mixed rims now build
status: open
opened: 2026-12-22
priority: P2
cost: M
---

Found by GREEN lane D on 2026-12-22, sorting nightlies 50735113468 and 50980679397.

## What moved, and what is left

Before PR 9514 every mixed rim's fillet refused at `Interval` at ε 1e-12, its section's `shared_row_touch` enclosing about `[0, 4e-12]` (`work/band/every-mixed-rims-section-escalates-its-touch-reading-at-interval-at-eps-1e-12.md`). The whole-edge contact reader decides that touch, so about fourteen rows of `band_closed_mixed_chain{,_shapes}`, `band_mixed_rim_shared_supports` and `band_open_mixed_chain{,_shapes}` that pinned the refusal went red by building. GREEN re-blessed them: they hold tier 3, their counts and Pappus's volume there as at every other ε. Bisected: the pin holds at `48ce8e0285` (the merge's first parent) and is red at `cee484d9fd`.

What still refuses there stops on a new reading, with an enclosure four to six orders wider than the one that went:

- `surgery contact edge` (`crates/sweep/src/blend/surgery.rs:6816`), `Escalated { check: Transversality }` on `contact_touch`, decided in `touch` (`crates/geom-brep/src/contact.rs:597`) on the bound `sine_bounds` (`:588`) reads off each piece of `decide_cover`'s cover (`:769`):
  - the rounded pentagon (`regular(5, 1.0, 0.3)`, `h = 0.5`, `r = 0.1`): `[0, 5.670e-8]`;
  - the four-arc barrel (`h = 0.5`, `r = 0.05`): `[0, 5.963e-6]` locally, `[0, 5.690e-6]` on a hosted runner (probe 51196093942);
  - the stadium's rim filleted at 0.1, moved off the grid, closed and across two cuts: `[0, 5.891e-8]` both times.
- `Join { Kernel { SeamUnspanned } }`, minted from the must-carry rule's `Span` rung in `seam_refusal` (`crates/topo/src/boolean/ops.rs:4144`), where `WedgeWalk::contact_class` (`crates/geom-brep/src/edge_wedge.rs:844`) decides no class for a tangency: a seam reads smooth at its stations and no bound carries that along it. The stadium's rim across two cuts (`r = 0.1` as built; `r = 0.25` as built and off the grid) and the slot's run with a cut on a section's tangent point (`r = 0.25`, off the grid).

All of them build at `f64` at every ε, and at `Interval` at 1e-9 and 1e-6. Each touch is exact in the geometry (a rolling ball's band meets its support tangent along the edge), so the width is the reader's. `5.67e-8` is the square root of `3.2e-15`, so a root taken of a rounding is one candidate; the cause is not checked.

## Pins

- `crates/sweep/tests/band_closed_mixed_chain_shapes.rs:471`, `TOUCH_UNREAD_AT_THE_TIGHTEST` (the pentagon and the barrel, each at its touch's end).
- `crates/sweep/tests/band_mixed_chain_across_a_cut.rs:450`, `TOUCH_UNREAD` (six witnesses and poses).

A listed rim that builds, or stops otherwise, reds its row. A touch is held within a factor of two of its listed end (`touch_encloses`), since its digits move with the machine's rounding.

## Fix

Read what widens `sine_bounds`' third bound on the pentagon's edge `20v1` (the smallest witness), and tighten that reading, not the band. Then take the entries off both lists.

Reproduce: `CAD_TOLERANCE_EPS=1e-12 cargo nextest run -p sweep --ignore-default-filter -E 'test(/rounded_polygons_fillet_whole|a_four_arc_barrel_fillets_whole|a_fillet_band_crosses_a_posts_cut_as_one_face_at_interval/)'`.
