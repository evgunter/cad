---
id: a-joins-first-chord-along-an-edge-knows-which-piece-is-empty
kind: issue
title: A join along an edge knows which piece is empty, so a hole need not wait for the next chord
status: open
opened: 2026-12-26
priority: P3
cost: M
---


## What

Where a section segment runs along an edge the face already has, that edge
stands in for one of the section's two chords (`JoinPlan`'s `stands_in`,
`crates/topo/src/chord_join.rs`). The other chord's `mef` walls off the edge
closed by its copy: the sliver between the two chords, which has no area. So
the new face holds none of the old one's holes, and that is known when the
chord is planned.

Ring re-homing does not use it. It reads the two pieces instead
(`LoopLegs::sliver_width`), and where neither's loop says which is empty (a
ball's whole seam) it lets the hole wait until a later chord shows it
(`Pending::Tied`, `ChordJoiner::settle_ties`).

## What it would save

`Pending::Tied`, `settle_ties`, `either_has_width`, `may_lie_in` and the
readers' care for a waiting ring, if every tie comes from such a chord. In the
review of PR 11306 and in its own runs over 1,100 holes waited, and every one
was on the right piece, as this argument says.

## To check first

- Whether a tie can come from any other join: a tool's side a hair off the
  seam is no section along the edge by its locus, so it may mint both chords.
- The split's joins, which order their halves by no reading.
- What the reading of the width is still needed for then.
