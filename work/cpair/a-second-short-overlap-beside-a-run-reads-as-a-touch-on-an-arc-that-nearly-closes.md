---
id: a-second-short-overlap-beside-a-run-reads-as-a-touch-on-an-arc-that-nearly-closes
kind: issue
title: Two arcs of one circle share a run and overlap a second time by 10 to 20 ε: the second reads as a touch where the long arc's own ends are as near
status: open
opened: 2026-12-23
priority: P2
cost: E
---


Found by the differential of PR 10022's review fixes, on main too.
**Measured**, at `f64`.

## What is wrong

`crates/geom-brep/src/curve_pair.rs` `Found::finish` asks what lies between two
meetings (`stretches`) of spans of one curve only where no meeting lies inside
both. With a run on the list it asks nothing, since a run's own witnesses and
ends are meetings of one stretch.

Two arcs of one circle can overlap twice. Where one overlap is a run and the
other is 10 to 20 ε long, the second's middle is held undecided, and refuses
the pair, unless a listed meeting rings it. That takes the long arc's own two
ends about as near each other: 8 to 22 ε, by the second review's derivation.
In the 104 silent reads out of 76,214 they stand 9.1 to 19.6 ε apart. The
answer is then `Ok`: the run, and one point where the second overlap is.

A circle of radius 0.5, one arc from 0 to a turn less 15 ε, the other from a
turn less 1 rad to a turn and 15 ε.

## How bad

**P2, because** the pair is still read as sharing a run
(`Meetings::shares_a_run`), so no reader takes the two for clear. What goes unsaid is that they overlap in two
places. No body is known to have such an arc.

## Owed

Tried: the ends always joined, and `stretches` asked of every two neighbours of
which neither lies inside both. It leaves no silent read, and refuses 744 of
76,214 that are answered now, each on an arc whose ends stand about that near,
where the *gap* between two runs is as undecided as the overlap is here. By C5
that may be right; the price was not paid in that PR.

**Closes when** the pose above refuses or reads two runs.
