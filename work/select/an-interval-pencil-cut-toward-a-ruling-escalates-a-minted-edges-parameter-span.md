---
id: an-interval-pencil-cut-toward-a-ruling-escalates-a-minted-edges-parameter-span
kind: issue
title: At Interval a pencil (cylinder under a coaxial frustum) cut toward a ruling does not split: a minted edge's parameter span escalates at interval_span_forward, where the f64 body builds
status: closed
opened: 2026-11-30
closed: 2026-12-24
priority: P2
cost: M
---



## Finding

From `embed/cone-image` (2026-11-30), found building a negative for the
injectivity certificate; not chased.

**The body.** The profile `(0,0) (0.5,0) (0.5,1) (0.2,1.6) (0,1.6)`
revolved a full turn about `y` (a cylinder of radius 0.5 and height 1
with a coaxial frustum to radius 0.2 on its top), split by
`topo::splitting::split` with the plane through `(0, 1, 0)` whose
normal is `y` tilted 0.4 toward `+x`: `(sin 0.4, cos 0.4, 0)`. The
plane crosses the seam circle between the two walls at `z = ±0.5`, and
its tilt is toward the rulings the revolve door splits the walls on
(`±x`). `pencil_cut` in
`crates/sweep/tests/self_intersection_proves_injectivity.rs`, cut
`(1.0, 0.4, 0.0)`.

**At `f64`** the split builds, both sides, 5 faces each.

**At `Interval`** it refuses, the same payload for both sides (the
split refuses before a side is taken), at ε = 1e-9:

```
Join(Euler(DescriptionUncertified { edge: Minted, error: Escalated {
  check: ParamSpan, sample: 4294967295, cause: Indeterminate {
    margin: MarginDiag(Enclosure { lo: -3.410841056178692,
      hi: 6.821682112357386, tag: None, zero: ZeroWord(0) }),
    terminal_sliver: false, band: Band { zero: 1e-9, escalate: 1e-8 },
    predicate: Some("interval_span_forward") } } }))
```

The margin's enclosure is metres wide and straddles zero: a minted
edge's stored parameter span is not decided forward
(`FORWARD_ROW`, `crates/geom-brep/src/certify.rs`). The same body cut
with the tilt turned off the rulings (`(1.0, 0.4, 0.7)`,
`(1.02, 0.5, 0.7)`, `(0.97, 0.3, 1.3)`) builds at both scalars. Which
edge is minted with that span, and whether the width is the span's own
or the metre's, was not traced.

**Band P2**: interval propagation, the band's standing example; a valid
body the certified scalar cannot build, no wrong answer.

## Pin

`self_intersection_proves_injectivity::a_pencils_cut_holds_on_both_sides_of_its_walls_seam_in_every_pose`
matches this refusal by variant on that one cut and fails on any other
error, so the day the cut builds at `Interval` the row goes red and
takes its `Interval` leg.

## Builds after `conic/quarter-turn` (2026-12-13, PR 9138)

With a section's arcs seamed on one axis the conic decides
(`geom::Ellipse::seamed_across`, called by `chord_arc` in
`crates/topo/src/chord_join.rs`) in place of the vertex nearest each
arc's middle, the cut `(1.0, 0.4, 0.0)` splits at `Interval` on both
sides and every pose reads `Embedded`. The pin
`self_intersection_proves_injectivity::a_pencils_cut_holds_on_both_sides_of_its_walls_seam_in_every_pose`
now asks that leg like the other three. Traced only as far as this: the
old per-arc rule decided its quarter turn on `|sin| − |cos|` of the arc's
middle, which a cut toward a ruling can leave straddling at `Interval`,
and a straddle hulls both seams; that the escalated span was this
hull was not proved. This row's owner closes it.

## Closed (2026-12-24, tracker clean-up): fixed

PR 9138 fixed it: the cut `(1.0, 0.4, 0.0)` splits at `Interval`. `a_pencils_cut_holds_on_both_sides_of_its_walls_seam_in_every_pose` asks that leg like the other cuts, with no exception left.
