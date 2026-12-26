---
id: a-second-one-sided-door-in-the-pair-poses-drops-the-reading-that-tells-one-line-from-two
kind: issue
title: first_road, a second one-sided door in the pair poses, drops the reading that tells one line from two
status: open
opened: 2026-12-25
priority: P1
---

`first_road` (`crates/geom-brep/src/curve_pair/pose.rs`) tries a reading before
a longer one: a yes goes on the record, and anything else, an undecided reading
too, is dropped whole. It is `k_stats::one_sided` written a second time, with
11 callers. The audit of that door
(`a-one-sided-tests-other-road-may-answer-otherwise-and-the-box-forgets-the-reading`)
found it.

## The one that answers otherwise

**`is_whole`**, in the line-line arm at `Beside::Ends`: two segments end to end.
Shown that their four ends are on one line, the pair is `Pose::Coincident`, and
`Meetings::shared` is `Some`. Not shown, it is a crossing or no pose, and
`shared` is `None`. Over a box that straddles, nothing on the record says so.

Drawn at `meet`, 12,000 pairs, `Interval` against `f64`, ε 1e-9: of the 1,961
boxes with their middle's answer and record, 33 hold a member with the other
answer. The meeting at the end is the same in all of them.

## It reaches no body that was found

- **By reading.** `topo/src/boolean/overlap.rs:816, 824, 841` read it as
  `one_curve`, only of an edge that a piece's middle lies on, and not on a
  vertex of it. Two edges end to end share no more than the band, so such a
  middle is within ε of the edge's end, and is read as its vertex. The others
  ask `shares_a_run`, which wants a meeting inside both spans, and there is none.
- **By a draw** (`attempts/one-sided-audit-draws`, `27e40dbdcc`): two blocks, corner to
  corner or side by side, one edge leaning by about ε, at `Sym<Interval>`.

| Asked | Aimed at the turn: boxes, and what they do | At random: certifying boxes | A member otherwise, or refusing |
|---|---|---|---|
| `region_meeting` of the tops | 12, all answer | 82 of 200 | 0 |
| union | 24, all refuse, each with an escalation | 28 of 160 | 0 |
| cut | 24, all refuse, each with an escalation | 28 of 160 | 0 |

**The limits.** A body was compared by whether it builds and by its counts of
solids, shells, faces, edges and vertices, and not by its geometry, and
`validate_geometric` was not run on the results. The random draw of
`region_meeting` was stopped at 200 of its 400.

**Another reading refuses the aimed booleans, and it is not known which.** A
change that lifts it, or takes it off the record, would expose this one.

## The other ten

| Caller | A no | |
|---|---|---|
| `plane.rs` `span`, `EndOff` | the span stands, where a yes **refuses** | a member can refuse inside a box that answers; its doc accepts it. By reading |
| `in_zero`, `found_run`, `owed`'s `across` | a second root is offered, which has to come to the meeting already found | **not settled** |
| `crosses`, beside `is_whole` | no pose, where a yes is a crossing | no difference in the draw at `meet` but `shared` |
| `held_off`, `spans_apart`, `past`, `proved`, `one_curve` | the longer reading answers | a prune or a proof, sound by reading |

## `beside`, the same shape through no door

`beside` (`curve_pair/pose.rs`) asks `EdgePairPose::Overlap` of two lines, and
splices its record superseded. A definite overlap goes on to answer `Run`,
`Crossing` or `Apart`; an undecided one answers `Ends` or `Open`. So the yes has
answers of its own, and the box forgets the reading. By reading, not drawn.
BOXFINISH saw it in a flush union over a corner's slide, whose record read Zero at
the nominal and nothing over the box.

## Done

`first_road` is gone, its callers ask the one door, `is_whole` keeps a reading
that straddles, `beside` too, and the three not settled are drawn. `pose.rs` is also in PRs
11050 and 10980: ask that lane before touching it.

## Read 2026-12-26 (nothing run)

Still so in this checkout for both. `first_road` drops a reading that is not
the answer by `dropped_under("F84")`, an undecided one too. In `beside`, `past`
turns an undecided `EdgePairPose::Overlap` into "not positive", which answers
`Ends` or `Open(None)` as an `Ok`, and the `Ok` arm ends in
`splice_superseded`. Only an undecided `Offset` keeps its record there
(`Beside::Open(Some(..))`), so the overlap has no such way out yet.
