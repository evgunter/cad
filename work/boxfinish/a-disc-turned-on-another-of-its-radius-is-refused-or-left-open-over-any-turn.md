---
id: a-disc-turned-on-another-of-its-radius-is-refused-or-left-open-over-any-turn
kind: issue
title: A disc standing on another of the same radius, turned about their axis, refuses or leaves its boolean open over every box on the turn tried
status: open
opened: 2026-12-24
priority: P2
---


Found while looking for a document in which one arc is centred on another of
its circle (`a-centred-flush-unions-record-parts-on-whether-two-middles-are-one-point`).

**Measured**, `Sym<Interval>`, ε 1e-9, on the branch of that row's PR. Two
discs of radius 1 and height 1 on one axis, the second standing on the first and
turned about the axis by a variable that is boxed alone; the first's rim is two
halves, the second's as below, its seams at `phase`.

| second rim | ±1e-6 | ±1e-3 and ±1e-2 |
|---|---|---|
| halves, 1 rad | the union builds with 26 open, the intersection with 14, the first at `AzimuthCut::Chart` | both refuse on containment, a loop's boundary: `[0, 7.9e-6]`, `[0, 8.1e-4]` |
| halves, a quarter turn | the union refuses, the intersection leaves 4 open | both refuse, `[0, 2.5e-6]`, `[0, 2.5e-4]` |
| quarters, 0.5 rad | both refuse `RegionRayExhausted` | both refuse, `[0, 7.4e-6]`, `[0, 7.5e-4]` |
| quarters, an eighth turn | both refuse on containment, ±1e-6 | both refuse, `[0, 8.7e-6]`, `[0, 8.8e-4]` |

**The 1 rad pose is a special one**, which this row first took for an ordinary
one: the first disc's seam then lies at -1 rad in the second's chart, and -1 is
where the angle window is cut (`geom::azimuth::ANGLE_WINDOW_START`). All 26
decisions left open there are `AzimuthCut::Chart`.

**At 0.7 rad**, which lines up with nothing, the union (traced 2026-12-24):

| box | read |
|---|---|
| ±1e-6 | builds with nothing open, and its record parts from the `f64` build's: 20416 decisions and 20383, first at entry 18960. Cured (below) |
| ±1e-4, ±1e-3, ±1e-2 | refuses on `CarrierRead::Gap`, `[0, 8.5e-8]`, `[0, 8.5e-6]`, `[0, 8.7e-4]` |

**Who asks.** The first refusal is a vertex of one disc placed against the rim of
the other (`reduce::vertex_on_face`, through `contain::cycles_pre_pass` to
`containment.rs`'s `hit`). It is another body's point, so nothing gives its place
on that rim beforehand, and the question is needed. What is wrong is how the gap is formed: as
the distance from the point to the circle evaluated at the point's own angle. The
angle is an `atan2` and the circle a `cos` and a `sin` of it, which the forms do
not reduce. That is
`work/boxfinish/a-circles-closed-foot-leaves-a-second-order-remainder-in-its-gap-over-a-box`.

**The gap's closed form alone does not cure it** (tried in a scratch build:
`circle_clearance` for a circle's gap). Containment then passes, and the union
refuses where the vertex splits the rim: `certify`'s `EndpointEnd` compares the
vertex with the circle at the split's angle, which is the same expression, and
reads the same `[0, 8.5e-8]` at ±1e-4.

The quarters at 0.3 rad refuse `RegionRayExhausted` at ±1e-6 and on the gap at
±1e-3.

**±1e-6 holds the `f64` record** (2026-12-24): the parting was a re-chart that dropped
restated edges' rows at the box scalar alone
(`work/topo/a-re-chart-keeps-a-restated-edges-rows-by-same-value-so-the-symbolic-scalar-drops-them`,
closed). Pinned by
`a_flush_pair_unions_over_a_box_interval::a_disc_standing_on_another_unions_over_a_box_on_its_turn`.

**Done** when the 0.7 rad pose holds the `f64` record over ±1e-3.
