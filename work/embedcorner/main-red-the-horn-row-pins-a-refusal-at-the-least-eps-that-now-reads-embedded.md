---
id: main-red-the-horn-row-pins-a-refusal-at-the-least-eps-that-now-reads-embedded
kind: issue
title: Main red (slow set) at ε 1.37e-12: rest_nested_strut's horn row pins WallsAtJoint a hundred units out at Interval, which reads Embedded since PR 8634
status: closed
closed: 2026-12-29
pr: 12144
opened: 2026-12-24
priority: P2
cost: E
---


`crates/sweep/tests/rest_nested_strut.rs`,
`a_horn_and_a_sector_at_a_fillets_joint_are_parted_in_every_pose`, is red
at the least admitted ε, 1.37e-12:

```
assertion `left == right` failed: Interval, Out: Embedded
  left: Some(Embedded)
 right: Some(WallsAtJoint(1.0))
```

It is on the slow list, so no per-PR run shows it. It passes at 1e-9 and
1e-6.

## Since when

PR 8634 (`embed/contact-depth`, merge `309ecd214c`), by a run of the row
at 1.37e-12 on that merge, which is red, and on its first parent
`4d3ef61c2d`, which passes.

## What it is

The cell is one that
`a-turned-horn-and-a-face-across-its-edge-refuse-across-it-at-interval-at-1e-12.md`
records as refused at this ε on the pair of tangent walls that share the
right joint alone. The same cell is pinned embedded at coarser ε, and at
`f64` at every ε, so the new answer looks right and the pin late. That is
not shown here. The turned cell, asked first, still refuses as it is
pinned, on that same pair. The assertion stops at the first cell that
differs, so the non-dyadic and mirrored cells after it are not read.

## Owed

Confirm that PR 8634 answers that pair soundly, pin what every `Interval`
cell of the row reads below ε 1e-9, and update the row named above.

## Resolution (EMBEDGATE, 2026-12-29, PR 12144)

**The answer is right.** The pair is the right fillet's cylinder wall and the
prism's wall over it. The block lies in `z ≤ 1` and the prism in `z ≥ 1`, so the
two walls meet in the plane `z = 1` alone, where they share the joint `(1, 1.4,
1)` and nothing else.

At 1.37e-12 on main `aae50539f22` every `Interval` cell reads `Embedded` but the
mirrored one, which refuses across the horn's edge as before. The row pins that
one alone, and the pin of the tangent walls is gone.
