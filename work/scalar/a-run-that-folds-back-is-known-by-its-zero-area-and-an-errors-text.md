---
id: a-run-that-folds-back-is-known-by-its-zero-area-and-an-errors-text
kind: issue
title: The Boolean joiner knows a run that folds back on itself by a Zero area and by an error's text
status: open
opened: 2026-12-23
priority: P1
cost: M
parent: a-mean-width-or-thickness-is-not-a-distance-margin
branch: scalar/a-run-that-folds-back-is-known-by-its-edges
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

Ask the structure first, before any area. Walk the run once, and leave out

1. null edges;
2. each edge that the run goes along both ways;
3. two chords that one join minted along one segment, where both are on
   the run.

If what is left is one edge that lies in the same place as the chord
about to be minted, the run encloses nothing, and its order is the
record's: the tie's, or the glued slit's. Otherwise `2·A/P` decides.
*Same place* is decided from keys: two straight edges with the same two
end point keys are one segment. A curved edge also needs the same section
curve; where that cannot be shown from what is stored, the run is not
"folded back", and is wound by its area.

A type, not a text, carries "this run encloses nothing" from where it is
found to where the slit's order is read, and a Zero area with no such
structure is a refusal of its own. What replaces `2·A/P` for a run that
does enclose something is not this row's: it stays with the parent.

## Measured (2026-12-23)

`topo` and `sweep`, each ring run read both ways by a temporary build
(the old area-then-tie answer beside the new one), on the tree of
`25d30e264` at opt-level 1.

| runs | default ε | `1e-6` | `1e-12` |
| --- | --- | --- | --- |
| Zero, with a tie, folds back | 102 | 102 | 102 |
| Zero, no tie, folds back | 68 | 68 | 68 |
| Zero, does not fold back | 0 | 0 | 0 |
| definite or refused, folds back | 0 | 0 | 0 |
| definite, with a tie at its end | 36 | 36 | 36 |
| new answer differs from the old | 0 | 0 | 0 |

- All 170 are on planes, come down to one straight edge with the chord's
  two end point keys, and are in four `topo` test files. 33 need step 3.
  None holds an edge run both ways, so step 2 is held by the planted row
  alone. The planted rows' own seven folded runs are not counted.
- No ring run on a wall, a quadric or a carried chord read Zero.
- The default ε ran both crates' fast and slow sets. The other two ran the
  fast set, `topo`'s integration tests, and each slow test that winds a
  planar ring at the default ε. Each test had a time cap, so a test that
  met it is read only up to the cap: 286, 59 and 78 tests.
