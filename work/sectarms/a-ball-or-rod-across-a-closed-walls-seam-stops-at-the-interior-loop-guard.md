---
id: a-ball-or-rod-across-a-closed-walls-seam-stops-at-the-interior-loop-guard
kind: issue
title: A ball or a rod whose cut runs across a closed spline wall's seam refuses at the interior-loop guard
status: open
opened: 2026-12-30
priority: P1
cost: M
refs: [interior-loop-cut-in]
---

Found by the last drive of `every-driven-boolean-on-a-closed-spline-wall-refuses`
(2026-12-30, main with PR 12285).

The solid is `topo::test_support::barrel_solid(&wall, cuts, tol)`: one spline wall closed in `u`,
held as two faces. `straight_barrel()` is a rounded sixteen-gon of radius 1;
"the square" is a rounded square 2 m across, the same knots with the control points
(1, 0), (1, ±0.25), (1, ±0.75), (±0.75, 1), … on its sides, z = 0 to 1 (a probe's net, in no fixture).

A ball of radius 0.3 at (0.95, 0.03, 0.52), and a rod of radius 0.2 along x at
y = 0.03, z = 0.52, from x = 0.5 or from −2 to 2, refuse under every operation

`CurvedPairUnsupported { site: InteriorLoopGuard }`

on the straight, the bulged and the square wall, parted on the seam or off it,
at ε 1e-9 and 1.37e-12, and at 1e-6 where they were run. The seam is at y = 0 on
the +x side. The same ball and rods at 45°, clear of the seam, build with the
right volumes.

## Traced

The section closes in a loop that crosses the seam, so it is listed as two arcs
with a joint at each crossing. The guard's verdict on the ball's pair is
`Refusal::Undecided` (`crates/topo/src/boolean/section_cert.rs`): no witness point
of a component is placed outside a face or inside both. It is not
`Refusal::Loop`, which is what `work/germ/interior-loop-cut-in.md` is about.
Not read: which of the two arcs it stops on, and whether the guard is right to
ask at all, as the loop clear of the seam is cut in and never comes to it.

Done when these poses build, each with its volume against a second path.
