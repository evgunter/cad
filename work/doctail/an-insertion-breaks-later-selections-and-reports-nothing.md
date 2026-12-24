---
id: an-insertion-breaks-later-selections-and-reports-nothing
kind: issue
title: an insertion into a chain breaks every later selection, reports nothing, and names a repair that is refused
status: open
opened: 2026-12-24
priority: P2
cost: M
---

**What happens.** A plate with ten cuts, a fillet and paint on the tenth.
Insert a cut before the fifth, or fillet another edge there, and re-point
the next cut to it. Every selection and paint on the later cuts stops
resolving. All seen by running it (branch `perf/probe-insertion`):

1. **The edit reports nothing.** `Applied.maintenance` is empty at each
   edit. Swapping two cuts reports `StrandedSelection` and
   `StrandedAppearance` for the same loss. DM7 says that the edit that
   strands a name reports it. From reading, `stranded_by_repoint` reports
   a name only where a node in it is no longer upstream, and after an
   insertion all of them are.
2. **The report depends on the order.** Re-pointing cut 6 and then
   deleting cut 5 reports the stranded selection. The other order ends in
   the same recipe, and does not.
3. **Nothing is offered**, though the wanted edge is whole and has one
   name in the new table.
4. **The recourse cannot be followed.** The refusal is a `Cascade` that
   says "repair the edge it derives from first". A `Rebind` of that edge
   is refused (`RebindNoReferences`), since no selection holds its name.

**What PR 10510 changes.** Its question 2 asks Ev whether a cut leaves
the names of what it keeps. If so, 1 to 3 go away for a chain, and what
stays is 4, and 1 for a name that the inserted operation divides, merges
or removes. If not, all four are owed. Wait for that answer.

Filed by the PERF orchestrator.
