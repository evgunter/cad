---
id: a-walls-aim-hangs-from-its-moving-edge-so-its-ray-reads-a-box-a-tenth-as-wide
kind: issue
title: A wall's aim hangs a fixed step under its moving top edge, so its ray reads only a box a tenth of the height wide
<<<<<<< HEAD
status: dispatched
opened: 2026-11-15
priority: P1
cost: M
branch: boxfinish/form-remainder-bound
=======
status: closed
opened: 2026-11-15
priority: P1
cost: M
closed: 2026-12-20
branch: boxfinish/form-remainder-bound
refs: [a-walls-ray-stops-at-the-top-caps-turn-past-three-tenths, the-read-doors-exact-method-reads-the-plain-form-where-a-selects-atoms-have-no-enclosure]
pr: 9657
>>>>>>> origin/main
---


Found by the ray-readings unit
(`an-aimed-rays-other-readings-still-carry-a-moving-faces-box-twice`,
branch `boxfinish/ray-readings`), measuring which reading stops which
aimed ray on the extrude door's slab at depth `1 ± w` (`Sym<Interval>`).

**What stops a wall's ray.** `side_reader::loop_aim` steps from a point
`m` of the face's first edge in walk order. On the door's slab and on
the fixture brick a wall's first edge is its TOP edge, so the wall's aim
stands a fixed step (`0.19` on the unit slab) under an edge that rides
the boxed depth `h`. Every member's ray passes that edge `0.18964` away
and crosses the cap's plane at advance `−1.628`, at every depth (read
at `f64`, depths 0.75, 1 and 1.25). Over the box the walk reads those
between separately stored copies of `h`: the aim's `z` (from the first
edge's stored line), the cap's plane origin, the other top edges'
lines, and the upright edges' far ends. Each difference of two of them
is `h − h`, which is not zero at `Interval`.

**What the unit took, and what is left.** The unit re-posed the loops'
turn and the aim's step, which carry the caps' rays; neither moves a
wall's ray, which reads to `± 0.05` on the door's slab before and
after. Three readings stop it, none of which can be re-posed from what
the walk holds by arithmetic:

- the advance to the cap's plane over the wall, and so the turn of
  that cap about the crossing (`side_at_infinity_winding`, the first
  stop, at `± 0.06`). Reading that advance from the aim's own edge
  lifts the walls to `± 0.09` (measured, not shipped):
  `the-aimed-faces-advance-is-zero-only-through-its-first-edges-incidence`;
- the ray's gap from its own top edge and from the top edges of the
  other walls (`side_at_infinity_edge`): the aim's `z` against an
  edge's line;
- the span test of an upright edge beside the aim
  (`side_at_infinity_edge_span`): how far the closest point lies under
  the edge's top end, `h` (the aim's) against `h` (the edge's length).

The caps' rays carry the slab instead: both read at `± 0.25`, the
bottom cap's to `± 0.46`.

**What would lift it.** Either of:

- the symbolic tier valuing a form that is constant in the parameters
  (`(h − s) − h` is `−s`): `Sym` proves a zero form today and values
  nothing else (`crates/geom-core/src/sym.rs`);
- a wall's aim stepped from an edge that does not move. That changes
  where aims land at `f64`, which is SIDETIES's ground
  (now HONEJOIN's: SIDETIES merged into it on 2026-11-20, `work/honejoin/program.md`).

**Who it holds.** No red row: a prism reads by its caps. It bounds a
body none of whose planar faces is square to the moving direction, and
it is why the walls' rays are not asked for in
`side_reader::boxed_brick_rows::a_lined_boxed_brick_reads_by_its_caps_own_rays`
and in `sweep`'s
`an_aimed_ray_over_boxed_door_bodies::a_door_slab_reads_its_side_by_its_caps_rays_over_a_wide_box`.

**The test that says it is closed.** Those two rows read all six aims
at `± 0.25`.

**Re-parked 2026-12-05.** The fixed ray this row waited on is not built
(`the-side-readers-ray-rides-the-body-it-reads-over-a-box`, "Closed"):
a first-order reading of the same asks reaches every width the fixed
ray did and more, with no mechanism for the ray. The row now waits on
the read door (`[ev]` PR 7852); when that is built, re-measure this
row's fixture and close it or say what is left.

## 2026-12-20: re-taken after the two doors

**MOVED.** The walls' rays read twice as wide a box as the row says,
and the closing test (all six aims at `± 0.25`) does not hold.

Measured on main `3cee88e99a`, ε 1e-9, `Sym<Interval>`, each face's
own aim (`sweep` `remeasure_after_the_doors::remeasure_door_slab_each_aim_per_face`
and `topo` `side_reader_remeasure_rows.rs`, both `#[ignore]`d, added by
this re-take):

| body | walls read to (the row) | walls read to (main) | caps |
|---|---|---|---|
| the extrude door's slab | ± 0.05 | ± 0.1 | top ± 0.6, bottom ± 0.46 |
| `lined_brick` | ± 0.05 | ± 0.1 | the same |

**What stops them now**, each wall's ray across the top cap (face
`1v1`), every wall alike:
- at `± 0.12`: `side_at_infinity_winding`, the top cap's turn about the
  crossing (`solid_contain::turned_inside`, solid_contain.rs:3559),
  margin `[−4.71, 1.90]`;
- from `± 0.15` to `± 0.46`: `side_at_infinity_edge`, the ray's gap
  from the top cap's edges (`solid_contain::edge_meets`, the
  `decide_magnitude` on `pass.gap[0]` from `census::line_passes`,
  solid_contain.rs:3285), `[0, 0.657]` at `± 0.15`, `[0, 0.879]` to
  `[0, 0.998]` at `± 0.25`;
- at `± 0.6`: the same predicate at the wall's own face.

So of the row's three readings the advance and the turn are lifted to
`± 0.1` (the read door: the expression of `h − h` is zero), and the
edge gap is now the first stop past `± 0.12`. The span test of an
upright edge (`side_at_infinity_edge_span`) is not reached.

**The smallest unit that would close it.** The gap is
`census::ee_lines_closest`'s: `|e·n|/s` (`gap_from_ends`, `s` the root
of `|d × e|²`) less a hand rounding charge (marked
`bare-rounding: re-pose`), taken from four end pairs and intersected by
`max`/`min` (`both_enclose`), clipped at `0`. Every member's gap is
`0.19`, and the read encloses `[0, 0.88]` at `± 0.25`. Under ERROR-DESIGN
E12 (no site re-spelled for the box's sake) the site is not to be
re-posed into a form the door reads. The unit is therefore the door's.
Trace which part of this expression the read's certified enclosure does
not carry (the absolute value, the root, the four-way `max`/`min`, or
the charge, which is owed a re-posing on its own account and is
probably not the box's), and make the tier enclose it. Then re-take the
winding at `± 0.12`, which is the next stop. The trace is not taken
here.
The design fork, stated and not weighed: whether the read door's
expression enclosure carries piecewise operations (`abs`, `max`, `min`)
and roots, or such a margin is read as opaque. The row's other arm, a
wall's aim stepped from an edge that does not move, is HONEJOIN's
ground and is still an alternative; it changes where aims land at `f64`.

**Correction to the re-take (2026-12-20).** The re-take's "smallest
unit" reads as if the edge gap were the first stop and the turn the
next. At main `3cee88e99a` the turn binds first, at `± 0.12`
(`side_at_infinity_winding`), before the gap (from `± 0.15`).

## 2026-12-20: decided by two designers, built, closed

Two designers weighed the fork independently and agreed after two
rounds (record: `analysis/design-fork/gap-a-read-encloses`, both
rounds' reports under it). The read door encloses every operation the
re-take named; the width came from the first-order form never learning
from its range. Built on `boxfinish/form-remainder-bound`: `sym::read`'s
`make` keeps the meet of the form's own remainder band and its range's,
`mid(v) ± (rad(v) + Σ|kᵢ|)`.

**The closing test holds.** Both rows read all six aims at `± 0.25`
(`side_reader::boxed_brick_rows::a_lined_boxed_brick_reads_by_every_faces_own_ray`,
`sweep`'s `an_aimed_ray_over_boxed_door_bodies::a_door_slab_reads_its_side_by_every_faces_own_ray_over_a_wide_box`,
both renamed for what they now assert). Measured on both remeasure rows
(ε 1e-9), each wall's first stop:

| half-width | caps | walls |
|---|---|---|
| `± 0.025` … `± 0.25` | `Out` | `Out` |
| `± 0.3` | `Out` | `side_at_infinity_winding`, `[−5.08, 4.21]`, value invalid |
| `± 0.45`, `± 0.46` | `Out` | `side_at_infinity_edge` |
| `± 0.5`, `± 0.6` | top `Out`, bottom `side_at_infinity_edge` | `side_at_infinity_edge` |

**What is left**, filed on READREACH: the turn at `± 0.3`
(`a-walls-ray-stops-at-the-top-caps-turn-past-three-tenths`; not
`an-invalid-value-the-door-reads-defined-and-straddling-is-undecided`,
since a `Held` walk reads the same width), the edge gap at `± 0.45`
(`the-read-doors-exact-method-reads-the-plain-form-where-a-selects-atoms-have-no-enclosure`),
and its condition (`the-early-forms-are-not-forgotten-when-a-bracket-moves`).
