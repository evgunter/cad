---
id: a-moved-corner-on-a-round-wall-is-never-found-over-a-box
kind: issue
title: A moved corner that the Newton seeks on a round wall is never found over a box, since each step widens its root
status: parked
opened: 2026-12-27
priority: P1
cost: M
blocked_on: [a-cut-edges-carrier-is-not-known-to-lie-on-the-wall-it-was-cut-from, a-round-shell-whose-end-moves-spends-its-cavity-gates-pair-budget-over-a-box]
---

**What happens.** A moved corner is a Newton's root of the wall's implicit form along its edge (`analytic_root`,
`crates/topo/src/offset_derive.rs`): 24 steps `t - f/(g·d)` at the caller's scalar. Over a box each step reads `t` twice, so the enclosure can
double at every one, and the check at the end that the corner is on the wall (`OffsetDeriveRead::CornerOnSurface`) is left open.

**Measured (2026-12-27, ε 1e-9):** a line along `x` at height `z` over a cylinder of radius 1 about `y`, the root sought from its own place,
with the wall's place, its radius or the line's height moving by ±`w`. `Interval` and `Sym<Interval>` alike:

| `z` | `w` = 0 | 1e-13 to 1e-9 | 1e-7 and up |
|---|---|---|---|
| 0 | the root, exactly | open | open, or a graze |
| 0.5, 0.95, 0.9999 | open | open, or a graze | open, or a graze |

So it answers over no box at all, one of no width included where the numbers round. A body built along one axis does not come this way
(`offset_axial.rs`), and finds its corners over a box: a block with a pocket along its height, shelled, passes them at ±1e-9 and ±1e-6. Nor does a
corner that is transported, or lies on planes alone. What comes this way is a shell of any other body with a flat face across a round one: two
notches across each other, a groove beside a cross hole. (A part turn of a ring does not: its shell passes the corners with the Newton as without.)

**First step: the root from the crossing table.** Where the table has the crossing in closed form (`curve_face::cross`, `Place::Solved`: a line on a
quadric, a conic on a plane), `kept_root` takes it as it takes a corner's own past the middle, and the Newton stays where the table searches (a round
edge on a round wall). Tried in a probe (2026-12-28, ε 1e-9, every face moved by 0.03 m ± `w`), over three blocks with a pocket and a quarter ring:
every kept root is found, with its sense decided, at every `w` to 1e-3.

**Second step: a corner's roots are one point.** A corner of two planes X, Y and a wall C is found three times: the line X∩Y on C, the ruling C∩X
on Y, the circle C∩Y on X. Their distances are then measured (`corner_apart`). At ±1e-6 they read zero; at ±1e-3 the first round corner stays open in all
four bodies, its gap bounded by 2e-5 to 7e-5 m. The linear part cancels and the square is left, so it stops reading at a few 1e-6. Nothing need be
measured there, since the three are one point:

- At a point of X∩Y∩C let D be the sign of `det(n_X, n_Y, n_C)`. Each edge runs along ± the product of its two faces' normals, so its sine against
  the third face has the sign of ±D, the ± fixed all along a carrier on which its two faces stay transverse.
- X∩Y meets a convex wall at most twice, once in each sense, so D tells the two points apart.
- Each moved carrier that runs as its old one did against its two faces' normals keeps its ±. A root that keeps its sense then keeps D, so all three
  keep the same D and are the same point.
- That a moved carrier runs so has to be asked, and the senses do not ask it: C∩X is two rulings of opposite ±, and a corner on the wrong one reads
  the same sense as on the right one.

So the corner's root is to carry D, read once at the corner. The measure stays where a place is searched, a carrier is a fit, or the wall can be met more
than once in a sense (a cone, a torus).

**What stands before it.** The first step alone brings no document to its certificate (2026-12-28, the wall's thickness ±1e-7): two notches stop at `a-cut-edges-carrier-is-not-known-to-lie-on-the-wall-it-was-cut-from` and, with that waved
through, spend the machine's memory in the cavity gate (killed at 7 to 10 GB). A groove beside a cross hole does the same. With the first step and that
certificate waved through, a prism with a shallow round pocket and one with slanted sides do build at ±1e-7, driven through `offset_surfaces_together`.
But no verb of the editor reaches `kept_root` except the shell, and a shell's gate comes after its corners. So this waits for the gate and for that
certificate, and comes back when either a shell passes the gate there or a verb moves such a face with no gate behind it.

**A part turn of a ring stops in the same gate without coming this way.** With an edge's image proved on the face across it (`image_is_on`), a
quarter turn refuses in 30 s, its departure arm at depth 40, at the straight edge between the turned end and the flat top: two planes at a right
angle, along a line that ends on the two cylinders (`probe/off-drives`, case 0).

The probes are on `boxfinish/probe-table-roots-corner-gaps` at `3e9d3ba7a34` (never to merge): `probe/off-drives`, the environment variables `TABLE` for the
first step and `TRUST` for the certificate waved through.

**It hides others.** The sense of the old corner (`CornerSense`) and the touch about the root (`touches_about`) are asked after it, so what
they leave undecided over a box is not reached today: see
`work/leafrecord/an-offset-corner-drops-an-undecided-sense-of-its-crossing.md`.

**Done** when a document whose shell takes the general door (`OffsetDoor::General`), with a flat face across a round one, certifies over a box, with
its members' record: the cube with two crossing notches.
