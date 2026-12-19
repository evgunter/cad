---
id: the-booleans-join-logs-edge-copies-its-lineage-does-not-read
kind: issue
title: The Boolean's chord join logs the edge copies it mints, and the Boolean's lineage does not read them
status: open
opened: 2026-12-15
priority: P3
cost: M
---

Filed by `heldrecords/edge-copies` (2026-12-15).

## What

`crates/topo/src/chord_join.rs` `ChordJoiner::join` now logs
`(copy, edge)` for every chord it mints where the adjacency skip let an
edge stand in for the segment's other chord (`JoinPlan`'s `stands_in`,
the `copies` list), in every lane. The split reads the list
(`ChordJoiner::take_copies`, `splitting::join::JoinRows`, then
`SplitNaming::edge_copies`). The Boolean's join
(`crates/topo/src/boolean/join.rs`, the two `ChordJoiner`s it runs per
operand) never takes it: its rows are dropped with the joiner.

So a chord a Boolean's join mints along a germ's locus edge
(`SegmentEdge::Locus`), or along a ring's closed edge
(`join_lone_ring`'s `LoneRing::Closed`), is stated nowhere in the
Boolean's lineage as a copy of that edge. Whether the Boolean's own
fates already hold it (its per-operand clone pieces, `ops::fate_of`)
was not checked: that lineage is built from other rows. Fixtures that
mint such copies are plentiful (the review of PR 9340 counted 226 topo
tests whose joins mint copies, 168 of them only inside a Boolean); none
was found where a record cites a copied edge through a Boolean.

## Owed

Read the copy rows into the Boolean's lineage where they state a copy
its fates miss, or show that every such chord is already an image of
the edge it copies, and say which. The split's principle
(`crates/topo/README.md`'s carry paragraph: a cut copies each cell
lying on it once per run of material it bounds there, and states each
copy where it mints it) is the standard either way.
