---
id: two-implicit-faces-are-read-in-two-orders-and-the-first-ones-escalation-stays-where-the-second-clears
kind: issue
title: Two implicit faces are read in two orders, and the first order's escalation stays on the node where the second clears
status: open
opened: 2026-12-24
priority: P2
cost: C
---


`read_implicit` (`crates/geom-brep/src/pair_section/spline_implicit/faces.rs:514`)
reads two implicit faces twice, each in turn as the wall, and clears where
either order does. The two are attempts at one question, and they are not
run through the reader door. Where the first order declines on an undecided
reading and the second clears, `clears`
(`crates/topo/src/boolean/faces_first.rs:44`) splices the whole log, so the
first order's escalation is on the node beside an answer that does not rest
on it.

It costs a leaf its answer at no point: the pair is cleared either way. It
costs a box drive a bisection, since a leaf with an escalation on its log is
split. Found by reading; no leaf that shows it has been looked for.

The cure is `geom_core::k_stats::read_in_turn` over the two orders, or the
first order's log spliced as superseded where the second clears. A row would
be a pair whose first order declines undecided and whose second clears, with
no escalation left on the record.
