---
id: two-meetings-in-an-order-a-box-leaves-open-are-asked-apart-between-the-wrong-neighbours
kind: issue
title: Two meetings whose order a box leaves open are put in either order, and only neighbours are asked whether they stand apart
status: open
opened: 2026-12-25
priority: P1
cost: M
---

## What

`stretches` (`crates/geom-brep/src/curve_pair.rs`) asks whether every two
meetings of a pair of spans that stand next to each other along the first are
two crossings and not one run: the point halfway between them has to read
definitely off the second. It puts the meetings in order by `param_order`, and
where a box leaves two in an open order it keeps them as they came. A member
may have them the other way round, and its neighbours are then others: the
point between those was never asked for.

The open order is on the log, but `topo`'s `meet_unlogged` drops the log of a
meeting that answered (ledger row F54). So a leaf can certify on it.

**Not shown.** By reading, a member whose own neighbours do not read apart
refuses (`MeetRead::Stretch`), and a refusal contradicts nothing. No pair that
certifies wrongly by it was looked for.

It is the shape of the reading `runs_cover` (`crates/topo/src/census/curved.rs`)
replaced: a sort that a box leaves open, whose answer is read off neighbours.

## What is owed

Measure first: of the drawn pairs, how many have two meetings in an open order,
at `f64` and over a box, and how many refuse under each cure:
- an open order between two meetings of two stretches escalates, as the
  meeting's fault;
- the point is asked between every two meetings that may stand next to each
  other. This refuses nothing that answers now for its order alone.
