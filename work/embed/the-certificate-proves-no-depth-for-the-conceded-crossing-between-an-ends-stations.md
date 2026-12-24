---
id: the-certificate-proves-no-depth-for-the-conceded-crossing-between-an-ends-stations
kind: issue
title: the certificate proves no depth for the conceded crossing between an end's stations
status: closed
opened: 2026-12-06
priority: P2
cost: M
rides_with: no-run-gates-a-cells-certificate-and-tier-3-keeps-none-for-the-question
design: true
refs: [8533]
pr: 8634
branch: embed/contact-depth
closed: 2026-12-14
---


## The finding

Beside a tangent contact (two faces leaving what they share along one
tangent ray) the stored faces may truly cross by a small depth, which
the embedding certificate concedes. On PR 8059 (2026-12-03) Ev asked
how deep ("by how much? < eps?") and was told at most ε. Three
designers traced main on 2026-12-06 (the lengths fork; the analysis
record is on the branch
`analysis/design-fork/what-the-certificate-may-multiply-by-a-length-once-no-run-is-kept`)
and agree:

- **At an edge's end, at tier 3's stations**: bounded, ε/(4K).
  `dihedral::read_dihedral` classes an end `Smooth` only where
  sin θ × the folded arm reads Zero (within ε), and
  `tangent_second_order` decides the sagitta past the band at the same
  `folded_lever_arm`; the arm cancels from rate² ÷ (2κ).
- **At a tied vertex**: bounded over every cell the certificate
  passes, ε/(4K), by `injective::tied_parted`'s own two readings at the
  tie's arm (`level`, and the bends' sagitta). Tier 3's tie alone
  would allow K·ε/4.
- **At a lens node**: bounded over the cell, ε, by the pencil's
  residual decided Zero.
- **At an edge's end, between tier 3's stations: nothing bounds it.**
  `injective::curving` takes the first-order rate as zero on tier 3's
  `End` and `end_parted` reads no rate over the cell; tier 3 reads
  stations (`edge_wedge.rs`, `interior_stations`), not cells, and an
  end is legal by its stations
  (`work/select/a-wedge-end-is-legal-by-its-stations-not-certified-along-the-edge.md`,
  whose 2026-12-04 note first recorded this). A strict sign of the
  relative curvature over a cell bounds no depth: the crossing is
  rate² ÷ (2 × the least relative curvature), unbounded as that
  curvature tends to zero. The sagitta at the run never bounded it
  either.

No body is known that reaches it. It is not shown unreachable.

## The fix, and where it waits

The designers' agreed answer is that the certificate read that depth
as a distance over each cell, decided within ε, which is the lengths
fork's question to Ev. If Ev takes it, the unit this row rides with
builds it (its second part), and this row closes with it. The
correction to what Ev was told is stated in that PR's body.

## 2026-12-14: the depth is read (`embed/contact-depth`, PR 8634)

`injective::contact_depth` reads, over each cell beside an `End` (and a
`Seam`) edge, `sine² / (2·κ_least)` and decides it within ε through
`order_two::depth_within`, the sine enclosed along the contact
(`sine_along`), not over the cell; a corner point by `corner_depth`.
The contact's point is read first and a failure there refuses at once
(`EngineRefusal::TangentContact`). `curving` no longer stands alone:
its strict sign is one of the two readings, and the run's sagitta is
gone. The fix this row waited on is that unit's.
