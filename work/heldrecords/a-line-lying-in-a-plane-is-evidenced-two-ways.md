---
id: a-line-lying-in-a-plane-is-evidenced-two-ways
kind: issue
title: A line lying in a plane is evidenced two ways: the Boolean cites its ends' rows, the split mints an edge row at the worse end
status: open
opened: 2026-12-06
priority: P2
cost: M
---


Filed by HELDRECORDS' `stack-land` lane (PR 7481's merge of main, on the
orchestrator's ruling of the `Lies`-margin fork, 2026-12-06).

## What

Two doors put a line edge in a plane and evidence it differently.

- The Boolean's `settle_in_plane` (`crates/topo/src/boolean/reduce.rs`)
  records each piece of a line lying in a planar face citing the records
  that placed the piece's two ends on the face
  (`ContactAcc::placed_on`). It mints no row of the edge itself.
- The split's `edge_in_plane` (`crates/topo/src/splitting/mod.rs`) mints a
  `DecisionSite::SplitOn` row of the operand line, its margin the worse of
  its two ends' ON margins (`MarginDiag::worst`), and the slit's or the
  pinch's record cites that one row.

Both rest on the same argument (a line's residual is affine, so its ends
decide it). But a reader of the records sees two shapes of one fact: an
edge row on one door, two vertex rows on the other.

## Owed

One evidence shape for a line lying in a plane, with the door that does
not use it brought to it. The choice is whether the edge gets a row of
its own or its ends' rows are what is cited.
