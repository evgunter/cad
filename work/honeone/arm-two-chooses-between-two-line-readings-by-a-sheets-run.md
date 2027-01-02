---
id: arm-two-chooses-between-two-line-readings-by-a-sheets-run
kind: issue
title: Arm 2 reads a line touch by the wedges or by the touch analysis, chosen by whether a sheet runs as far as the edge, though the wedges no longer weigh anything past a sheet's end
status: open
opened: 2026-12-29
priority: P2
cost: E
---

`crates/topo/src/census.rs` `wedges_answer_alone` compares every sheet's run
with the edge's length, and leaves a line touch of two solids to the touch
analysis where a sheet is shorter. It was put there (PR 9748) because the
wedges weighed every sheet at the edge's length, and so read past a short
sheet's end. They now weigh a planar sheet at its own run (`sheet_reach`), and
the comparison is asked of planar walls alone.

So the reason is gone, and one question is still read in two ways by a length
that has nothing to do with it. Not tried: what taking the comparison out
changes. The two differ on `census::edge_in_face_agreement`'s bodies at least
where a corner spike stands 0.12 ε inside a slab's side: the touch analysis
leaves it in band and the wedges read a rest.
