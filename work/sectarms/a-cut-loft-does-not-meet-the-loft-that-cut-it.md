---
id: a-cut-loft-does-not-meet-the-loft-that-cut-it
kind: issue
title: What one loft leaves of another refuses its next boolean with either: a cut loft and its tool, a union and its part
status: open
opened: 2026-12-29
priority: P0
cost: H
---


## What

Two crossing lofts build under every operation
([their row](two-crossing-lofts-refuse-every-boolean.md)), and the result then
refuses its next boolean with either of them. A part cut by a tool and joined
to it, or trimmed again, is ordinary authoring, so the row is P0.

Found by both reviews of PR 11582. Below: that branch at `10c66f1162a`, with
PRs 11663 and 12103 and commit `999fbaed1fa` in, ε 1e-9, release. Every refusal is typed, and nothing
wrong is built.

| | square rod | cylinders | cone and rod | barrels |
|---|---|---|---|---|
| (A ∖ B) ∪ B | 1 | 3 | 3 | 1 |
| B ∪ (A ∖ B) | 1 | 3 | 3 | 1 |
| (A ∖ B) ∖ B | 2 | 3 | 3 | 2 |
| (A ∖ B) ∩ B | empty, right | 3 | 3 | empty, right |
| (A ∖ B) ∪ (A ∩ B) | 4 | 3 | 3 | **builds A**, 5.792, 6 faces |
| (A ∪ B) ∖ B | 1 | 3 | 3 | 1 |
| (A ∪ B) ∩ A | 1 | 1 | 1 | 1 |
| (A ∪ B) ∪ A | 5 | 2 | 2 | 2 |

1. `EdgeCarrierUnsupported { site: GermFrame }`: the join has no frame for a
   germ on an edge of the crossing, whose carrier is a fit.
2. `CurvedBooleanUnsupported { kind: Nurbs }` on one of the uncut operand's
   walls.
3. `Escalated`, `Coincidence(SectorSide)` or `Coincidence(Sectors)`: a side
   read 1.3 ε (cylinders) and 2.2 ε (cone) from the partner, which is the fit
   of the crossing's own edge off the wall that it was cut by.
4. `OneRecordUncertified { OutlivesMerge, Unimplemented }`, after 23 s: the
   merge leaves two faces on one spline record, and an edge still between them
   does not certify in that record's chart. Before those PRs, `Join(SectionLoopUndecided)`.
5. `ShellWitnessExhausted`, as [a loft with its own
   copy](a-loft-refuses-every-boolean-with-its-own-copy.md).

Main before PR 11582 never got here, since the first operation refused.

## Traced (2026-12-30)

The same 32 cells (eight operations, four poses), 1e-9, release: on main at
`33004aa5df3`, and there with PR 12196 merged in (`492d36b8011`).

| | main | with 12196 |
|---|---|---|
| answers, right in volume and counts | 4 | 10 |
| refuses | 28 | 22 |

Main now builds (A ∖ B) ∪ (A ∩ B) on the square rod too. 12196 cures 1 in the
list above, ten cells: six then build, and four go on to what is below. The 22
that are left have three causes:

1. **A crossing's own edge is measured against a spline wall that the glue has
   no record of it on**, and reads 1.3 ε and 2.2 ε: `side_read` and
   `charged_read` in `boolean/sectors.rs`. The first six operations on the
   cylinders and on the cone, twelve cells. The edge is recorded on one of the
   tool's two walls, and the other is the next one round, which that wall runs
   into smoothly at the seam. The germs lane has the rule: an edge on a wall is
   on the face that the wall runs on into over a smooth rim.
2. **A spline face has no outward normal at a corner** by the door that
   `boolean/fate.rs`, `normal_at`, asks, from `places`, where a flush face's
   edge is placed. Nine cells on all four poses: (A ∖ B) ∖ B, (A ∪ B) ∩ A and
   (A ∪ B) ∪ A. Traced on the rod and the cylinders. The side notch lane has it.
3. **`ShellWitnessExhausted`**, the rod's (A ∪ B) ∪ A, as 5 above.

## The poses

Each loft has straight sides and stands on `z` unless said:

- **square rod**: A a square of half-width 1 over `z` −1 to 1; B one of 0.4,
  4 long about `(0.03, 0.1, 0.07)`, along `(1, 0.31, 0.24)`, its first axis
  towards `(0, 1, 0.3)`.
- **cylinders**: radii 1 and 0.6, each 4 long; B along `x` through the same
  point.
- **cone and rod**: radius 1 to 0.5 over `z` −1 to 1; a cylinder of 0.3, 4
  long, placed as the last.
- **barrels**: squares of half-width 1, 1.3 and 1 at `z` 0, 0.5 and 1,
  quadratic; B the same, turned 0.7 rad about `z` at `(0.9, 0.6, 0.2)`.

**Done when** each cell of the table holds: the first two rows are `A ∪ B`,
(A ∖ B) ∖ B is A ∖ B, (A ∖ B) ∪ (A ∩ B) is A, (A ∪ B) ∖ B is A ∖ B, (A ∪ B) ∩ A
is A and (A ∪ B) ∪ A is A ∪ B, in volume and in counts.
