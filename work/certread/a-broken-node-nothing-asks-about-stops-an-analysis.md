---
id: a-broken-node-nothing-asks-about-stops-an-analysis
kind: issue
title: a drive, a Monte-Carlo run and a range refuse on any node that does not build, though the question does not read it
status: open
opened: 2026-12-23
priority: P3
cost: M
---


## Finding

`first_unusable` (`crates/editor-core/src/drive.rs`) walks every node of
the nominal build and names the first that has no value. Three doors
refuse on it: a drive's witness (`DriveRefusal::WitnessDoesNotBuild`), a
Monte-Carlo run's nominal (`McRefusal::NominalDoesNotBuild`) and a
range's admission (`range::admit`). None asks whether the question reads
that node. So a boolean that refuses in one corner of a document stops
the stackup of a measure that shares nothing with it.

## The case that showed it

An outline half drawn, which nothing reads, stopped all three
(`crates/editor-core/tests/review_outline_held.rs`,
`an_unread_unfinished_outline_stops_no_monte_carlo` and the two rows
after it). That case is answered: an outline only unfinished
(`Evaluation::unfinished`) is not one of the nodes `first_unusable`
judges, and a drive's leaves leave it out of what they compare. A node
that is *wrong* and unread still stops them.

## What to decide

Whether such a run answers about what it reads and says beside the answer
which nodes did not build, or goes on refusing. A person notices the
difference, so it is a decision. The row
`work/perf/an-analysis-of-one-measure-replays-nodes-the-measure-does-not-read.md`
asks the same of the cost, and names this refusal as what to settle first.
