---
id: the-standing-row-reads-boundary-meets-itself-aborting-where-its-ending-offers-a-lever
kind: issue
title: The standing agreement row finds BoundaryMeetsItself aborting where its ending offers a lever
status: open
opened: 2026-12-17
priority: P2
cost: E
---

## Finding

CI's `test (kernel)` job on PR 9553 (run 50141295039, job 154615775132, head `dd8728c2c3`, default ε, `--profile ci`) reds `topo finish::standing_tests::a_finding_stands_as_its_ending_reads`
(`crates/topo/src/finish.rs:3335`): "1 disagree: BoundaryMeetsItself
Some(Lever) Err(Aborts)". The ending of `BoundaryMeetsItself` reads a
lever, but the finding's standing aborts. The same red appears in a local
topo run on PR 9542's branch merged with the gate (2026-12-17).

`BoundaryMeetsItself` is the at-rest gate's finding, and it is in `crates/`
on the gate only, not on main `2bc8597ba0`. So the gate brought this
disagreement. Which merge did has not been traced.
`work/embedcorner/findings-that-abort-though-not-definite.md` holds the
neighbouring question for findings whose payload mixes classes; it does
not name this one.

## Fix

Decide `BoundaryMeetsItself`'s class: either the ending stops offering a
lever, or the standing reads it as one. That is the finish's call, so it
goes to the at-rest gate's owner.
