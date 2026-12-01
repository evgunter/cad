---
id: the-unfinished-reach-doors-and-a-stored-turns-bound-from-above-have-no-behavioural-case
kind: issue
title: topo: the three doors that read their reach unfinished, and a stored edge's turn on the mark, have no behavioural test
status: open
opened: 2026-12-01
---


## What

PR 7262's mutants show two gaps.

**Three doors are held only by a source check.** They read their reaches
unfinished:
- `euler::certify_rebased_run` (`crates/topo/src/euler.rs:4034`);
- `attach::set_face_surfaces_certifying` (`crates/topo/src/attach.rs:363`);
- the boolean graft (`crates/topo/src/boolean/combine.rs:967`).

Swapping any of them back to a finished read
fails only `the_unfinished_doors_read_their_reaches_unfinished`
(`crates/topo/src/wedge_reach.rs:563`), which looks for the call in the
source. No test reaches one of those doors with a Zero whose bound from
above a stale cover would serve. `topo --lib` and the sweep corpus stay
green under each mutant.

**A stored edge's turn on the mark.** `TurnReach::of`
(`crates/topo/src/pcurves/decision.rs:232`) carries a stored edge's bound
from above to the turn on the singular set (`stored_reach`,
`crates/topo/src/pcurves/decision.rs:371`). Dropping it moves no test. No
turn on the mark in the corpus reads a stored edge's reach. The pole cap's
turns are minted faces (`edge_reach`).

## Fix shape

For each door, a case where the reading there is a Zero at the bound from
below, and the stale cover would read a Zero at the bound from above and
serve it. The test asserts that the door refuses. Also a joint on a
sphere's pole, between two stored edges, whose gap lies on the mark.

## Done when

Each of the four mutants fails a behavioural test.
