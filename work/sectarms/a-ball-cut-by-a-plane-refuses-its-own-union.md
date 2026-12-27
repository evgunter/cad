---
id: a-ball-cut-by-a-plane-refuses-its-own-union
kind: issue
title: A ball cut by a plane refuses the union of its two halves
status: closed
opened: 2026-12-24
closed: 2026-12-25
priority: P0
---


Found by the `sectarms/guard-asks-the-faces-first` lane, beside the cut
torus.

## What

The ball has radius 1, its centre at the origin and its poles on `y`. The
brick fills `x` from `c` to 5, `y` from −3 to 3 and `z` from −5 to 5, so
its face `x = c` cuts the ball beside the poles' axis or through it. The
near half is the ball less the brick, and the far half their intersection.
Both build. Their union, which is the ball, is refused in both operand
orders:

| `c` | Refusal |
| --- | --- |
| 0, 0.3, 0.5 | `Join(BooleanJoin(SectionLoopUndecided))` |
| −0.4 | `CurvedBooleanUnsupported { kind: Sphere }` |

Run on main at `da474d7a6` by `topo::{subtract, intersect, union}`, at
ε 1e-6, 1e-9 and 1.37e-12, with the same refusal at each. The four cuts are all
that was tried: no other radius, axis or side.

## Why

Two causes, both in `crates/topo/src/boolean/join.rs`.

- **0, 0.3 and 0.5.** The join asks which loop of the cut lies inside the
  other half. One loop's region is the cut disc, flush with the other's.
  The other region is a sphere face with the rim as its only boundary, so
  all its vertices and edges lie on the other half and are no witness. The
  fallback reads the region beside a chord (`seam_germ_side`), but only
  where the chord's middle lay strictly inside one face, and here it lies
  on the other half's rim.
- **−0.4.** The far half keeps the ball's wrap edge whole, so the rim is a
  ring of its sphere face, and `choose_roles` closed a ring along an edge
  on planar faces alone. Past that, this cut meets the first cause too.

## Done when

The four unions are the ball, with its volume, in both orders at the three
ε, or each cause that is left has a row of its own.

## Read 2026-12-26 (nothing run)

Why `loop_roles` (`crates/topo/src/boolean/join.rs`) can find no point here:
its readings come from `complex_side` (`boolean/shell_witness.rs`), whose
ladder takes an interior point from planar faces only.
`stands::planar_offer` answers none where `face_plane` does, as on a sphere.
A region of ball patches therefore offers only its vertices and edges.
Likely, by inference: where the regions' edges lie on the other half's
boundary, both loops read no side, and `seam_germ_side` gave none either.
`work/cleavetail/the-uncut-shell-witness-reads-no-curved-face-interior.md`
(P3) is that limit, and its Evidence records a slab less a ball stopping
there with every witness on the boundary. The next step is to print the
two loops' tallies at `c = 0.3`. If all are on the boundary, that row is the
cause of the first line of the table. The refusal at `c = -0.4` is another
one, and was not traced.

## Closed

A chord on an edge of the other body now reads the region's direction
against the edge's wedge: at a convex edge one face's outside settles it,
at a concave one one face's inside (`wedge_side`). A match whose halves lie
either side of the segment's own edge is decided by which chords the join
mints, on a face of any kind, so the ring needs no closing. The four
unions are the ball in both orders at the three ε
(`crates/sweep/tests/a_body_cut_in_two_unites_again.rs`), as are the other
poles, a ball cut in three, cones, drums, and rims of several arcs there.

What is left has rows of its own:

- the difference and the meet of two halves where a sphere face has the
  rim alone refuse `CoincidentShell`
  (`a-balls-two-halves-refuse-their-difference-and-their-meet`). A witness
  inside a curved face would also retire the fallback above;
- the ball with its own half at the negative cuts
  (`a-ball-with-its-own-half-refuses-at-the-rims-one-vertex`);
- a union of halves cut by a tilted plane through the ball's own pole, or
  across its wrap edge
  (`a-ball-halved-by-a-tilted-plane-through-its-own-pole-refuses-its-own-union`);
- a match along an edge on a curved face whose halves lie otherwise
  (`along-edge-ring-on-a-curved-face-has-no-join-arm`).
