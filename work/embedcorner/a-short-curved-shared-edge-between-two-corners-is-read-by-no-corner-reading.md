---
id: a-short-curved-shared-edge-between-two-corners-is-read-by-no-corner-reading
kind: issue
title: A cell holding both ends of a short curved shared edge, a corner at each, is read by no presentation: the cylinder side is Structural at its two-curve corner and the walk splits to the depth floor
status: closed
opened: 2026-12-14
priority: P1
cost: M
refs: [a-short-shared-edge-between-two-corners-is-read-by-no-corner-reading, budget-refusals-on-valid-bodies-at-the-merged-gate]
closed: 2026-12-15
pr: 9420
branch: embedcorner/curved-far-corner
---


## Finding

Traced by EMBEDWALK's umbrella lane on 2026-12-14
(`embedwalk/umbrella3-probe-dist`, MEASUREMENT ONLY: the gate's ask
logged and passed on main `79fbd73d9e`, the departure's floor pair
traced, and every `Unpresented::Local` and `Unpresented::Structural` site
in `injective.rs` marked by its line). Hosted `probe.yml` runs
49468778804, 49473877996 and 49475941022 (`sweep`, slow set, default ε).

`sweep` `band_turn_overrun_fillet::the_needle_builds_then_refuses_at_the_turn_as_it_flattens`:
the needle at 1° builds its fillet (a valid body, the test's `"builds"`
line), and both of that body's asks refuse `Uncertified { Departure }`
at the shared edge `3v3`. Its other 49 asks are `Embedded`.

- **The pair:** Cylinder `4v3` / Plane `7v1`, across the crease `3v3`
  (tier 3: `Crease(Convex)`). The normals at the two floor cells' centres
  are 0.89° apart.
- **The shared edge is short and curved:** `3v3` is an ellipse arc
  6.09e-6 m long, from `18v5` (0, 0.0723607, 0.1447214) to `5v3`
  (−1.19e-8, 0.0723580, 0.1447159). It is curved on both faces
  (`is_curved`).
- **A corner at each end, both in the cell:** on the cylinder, the
  ruling `8v3` leaves `18v5` and the ellipse `28v3` leaves `5v3`. On the
  plane, the lines `9v3` (at `18v5`) and `25v5` (at `5v3`). Both floor
  cells' `Local` hold the three edges and both vertices.
- **Where each side stops:**
  - The cylinder is `Structural(Vertices([5v3]))`, from `beside_curve`'s
    `unread_corners` arm (`injective.rs` `beside_curve`, the
    `return Unpresented::Structural(Stuck::Vertices(unread_at))` at
    about line 8858; `unread_corners` at about 8736). At `5v3` two curves
    meet, `3v3` and `28v3`, and none of `lines`, `corner_read` and
    `beside_read` reads them with `18v5` also in the cell.
  - The plane is `Local(None)`, from `beside_wall`'s three- or four-wall
    arm (`injective.rs` `beside_wall`, the `.ok_or(Unpresented::Local(None))`
    at about line 8538). No corner of two of its walls reads with the
    rest beside it.
- **Path:** `first_order` takes the unpresented exit (`let (Ok(px), Ok(py))
  = (&px, &py) else`, about line 18085). `notch_apart` and `seam_parted`
  read nothing, so it answers `Split { Departure }`. `clearance.rs`'s
  walk splits the pair to the depth floor (pair depth 75) and refuses
  `Uncertified` (`clearance.rs` `Bound::pair`, the `CellBudget::Depth`
  arm at about line 2716). The floor cells are 9.6e-5 rad by 1.9e-5 in the
  cylinder's chart. They never get small enough to hold `5v3` without
  `18v5`. The cylinder's `Structural` says no smaller cell would read it
  anyway.

PR 8126 (`a-short-shared-edge-between-two-corners-is-read-by-no-corner-reading`,
closed) admits the read edge's own far end (`far_corner`) in
`present_line_corner` and `present_plane_corner`. Its "What a fix needs"
says the argument does not carry to a curved read edge, because a
curve's run stops at both ends (`monotone_run`). It also says "No witness
reaches a short *curved* read edge, so no row is owed for it." This is
that witness.

On 2026-12-11 the same body's first refusal was `Budget(Depth)` on
Cylinder `3v3` / Plane `8v1`, and this pair split 40 times at the
departure beside it with the cylinder `Structural`
(`embedwalk/budget-refusals-on-valid-bodies-at-the-merged-gate`). That
pair now certifies, which exposes this one. PR 9027
(`embedwalk/split-cuts`) does not change it: run 49471794772, the probe
merged with that branch, gives the same refusal and the same states.

## What a fix needs

For a curved read edge `E`, from `V1` to `V2`, with both ends in `R` and
the other edges `O1` at `V1` and `O2` at `V2`, one of the following:

- **A far-end corner for a curved read edge**, `far_corner`'s analogue
  for the curve reading. `E`'s run passes through the cell between its
  two ends instead of past both column ends. Each `Oi` is read leaving
  its vertex into `E`'s face side, as `leaves_line` reads a straight
  `O'`.
- **A two-corner reading of the cell** that reads `E` as one wall
  between two corners: a curve–curve corner at one end (`28v3`/`3v3` on
  the cylinder), a curve–line corner at the other.

The plane needs the same in `beside_wall`'s three- or four-wall arm: the
curve `3v3` with a line at each end.

Priority P1: a valid body refuses at the default ε, and the gate would
refuse it.

## Cheapest reproducer

`sweep` `band_turn_overrun_fillet::the_needle_builds_then_refuses_at_the_turn_as_it_flattens`
(slow set). The refusing body is the 1° needle's fillet. Its asks are the
25th and 27th of the test's 51.

## Resolution (2026-12-15)

`embedcorner/curved-far-corner` (PR 9420) takes the first fix above. On
the needle it is the cylinder's side that needs it. The plane's side is
read by the corner readings it already had. The far reading never
succeeds there on the needle, and with it off on planes alone the needle
is still `Embedded`, as both reviews of PR 9420 measured.

**What the trace showed** (hosted `probe.yml` run 49587762799, the
umbrella's instrumented tree with the corner readings traced at the floor
pair):
- On both faces, the curve reading through either corner refuses at
  `monotone_run`: the far end is in the columns, and the curve stops there.
- On the cylinder, the corner at `5v3` has no reading. `3v3` and `28v3`
  lean by no decided amount (`corner_lean` is `Undecided`), and a
  periodic chart reads no run. So `unread_corners` types the cell
  `Structural` before `beside_wall` is asked.

**The reading** (`injective.rs`):
- `far_through` covers a corner whose shared curve `E` is read alone, not
  as a conic, a run or a notch. Where the reading from that corner alone
  is `Local`, `present_curved` asks it again with `E` continued past both
  ends, by a quarter of what a turn leaves.
- `graph_read` then does four things:
  - widens the cell to hold the far end `V′`;
  - admits the one other edge `O′` at `V′`, and its far end where `O′` is
    straight;
  - checks that `V′` is on the run read;
  - reads `O′` leaving `V′` onto `E`'s face side, as `O` leaves `V`:
    `leaving` for a straight edge, `leaves_curve` for a curved one.

  The walls beside are still `graph_beside`'s. Other runs are still
  `apart`'s, which is load-bearing here: the curve continued past `V′`
  can come back into `R` as a run holding neither end.
- `far_end_of` is the one test both `far_through` and `far_read` use for
  the far end and its other edge.
- The reading's checks do not depend on how long the edge is. It covers
  an open curve shorter than a turn whose cell holds both of its ends,
  where the curve continued past both is one monotone graph across the
  cell's columns. So `sweep`'s
  `self_intersection_proves_injectivity::a_kernel_built_oblique_cut_holds_across_its_curved_corners`
  now certifies each wall half, a cylinder's, whole. Its floor of corner
  certificates is re-pinned from 10 to 6.
- `far_read` keeps `unread_corners` from typing `Structural` a corner
  that `far_through` may read from the other end of a shared curve ending
  there. A cell holding the cylinder's three walls now reaches
  `beside_wall`. The cost: a corner it admits that no cell holding both
  ends reads is `Local` at every depth, and the walk splits there to its
  floor. That cost is not measured; the residue row records it.

**The witness certifies.**
`sweep` `band_turn_overrun_fillet::the_needles_fillet_is_embedded_wherever_it_builds`
(new, slow set) asks the needle's fillet whole, at 10°, 3° and 1°, at
the gate's budgets. It is `Embedded` at all three. With `far_through`
off, or with `far_read` off, it is red at 1°.

The unit rows are
`a_planes_short_arc_between_two_corners_is_read_from_both_ends` (a plane)
and
`a_cylinders_short_section_between_two_corners_is_read_from_both_ends`
(a cylinder).

Residue: the same shape, read through a torus wall image or as one run,
is filed as
`a-short-curved-edge-read-as-a-wall-image-or-a-run-is-read-from-one-end-only`
(P3, no witness).
