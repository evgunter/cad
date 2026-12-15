---
id: a-gather-under-a-union-parts-at-a-box-on-the-census-question-the-lanes-ask
kind: issue
title: A ⊔ taken by a union parts at a box leaf: the census at the taker asks a curve-pair chord at the box lane where f64 asks the edge-face residual
status: closed
opened: 2026-12-13
priority: P1
cost: M
refs: [a-moved-gather-leaf-is-finished-again-at-f64-without-its-census-so-the-lanes-part-at-its-taker]
branch: boxfinish/gather-taker-census
pr: 9192
closed: 2026-12-13
---


Found by the gather-carries lane's trace for PR 7723 (2026-12-13), on
that PR's head merged with main `fd29d721c3`, and the same on main
alone, so it is not that unit's.

**The document.** A ⊔ of the union of two blocks turned about z by a
driven angle at x = 3 cm, plus one copy at rest at x = −3 cm, taken by
`Union{[gather]}` (through `lone_member` → `Held::finished` →
`finish_assembled`; the records sit at the union node), range-driven
with `drive()`.

**What happens.**
- At ±0.01 rad the leaf finishes from the root and the root is refused
  `Parted` at node #89, step 1. On main the root fails `UnfinishedLeaf`,
  bisects, and both halves are `Parted` at the same node and step.
- At ±0.6 rad, where the carry holds, the leaf logs 653 entries against
  the witness's 293. At step 1 the witness holds
  `pm_census_ef_residual` (Choice) where the leaf holds
  `curve_pair_span_end_chord` (Choice): the census at the box lane asks
  a different question from the one `f64` asks.
- At ±0.8 and ±0.6 with 16 leaves, both trees bisect and refuse every
  leaf on budget; the narrower boxes carry and still do not certify,
  because they part here.

**What it is.** Not the moved-⊔-leaf defect (`refs`): this ⊔ is not
moved, and its members are finished once. The two lanes take different
routes through the census at the taker and both routes are on the
record, so the records differ with no decision turned. `Parted` is
typed only while rows like this one are open (Ev, PR 7700,
2026-12-05).

**Final state.** One drive's two lanes ask the census the same
questions at a taker, or the route is not on the record. Whether that
is the lane-partings unit's ground (`probe/briefs/lane-partings.md` on
`boxfinish/briefs`) is for that unit's report to say; the fix names the
site where the box lane chooses the chord reading.

**Measurement owed.** The count of leaves over the box-lane suites and
the tour that part at a census `Choice` whose role differs between the
lanes.

The cut-of-⊔ variant is no witness: its Boolean fails first
(`ShellWitnessExhausted`, `bool_point_in_solid_plane`).

## Closed (2026-12-13, PR 9192)

A `⊔`'s census is decided once, by its gate, for every reader of the
value at the box scalars, and by its door's finish at `f64`, `Probe`
and a dual. `topo::CensusedLeaf` says which by type (`Finished` or
`AtItsGate`), so the taker asks the census question the f64 lane asks.
The single FULL review and its delta read (Opus 5.5) are taken; the
last fix list (guards carried by type, one `Arrivals`, the gate's key
naming the symbolic session) was read by the orchestrator at
4972fc422d, hosted green (run 49151674717).
