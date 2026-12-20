---
id: a-lily-spine-curl-wall-reads-itself-crossing-at-rest
kind: issue
title: A lily blade whose spine curls 9 rad over 17 stations reads its own wall crossing itself at rest (BoundaryMeetsItself, 1.3e-14 m)
status: open
opened: 2026-12-20
priority: P1
cost: E
---

## Finding

`demo-tour::all lily::review_probes::the_spine_curl_wall_re_measured`
(`demos/tour/tests/lily.rs:1453`, its assert at `:1472`) is red in PR 9561's CI on head `a666bdfbe3` (run 50244822523),
`demos (tour + wild)` job 154966698050. The blade at curl 9 rad over 17
stations is refused: `LoftError::SelfIntersecting`, two `LoftedMeeting`s on
`Wall { loop_index: 0, segment: 1, sub_arc: 0, slab: 0 }`, sections
`0..=16`, at stations `(0.570, 0.294)` and `(0.0153, 0.990)`. The witness
points are "at most 1.27e-14 m apart", and the finding is
`BoundaryMeetsItself { faces: [4v1, 4v1] }`: one face against itself.

It is gate-carried. It fails the same way locally on gate `10dca666b7`
with only the demos root's `max_decisions` fix applied (that fix landed
on PR 9561). No gate PR ran the demos' tests before 9561, because the
tour did not compile against the gate since PR 9539.

It is P1: a valid demo body refused at the default ε. The row asserts that
every curl in `[0.45, …, 13.0]` lofts.

## Fix

Read whether the wall truly meets itself at 9 rad (a spine curl that
folds the blade). If it does, the pin moves to the refusal. If not, trace
why the at-rest gate's question finds two points of one face 1e-14 m apart
off every shared cell.
