---
id: a-run-window-could-refuse-a-carry-a-span-window-would-pass
kind: issue
title: A chart tube laid as runs could make the spline x implicit carry refuse where a window per span would not, in a pose family no row has found
status: open
opened: 2026-12-22
---


Filed by the `sectarms/teapot-tour-cost` lane (PR 9744), which lays a
chart tube's windows over runs of spans and dropped a carry fallback it
had built for this case.

## What

Limb 3 lays a chart tube's windows over runs of spans
(`ChartLayout::Runs`, `crates/geom-brep/src/ssi/certify.rs:2565`): a
run grows while its hull stays within `RUN_EXTENT_PADS` of the graded
pad along each axis (`certify.rs:2434`). The ladder lays the windows
per span (`ChartLayout::Spans`) when a refusal the layout can change
answers on runs (`chart_ladder`, `certify.rs:3355`). The certificate
records the layout, and every reader of the tube reads it, including
the spline x implicit carry (`Enclosure::first`,
`crates/geom-brep/src/pair_section/spline_implicit/cells.rs:357`).

The carry has no such fallback. Two arcs of a section are held apart on
their cells (`cells::apart`, `cells.rs:840`, called from `listed` at
`spline_implicit.rs:1296`), each cell widened by the band's escalation
`e`. An axis-aligned window over a run of slope `s` reaches
`pad + s·(run + pad)` across its line, farther than its spans' windows.
So a run's window can stand within `e` of the other arc where no span's
window does, and then the arcs refuse `PadsMeet` where per-span windows
would carry.

## Why no proved tube in the two-line pose family needs it

The case was built by hand: two parallel lines a rung and a tenth
apart, cut by a slanted rod on the flat wall, at a rung of `0.005`,
with spans half a rung long and pads of a rung, escalating at `1e-5`
(ε = 1e-6). Laid as runs, a window's far corner stood 6.8e-6 from the
other line, inside the escalation, and the arcs refused `PadsMeet`.
Laid per span, the corner stood 1.3e-4 short.

That certificate is one the kernel cannot make. A pad of a rung is more
than half the gap (`0.55` rungs), so every window crosses the rod's
midline. There the partner's gradient across the line changes sign,
and the chart probe refuses both layouts (`Straddles`). The probe
proves a window only while it stands short of the midline, which takes
pads under about half the gap.

- A tube certified on runs is proved on runs, so each run window
  stands short of the midline, and its corner is more than half the gap
  from the other line. For that corner to come within `e` of the other
  line, `e` would have to exceed half the gap. The family has no node
  ends, so no window is graded, and a span window is nested in its
  run's window and stands farther still. (Under node grading a run's
  pad is graded for the run's hull and can be narrower than a span's,
  so the nesting does not hold there.)
- At that size the two lines' bands overlap, and the section refuses
  whatever the layout.

So no tube the probe proves in this family needs the fallback. The
cells row
`two_arcs_a_rung_and_a_tenth_apart_are_carried_each_point_on_its_own`
(`crates/geom-brep/src/pair_section/spline_implicit/cells/rows.rs:737`)
now carries the lines at pads of 0.4 of a rung, over spans an eighth
of a rung long so its chain still lays runs, and asserts that the probe
proves them (`chart_proves`, `certify.rs:3560`). It passes at three ε.

## What is unproved

Other pose families are not covered by this argument:

- arcs that are not parallel lines;
- a partner whose gradient across the line changes sign between the
  arcs away from the midpoint. Between two zeros of one form along a
  transverse line its derivative vanishes somewhere (Rolle), so a sign
  change always lies between the arcs. Where it lies nearer one arc,
  the other arc's proved windows may reach to within less than half
  the gap of it, and the argument above does not bound them;
- curved arcs, where a run's hull bulges toward a neighbour.

No row shows one of these refusing on runs and carrying per span.

## What a fallback would look like

If a pose ever shows that the carry needs a fallback, it would sit in
`listed`:

1. Where `cells::apart` returns `PadsMeet`, or where `ray_at` refuses
   for an arc whose certificate is laid as runs, re-prove that arc
   with the chart probe per span. Use the rung, pads and node boxes the
   certificate records, judged as `limb_three` judges a rung.
2. Replace the certificate's tube, box count and transversality, and
   keep its first two limbs.
3. Re-read the cells and hold the arcs apart again, once.

The lane built this on `sectarms/teapot-tour-cost-layout-wip` at
a9a4bd1ef18 (`chart_reproved_per_span` with `carried_section`). It
dropped the build because no provable fixture turns it red.

## Done when

Either a row in a new pose family shows a proved tube laid as runs
refusing the carry where per-span windows carry, and the fallback lands
with that row; or the argument above is extended to the carry's whole
domain, and this item closes on it.
