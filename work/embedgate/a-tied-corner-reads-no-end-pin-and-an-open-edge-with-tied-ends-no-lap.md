---
id: a-tied-corner-reads-no-end-pin-and-an-open-edge-with-tied-ends-no-lap
kind: issue
title: At a tied corner the question reads no composed corner, and an open edge whose ends are tied is read by no lap: both need the tie's own distance as a residual
status: open
opened: 2026-12-23
priority: P3
---

## Finding

A face's lifted boundary names its cells by the class of a tie
(`clearance::PointTies`, `clearance::boundary_of`). Two readings main built
read the body's own cells, and each is withheld where a name is a tie's.
The orchestrator ruled both in the merge of main `a706d710cda`: withhold,
and price the readings later.

- **The composed corner read** (`injective::corner_on_its_anchor`). Under a
  separator through the vertex `V`, at a corner spelled from a shared
  edge's end, it sums the edge's end pin at `V` and check 5's residual and
  decides the sum once. A pin is measured from the edge's own vertex. Where
  a record ties that vertex to another, the separator may stand at the
  other's point, and the distance between the two, up to the band, is in
  neither residual. `injective::Facts::end_pins` keeps no pin at a tied
  name, so the corner is spelled from the first edge's end and read by its
  value.
- **A closed spline edge read by laps** (`injective::CarrierLaps`,
  `injective::Params::of_curve`). It reads the carrier's two ends as one
  point to the edge's end tolerance. An open edge whose two ends are tied is
  closed by its names, and its ends stand apart by the tie's distance too.
  `injective::Rim::tied_ends` marks it, and it is read on its span. A
  conic is held to the same, since its span is no whole turn there.

Neither was seen to refuse a body: both were found by reading.

## What would read them

**The tie's own distance as a third residual.** The confirm that keeps a
record tie reads its two points within the band. Kept with how it was
decided (`geom_brep::Recorded`), it would be one more term of the corner's
sum, and of the join's gap. At a point scalar a pass counts the whole band,
so a sum holding two never decides: the gain is at the enclosure scalars.

**A point-key tie has no distance**: its vertices are one point. A pin kept
there needs its own argument, that the pin and check 5's residual are of one
edge, since a tied edge's rim is read on its class's least edge's carrier.

## Beside it

**The other readers of "closed" by name were asked the same question.** An
image's `Iso::full` now needs the body's own two ends to be one vertex: an
arc of nearly a turn between tied ends is not its whole chart line. A chart
row's lap (`injective::ChartCurve::deck`) stays open to a name: it is read
only where the row's own two ends stand within a rounding of whole turns,
and the lap's shift holds their displacement.

**Still to ask.** `injective::near_run::Keyed::rests_beside` starts a head
at each shared vertex by name. Nothing asks the rests yet; the unit that
wires them must ask whether a tied vertex is such a start. The function's
doc says so.
