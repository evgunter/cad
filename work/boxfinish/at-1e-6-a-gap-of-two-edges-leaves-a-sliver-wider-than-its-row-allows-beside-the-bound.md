---
id: at-1e-6-a-gap-of-two-edges-leaves-a-sliver-wider-than-its-row-allows-beside-the-bound
kind: issue
title: At 1e-6 the gap of two edges' drive refuses a sliver further from the bound than its row allows, since PR 11942
status: open
opened: 2026-12-28
priority: P2
cost: E
---


`editor-core::all a_gap_of_two_edges_covers_every_member_of_its_box::an_assertion_on_a_gap_does_not_hold_over_a_box_whose_member_violates_it`
(`crates/editor-core/tests/a_gap_of_two_edges_covers_every_member_of_its_box.rs`)
asks that every leaf the drive refuses stands within 1e-4·h of where the gap
meets its asserted bound. At ε 1e-6 one does not:

```
[-0.835938, -0.833984]h is refused away from the bound: SliverTerminal { predicate: "editor_core::AssertionRead::Bound" }
```

**Since BOXFINISH PR 11942** ("A link's least leaves no route on the record",
merge `3de731f9a22`): at 1e-6 its first parent `5696bd818a3` passes, and the
merge fails so. PR 11849's merge `8779e7a8cf6`, which added the row, passes
too. The same on main `97d835719df` (2026-12-28). The nightly of 2026-12-28
(run 52231440220) was the first to run it after the merge. At the default ε
and the least ε the row holds.

PR 11942 drives the document to its end, where it used to run out, and says
that the refused leaves close in on the bound and that a leaf also stays
refused where a segment's end stands in band of a face's plane. At 1e-6 the
band is a thousand times wider, so a sliver this far off may be the second
kind, or the row's 1e-4·h may want to scale with ε. Not looked into.

The row is pinned red at 1e-6 on that stop (GREEN, lane C, round 14).

## Done when

Each leaf refused at 1e-6 is shown to be where the gap meets its bound, or
the row's allowance is set from the ε with the sentence that says why, and the
wrapper comes off.
