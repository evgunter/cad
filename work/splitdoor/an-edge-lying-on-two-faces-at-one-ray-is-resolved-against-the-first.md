---
id: an-edge-lying-on-two-faces-at-one-ray-is-resolved-against-the-first
kind: issue
title: An edge read on two of the other solid's faces along one ray is resolved against the first alone
status: open
opened: 2026-12-26
priority: P3
cost: M
---


Found by the sweep of `splitdoor/germ-in-band` (PR 11515), by reading only. No body is known to reach it.

`crates/topo/src/boolean/recl.rs` `resolve_edge_sector` takes one reference sector for an edge's event, the first record's (`find_ref_sector`). Where the edge reads `On` against two faces of the other solid, and no edge of that solid reads `On` the ray, the second face's crossing is dropped with the event. The bisector's graze had the same gap, and `resolve_bisector_grazes` closes it there: two faces of a ridge that rises off a plane within the band both hold the bisector.

For a real edge both faces hold it at its own length, so the ridge between them lies within the band of it that far. The reduction then splits the longer of the two at the shorter one's far end, both read at one length, and the event is one of two edges. That argument is not checked by a row. If it fails, the survivors' count is odd, and `insert::plan_null_pairs` refuses as a fault.

To do: look for a pose (a ridge along a short edge of the other solid, in the band's gap at its far end), and then either resolve one crossing per face as the graze does, or pin why none is there.
