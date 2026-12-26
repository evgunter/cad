---
id: shared-area-ends-its-readings-by-a-spelling-of-its-own-and-claims-every-member-for-an-enclosures-limits
kind: issue
title: shared_area ends its readings by a spelling of its own, and claims every member of a box for limits an enclosure reaches
status: open
opened: 2026-12-24
priority: P2
cost: E
---


`shared_area` (`crates/topo/src/chart_region.rs`) asks its question
(`ChartRegionRead::Shared`) through the reader door. `AreaReport::stopped`
gives a reading's ending there by a match of its own: undecided on
`Escalated`'s margin, and `Unread` on every other refusal.
`ChartRegionError`'s `AttemptRefusal::ending` is the home of that, and says
otherwise of these:

- `EdgeScale` and `WitnessCellCapExceeded` can be reached by an enclosure
  where no member of the box reaches them. `Unread` claims every
  member, so an escalation beside one is recorded terminal where a smaller box
  may decide the pair.
- `TouchingBoundary` and `RayExhausted` are in band, on no margin, and end
  unsettled by their standing.

`AreaReport::Silent` ends `Unread` too where the interior witness declined
(`WitnessOutcome::Declined`), and where the outlines are not proved apart or
meeting (`Interiors::Unproven`). The witness's own doc says that what it does not
find is no claim about another member of a box.

Nothing certifies wrongly by this. An escalation read terminal ends the search
at a box that a split might have certified.

**Cure**: `stopped` takes `refusal.ending()`, and a declined witness and
unproven outlines end unsettled. It can cost leaves, since a pair recorded terminal today would be
split, so measure a boxed drive that meets a flush seat before and after.

Found in PR 10613's fix pass, whose readers call the region door and take the
trait's ending.
