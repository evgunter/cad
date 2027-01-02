---
id: a-touch-in-band-beside-a-confirmed-pair-is-read-for-no-side
kind: issue
title: A touch whose own meeting reads in band beside a confirmed face pair is the pair's, and nothing reads its sides
status: open
opened: 2026-12-25
priority: P2
cost: M
refs: [a-confirmed-face-pair-swallows-the-crossing-lanes-side-verdict]
---

## What

A confirmed face pair answers for a touch in the closure of its overlap, in
the band too (`crates/topo/README.md`, "Confirmed pairs"). For its sides the
touch is left to the touch analysis: `Declared::answer`
(`crates/topo/src/census.rs`) turns the lane's unrecorded finding into a site
in `Declared::vouched`. A lane that escalated has no such finding, only a
`CensusEscalated` or a `CensusUnsupported`, and `answer` drops those. So
the touch is no site, and no reading says that its materials keep apart.

Found by reading, while `record-sides` was built; main did the same. No body
has been built that passes a crossing by it.

## Why P2

The page marks it *Not yet*. It takes a meeting read in band beside a
confirmed pair, with an overlap that no other touch of the two solids shows,
and none is known.

## Owed

A site for the lane's pair of cells whatever the lane read. The page lets a
valid seat's corner read in band there and pass, so measure first which
bodies a strict reading would refuse.
