---
id: a-pair-not-shown-apart-and-then-answered-leaves-its-gap-open-at-a-moved-edge-and-a-drafted-wall
kind: issue
title: A pair not shown apart, and then answered, leaves the gap open: a replaced face's moved edges, and a drafted wall against a curved face
status: open
opened: 2026-12-26
priority: P2
cost: E
---

**Found by reading, not measured** (the review of PR 11247). Two callers ask whether a direction parts two
items, and read the pair whole where none does. Where that reading answers, the gap that the test left
undecided stays on the record beside the answer, so a box is split for it:

| who asks | what is read behind it |
|---|---|
| `crates/topo/src/replace_face.rs`, `moved_edges_apart` (`separating::apart`) | `census::meet_off_joints`, which may answer `OnlyJoined` |
| `crates/topo/src/draft.rs`, `faces_stand_apart` (`census::faces_apart`) | `clearance::embedded`, which may answer `Embedded` |

PR 11247 cures the same in the Boolean's two callers. The test is held off the record
(`separating::unparted`), the reading behind it says what the pair holds (`PairHolds`: clear, or a point
shared, or neither), and the test stays only for the last, ahead of the pair's own reading.

**To settle first:** the operands' axes. Neither caller has any to hand (both pass none), and `unparted`
takes them. Two edges that share a joint meet there, so `OnlyJoined` is not "clear": say what a member that
the test parts would have answered.

**Closes when** both leave nothing of the test beside an answer, each with a row over a box, or this row says
why one should not.

