---
id: a-run-that-folds-back-is-known-by-its-zero-area-and-an-errors-text
kind: issue
title: The Boolean joiner knows a run that folds back on itself by a Zero area and by an error's text
status: closed
opened: 2026-12-23
priority: P1
cost: M
parent: a-mean-width-or-thickness-is-not-a-distance-margin
branch: scalar/a-run-that-folds-back-is-known-by-its-edges
closed: 2026-12-24
pr: 10104
---

## What is wrong

When the Boolean's joiner closes a ring run with a chord
(`boolean::join::ring_run_ccw`, `crates/topo/src/boolean/join.rs:4448` at
`46999ec16`), the run may enclose nothing: it goes out along one edge and
back along the same place. Which face goes on which side is then a fact
that the operation already holds, a tie (`PierceRingRecord::ties`) or a
glued slit. The joiner finds this out by measuring:

- it divides the run's area by its perimeter, and asks the tie only where
  that reads Zero (`ring_winding_order`, `join.rs:4763`). A mean width
  decides nothing against ε (DESIGN `[intrinsic.epsilon]`), and a tie
  holds only two germs' order at one vertex, so it says nothing of where
  the run goes next;
- with no tie it raises a desync, and `pinch_ray_refusal`
  (`join.rs:4560`) and `glued_slit_roles` (`join.rs:4668`) then compare
  that error's *text* (`DEGENERATE_RING_WINDING`, `join.rs:4745`) to
  choose the slit's order.

## What to build

Ask what the operation has recorded first, before any area.

- **A place is a vertex up to what the operation has recorded as one
  place**: its point key, which a null edge's two ends share, and a vertex
  contact or a pierce, by which two vertices of one operand are both tied
  to one vertex of the other.
- **Two straight edges between the same two places are one segment.** Two
  of them on the run, run opposite ways, bound nothing and are left out,
  whoever minted them. So are the two halves of one edge, two curved
  chords that one join minted along one segment, and null edges.

If one straight edge is left and the chord is straight, the run goes back
along its chord and encloses nothing, and its order is the record's: the
tie's, or the glued slit's. Otherwise `2·A/P` decides. Nothing is one
place because it computes near.

**One kind of run goes back along its chord with no record of it**: out
along two collinear edges and back along one chord, past a vertex that the
operation never put on the chord. Where the area reads Zero, and only
there, the joiner asks of a run whose edges left over and chord are all
straight whether each corner left stands within ε of the chord. If each
does, the run is within ε of the chord all along, bounds nothing, and the
record orders it. Two lobes that cancel have a corner off the chord, and
refuse. This is a distance, not a mean width. It goes when
[the chord is divided at that vertex](../cleavetail/a-chord-past-a-vertex-of-its-own-line-is-not-divided-there.md).

A type, not a text, carries "this run encloses nothing" from where it is
found to where the slit's order is read, and a Zero area with no such
structure is a refusal of its own.

A curved edge left over takes the area path, whatever closes it: two
curved edges between the same two places may be two arcs, and nothing
recorded says which. Where such a run does enclose nothing, and its area
does not decide, it refuses.

What replaces `2·A/P` for a run that
does enclose something is not this row's: it stays with the parent.

## Measured (2026-12-23)

`topo` and `sweep`, by a temporary build at opt-level 1 that logged, for
each ring run, whether `folds_back` says it folds and what its area reads.
The fast sets, the planted rows left out:

| runs | default ε | `1e-6` | `1e-12` |
| --- | --- | --- | --- |
| Zero, folds back (all on planes, all with a tie) | 18 | 18 | 18 |
| Zero, does not fold back | 0 | 0 | 0 |
| **definite, folds back** | **0** | **0** | **0** |
| definite, does not fold back | 1890 | 1863 | 1855 |
| the area refuses, does not fold back | 5 | 5 | 5 |

- A drum's wall gives runs that the suites do not hold: over the 972
  carried runs of a family of two lumps touching along a ruling, 108 fold
  back, each with a tie, and the area refuses all 108. The other 864 are
  definite, and none of them folds back.
- 36 of the 108 pass two arcs that one join minted, which `twins` alone
  shows to be one segment.
- A run with a slit and no tie is in the slow set (`topo`'s keel rows).

## Closed by PR 10104 (2026-12-24)

The joiner asks what the operation has recorded before it reads any area (`folds_back`,
`crates/topo/src/boolean/join.rs`), and a run that folds back takes its order from the tie or the glued
slit. No error's text is compared any more: `RunTurn` carries "this run encloses nothing" to where the
slit's order is read, and a zero area with no such structure is a refusal of its own.

One kind of run is still known by a reading and not by a record: out along two collinear edges and back
along one chord, past a vertex that the operation never put on the chord (`corners_on_chord`). It goes with
`work/cleavetail/a-chord-past-a-vertex-of-its-own-line-is-not-divided-there.md`. What replaces `2·A/P` for
a run that encloses something is the parent's.
