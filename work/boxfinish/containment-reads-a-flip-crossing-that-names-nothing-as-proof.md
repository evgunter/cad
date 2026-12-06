---
id: containment-reads-a-flip-crossing-that-names-nothing-as-proof
kind: issue
title: The drive's containment reads boundary leaves refused FlipCrossing as proven off the witness's branch, including ones whose evidence names nothing
status: closed
opened: 2026-11-24
priority: P1
cost: M
branch: boxfinish/parted-gate
closed: 2026-12-06
pr: 8455
---


Found by all three designers weighing
`a-parted-path-with-no-turn-is-reported-as-an-empty-flip-crossing`
(2026-11-24), by reading; not measured.

`editor_core::drive`'s containment (`MeasureAccounting::containment`,
`drive::contained`: E2's chamber containment) reads "every boundary
leaf is `FlipCrossing`" as "all mass outside the box is provably off
the witness's branch, so the unresolved budget is exact". A
`FlipCrossing` whose evidence names nothing is no such proof: it is a
leaf whose record differs from the witness's with no decision shown
turned. While PR 7344's defect stood, every curved depth-0 drive
reported containment on that. The range search already declines to
read an empty flip as proof (`Unproven::FlipUnfounded`); containment
and the viewer's "boundary at the current value" do not.

It falls with the parted-path weighing's final state (a `FlipCrossing`
names what differs, by type). Until that lands, the first step is a
row pinning containment against a boundary leaf whose flip names
nothing. P1: a containment claimed on nothing is a wrong answer a
consumer reads. (BOXFINISH orchestrator)

## Closed

By the parted gate (`boxfinish/parted-gate`, 2026-12-06). What
`drive::contained` reads, as fact on that head: a boundary leaf counts
only when it is refused `RefusalReason::FlipCrossing`, and a
`FlipEvidence` holds at least one named decision by type (a private
first `Turn` beside the rest; no constructor takes none), so every leaf
containment counts names a decision answered with the other definite
sign. A leaf whose record parts with no decision turned is
`RefusalReason::Parted`, and one such leaf on the boundary makes
containment false. The range search reads a flip the same way: a
difference only off the interval holding the current value, which is
`Unproven::Floor` (`Unproven::FlipUnfounded` is gone), so the viewer's
"it builds, differently" is said only of a named flip.

What remains is not this row: whether a named flip that moves only
coordinates proves the mass off the witness's branch (318 measured,
`a-lane-choice-is-logged-as-a-choice-so-a-turned-one-refuses-a-leaf-the-general-lane-serves`).
Containment's rule was not widened. (BOXFINISH parted-gate lane)
