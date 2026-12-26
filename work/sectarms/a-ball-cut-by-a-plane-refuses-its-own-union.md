---
id: a-ball-cut-by-a-plane-refuses-its-own-union
kind: issue
title: A ball cut by a plane refuses the union of its two halves
status: open
opened: 2026-12-24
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

Not traced. `SectionLoopUndecided` is `join::loop_roles` finding no point
that tells which loop of a cut face is inside.
`a-loft-cut-in-two-does-not-unite-again` stops there too (its stop 9),
where the points it tried all lay on the other half. Whether the ball's do
is not known.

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
