---
id: link-lowest-on-a-least-at-two-candidates-or-an-end-on-a-tie-reads-an-order-chosen-tangent
kind: issue
title: Link::lowest_on: a least tied in value at two candidates, or at an end standing on a tie, reads an order-chosen one-sided tangent
status: closed
opened: 2026-12-09
closed: 2026-12-24
priority: P2
cost: M
---


`Link::lowest_on` folds its candidates' readings by `T::min`
(`crates/topo/src/link.rs:4114`), and `Dual::min` keeps the first of two
equal values. So where the least is reached at two candidates, or at one
whose value has two one-sided derivatives that no pair of nearest pieces
names, the Dual tangent is one side, chosen by candidate order. Review
R3 of PR 8797 found two shapes of this (probe `r3_valuetie`, run at
default ε, 1e-6 and 1e-12, all alike):

- **A plateau whose ends move apart.** On a block's corner, take a
  segment parallel to a face whose two ends stand equally far from it.
  Move one end along `z` and the other along `−z/2`. The least is the
  nearer end, so the true derivative is one-sided: fwd −0.5, bwd 1.0. The
  Dual reads 1.0, and with the ends swapped it reads −0.5. This happens
  both outside the material (v = 0.2) and inside it (v = −0.1). Moved
  rigidly, it reads 1.0 = 1.0 correctly. `face_reads_edge` folds a line
  edge's two end readings the same way, by `.min`
  (`crates/editor-core/src/eval/measure.rs:1281`).
- **An end standing on a two-face tie.** On a 90° knife, take a segment
  whose end lies in the bisector plane, moved generically. The end is
  clamped by `on_segment` (`crates/topo/src/link.rs:3803`), and it keeps
  the tie's grafted tangent through the clamp. The Dual reads 0.0354,
  against one-sided differences of fwd 0.919 and bwd 0.0354, so it reads
  one side. Lowered, it reads −0.0354, against fwd −0.0354 and bwd
  −0.919. Swapped, it reads the same as unswapped.

- **A plateau's points tied only to rounding.** Turn the block (the
  cone_oracle row `where_the_least_has_two_sides_it_reads_one`, turn 2).
  The plateau's candidate inside it can read an ulp below its ends and
  win the `T::min` fold (`crates/topo/src/link.rs:4114`). It carries its
  own motion: −0.2, against fwd −0.5 and bwd 1.0, which is between the
  sides but is neither. Main reads the same: the only nearest piece is
  the face.

Ev ratified on #8890 that an `f64` tangent carries a left and a right
slope. The unit that builds it,
`work/atrest/an-f64-dual-tangent-carries-left-and-right-slopes.md`,
turns this fold and the clamp into plain `min`/`max` per side, which
names both sides.

## Closed (2026-12-24, tracker clean-up): merged into `an-f64-dual-tangent-carries-left-and-right-slopes`

Carried under `## Merged from link-lowest-on-a-least-at-two-candidates-or-an-end-on-a-tie-reads-an-order-chosen-tangent` in `work/atrest/an-f64-dual-tangent-carries-left-and-right-slopes.md`.
