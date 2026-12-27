---
id: a-pinched-seam-region-has-no-witness
kind: issue
title: check 6 leaves a pinched seam region unread, and no body reaches that branch
status: open
opened: 2026-10-12
priority: P3
cost: M
refs: [4746]
---

## What

`crates/topo/src/validate.rs`, `seam_region`, marks a seam region
`pinched` when a boundary cycle passes through one vertex twice. Check 6
then leaves the region unread, because the side readers take simple
loops. No row reaches that branch: a mutant that ignores it survives
every suite (second review of PR 4746).

## Why no witness

A pinch needs a face that meets the region at one vertex alone. On one
sphere that face would lie on a second sphere entity coincident with the
first. The second review of PR 4746 measured both routes:

- `mef` minting such a face on a new coincident entity refuses
  `RechartUnvouched`: the run's edges are at rest on the old chart.
- STEP import merges coincident `SPHERICAL_SURFACE`s into one entity
  (`review_4746_2_import::review_4746_2_bowtie`).

A tangent pinch (a face touching the region along a tangent) has cusp
corners, which `sphere_loop`'s `props_sphere_loop_cusp` refuses before any
side is read.

## What closes it

Either of these:

- a door that reaches a coincident second sphere entity, plus a row on
  it that goes red when the branch is removed;
- the branch's deletion, once it is shown no body can reach it.

Until then the branch errs toward exemption, never toward a wrong read.

## Not the cover census's either (2026-10-20)

The cover census that closed
`a-seam-region-covering-the-sphere-twice-is-unread` and
`a-seam-region-whose-boundary-carries-both-poles-is-unread` skips the
pinched region too (`crates/topo/src/validate.rs`, check 6). A pinched
boundary cycle passes through one vertex twice, so it is no simple
loop. The census reads each loop's area through `solid_angle`, whose
Gauss–Bonnet anchor (`2π ∓ turning`) holds for a simple loop only, so
it would read a figure-eight's turning, not its area. Splitting the
cycle at its repeated vertex into simple loops would let the census
read it, but no body reaches the branch for a row to pin that, so the
row stays open as it is.

## A face's own loop can be pinched, and a wrap tip does not pinch one (2026-12-25)

An instrument in `read_seam_regions` logged every sphere region that the
fast sets of `topo`, `sweep`, `editor-core` and `step-import` read.

- **Four are pinched, so a body does reach the branch.** All are in
  `the_turn_at_the_pole_is_served_on_the_mark_at_both_bounds`
  (`crates/sweep/tests/a_plane_through_a_pole_cuts_a_cap.rs`), which cuts
  a hemisphere by a plane through its pole that touches its rim. The
  region is one face of one loop, and that loop passes a vertex twice. So
  "Why no witness" above holds for a second face that meets the region at a
  vertex, and misses a face that meets itself there. By that file's account
  the rest of the cut refuses its measure for a zero-angle corner; whether a
  sound body can have such a face is not shown.
- **A wrap tip pinches nothing**: 10,344 regions held one, and none of them
  was pinched. Both halves of a wrap edge lie in one face, so
  `surface_boundary::boundary_cycles` never takes them for the boundary, and
  passes the vertex where the edge leaves it once.

No row pins the branch yet: the four are of one member, so no census reads
them, and a mutant that ignores `pinched` has not been run on them.

## The cover census reads a pinched region now (2026-12-26)

A region of two faces or more whose circles are not read, a pinched one
among them, is counted by its faces' areas
(`geom_brep::props::quad::region_cover_by_area`), which never walks the
boundary. So a pinched region of two faces, both turned, is refused if one
is ever built. What is left of this row is the pole read
(`ReadRegion::side`), which still skips a pinched region, and that no body
has a pinched region of two faces for a row to stand on.
