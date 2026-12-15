---
id: a-spline-walls-rim-flush-on-a-plane-face-mints-no-carried-arc
kind: issue
title: A spline wall's rim lying in a plane face of the other solid mints no carried arc: the boolean stops at the carry's Unminted(WallRegion)
status: review
opened: 2026-12-14
priority: P0
cost: M
refs: [the-join-reads-a-spline-implicit-section, a-spline-solid-flush-on-a-plane-face-refuses-at-the-fallbacks-nurbs-re-gate, a-brick-face-just-below-a-spline-rim-refuses-the-union-as-a-join-desync]
branch: sectarms/flush-rim-carried
pr: 9303
---

Filed by the `sectarms/join-retire-plane-wall` lane (2026-12-14).

## What

A lofted solid stood flush on a brick's face (or a brick around it
sharing a cap's plane) puts each spline wall's rim, an edge of the
wall lying in the brick's plane, against that plane. The germ along the
rim rides the plane × spline section's component at its foot
(`topo::boolean::join::germ_branch`), and that section runs along the
side of the wall's knot rectangle: `geom_brep::pair_section` classifies
it `Side`/`Corner` and mints no carrier
(`NoCarrier::WallRegion`). The union refuses there, in either order:

`GermSectionUnbuilt { a_kind: Nurbs, b_kind: Plane, why: Carry(Unminted(WallRegion)) }`

Measured at the witness ε in `sweep`'s
`spline_subtract_intersect_census`:

- `every_op_of_a_spline_operand_refuses_typed_or_builds_right`, the loft
  prism's straight rims: "stacked under, wide", "stacked over, wide (a
  flush slab on the cap)" and the other flush placements, O∪B and B∪O;
- `a_lofted_cylinder_flush_on_a_brick_reads_its_rim_on_the_carried_section`,
  the lofted cylinder's round rims, stacked under and with a brick around
  it sharing its bottom (pinned there as the stop).

The intersections and differences of the same placements stop earlier,
at `NurbsExtentUnsupported`.

## What it needs

A carried component for a spline × implicit section lying along a side
of the wall's rectangle, where the section is the wall's boundary row
that the partner holds. The pinned row above
goes red when it lands and is re-pinned to the next stop then.

## Band (SECTARMS orchestrator, 2026-12-14)

P0, on PR 9283's review: a union of a lofted part with the box it stands
on is an ordinary operation on ordinary geometry, and bands are absolute
(`work/README.md`); that main refused it too does not lower the band.
When this lands it is the first time the plane × spline curved-edge
route (`germ_branch`, `join.rs`) builds anything: on PR 9283 every input
that reaches it refuses at `WallRegion`. Its row then holds the flush
lofted cylinder to its volume in the 8 of its 18 runs (three placements
× six operations) that reach the join; the other 10 stop at the
fallback's re-gate
(`a-spline-solid-flush-on-a-plane-face-refuses-at-the-fallbacks-nurbs-re-gate`).

## Carried (`sectarms/flush-rim-carried`)

A `Side` region is read as the branch along the wall's side row
(`ImplicitSection::region_rows`): the net's row verbatim, its pcurve the
side's own line, certified on the chart lane, limb 3 holding it by its
side arm, and carried on its cells as an open branch is. Every run of
the census that stopped at `Unminted(WallRegion)` now builds at its
closed form: the lofted cylinder stacked under (both unions), around it
sharing its bottom or both caps (O∪B, B∩O, B∖O), and the loft prism's
flush placements. The other runs of the same placements stop before the
join, at the containment fallback's NURBS re-gate, as they did on main:
`a-spline-solid-flush-on-a-plane-face-refuses-at-the-fallbacks-nurbs-re-gate`.

What stays refused, by pose. Limb 3's side arm holds no stretch of a
side that the boundary pass reads clear (C2; the clear test is Ev's
#3862 rule): `φ` along it on one side of the plane and the wall moving
further that way inward, where the wall meets the plane nowhere. So a
`Side` region's row certifies only where no stretch of it stands within
the band on the side of the plane the wall rises away from. A row on
the plane, or within the band on the wall's side of it, carries. A row
in the band but partly above it refuses
`Carry(SideRow(TubeNotOneArc { .. }))`. Examples are a row tilted above
it at one end, crossing it, or bumped `1e-10` above it, and the brick
turned `3e-13` rad about `x`. Where the whole row stands above it, the
pass clears the side, and the join refuses `JoinDesync`, as on main.
That case is
`a-brick-face-just-below-a-spline-rim-refuses-the-union-as-a-join-desync`
(P1), which bounds what "flush" means here. Pinned by
`a_side_regions_row_certifies_only_where_no_stretch_of_it_clears`
(`ssi/implicit_chart.rs`) and
`a_rim_partly_clear_of_the_plane_carries_its_rows_refusal`
(`carry_rows.rs`), both in the slow set, since a refused row spends
every one of limb 3's rungs.
