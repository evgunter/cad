---
id: a-clamped-splines-kept-edge-is-picked-past-an-undecided-reach
kind: issue
title: Which of two clamped splines a join keeps is picked past an undecided reach
status: open
opened: 2026-12-25
priority: P2
---

Where two clamped splines stated apart meet at a joinable vertex,
`only_the_first_reaches` (`crates/topo/src/boolean/edge_join.rs`) keeps the
first if it runs on over the second and the second does not over the first. It
matches `Ok(Some(_))` alone, so a reach that the band leaves undecided, or a
walk that could not run, counts as one that does not reach. If the first
reaches and the second's reading is undecided, the first is kept.

The join that is then built is right, since the first is read to run on over
the whole of the second. But which edge stays is picked by an undecided
reading that refuses nothing, so a box and its witness can keep different
edges, and a reading in the band goes by where `[verdicts]` has it escalate.

Read, not run: no body is known that reaches it. Two pieces of one statement
do not come here: neither is asked, and the second is kept.
